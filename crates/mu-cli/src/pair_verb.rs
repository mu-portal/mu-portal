//! The verb `mu pair`: the side of the host in a pairing.

use std::fmt::Write as _;
use std::io::{self, BufRead, IsTerminal as _};
use std::pin::pin;
use std::process::ExitCode;
use std::time::Duration;

use clap::{Args, ValueEnum};
use mu_client::{ClientError, PairingStream, PortalClient, Refusal};
use mu_config::DeviceName;
use mu_proto as proto;
use mu_server::devices::RELAY_MAX;
use proto::__buffa::oneof::open_pairing_response::Message;
use qrcode::render::unicode::Dense1x2;
use qrcode::{EcLevel, QrCode};
use rustix::termios::{QueueSelector, tcflush, tcgetwinsize};
use tokio::sync::oneshot;

use crate::bootstrap::{SERVER_ENV, given_device, host_name, host_server_of};
use crate::client::timed;
use crate::name_offer::host_or_offer;
use crate::password::{first_line, is_yes};
use crate::reached::Reached;

const VERB: &str = "pair";

/// What the device can do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
enum ScopeArg {
    /// Read the worlds and their lines.
    Read,
    /// Also play, reload the configuration and change the layouts.
    #[default]
    Play,
    /// Also change the worlds, the secrets and the server.
    Owner,
}

impl ScopeArg {
    const fn proto(self) -> proto::DeviceScope {
        match self {
            Self::Read => proto::DeviceScope::Read,
            Self::Play => proto::DeviceScope::Play,
            Self::Owner => proto::DeviceScope::Owner,
        }
    }
}

/// Arguments of `mu pair`.
#[derive(Clone, Debug, Args)]
pub struct PairArgs {
    #[arg(
        long,
        env = SERVER_ENV,
        value_name = "URL",
        help = "The URL of the server: unix:// and the path of its socket. The query option \
                connect_wait sets the seconds to wait for an answer"
    )]
    server: Option<String>,
    #[arg(
        long,
        value_name = "NAME",
        help = "The name of this server on the device. The default is MU_DEVICE, then the name \
                that the server keeps, then the host name in lowercase"
    )]
    device: Option<String>,
    /// What the device can do
    #[arg(long, value_enum, default_value_t)]
    scope: ScopeArg,
}

/// Runs `mu pair`.
pub fn run(args: &PairArgs) -> ExitCode {
    match pair(args) {
        Ok(name) => {
            say(&format!("{name} is paired"));
            ExitCode::SUCCESS
        }
        Err(error) => crate::fail(VERB, &error),
    }
}

/// Writes `text` as one line to stderr.
fn say(text: &str) {
    crate::report(&format_args!("mu {VERB}: {text}"));
}

/// Opens a pairing, asks the user about the device, and gives its name after a yes.
fn pair(args: &PairArgs) -> Result<String, String> {
    let host = host_server_of(args.server.as_deref())?;
    let given = given_device(args.device.as_deref())?;
    let (reached, ()) = Reached::on(host.server, async |_| Ok(()))?;
    let open = |request: proto::OpenPairingRequest| {
        reached.unbounded(async |client: &PortalClient, wait: Duration| {
            // The server waits for a relay before it gives the link.
            let call = async { Ok(client.open_pairing(request).await) };
            Box::pin(timed(call, RELAY_MAX + wait, || reached.late())).await
        })
    };
    let text = |error: ClientError| error.reason();
    let opened = match open(request(args.scope, given.as_ref(), false))? {
        // The server keeps no name, so the host gives one.
        Err(ClientError::Refused {
            refusal: Refusal::InvalidArgument,
            ..
        }) if given.is_none() => {
            let input = &mut io::stdin().lock();
            open(request_of_host(args.scope, &host_name(), input, &mut say)?)?
        }
        opened => opened,
    };
    let (link, messages) = opened.map_err(text)?;
    if !link.silent_relays.is_empty() {
        crate::warn(
            VERB,
            &format_args!(
                "no relay answered: {}. The link holds the addresses of this machine",
                link.silent_relays.join(", ")
            ),
        );
    }
    if crate::print(VERB, &format!("{}\n", link.link)) != ExitCode::SUCCESS {
        return Err("the link could not be shown".to_owned());
    }
    if io::stdout().is_terminal() {
        show_code(&link.link);
    }
    say("run mu join on the device, and give it the link. The link works for five minutes");
    reached.unbounded(async |client: &PortalClient, _| answered(client, messages, args.scope).await)
}

/// The request for a pairing with `scope`. The server keeps `name` if `keep_name` is true.
fn request(
    scope: ScopeArg,
    name: Option<&DeviceName>,
    keep_name: bool,
) -> proto::OpenPairingRequest {
    proto::OpenPairingRequest {
        scope: scope.proto().into(),
        server_name: name.map(|name| name.as_str().to_owned()),
        keep_name,
        ..Default::default()
    }
}

/// The request with the name of the host `host`, or with the name that the user of `input`
/// accepted. The server keeps only an accepted name.
fn request_of_host(
    scope: ScopeArg,
    host: &str,
    input: &mut impl BufRead,
    say: &mut impl FnMut(&str),
) -> Result<proto::OpenPairingRequest, String> {
    let (name, is_offered) = host_or_offer(host, "--device", input, say)?;
    Ok(request(scope, Some(&name), is_offered))
}

/// Shows `link` as a QR code, or says why it does not.
fn show_code(link: &str) {
    let size = tcgetwinsize(io::stdout()).map_or((0, 0), |size| {
        (usize::from(size.ws_col), usize::from(size.ws_row))
    });
    match code_of(link, size) {
        // The link is there already, so the pairing goes on with no picture.
        Ok(code) => drop(crate::print(VERB, &code)),
        Err(reason) => say(reason),
    }
}

/// The QR code of `link` in black on white, for a terminal of `columns` and `rows`.
fn code_of(link: &str, (columns, rows): (usize, usize)) -> Result<String, &'static str> {
    let code = QrCode::with_error_correction_level(link, EcLevel::L)
        .map_err(|_| "the link is too long for a QR code")?;
    let image = code.render::<Dense1x2>().build();
    let lines: Vec<&str> = image.lines().collect();
    let width = lines.first().map_or(0, |line| line.chars().count());
    // The line with the next step and the cursor stay below the code.
    if width > columns || lines.len() + 2 > rows {
        return Err("the terminal is too small for the QR code of the link");
    }
    let mut shown = String::new();
    for line in lines {
        let _ = writeln!(shown, "\x1b[38;5;16;48;5;231m{line}\x1b[0m");
    }
    Ok(shown)
}

/// Reads the messages of the pairing to its end, and asks the user when a device came.
async fn answered(
    client: &PortalClient,
    mut messages: PairingStream,
    scope: ScopeArg,
) -> Result<String, String> {
    let mut message = next(&mut messages).await?;
    if let Message::Question(question) = message {
        say(&format!(
            "{} asks to pair with the scope {}, and its code must be {}. Does it show this \
             code? Type y or yes",
            question.device,
            name_of(scope),
            question.code
        ));
        let mut ended = pin!(next(&mut messages));
        message = tokio::select! {
            ended = &mut ended => ended?,
            yes = ask() => {
                client
                    .answer_pairing(&question.id, yes)
                    .await
                    .map_err(|error| error.reason())?;
                ended.await?
            }
        };
    }
    match message {
        Message::End(end) => ending(*end),
        _ => Err("the server sent a message out of its order".to_owned()),
    }
}

fn name_of(scope: ScopeArg) -> String {
    scope
        .to_possible_value()
        .map_or_else(String::new, |value| value.get_name().to_owned())
}

async fn next(messages: &mut PairingStream) -> Result<Message, String> {
    messages
        .next()
        .await
        .map_err(|error| error.reason())?
        .ok_or_else(|| "the server stopped, so the pairing ended".to_owned())
}

/// Whether the next line of stdin is a yes. What the user typed before the question does not
/// count on a terminal.
async fn ask() -> bool {
    let (send, answer) = oneshot::channel();
    if io::stdin().is_terminal() {
        // Without the flush, an early yes would answer a question that nobody read.
        if let Err(error) = tcflush(io::stdin(), QueueSelector::IFlush) {
            return no(&error);
        }
    }
    // A thread of its own, because the end of a runtime waits for its blocking tasks, and a
    // pairing can end with no answer.
    std::thread::spawn(move || {
        let line = first_line(&mut io::stdin().lock(), "answer");
        let _ = send.send(line.map_or_else(|error| no(&error), |line| is_yes(&line)));
    });
    answer.await.unwrap_or(false)
}

/// The no of a stdin that gives no answer, with its reason on stderr.
fn no(error: &dyn std::fmt::Display) -> bool {
    say(&format!(
        "no answer came from stdin, which counts as a no: {error}"
    ));
    false
}

/// The name of the paired device, or the reason that the pairing gave none.
fn ending(end: proto::PairingEnd) -> Result<String, String> {
    let device = &end.device;
    Err(match end.outcome.as_known() {
        Some(proto::PairingOutcome::Paired) => return Ok(end.device),
        Some(proto::PairingOutcome::Refused) => {
            format!("{device} is refused, so the server stored no device")
        }
        Some(proto::PairingOutcome::NoAnswer) => {
            format!("no answer came in time, so {device} is not paired: run mu pair again")
        }
        Some(proto::PairingOutcome::Gone) => {
            format!("{device} went away before the answer, so it is not paired: run mu pair again")
        }
        Some(proto::PairingOutcome::Expired) => {
            "no device came in time, so the link works no more: run mu pair again".to_owned()
        }
        Some(proto::PairingOutcome::Failed) => end.reason,
        Some(proto::PairingOutcome::Unspecified) | None => {
            "the pairing ended for a reason that this mu does not know".to_owned()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_keeps_only_a_name_that_the_user_accepted() {
        let of = |host: &str, input: &str| {
            let input = &mut input.as_bytes();
            let request = request_of_host(ScopeArg::Play, host, input, &mut |_| {}).unwrap();
            (request.server_name.unwrap(), request.keep_name)
        };
        assert_eq!(of("my desk!", "blue-fox\n"), ("blue-fox".to_owned(), true));
        assert_eq!(of("laptop", ""), ("laptop".to_owned(), false));
    }
}
