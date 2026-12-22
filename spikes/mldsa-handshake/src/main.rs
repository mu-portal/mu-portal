//! Runs each check of the spike and prints the results as JSON. The exit status is 1 if a check
//! gives another result than the decision page states.

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use mldsa_handshake::api::{Call, TlsTransport, VERSION, router, serve};
use mldsa_handshake::memory::{Done, handshake};
use mldsa_handshake::{Form, Identity, KeyType, PublicKey, Trust, client_config, server_config};
use mu_client::PortalClient;
use rustls::HandshakeKind;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::sync::mpsc;

const ROUNDS: usize = 1000;
const FORMS: [Form; 2] = [Form::RawKey, Form::SelfSigned];

fn only(key: PublicKey) -> Trust {
    Arc::new(move |peer| *peer == key)
}

/// The checks that failed.
#[derive(Default)]
struct Failures(Vec<String>);

impl Failures {
    fn expect(&mut self, held: bool, what: impl Into<String>) {
        if !held {
            self.0.push(what.into());
        }
    }
}

fn micros(duration: Duration) -> f64 {
    (duration.as_secs_f64() * 1e7).round() / 10.0
}

/// Describes a handshake that succeeded.
fn describe(form: Form, done: &Done) -> Value {
    json!({
        "client_bytes": done.client_bytes,
        "server_bytes": done.server_bytes,
        "flights": done.flights,
        "kind": format!("{:?}", done.server.handshake_kind()),
        "protocol": format!("{:?}", done.server.protocol_version()),
        "key_exchange": format!("{:?}", done.server.negotiated_key_exchange_group().map(|group| group.name())),
        "cipher_suite": format!("{:?}", done.server.negotiated_cipher_suite().map(|suite| suite.suite())),
        "server_reads_device_key": format!("{:?}", PublicKey::of_peer(form, &done.server)),
        "device_reads_server_key": format!("{:?}", PublicKey::of_peer(form, &done.client)),
    })
}

/// One handshake with both keys, its sizes, and the time of many.
fn measure(form: Form, key_type: KeyType, failures: &mut Failures) -> Value {
    let (server, device) = (Identity::generate(key_type), Identity::generate(key_type));
    let server_side = Arc::new(server_config(
        form,
        server.certified(form),
        key_type,
        only(device.public_key()),
    ));
    let client_side = Arc::new(client_config(
        form,
        device.certified(form),
        key_type,
        only(server.public_key()),
    ));
    let done = handshake(&client_side, &server_side);
    let what = format!("{form:?} {key_type:?}");
    failures.expect(done.error.is_none(), format!("{what}: {:?}", done.error));
    failures.expect(
        PublicKey::of_peer(form, &done.server) == Some(device.public_key()),
        format!("{what}: the server reads the key of the device"),
    );
    failures.expect(
        PublicKey::of_peer(form, &done.client) == Some(server.public_key()),
        format!("{what}: the device reads the key of the server"),
    );

    let mut times: Vec<Duration> = (0..ROUNDS)
        .map(|_| {
            let start = Instant::now();
            let done = handshake(&client_side, &server_side);
            let time = start.elapsed();
            failures.expect(done.error.is_none(), format!("{what}: a timed handshake"));
            time
        })
        .collect();
    times.sort_unstable();

    json!({
        "form": format!("{form:?}"),
        "key": format!("{key_type:?}"),
        "private_key_file_bytes": server.pkcs8().len(),
        "public_key_bytes": server.public_key().der().len(),
        "entry_bytes": server.entry(form).len(),
        "handshake": describe(form, &done),
        "both_sides_micros": {
            "rounds": ROUNDS,
            "median": micros(times[ROUNDS / 2]),
            "p95": micros(times[ROUNDS * 95 / 100]),
            "max": micros(times[ROUNDS - 1]),
        },
    })
}

/// The handshakes that must fail.
fn refusals(form: Form, failures: &mut Failures) -> Value {
    let key_type = KeyType::MlDsa65;
    let (server, device, other) = (
        Identity::generate(key_type),
        Identity::generate(key_type),
        Identity::generate(key_type),
    );
    let ed25519 = Identity::generate(KeyType::Ed25519);
    let server_side = |own| {
        Arc::new(server_config(
            form,
            own,
            key_type,
            only(device.public_key()),
        ))
    };
    let client_side = |own| {
        Arc::new(client_config(
            form,
            own,
            key_type,
            only(server.public_key()),
        ))
    };
    let cases = [
        (
            "a device that is not paired",
            client_side(other.certified(form)),
            server_side(server.certified(form)),
        ),
        (
            "a server with another key",
            client_side(device.certified(form)),
            server_side(other.certified(form)),
        ),
        (
            "a client that shows the key of the device and signs with its own",
            client_side(other.certified_as(device.entry(form))),
            server_side(server.certified(form)),
        ),
        (
            "a server that shows the right key and signs with its own",
            client_side(device.certified(form)),
            server_side(other.certified_as(server.entry(form))),
        ),
        (
            "a device with an Ed25519 key",
            client_side(ed25519.certified(form)),
            server_side(server.certified(form)),
        ),
    ];
    cases
        .into_iter()
        .map(|(case, client, server)| {
            let done = handshake(&client, &server);
            failures.expect(done.error.is_some(), format!("{form:?}: {case} is refused"));
            json!({
                "case": case,
                "refused_by": done.error.as_ref().map(|(side, _)| format!("{side:?}")),
                "error": done.error.as_ref().map(|(_, error)| error.to_string()),
                "the_other_side_reads": done.alert.as_ref().map(ToString::to_string),
                "client_had_finished": !done.client.is_handshaking(),
            })
        })
        .collect()
}

/// A device connects, the owner revokes it, and it connects again. With tickets, the second
/// handshake resumes the first one.
fn revocation(form: Form, tickets: usize, failures: &mut Failures) -> Value {
    let key_type = KeyType::MlDsa65;
    let (server, device) = (Identity::generate(key_type), Identity::generate(key_type));
    let revoked = Arc::new(AtomicBool::new(false));
    let trust: Trust = {
        let revoked = Arc::clone(&revoked);
        Arc::new(move |_| !revoked.load(Ordering::Relaxed))
    };
    let mut config = server_config(form, server.certified(form), key_type, trust);
    config.send_tls13_tickets = tickets;
    let config = Arc::new(config);
    let client = Arc::new(client_config(
        form,
        device.certified(form),
        key_type,
        only(server.public_key()),
    ));
    let first = handshake(&client, &config);
    failures.expect(
        first.error.is_none(),
        format!("{form:?}: {:?}", first.error),
    );
    revoked.store(true, Ordering::Relaxed);
    let second = handshake(&client, &config);
    let accepted = second.error.is_none();
    failures.expect(
        accepted == (tickets > 0),
        format!("{form:?}: a revoked device with {tickets} tickets, accepted: {accepted}"),
    );
    if tickets > 0 {
        failures.expect(
            second.server.handshake_kind() == Some(HandshakeKind::Resumed)
                && PublicKey::of_peer(form, &second.server) == Some(device.public_key()),
            format!("{form:?}: the server reads the key in a resumed session"),
        );
    }
    json!({
        "tickets": tickets,
        "revoked_device_connects": accepted,
        "kind": format!("{:?}", second.server.handshake_kind()),
        "error": second.error.map(|(_, error)| error.to_string()),
        "server_reads_device_key": PublicKey::of_peer(form, &second.server).is_some(),
    })
}

/// One unary call and one stream of the API of `mu`, over TCP.
async fn api(form: Form, failures: &mut Failures) -> Value {
    let key_type = KeyType::MlDsa65;
    let (server, device) = (Identity::generate(key_type), Identity::generate(key_type));
    let server_side = server_config(
        form,
        server.certified(form),
        key_type,
        only(device.public_key()),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let address = listener.local_addr().expect("an address");
    let (calls, mut seen) = mpsc::unbounded_channel();
    let (router, _stop) = router();
    let serving = tokio::spawn(serve(form, listener, Arc::new(server_side), router, calls));

    let transport = |own: &Identity| TlsTransport {
        address,
        config: Arc::new(client_config(
            form,
            own.certified(form),
            key_type,
            only(server.public_key()),
        )),
    };
    let client = PortalClient::over(transport(&device));
    let status = client.server_status().await;
    let version = status.as_ref().map(|status| status.version.clone());
    failures.expect(
        version.as_deref().ok() == Some(VERSION),
        format!("{form:?}: GetServerStatus gave {version:?}"),
    );
    let hello = match client.subscribe(0).await {
        Ok(mut events) => events.next().await.map(|message| message.is_some()),
        Err(error) => Err(error),
    };
    failures.expect(
        matches!(hello, Ok(true)),
        format!("{form:?}: Subscribe gave {hello:?}"),
    );
    let mut calls: Vec<Call> = Vec::new();
    while let Ok(call) = seen.try_recv() {
        failures.expect(
            call.device == device.public_key() && call.http == "HTTP/2.0",
            format!("{form:?}: the server knows the device of {call:?}"),
        );
        calls.push(call);
    }
    failures.expect(calls.len() == 2, format!("{form:?}: {} calls", calls.len()));

    let unpaired = PortalClient::over(transport(&Identity::generate(key_type)));
    let refused = unpaired.server_status().await;
    failures.expect(
        refused.is_err() && seen.try_recv().is_err(),
        format!("{form:?}: no call of an unpaired device reaches the API"),
    );
    serving.abort();

    json!({
        "form": format!("{form:?}"),
        "version_in_the_answer": version.ok(),
        "first_message_of_the_stream": hello.ok(),
        "calls": calls.iter().map(|call| format!("{} {}, {:?}", call.http, call.path, call.device)).collect::<Vec<_>>(),
        "call_of_an_unpaired_device": refused.err().map(|error| error.to_string()),
    })
}

#[tokio::main]
async fn main() -> ExitCode {
    let mut failures = Failures::default();
    let mut handshakes = Vec::new();
    for key_type in [KeyType::MlDsa65, KeyType::Ed25519] {
        for form in FORMS {
            handshakes.push(measure(form, key_type, &mut failures));
        }
    }
    let mut refused = serde_json::Map::new();
    let mut revoked = serde_json::Map::new();
    let mut calls = Vec::new();
    for form in FORMS {
        refused.insert(format!("{form:?}"), refusals(form, &mut failures));
        let runs = [2, 0].map(|tickets| revocation(form, tickets, &mut failures));
        revoked.insert(format!("{form:?}"), json!(runs));
        calls.push(api(form, &mut failures).await);
    }
    let results = json!({
        "system": format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        "handshakes": handshakes,
        "refusals": refused,
        "revocation": revoked,
        "api": calls,
        "failures": failures.0,
    });
    println!("{results:#}");
    if failures.0.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
