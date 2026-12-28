//! Prints the cost of the copies that the interface of the core makes: a page of 200 lines, a
//! snapshot with 20 worlds, and a change with one line. The pane holds 100,000 lines, which are
//! the lines of the telnet transcripts of `mu-core` again and again.
//!
//! `cargo run -p mu-model --release --locked --example copy_cost`

use std::hint::black_box;
use std::io::{self, Write as _};
use std::path::Path;
use std::time::{Duration, Instant};
use std::{error, fs};

use mu_client::{ClientEvent, NamedWorld, WorldId};
use mu_config::Kind;
use mu_model::{CAPACITY, Core, Input, PaneId, PaneKey, Port, Setup, core};
use mu_proto::{Event, EventKind, Source};

#[path = "../../mu-core/tests/support/transcript.rs"]
mod transcript;
use transcript::transcript_reads;

/// The runs of each measurement.
const RUNS: usize = 1001;

const WORLDS: usize = 20;

const PAGE: u32 = 200;

/// The game lines of the transcripts. A line with a command of telnet stays out.
fn game_lines() -> io::Result<Vec<String>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mu-core/tests/fixtures/telnet");
    let mut lines = Vec::new();
    for entry in fs::read_dir(folder)? {
        let text = fs::read_to_string(entry?.path())?;
        let bytes = transcript_reads(&text).concat();
        let of_game = bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.contains(&0xff))
            .map(|line| String::from_utf8_lossy(line).trim_end().to_owned());
        lines.extend(of_game);
    }
    Ok(lines)
}

fn world(number: usize) -> NamedWorld {
    let id = WorldId::parse(&format!("01JG3ZK0A1B2C3D4E5F6G7H8{number:02X}"));
    NamedWorld::new(id.expect("an id"), format!("game{number}/player"))
}

fn feed(port: &Port, world: &NamedWorld, text: &str) {
    port.feed(Input::Event(ClientEvent::Event(Event {
        world: world.name().to_owned(),
        world_id: world.id().to_string(),
        kind: EventKind::EVENT_KIND_LINE.into(),
        source: Source::SOURCE_GAME.into(),
        text: text.to_owned(),
        ..Default::default()
    })));
}

/// Takes each change that waits.
fn drain(port: &Port) {
    while let Some(change) = port.take().change {
        black_box(change);
    }
}

/// The median and the longest time of [`RUNS`] runs of `run`.
fn times<T>(mut run: impl FnMut(usize) -> T) -> (Duration, Duration) {
    let mut times: Vec<Duration> = (0..RUNS)
        .map(|index| {
            let start = Instant::now();
            black_box(run(index));
            start.elapsed()
        })
        .collect();
    times.sort_unstable();
    (times[RUNS / 2], times[RUNS - 1])
}

fn filled(lines: &[String]) -> (Core, Port, PaneId) {
    let (core, port) = core(Setup {
        worlds: Some((0..WORLDS).map(world).collect()),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
    });
    for number in 1..WORLDS {
        feed(&port, &world(number), "a line");
    }
    for text in lines.iter().cycle().take(CAPACITY) {
        feed(&port, &world(0), text);
    }
    drain(&port);
    let pane = core.snapshot().pane(&PaneKey::main(Some(world(0).id())));
    (core, port, pane.expect("the pane of the first world"))
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let lines = game_lines()?;
    let (core, port, pane) = filled(&lines);
    let middle = u64::try_from(CAPACITY / 2)?;
    let newest = times(|_| core.lines(pane, None, PAGE));
    let older = times(|_| core.lines(pane, Some(middle), PAGE));
    let snapshot = times(|_| core.snapshot());
    let change = times(|index| {
        feed(&port, &world(0), &lines[index % lines.len()]);
        drain(&port);
    });
    let mut out = io::stdout().lock();
    writeln!(out, "{CAPACITY} lines in the pane, {RUNS} runs of each")?;
    let shown = core.lines(pane, None, PAGE).lines;
    let bytes: usize = shown.iter().map(|line| line.text.len()).sum();
    let runs: usize = shown.iter().map(|line| line.runs.len()).sum();
    writeln!(
        out,
        "the newest page: {bytes} bytes of text, {runs} style runs"
    )?;
    for (what, (median, longest)) in [
        (format!("the newest page of {PAGE} lines"), newest),
        (format!("an older page of {PAGE} lines"), older),
        (format!("a snapshot with {WORLDS} worlds"), snapshot),
        ("a change with one line".to_owned(), change),
    ] {
        writeln!(out, "{what}: median {median:?}, longest {longest:?}")?;
    }
    Ok(())
}
