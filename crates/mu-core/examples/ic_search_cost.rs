//! Prints the cost of five calls of a search for the IC lines, each on a journal file of 1 million
//! events of one world, and the cost of a change of the line rules on such a file.
//!
//! 1. 32 exclude patterns that match no line, on lines of 80 characters.
//! 2. The pattern `^(a|aa)+\1b`, which passes the backtrack limit on each line, on lines of 40
//!    letters `a`. A second thread appends lines while the call runs, and the program prints the
//!    longest wait of an append. Before each run of the call, the thread appends for 1 second
//!    with no search, so the two longest waits compare.
//! 3. A limit of one line, and a pattern that drops each line.
//! 4. A scene: of 20 events, one pose and one other command of the player, one empty line, 13
//!    lines with text and 4 lines that answer the other command. Each 100,000th event is a
//!    connect. The file gets its events at full speed, so the time after a login holds many more
//!    events than in a real game.
//! 5. A search for a word in that scene, which only the answers to the command hold, so the call
//!    drops each line that the index gives. A second thread appends as in the second call.
//!
//! The change of the rules is a pass over the lines of 80 characters, with 3 and with 63 rules of
//! which only the last one matches. It gives each line another stream, so each line gets a row. The
//! program prints the time of the judgement, the time of the write and the size of the file.
//!
//! Each call reads from the newest line with a step of 20,000 rows, as a call of `SearchLines`
//! does. The program keeps its four journal files in the directory, so a second run makes none.
//! The appended lines stay in the files, so the fourth call needs a new file `scene.db`. The rows
//! stay too, so the size before the first change needs a new file `rules.db`.
//!
//! `cargo run -p mu-core --release --locked --example ic_search_cost -- <directory> [<runs>]`
//!
//! `<runs>` is the count of the runs of the second and of the fifth call, 5 with no value.

use std::error::Error;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use std::{env, fmt, fs, thread};

use mu_config::matching::Query;
use mu_config::stream::Streams;
use mu_core::journal::search_dropping;
use mu_core::rules::{EXCLUDE_BUDGET, IcSettings, RuleState, Rules, drop_test};
use mu_core::world::{Entry, Ic, IcFields, LayerOrigin, QuoteFields};
use mu_core::{
    EventKind, FileJournal, Journal, JournalError, LineKinds, MatchKib, NewEvent, Quote,
    SearchPage, SearchRequest, SearchStart, Seq, Source, StreamsChange, WorldName,
};

/// The events of each journal file.
const LINES: usize = 1_000_000;
/// The most lines of a call, the default of `SearchLines`.
const LIMIT: usize = 100;
/// The most rows of a call, the step of `SearchLines`.
const STEP: usize = 20_000;
/// The pause of a thread between two appends. With none, the thread takes the lock of the journal
/// again before a search can take it, which no game does.
const PAUSE: Duration = Duration::from_millis(1);
/// The runs of a call whose median the program prints.
const RUNS: usize = 5;
const WORLD: &str = "alpha/aria";
const APPENDER_PANICKED: &str = "the thread that appends panicked";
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
        metadata: mu_core::Metadata::default(),
        streams: Streams::main(),
        ways: mu_config::Ways::NONE,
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

/// The event `number` of the scene.
fn scene(number: usize) -> NewEvent {
    let of = |kind, source, text: &str| NewEvent {
        kind,
        source,
        ..line(text.to_owned())
    };
    if number.is_multiple_of(100_000) {
        return of(EventKind::Connected, Source::System, "");
    }
    match number % 20 {
        0 => of(EventKind::Input, Source::Player, ":nods."),
        7 => line(String::new()),
        15 => of(EventKind::Input, Source::Player, "who"),
        16..=19 => line(format!("xylophone {}", words(number))),
        _ => line(words(number)),
    }
}

/// The journal file `name` of `dir`. If the file is new, it gets [`LINES`] events of `event`. A file
/// with fewer events is an error, because an earlier run did not fill it.
fn journal(
    dir: &Path,
    name: &str,
    event: impl Fn(usize) -> NewEvent,
) -> Result<FileJournal, Box<dyn Error>> {
    let path = dir.join(name);
    let new = !path.exists();
    let journal = FileJournal::open(&path)?;
    if new {
        for number in 0..LINES {
            journal.append(&event(number))?;
        }
    }
    let events = journal.last().0;
    if events < u64::try_from(LINES)? {
        return Err(format!(
            "{} holds only {events} events, so delete it",
            path.display()
        )
        .into());
    }
    Ok(journal)
}

/// The settings of a world with the exclude patterns `patterns`.
fn excluding(patterns: &[String]) -> Result<IcSettings, Box<dyn Error>> {
    let fields = QuoteFields {
        exclude: Some(patterns.to_vec()),
        ..QuoteFields::default()
    };
    Ok(IcSettings {
        quote: Quote::new(&fields).map_err(|error| error.to_string())?,
        ..IcSettings::default()
    })
}

/// `count` rules on the stream of a line, of which only the last one matches the lines of [`words`].
fn rules(count: usize) -> Result<Rules, Box<dyn Error>> {
    let entry = |number: usize| -> Result<Entry, Box<dyn Error>> {
        let pattern = if number + 1 == count {
            "^".to_owned()
        } else {
            format!("^<Channel {number}> ")
        };
        Ok(Entry {
            name: format!("rule-{number}"),
            table: format!("pattern = '{pattern}'\nstream = 'of-{count}'").parse()?,
            origin: LayerOrigin::Default,
        })
    };
    let entries = (0..count).map(entry).collect::<Result<_, _>>()?;
    Ok(Rules::new(entries)?)
}

/// The bytes of the file of the journal and of its log.
fn size(path: &Path) -> Result<u64, Box<dyn Error>> {
    let log = fs::metadata(path.with_extension("db-wal")).map_or(0, |log| log.len());
    Ok(fs::metadata(path)?.len() + log)
}

/// Gives each line of `journal` the streams of `count` rules, as a change of the rules does, and
/// prints the times.
fn change_rules(journal: &FileJournal, count: usize) -> Result<(), Box<dyn Error>> {
    let world: WorldName = WORLD.parse()?;
    let rules = rules(count)?;
    let match_kib = MatchKib::default();
    let mut state = RuleState::default();
    let mut lines = Vec::new();
    let mut from = Seq(1);
    let start = Instant::now();
    loop {
        let events = journal.read_world(&world, from, 1000)?;
        let Some(last) = events.last() else { break };
        from = last.seq.next();
        for event in &events {
            if let Some(route) = state.take(&rules, event.into(), match_kib)
                && route.streams != event.streams
            {
                lines.push((event.seq, route.streams));
            }
        }
    }
    let judged = start.elapsed();
    let change = StreamsChange {
        lines,
        rules: Some(rules.fingerprint(match_kib)),
    };
    let start = Instant::now();
    journal.set_streams(&world, &change)?;
    println!(
        "a change to {count} rules: {judged:?} to judge the lines, {:?} to write the streams of {} lines",
        start.elapsed(),
        change.lines.len()
    );
    Ok(())
}

/// The page of a call, the count of the lines that the drop test saw, the time of the call, and the
/// time to the first of these lines.
type Call = (SearchPage, usize, Duration, Duration);

/// One call for the IC lines of the world that match `query`, from the newest line, with `limit` and
/// `settings`.
/// Gives the page, the count of the lines that the drop test saw, the time of the call, and the
/// time to the first line that the drop test saw, which is the time of the first read of the
/// journal.
fn call(
    journal: &dyn Journal,
    settings: &IcSettings,
    query: &str,
    limit: usize,
) -> Result<Call, Box<dyn Error>> {
    let world: WorldName = WORLD.parse()?;
    let request = SearchRequest {
        world: Some(world),
        query: Query::new(query),
        kinds: LineKinds::GAME,
        start: SearchStart::Newest,
        limit,
        step: STEP,
        only_main: true,
    };
    let mut judged = 0;
    let mut first_read = Duration::ZERO;
    let start = Instant::now();
    let mut test = drop_test(journal, |_| Some(settings.clone()));
    let page = search_dropping(journal, &request, &mut |event| {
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
    settings: &IcSettings,
    query: &str,
    limit: usize,
) -> Result<(), Box<dyn Error>> {
    let mut times = Vec::new();
    let mut last = None;
    for _ in 0..RUNS {
        let (page, judged, took, _) = call(journal, settings, query, limit)?;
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

/// Appends lines to `journal` until `done` is set, with [`PAUSE`] after each one.
fn appends(journal: &FileJournal, done: &AtomicBool) -> Result<Waits, JournalError> {
    let mut waits = Waits::default();
    let first = Instant::now();
    while !done.load(Ordering::Relaxed) {
        let at = first.elapsed();
        let start = Instant::now();
        journal.append(&line("a".repeat(40)))?;
        waits.add(at, start.elapsed());
        thread::sleep(PAUSE);
    }
    Ok(waits)
}

/// Prints `runs` runs of `search`, each while a thread appends to `journal`, and the waits of the
/// appends with and without the search.
fn with_appends(
    what: &str,
    journal: &FileJournal,
    runs: usize,
    search: &dyn Fn() -> Result<Call, Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    for run in 1..=runs {
        let done = AtomicBool::new(false);
        let alone = thread::scope(|scope| {
            let appender = scope.spawn(|| appends(journal, &done));
            thread::sleep(EXCLUDE_BUDGET);
            done.store(true, Ordering::Relaxed);
            appender.join()
        })
        .map_err(|_| APPENDER_PANICKED)??;
        println!("run {run}, appends for 1 second with no search: {alone}");
        let done = AtomicBool::new(false);
        let (result, waits) = thread::scope(|scope| {
            let appender = scope.spawn(|| appends(journal, &done));
            let result = search();
            done.store(true, Ordering::Relaxed);
            (result, appender.join())
        });
        let waits = waits.map_err(|_| APPENDER_PANICKED)??;
        let (page, judged, took, first_read) = result?;
        println!(
            "run {run}, {what}: {took:?}, {} rows examined, {judged} lines judged, {} lines given, \
             the first read of the journal {first_read:?}",
            page.examined,
            page.events.len(),
        );
        println!("run {run}, appends while that call ran: {waits}");
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = env::args().nth(1).ok_or("give a directory")?;
    let dir = Path::new(&dir);
    fs::create_dir_all(dir)?;
    let pairs = match env::args().nth(2) {
        Some(count) => count.parse()?,
        None => RUNS,
    };

    let of_words = journal(dir, "words.db", |number| line(words(number)))?;
    let none: Vec<String> = (0..32).map(|n| format!("^<Channel {n}> ")).collect();
    print_median(
        "32 patterns that match no line",
        &of_words,
        &excluding(&none)?,
        "",
        LIMIT,
    )?;
    print_median(
        "a limit of 1 line, each line dropped",
        &of_words,
        &excluding(&["^".to_owned()])?,
        "",
        1,
    )?;
    drop(of_words);

    let of_rules = journal(dir, "rules.db", |number| line(words(number)))?;
    let path = dir.join("rules.db");
    println!("the file before the first change: {} bytes", size(&path)?);
    // In a new file, the first change writes a row for each line. Each other change replaces them.
    for count in [3, 63, 3, 63, 3, 63] {
        change_rules(&of_rules, count)?;
    }
    drop(of_rules);
    println!("the file with a row for each line: {} bytes", size(&path)?);

    let letters = "a".repeat(40);
    let of_letters = journal(dir, "letters.db", |_| line(letters.clone()))?;
    let slow = excluding(&[r"^(a|aa)+\1b".to_owned()])?;
    let pattern = &slow.quote.exclude()[0];
    let start = Instant::now();
    let failed = pattern.is_match(&letters).is_err();
    println!(
        "one match of the pattern at the backtrack limit: {:?}, failed: {failed}",
        start.elapsed()
    );
    with_appends(
        "the pattern at the backtrack limit",
        &of_letters,
        pairs,
        &|| call(&of_letters, &slow, "", LIMIT),
    )?;
    drop(of_letters);

    let of_scene = journal(dir, "scene.db", scene)?;
    let fields = IcFields {
        commands: Some(vec![":".to_owned()]),
        ..IcFields::default()
    };
    let settings = IcSettings {
        ic: Ic::new(&fields).map_err(|error| error.to_string())?,
        ..IcSettings::default()
    };
    print_median("a scene", &of_scene, &settings, "", LIMIT)?;
    print_median(
        "a word of the answers",
        &of_scene,
        &settings,
        "xylophone",
        LIMIT,
    )?;
    with_appends("a word of the answers", &of_scene, pairs, &|| {
        call(&of_scene, &settings, "xylophone", LIMIT)
    })
}
