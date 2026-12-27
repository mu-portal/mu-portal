//! Prints the cost of three calls of a search for the IC lines, each on a journal file of
//! 1 million lines of the game of one world.
//!
//! 1. 32 exclude patterns that match no line, on lines of 80 characters.
//! 2. The pattern `^(a|aa)+\1b`, which passes the backtrack limit on each line, on lines of 40
//!    letters `a`. A second thread appends lines while the call runs, and the program prints the
//!    longest wait of an append. Before each run of the call, the thread appends for 1 second
//!    with no search, so the two longest waits compare.
//! 3. A limit of one line, and a pattern that drops each line.
//!
//! Each call reads from the newest line with a step of 20,000 rows, as a call of `SearchLines`
//! does. The program keeps its two journal files in the directory, so a second run makes none.
//!
//! `cargo run -p mu-core --release --locked --example ic_search_cost -- <directory> [<runs>]`
//!
//! `<runs>` is the count of the runs of the second call, 5 with no value.

use std::error::Error;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use std::{env, fmt, thread};

use mu_config::matching::Query;
use mu_config::stream::Streams;
use mu_core::journal::{Judged, search_dropping};
use mu_core::rules::{EXCLUDE_BUDGET, Exclude, drop_test};
use mu_core::world::QuoteFields;
use mu_core::{
    EventKind, FileJournal, Journal, LineKinds, MatchKib, NewEvent, Quote, SearchPage,
    SearchRequest, SearchStart, Source, WorldName,
};

/// The lines of each journal file.
const LINES: usize = 1_000_000;
/// The most lines of a call, the default of `SearchLines`.
const LIMIT: usize = 100;
/// The most rows of a call, the step of `SearchLines`.
const STEP: usize = 20_000;
/// The runs of a call whose median the program prints.
const RUNS: usize = 5;
const WORLD: &str = "alpha/aria";
const WORDS: &[&str] = &[
    "the", "dragon", "enters", "cave", "with", "a", "torch", "and", "looks", "around", "slowly",
    "then", "says", "hello", "to", "everyone", "in", "room", "smiles", "waves",
];

fn line(text: String) -> NewEvent {
    NewEvent {
        world: WORLD.parse().expect("a name"),
        kind: EventKind::Line,
        source: Source::Game,
        text,
        depth: 0,
        streams: Streams::main(),
    }
}

/// The waits of the appends of one thread.
#[derive(Clone, Copy, Debug, Default)]
struct Waits {
    count: usize,
    longest: Duration,
    /// The time from the first append to the start of the longest one.
    longest_at: Duration,
    /// The appends that waited more than 100 ms.
    long: usize,
}

impl Waits {
    fn add(&mut self, at: Duration, took: Duration) {
        self.count += 1;
        if took > self.longest {
            self.longest = took;
            self.longest_at = at;
        }
        if took > Duration::from_millis(100) {
            self.long += 1;
        }
    }
}

impl fmt::Display for Waits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} appends, the longest {:?} after {:?}, {} above 100 ms",
            self.count, self.longest, self.longest_at, self.long
        )
    }
}

/// A line of 80 characters of the words of [`WORDS`], which differs with `number`.
fn words(number: usize) -> String {
    let mut text = String::new();
    let mut place = number;
    while text.len() < 80 {
        text.push_str(WORDS[place % WORDS.len()]);
        text.push(' ');
        place = place / WORDS.len() + number + 7;
    }
    text.truncate(80);
    text
}

/// The journal file `name` of `dir`. If the file is new, it gets [`LINES`] lines of `text`.
fn journal(
    dir: &Path,
    name: &str,
    text: impl Fn(usize) -> String,
) -> Result<FileJournal, Box<dyn Error>> {
    let path = dir.join(name);
    let new = !path.exists();
    let journal = FileJournal::open(&path)?;
    if new {
        for number in 0..LINES {
            journal.append(&line(text(number)))?;
        }
    }
    Ok(journal)
}

/// The exclude patterns `patterns` of a world.
fn exclude(patterns: &[String]) -> Result<Exclude, Box<dyn Error>> {
    let fields = QuoteFields {
        exclude: Some(patterns.to_vec()),
        ..QuoteFields::default()
    };
    Ok(Exclude {
        quote: Quote::new(&fields).map_err(|error| error.to_string())?,
        match_kib: MatchKib::DEFAULT,
    })
}

/// One call for the IC lines of the world from the newest line, with `limit` and `exclude`.
/// Gives the page, the count of the lines that the drop test saw, the time of the call, and the
/// time to the first line that the drop test saw, which is the time of the first read of the
/// journal.
fn call(
    journal: &dyn Journal,
    exclude: &Exclude,
    limit: usize,
) -> Result<(SearchPage, usize, Duration, Duration), Box<dyn Error>> {
    let world: WorldName = WORLD.parse()?;
    let request = SearchRequest {
        world: Some(world),
        query: Query::new(""),
        kinds: LineKinds {
            game: true,
            sent: false,
            typed: false,
        },
        start: SearchStart::Newest,
        limit,
        step: STEP,
        only_main: true,
    };
    let mut judged = 0;
    let mut first_read = Duration::ZERO;
    let start = Instant::now();
    let mut test = drop_test(|_| Some(exclude.clone()));
    let page = search_dropping(journal, &request, &mut |event| -> Judged {
        if judged == 0 {
            first_read = start.elapsed();
        }
        judged += 1;
        test.judge(event)
    })?;
    Ok((page, judged, start.elapsed(), first_read))
}

/// Prints the median time of [`RUNS`] runs of the call, and the counts of its last run.
fn print_median(
    what: &str,
    journal: &dyn Journal,
    exclude: &Exclude,
    limit: usize,
) -> Result<(), Box<dyn Error>> {
    let mut times = Vec::new();
    let mut last = None;
    for _ in 0..RUNS {
        let (page, judged, took, _) = call(journal, exclude, limit)?;
        times.push(took);
        last = Some((page, judged));
    }
    times.sort();
    let (page, judged) = last.ok_or("no run")?;
    println!(
        "{what}: {:?} (median of {RUNS}), {} rows examined, {judged} lines judged, {} lines given",
        times[RUNS / 2],
        page.examined,
        page.events.len()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = env::args().nth(1).ok_or("give a directory")?;
    let dir = Path::new(&dir);
    let pairs = match env::args().nth(2) {
        Some(count) => count.parse()?,
        None => RUNS,
    };

    let of_words = journal(dir, "words.db", words)?;
    let none: Vec<String> = (0..32).map(|n| format!("^<Channel {n}> ")).collect();
    print_median(
        "32 patterns that match no line",
        &of_words,
        &exclude(&none)?,
        LIMIT,
    )?;
    print_median(
        "a limit of 1 line, each line dropped",
        &of_words,
        &exclude(&["^".to_owned()])?,
        1,
    )?;
    drop(of_words);

    let letters = "a".repeat(40);
    let of_letters = journal(dir, "letters.db", |_| letters.clone())?;
    let slow = exclude(&[r"^(a|aa)+\1b".to_owned()])?;
    let pattern = &slow.quote.exclude()[0];
    let start = Instant::now();
    let failed = pattern.is_match(&letters).is_err();
    println!(
        "one match of the pattern at the backtrack limit: {:?}, failed: {failed}",
        start.elapsed()
    );
    let append = |journal: &FileJournal| -> Result<Duration, Box<dyn Error>> {
        let start = Instant::now();
        journal.append(&line(letters.clone()))?;
        Ok(start.elapsed())
    };
    // The appends of one thread until `done` is set. An append that fails ends them.
    let appends = |done: &AtomicBool| {
        let mut waits = Waits::default();
        let first = Instant::now();
        while !done.load(Ordering::Relaxed) {
            let at = first.elapsed();
            let Ok(took) = append(&of_letters) else {
                break;
            };
            waits.add(at, took);
        }
        waits
    };
    for run in 1..=pairs {
        let done = AtomicBool::new(false);
        let alone = thread::scope(|scope| {
            let appender = scope.spawn(|| appends(&done));
            thread::sleep(EXCLUDE_BUDGET);
            done.store(true, Ordering::Relaxed);
            appender.join().unwrap_or_default()
        });
        println!("run {run}, appends for 1 second with no search: {alone}");
        let done = AtomicBool::new(false);
        let (page, judged, took, first_read, waits) = thread::scope(|scope| {
            let appender = scope.spawn(|| appends(&done));
            let result = call(&of_letters, &slow, LIMIT);
            done.store(true, Ordering::Relaxed);
            let waits = appender.join().unwrap_or_default();
            result.map(|(page, judged, took, first)| (page, judged, took, first, waits))
        })?;
        println!(
            "run {run}, the pattern at the backtrack limit: {took:?}, {} rows examined, \
             {judged} lines judged, {} lines given, the first read of the journal {first_read:?}",
            page.examined,
            page.events.len(),
        );
        println!("run {run}, appends while that call ran: {waits}");
    }
    Ok(())
}
