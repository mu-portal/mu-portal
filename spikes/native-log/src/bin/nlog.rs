//! The driver of the spike.
//!
//! - `nlog fill <journal> <world> <n>` writes `n` lines of the corpus to a new journal file.
//! - `nlog feed <socket> <world> <rate> <seconds>` makes the fake world send `rate` lines each
//!   second, then the line `NLOG-END`.
//! - `nlog core <socket> <world> <tail>` measures the core alone, with no app, and prints JSON.
//! - `nlog corpus <n>` prints the lines that `fill` writes.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use mu_client::{NamedWorld, SendAnswer, Sends};
use mu_core::{EventKind, FileJournal, Journal as _, NewEvent, Source, WorldName};
use native_log::{Change, Listener, LogCore, Options, PANE, corpus, named_world};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["fill", journal, world, n] => fill(Path::new(journal), world, n.parse().expect("a count")),
        ["feed", socket, world, rate, seconds] => feed(
            socket,
            world,
            rate.parse().expect("a rate"),
            seconds.parse().expect("seconds"),
        ),
        ["core", socket, world, tail] => core(socket, world, tail.parse().expect("a tail")),
        ["render-cases"] => println!("{}", corpus::render_json()),
        ["corpus", n] => {
            for line in corpus::journal(n.parse().expect("a count")) {
                println!("{line}");
            }
        }
        _ => {
            eprintln!("usage: nlog fill|feed|core|corpus ...");
            std::process::exit(2);
        }
    }
}

fn fill(journal: &Path, world: &str, n: usize) {
    let world: WorldName = world.parse().expect("a world name");
    let file = FileJournal::open(journal).expect("the journal opens");
    let started = Instant::now();
    for text in corpus::journal(n) {
        file.append(&NewEvent {
            world: world.clone(),
            kind: EventKind::Line,
            source: Source::Game,
            text,
            depth: 0,
            streams: mu_config::stream::Streams::main(),
            metadata: mu_core::Metadata::default(),
        })
        .expect("the journal takes the event");
    }
    eprintln!(
        "filled {n} lines in {:.1} s",
        started.elapsed().as_secs_f64()
    );
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis())
}

fn feed(socket: &str, world: &str, rate: u32, seconds: u32) {
    let runtime = tokio::runtime::Runtime::new().expect("a runtime");
    runtime.block_on(async {
        let client = mu_client::PortalClient::unix(socket);
        let world = named_world(&client, world)
            .await
            .unwrap_or_else(|error| panic!("{error}"));
        connect(&client, &world).await;
        let failed = Arc::new(AtomicU64::new(0));
        let mut tasks = tokio::task::JoinSet::new();
        // A tick of 10 ms, with the lines of each tick spread by a running sum.
        let ticks = seconds * 100;
        let mut interval = tokio::time::interval(Duration::from_millis(10));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Burst);
        let mut sent = 0u64;
        let started = Instant::now();
        for tick in 0..ticks {
            interval.tick().await;
            let due = u64::from(rate) * u64::from(tick + 1) / 100;
            while sent < due {
                let text = format!("@line {} lat:{}", corpus::chatter(sent as usize), now_ms());
                let client = client.clone();
                let world = world.clone();
                let failed = Arc::clone(&failed);
                tasks.spawn(async move {
                    if let Some(send) = Sends::new().add(&world, [text])
                        && let SendAnswer::Refused(_) = client.send(&send).await
                    {
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                });
                sent += 1;
            }
            while tasks.try_join_next().is_some() {}
        }
        while tasks.join_next().await.is_some() {}
        let elapsed = started.elapsed().as_secs_f64();
        if let Some(send) = Sends::new().add(&world, ["@line NLOG-END".to_owned()]) {
            let _ = client.send(&send).await;
        }
        eprintln!(
            "fed {sent} lines in {elapsed:.2} s ({:.0}/s), {} failed",
            sent as f64 / elapsed,
            failed.load(Ordering::Relaxed)
        );
    });
}

/// Connects the fake world and waits until it is connected.
async fn connect(client: &mu_client::PortalClient, world: &NamedWorld) {
    let _ = client.connect(world).await;
    for _ in 0..200 {
        let worlds = client.list_worlds().await.expect("the server answers");
        if worlds.iter().any(|w| {
            w.name == world.name()
                && w.state.as_known() == Some(mu_proto::WorldState::WORLD_STATE_CONNECTED)
        }) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("{} did not connect", world.name());
}

struct Counter(AtomicU64);

impl Listener for Counter {
    fn on_change(&self, change: Change) {
        if let Change::LinesAppended { lines, .. } = change {
            self.0.fetch_add(lines.len() as u64, Ordering::Relaxed);
        }
    }
}

fn rss_kib() -> u64 {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .expect("ps runs");
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .unwrap_or(0)
}

fn core(socket: &str, world: &str, tail: u32) {
    let before = rss_kib();
    let core = LogCore::new(
        socket.to_owned(),
        world.to_owned(),
        Options {
            tail,
            coalesce_ms: 16,
        },
        Arc::new(Counter(AtomicU64::new(0))),
    );
    let deadline = Instant::now() + Duration::from_secs(600);
    while !core.snapshot().history_complete || core.snapshot().panes.is_empty() {
        assert!(Instant::now() < deadline, "the history did not end");
        if let Some(error) = core.timings().error {
            panic!("{error}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let after = rss_kib();
    let snapshot = core.snapshot();
    let pane = &snapshot.panes[0];
    let started = Instant::now();
    let page = core.lines(PANE.to_owned(), pane.newest_line + 1, 200);
    let page_ms = started.elapsed().as_secs_f64() * 1000.0;
    let started = Instant::now();
    let mut before_line = pane.newest_line + 1;
    let mut read = 0usize;
    loop {
        let page = core.lines(PANE.to_owned(), before_line, 1000);
        let Some(first) = page.first() else { break };
        before_line = first.number;
        read += page.len();
    }
    let all_ms = started.elapsed().as_secs_f64() * 1000.0;
    let timings = core.timings();
    println!(
        "{}",
        serde_json::json!({
            "lines": pane.line_count,
            "tail_ms": timings.tail_ms,
            "history_ms": timings.history_ms,
            "text_bytes": timings.text_bytes,
            "rss_before_kib": before,
            "rss_after_kib": after,
            "page_200_ms": page_ms,
            "page_200_lines": page.len(),
            "all_pages_of_1000_ms": all_ms,
            "all_pages_lines": read,
        })
    );
}
