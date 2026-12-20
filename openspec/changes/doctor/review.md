---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-20T15:45:20+00:00
head: 29e29739c5597a88728adaa62a33c6d6af8bc758
round: 6
next_id: 32
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-27 | verify | blocker | in-change | The restore finds no copy under a linked directory. copies_in walks the directory with DirEntry::file_type, which does not follow a link, so a link to a directory (such as <dir>/clients linked to another directory, which config-store counts as a directory) is never entered. The run of the migration takes its plan from DirSnapshot, which follows such a link, and writes the file and its copy through it. So after a migration of clients/global.toml through a linked clients/, mu migrate --restore and --restore --apply (and MigrateConfig with restore) print nothing to restore and put nothing back, though the copy clients/global.toml.before-<step> exists. | crates/mu-server/src/migrate.rs:520 — "let kind = entry" | In copies_in of crates/mu-server/src/migrate.rs, find the candidates through the link rules of the snapshot: take DirSnapshot::take(root), and for each file entry whose FileKind is the kind of a step, check root.join(<path><copy_suffix>) for each step. Or follow a link to a directory with fs::metadata and a loop guard, as Walker::link does. Add a test to crates/mu-server/tests/config_migration.rs that migrates and restores clients/global.toml under a clients/ that is a link to another directory. |  |  | wrong-behaviour |
| R-28 | verify | blocker | in-change | The check configuration treats any path that is not a directory as a missing directory and reports ok. With --config naming a regular file, mu server stops at DirSnapshot::take with 'Not a directory', but mu doctor prints 'configuration: ok: <path>: no directory' and exits 0. The same happens for a path whose metadata cannot be read (is_dir() is false on an error), where the server stops with the error of the read. So the check does not load the directory as the server does. | crates/mu-cli/src/doctor_verb.rs:261 — "let Some(dir) = dir.filter(\|dir\| dir.is_dir()) else {" | Drop the is_dir filter at doctor_verb.rs:261 and call DirSnapshot::take on the path: it already gives an empty snapshot for a missing path (ok), and its error for a file or an unreadable path becomes the problem line. Add a test with --config naming a regular file that expects a configuration problem line. |  | severity? should-fix 0.81 | wrong-behaviour |
| R-30 | verify | blocker | in-change | the requirement 'mu migrate --restore puts back a migrated file' is PARTIAL: The code breaks "WHERE the user gives `--restore`, `mu migrate` SHALL list each file that has a copy `<file>.before-<step>` and that it can put back". Input: <dir>/clients is a symbolic link to another directory, which config-store counts as a directory; a migration through the link changed clients/global.toml and left clients/global.toml.before-<step>. copies_in does not enter the linked clients/, so mu migrate --restore prints nothing to restore and --apply puts nothing back (ver-1). The four scenarios hold and have tests. | review > requirement — "mu migrate --restore puts back a migrated file" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'The check of the configuration reports each bad file and each old form' is PARTIAL: The code breaks "The check `configuration` SHALL load the configuration directory as the server does, with no write." Input: mu doctor --config <dir>/conf where <dir>/conf is a regular file. The server stops at DirSnapshot::take with 'Not a directory', but the is_dir filter at doctor_verb.rs:261 makes the check print 'configuration: ok: <dir>/conf: no directory' and exit 0 (ver-1). The four scenarios hold and have tests. | review > requirement — "The check of the configuration reports each bad file and each old form" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | should-fix | in-change | D3 says the check socket calls checked_dir of socket.rs. The code does not call it: socket() repeats the rule of checked_dir (symlink_metadata, is_dir, owner, mode & 0o077) in doctor_verb.rs. The two copies of the rule of a private socket directory can change apart, and then mu doctor reports ok for a directory that mu server refuses. design.md records no deviation. | design.md > D3: The checks of mu doctor and the report — "The check `socket` calls `checked_dir` of `crates/mu-cli/src/socket.rs` with no change of the directory." | Call checked_dir in socket() for the verdict and map each PrivateDirError variant to a finding (an Io error of NotFound is ok), reading the mode only for the text; or record in D3 why the doctor keeps its own copy. |  |  | drift |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | b1105b23c9c077035a89c2d8bfb027b434b1ae3f | e9539b529691880ecf2249db408cda935b25d5229d60234fd09ea78438ff4d84 | b44ea7a993d9 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | 8f0e8a378024c4bf861c9bb139be666e6225ffcc | 500b8c86d5df53b6bf67284c42250f284ecb9a8ad199752262380bf267b323d9 | c917b0c00769 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 9cfa739a9b23d5adb268453314f515baaf2ba158 | 13a595249b07544860bda32ba8311316e0b2392e7e873e6976e40de1f5acfbb9 | 3f41613961c3 | changes-requested | 7 | 0 | 0 | 18 |  |
| 4 | implementation | retry | 8a18fe57945de5e5617d56e38bde81d14cf89230 | c64db3074caabd6423ad769b7face126200cf16ad9255c814d155146caf04f7e | 3f41613961c3 | changes-requested | 0 | 0 | 2 | 5 |  |
| 5 | implementation | retry | 58e39b87382d28a195942a13e696a8e8e4a971b1 | c64db3074caabd6423ad769b7face126200cf16ad9255c814d155146caf04f7e | 3f41613961c3 | changes-requested | 1 | 0 | 0 | 2 | escalated: the operator picks spec, code or test |
| 6 | implementation | pass | 29e29739c5597a88728adaa62a33c6d6af8bc758 | c64db3074caabd6423ad769b7face126200cf16ad9255c814d155146caf04f7e | 3f41613961c3 | changes-requested | 5 | 0 | 0 | 1 | the code was wrong at R-26 and is fixed in cfd68261 |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| One binary with verbs | MET | crates/mu-cli/src/lib.rs:114 — "/// Find what is wrong with the installation, and fix what mu can with --fix"; crates/mu-cli/src/lib.rs:116 — "/// List the pending migrations of the journal and the configuration, and run them with --apply"; crates/mu-cli/tests/cli.rs:48 — ""client", "config", "doctor", "journal", "layout", "migrate", "secret", "server","; crates/mu-cli/tests/cli.rs:53 — "assert!(!description.is_empty(), "{verb} has a description");"; crates/mu-cli/tests/cli.rs:69 — "assert!(help.contains(&format!("Usage: mu {verb}")), "{verb}");" |  | 6 |
| An old form names the migration | MET | crates/mu-server/src/migrate.rs:133 — "format!("old form, step {steps}: run mu migrate --apply")"; crates/mu-server/src/store.rs:1238 — "match old_form_note(steps, &snapshot, error.path()) {"; crates/mu-server/src/store.rs:1245 — "let part = ClientPart::new(&snapshot).with_old_forms(steps);"; crates/mu-server/src/store.rs:1584 — "let mut notices = world_notices(self.steps, snapshot);"; crates/mu-cli/src/server_config.rs:245 — ".map_or_else(Vec::new, \|text\| old_forms(steps, SERVER_FILE, text));"; crates/mu-cli/src/server.rs:333 — "let checked = server_config::check(dir.as_deref(), snapshot.server_file(), STEPS, \|name\| {"; crates/mu-cli/src/server.rs:399 — ".migration_steps(STEPS)"; crates/mu-server/tests/config_migration.rs:488 — "&& lines[0].contains("echo-mode")"; crates/mu-server/tests/config_migration.rs:521 — "&& error.contains("port-name")"; crates/mu-cli/src/server_config.rs:307 — "&& error.contains("export-name")"; crates/mu-server/tests/config_migration.rs:535 — "lines.len() == 1 && lines[0].contains("echo") && !lines[0].contains("mu migrate")," |  | 6 |
| The server never migrates a configuration file by itself | MET | crates/mu-server/src/store.rs:393 — "let names = old_forms(steps, path, text);"; crates/mu-server/src/store.rs:1932 — "pub async fn migrate(self: &Arc<Self>, restore: bool) -> Result<Outcome, WriteError> {"; crates/mu-server/src/service.rs:1331 — "let outcome = self.store.migrate(restore).await.map_err(\|error\| {"; crates/mu-server/tests/config_migration.rs:551 — "assert_eq!("; crates/mu-server/tests/config_migration.rs:557 — ".join("clients/global.toml.before-echo-mode")" |  | 6 |
| mu migrate lists and writes nothing | MET | crates/mu-cli/src/migrate_verb.rs:331 — "run.line("nothing written: run mu migrate --apply to write");"; crates/mu-cli/src/migrate_verb.rs:316 — ""{}: journal format {} to format {}","; crates/mu-cli/tests/migrate.rs:68 — "assert_eq!(fs::read(&path).unwrap(), before);"; crates/mu-cli/tests/migrate.rs:79 — "output.status.success() && stdout(&output).contains("nothing to migrate")," |  | 6 |
| mu migrate --apply runs each pending migration | MET | crates/mu-cli/src/migrate_verb.rs:335 — "migrate_journal(journal, run);"; crates/mu-cli/src/migrate_verb.rs:338 — "migrate_config(target, looked, &dir, &snapshot, run)?;"; crates/mu-cli/tests/migrate.rs:95 — "assert_eq!(format_of(&path), 3);"; crates/mu-cli/tests/migrate.rs:128 — "output.status.code() == Some(1)" |  | 6 |
| mu migrate starts no server and uses the files of a running server | MET | crates/mu-cli/src/migrate_verb.rs:149 — "if from_line("journal_file") {"; crates/mu-cli/src/migrate_verb.rs:167 — "config: config.dir_from_env(),"; crates/mu-cli/tests/migrate.rs:145 — "assert!(!dir.path().join("s.sock").exists());"; crates/mu-cli/tests/migrate.rs:163 — "output.status.code() == Some(2)"; crates/mu-cli/tests/migrate.rs:227 — "&[("MU_JOURNAL_KIND", Some("memory"))]," |  | 6 |
| The journal of a running server needs no migration by the verb | MET | crates/mu-cli/src/migrate_verb.rs:351 — "Err(LockError::Held) => {"; crates/mu-cli/src/migrate_verb.rs:353 — ""{}: another process holds its lock {}, so the journal stays as it is","; crates/mu-cli/tests/migrate.rs:182 — "output.status.code() == Some(1) && text.contains(&path.display().to_string()),"; crates/mu-cli/tests/migrate.rs:185 — "assert_eq!(fs::read(&path).unwrap(), before);" |  | 6 |
| A step of the configuration finds an old form by the content of a file | MET | crates/mu-server/src/migrate.rs:211 — "let ours: Vec<&Step> = steps.iter().filter(\|step\| step.kind == kind).collect();"; crates/mu-server/src/migrate.rs:214 — "if (step.find)(&file) {"; crates/mu-server/tests/config_migration.rs:160 — "assert_eq!(read(root, "clients/global.toml"), "echo = \\"show\\"\\n");"; crates/mu-server/tests/config_migration.rs:171 — "assert_eq!(read(root, "server.toml"), "echo_mode = \\"hide\\"\\n");" |  | 6 |
| A step keeps the comments and the layout of a file | MET | crates/mu-server/src/migrate.rs:355 — "let mut document: DocumentMut = text.parse().map_err(\|error\| format!("{error}"))?;"; crates/mu-server/tests/config_migration.rs:187 — ""# my echo\\necho = \\"hide\\"  # quiet\\n\\n[keys]\\n\\"alt+n\\" = \\"focus-next\\"\\n"" |  | 6 |
| A migration of a file keeps a copy of the old file | MET | crates/mu-server/src/migrate.rs:370 — "write_copy(&root.join(&copy), &copy, old, mode.clone())?;"; crates/mu-server/src/write.rs:167 — "fs::set_permissions(file.path(), mode).map_err(\|error\| failed(&error))?;"; crates/mu-core/src/world/snapshot.rs:338 — "if parts.last().is_some_and(\|name\| is_copy_name(name)) {"; crates/mu-server/tests/config_migration.rs:207 — "fs::metadata(&copy).unwrap().permissions().mode() & 0o777,"; crates/mu-cli/tests/config_store.rs:1831 — "output.status.success() && !text.contains(".before-")," |  | 6 |
| A migration never replaces a copy | MET | crates/mu-server/src/migrate.rs:367 — "Ok(existing) if existing == old.as_bytes() => {}"; crates/mu-server/src/migrate.rs:368 — "Ok(_) => return Err(format!("{copy} holds other bytes, so it stays as it is")),"; crates/mu-server/tests/config_migration.rs:225 — "assert_eq!(read(root, "clients/global.toml.before-echo-mode"), "keep");"; crates/mu-server/tests/config_migration.rs:239 — "assert_eq!(read(root, "clients/global.toml"), "echo = \\"hide\\"\\n");" |  | 6 |
| A migration checks each new file before it writes it | MET | crates/mu-server/src/migrate.rs:359 — "check_load(snapshot, server_check, &file.path, &text)?;"; crates/mu-server/tests/config_migration.rs:250 — "assert_eq!(read(root, "clients/global.toml"), "echo_mode = \\"hide\\"\\n");"; crates/mu-server/tests/config_migration.rs:251 — "assert!(!root.join("clients/global.toml.before-bad-echo").exists());" |  | 6 |
| A failed run puts back each file that it changed | MET | crates/mu-server/src/migrate.rs:271 — "for (path, bytes) in self.files.iter().rev() {"; crates/mu-server/src/migrate.rs:321 — "let not_back = undo.run(root);"; crates/mu-server/tests/config_migration.rs:273 — "assert_eq!(error.path, "clients/global.toml");"; crates/mu-server/tests/config_migration.rs:300 — "read(root, "clients/devices/laptop.toml.before-echo-mode")," |  | 6 |
| A migration writes a file only if nobody changed it | MET | crates/mu-server/src/migrate.rs:378 — "if now.as_deref() != Some(file.bytes.as_slice()) {"; crates/mu-server/tests/config_migration.rs:312 — "assert_eq!(read(root, "clients/global.toml"), "echo_mode = \\"show\\"\\n");" |  | 6 |
| mu migrate --restore puts back a migrated file | PARTIAL | crates/mu-server/src/migrate.rs:523 — "if kind.is_dir() {"; crates/mu-server/src/migrate.rs:489 — "if applied(step, &old).as_deref() != Some(present.as_str()) {"; crates/mu-server/tests/config_migration.rs:333 — "assert_eq!(restored.files, ["clients/global.toml"]);"; crates/mu-cli/tests/migrate.rs:200 — "output.status.success() && stdout(&output).contains("nothing to restore")," | The code breaks "WHERE the user gives `--restore`, `mu migrate` SHALL list each file that has a copy `<file>.before-<step>` and that it can put back". Input: <dir>/clients is a symbolic link to another directory, which config-store counts as a directory; a migration through the link changed clients/global.toml and left clients/global.toml.before-<step>. copies_in does not enter the linked clients/, so mu migrate --restore prints nothing to restore and --apply puts nothing back (ver-1). The four scenarios hold and have tests. | 6 |
| A running server runs the migration of its configuration | MET | crates/mu-server/src/service.rs:1331 — "let outcome = self.store.migrate(restore).await.map_err(\|error\| {"; crates/mu-server/src/service.rs:1339 — "self.store.apply(self.portal.clone(), recipe).await;"; crates/mu-server/src/store.rs:1942 — "migrate::run(root, &snapshot, store.steps, &\|entry\| {"; crates/mu-cli/src/migrate_verb.rs:388 — "Found::Server { .. } => call(target, false)?,"; crates/mu-cli/src/migrate_verb.rs:402 — "match migrate::run(dir, snapshot, STEPS, &check) {"; crates/mu-server/tests/config_migration.rs:609 — "assert_eq!(files, [("clients/global.toml", vec!["echo-mode"])]);"; crates/mu-server/tests/config_migration.rs:616 — "("hide", Some("clients/global.toml"))"; crates/mu-server/tests/config_migration.rs:629 — "assert_eq!(files(dir.path()), before);"; crates/mu-server/tests/config_migration.rs:656 — "notices.len() == 1 && notices[0].contains("echo-mode")," |  | 6 |
| The release list of steps | MET | crates/mu-server/src/migrate.rs:70 — "pub const STEPS: &[Step] = &[];"; crates/mu-server/src/migrate.rs:95 — "pub fn check_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<(), String> {"; crates/mu-cli/src/server.rs:399 — ".migration_steps(STEPS)"; crates/mu-server/src/migrate.rs:549 — "r#""echo" comes twice, "Echo" is no step name, "" is no step name"#"; crates/mu-server/src/migrate.rs:551 — "assert_eq!(check_names(STEPS.iter().map(\|step\| step.name)), Ok(()));" |  | 6 |
| mu doctor prints one line for each check | MET | crates/mu-cli/src/doctor_verb.rs:177 — "let mut findings = journal(looked);"; crates/mu-cli/src/doctor_verb.rs:162 — "let _ = writeln!(out, "{}: {}: {text}", finding.check, finding.level.word());"; crates/mu-cli/tests/doctor.rs:136 — "["journal", "pictures", "configuration", "socket", "server"]," |  | 6 |
| The exit status of mu doctor | MET | crates/mu-cli/src/doctor_verb.rs:169 — "Ok(ExitCode::from(1))"; crates/mu-cli/src/doctor_verb.rs:125 — "ExitCode::from(2)"; crates/mu-cli/tests/doctor.rs:141 — "exits(&output, 0);"; crates/mu-cli/tests/doctor.rs:157 — "exits(&output, 1);"; crates/mu-cli/tests/doctor.rs:163 — "exits(&output, 2);" |  | 6 |
| mu doctor changes nothing | MET | crates/mu-cli/src/doctor_verb.rs:136 — "if args.fix {"; crates/mu-cli/tests/doctor.rs:180 — "assert_eq!(fs::read(&journal).unwrap(), before);"; crates/mu-cli/tests/doctor.rs:191 — "assert_eq!(mode(&run), 0o755);" |  | 6 |
| mu doctor starts no server | MET | crates/mu-cli/src/doctor_verb.rs:378 — "Found::Nothing => Finding::note(CHECK, format!("no server runs on {socket}")),"; crates/mu-cli/src/migrate_verb.rs:106 — "Ok(Listening::Nothing) => Found::Nothing,"; crates/mu-cli/tests/doctor.rs:202 — "assert!(!socket.exists());" |  | 6 |
| The check of the journal reports its migration state | MET | crates/mu-cli/src/doctor_verb.rs:191 — "return vec![Finding::ok(CHECK, "a journal in memory".to_owned())];"; crates/mu-cli/src/doctor_verb.rs:202 — "format!("{shown}: format {from}, this build writes the format {to}: {MIGRATE}"),"; crates/mu-cli/src/doctor_verb.rs:215 — "format!("{shown}: not a journal file of mu; no command fixes it"),"; crates/mu-cli/tests/doctor.rs:220 — "&["problem", show(&journal), "format 2", "mu migrate --apply"],"; crates/mu-cli/tests/doctor.rs:241 — "&["problem", show(&journal), "format 4"],"; crates/mu-cli/tests/doctor.rs:277 — "holds(&line_of(&output, "journal"), &["ok", "memory"]);" |  | 6 |
| The check of the pictures file reports and asks nothing | MET | crates/mu-cli/src/doctor_verb.rs:251 — "format!("{shown}: not a pictures file, so the server replaces it"),"; crates/mu-server/src/images/store.rs:319 — "let Some(header) = mu_core::sqlite::sqlite_header(path)?"; crates/mu-cli/tests/doctor.rs:307 — "holds(&line_of(&output, "pictures"), &["note", show(&file)]);" |  | 6 |
| The check of the configuration reports each bad file and each old form | PARTIAL | crates/mu-cli/src/doctor_verb.rs:261 — "let Some(dir) = dir.filter(\|dir\| dir.is_dir()) else {"; crates/mu-cli/src/doctor_verb.rs:285 — "let notices = load_notices(&snapshot, steps, &check);"; crates/mu-cli/tests/doctor.rs:338 — "assert_eq!(problems.len(), 4, "{problems:#?}");"; crates/mu-cli/src/doctor_verb.rs:448 — "texts.iter().any(\|text\| text.contains("clients/global.toml")" | The code breaks "The check `configuration` SHALL load the configuration directory as the server does, with no write." Input: mu doctor --config <dir>/conf where <dir>/conf is a regular file. The server stops at DirSnapshot::take with 'Not a directory', but the is_dir filter at doctor_verb.rs:261 makes the check print 'configuration: ok: <dir>/conf: no directory' and exit 0 (ver-1). The four scenarios hold and have tests. | 6 |
| The check of the socket directory | MET | crates/mu-cli/src/doctor_verb.rs:366 — ""{shown}: the mode {mode:04o} gives access to other users: run mu doctor --fix""; crates/mu-cli/src/doctor_verb.rs:371 — "Finding::ok(CHECK, format!("{shown}: private, mode {mode:04o}"))"; crates/mu-cli/tests/doctor.rs:374 — "&["problem", show(&run), "0755"],"; crates/mu-cli/tests/doctor.rs:386 — "holds(&line_of(&output, "socket"), &["ok"]);" |  | 6 |
| The check of the server | MET | crates/mu-cli/src/doctor_verb.rs:389 — "match build_of(status, binary_mark()) {"; crates/mu-cli/src/doctor_verb.rs:382 — ""{reason}: something listens on {socket} and gives no good answer; no command \\"; crates/mu-cli/tests/doctor.rs:411 — "&["problem", "mu server restart"],"; crates/mu-cli/tests/doctor.rs:429 — "holds(&line_of(&output, "server"), &["problem", show(&socket)]);" |  | 6 |
| mu doctor checks the files of a running server | MET | crates/mu-cli/src/migrate_verb.rs:145 — "if from_line("config") {"; crates/mu-cli/src/migrate_verb.rs:183 — "if used.map(resolved) == Some(resolved(named)) {"; crates/mu-cli/tests/doctor.rs:461 — "holds(&stderr(&output), &[show(conf.path()), show(other.path())]);"; crates/mu-cli/tests/doctor.rs:472 — "assert_ne!(output.status.code(), Some(2), "{}", stderr(&output));"; crates/mu-cli/tests/doctor.rs:542 — "holds(&line_of(&output, "journal"), &["ok", show(&journal)]);" |  | 6 |
| mu doctor --fix runs each fix that it can | MET | crates/mu-cli/src/doctor_verb.rs:142 — "pending(&target, &looked, true, &mut run)"; crates/mu-cli/src/doctor_verb.rs:150 — "match fs::set_permissions(dir, fs::Permissions::from_mode(0o700)) {"; crates/mu-cli/src/doctor_verb.rs:158 — "findings = checks(&target, &looked, STEPS);"; crates/mu-cli/tests/doctor.rs:494 — "assert_eq!(user_version, 3);"; crates/mu-cli/tests/doctor.rs:505 — "assert_eq!(mode(&run), 0o700);"; crates/mu-cli/tests/doctor.rs:520 — "exits(&output, 1);" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Help lists the verbs | crates/mu-cli/tests/cli.rs: help_lists_verbs | covered | pass | 6 |
| Help for one verb | crates/mu-cli/tests/cli.rs: help_for_one_verb | covered | pass | 6 |
| An old client layer at start | crates/mu-server/tests/config_migration.rs: an_old_client_layer_at_start | covered | pass | 6 |
| An old world file at start | crates/mu-server/tests/config_migration.rs: an_old_world_file_at_start | covered | pass | 6 |
| An old server.toml at start | crates/mu-cli/src/server_config.rs: an_old_server_toml_at_start | covered | pass | 6 |
| A bad file in no old form | crates/mu-server/tests/config_migration.rs: a_bad_file_in_no_old_form | covered | pass | 6 |
| A start keeps the old file | crates/mu-server/tests/config_migration.rs: a_start_keeps_the_old_file | covered | pass | 6 |
| A pending journal migration | crates/mu-cli/tests/migrate.rs: a_pending_journal_migration | covered | pass | 6 |
| Nothing pending | crates/mu-cli/tests/migrate.rs: nothing_pending | covered | pass | 6 |
| A journal of the format 1 | crates/mu-cli/tests/migrate.rs: a_journal_of_the_format_1 | covered | pass | 6 |
| A journal that does not check | crates/mu-cli/tests/migrate.rs: a_journal_that_does_not_check | covered | pass | 6 |
| No server is started | crates/mu-cli/tests/migrate.rs: no_server_is_started | covered | pass | 6 |
| A flag that names another journal | crates/mu-cli/tests/migrate.rs: a_flag_that_names_another_journal | covered | pass | 6 |
| A held journal of an older format | crates/mu-cli/tests/migrate.rs: a_held_journal_of_an_older_format | covered | pass | 6 |
| A file in an old form | crates/mu-server/tests/config_migration.rs: a_file_in_an_old_form | covered | pass | 6 |
| Two steps on one file | crates/mu-server/tests/config_migration.rs: two_steps_on_one_file | covered | pass | 6 |
| A file of another kind | crates/mu-server/tests/config_migration.rs: a_file_of_another_kind | covered | pass | 6 |
| A comment stays | crates/mu-server/tests/config_migration.rs: a_comment_stays | covered | pass | 6 |
| The copy of a migrated file | crates/mu-server/tests/config_migration.rs: the_copy_of_a_migrated_file | covered | pass | 6 |
| A reload after a migration | crates/mu-cli/tests/config_store.rs: a_reload_after_a_migration | covered | pass | 6 |
| A copy of other bytes | crates/mu-server/tests/config_migration.rs: a_copy_of_other_bytes_stops_the_run | covered | pass | 6 |
| A step that gives a bad file | crates/mu-server/tests/config_migration.rs: a_step_that_gives_a_bad_file | covered | pass | 6 |
| A failure at the second file | crates/mu-server/tests/config_migration.rs: a_failed_run_puts_back_each_file | covered | pass | 6 |
| A failed run keeps an earlier copy | crates/mu-server/tests/config_migration.rs: a_failed_run_keeps_an_earlier_copy | covered | pass | 6 |
| A hand edit during a run | crates/mu-server/tests/config_migration.rs: a_hand_edit_during_a_run | covered | pass | 6 |
| A restore after a migration | crates/mu-server/tests/config_migration.rs: a_restore_after_a_migration | covered | pass | 6 |
| A restore with no apply | crates/mu-server/tests/config_migration.rs: a_restore_with_no_apply | covered | pass | 6 |
| A file edited after the migration | crates/mu-server/tests/config_migration.rs: a_file_edited_after_the_migration | covered | pass | 6 |
| The verb with nothing to restore | crates/mu-cli/tests/migrate.rs: the_verb_with_nothing_to_restore | covered | pass | 6 |
| A migration through the server | crates/mu-server/tests/config_migration.rs: a_migration_through_the_server | covered | pass | 6 |
| A server with nothing to migrate | crates/mu-server/tests/config_migration.rs: a_server_with_nothing_to_migrate | covered | pass | 6 |
| A restore through the server | crates/mu-server/tests/config_migration.rs: a_restore_through_the_server | covered | pass | 6 |
| The names of the steps | crates/mu-server/src/migrate.rs: the_names_of_the_steps | covered | pass | 6 |
| A bad list of names | crates/mu-server/src/migrate.rs: the_names_of_the_steps | covered | pass | 6 |
| An installation with no fault | crates/mu-cli/tests/doctor.rs: an_installation_with_no_fault | covered | pass | 6 |
| No problem | crates/mu-cli/tests/doctor.rs: an_installation_with_no_fault | covered | pass | 6 |
| One problem | crates/mu-cli/tests/doctor.rs: one_problem | covered | pass | 6 |
| An unknown flag | crates/mu-cli/tests/doctor.rs: an_unknown_flag | covered | pass | 6 |
| An old journal stays as it is | crates/mu-cli/tests/doctor.rs: doctor_changes_nothing | covered | pass | 6 |
| An open socket directory stays as it is | crates/mu-cli/tests/doctor.rs: an_open_socket_directory_stays_as_it_is | covered | pass | 6 |
| No server | crates/mu-cli/tests/doctor.rs: no_server | covered | pass | 6 |
| A journal of an older format | crates/mu-cli/tests/doctor.rs: a_journal_of_an_older_format | covered | pass | 6 |
| A journal of a later format | crates/mu-cli/tests/doctor.rs: a_journal_of_a_later_format | covered | pass | 6 |
| A file that is not a journal | crates/mu-cli/tests/doctor.rs: a_file_that_is_not_a_journal | covered | pass | 6 |
| A current journal | crates/mu-cli/tests/doctor.rs: a_current_journal | covered | pass | 6 |
| A server with a memory journal | crates/mu-cli/tests/doctor.rs: a_server_with_a_memory_journal | covered | pass | 6 |
| A memory journal with no server | crates/mu-cli/tests/doctor.rs: a_memory_journal_with_no_server | covered | pass | 6 |
| A pictures file that is not a database | crates/mu-cli/tests/doctor.rs: a_pictures_file_that_is_not_a_database | covered | pass | 6 |
| A bad world file | crates/mu-cli/tests/doctor.rs: a_bad_world_file | covered | pass | 6 |
| Each bad file at once | crates/mu-cli/tests/doctor.rs: each_bad_file_at_once | covered | pass | 6 |
| A bad client layer | crates/mu-cli/tests/doctor.rs: a_bad_client_layer | covered | pass | 6 |
| A file in an old form | crates/mu-cli/src/doctor_verb.rs: a_file_in_an_old_form | covered | pass | 6 |
| An open socket directory | crates/mu-cli/tests/doctor.rs: an_open_socket_directory | covered | pass | 6 |
| A private socket directory | crates/mu-cli/tests/doctor.rs: a_private_socket_directory | covered | pass | 6 |
| A server of the same build | crates/mu-cli/tests/doctor.rs: a_server_of_the_same_build | covered | pass | 6 |
| A server of another build | crates/mu-cli/tests/doctor.rs: a_server_of_another_build | covered | pass | 6 |
| A listener that does not answer | crates/mu-cli/tests/doctor.rs: a_listener_that_does_not_answer | covered | pass | 6 |
| The directory of the server | crates/mu-cli/tests/doctor.rs: the_directory_of_the_server | covered | pass | 6 |
| A flag that names another directory | crates/mu-cli/tests/doctor.rs: a_flag_that_names_another_directory | covered | pass | 6 |
| A flag that names the same directory | crates/mu-cli/tests/doctor.rs: a_flag_that_names_the_same_directory | covered | pass | 6 |
| A fix of an old journal | crates/mu-cli/tests/doctor.rs: a_fix_of_an_old_journal | covered | pass | 6 |
| A fix of an open socket directory | crates/mu-cli/tests/doctor.rs: a_fix_of_an_open_socket_directory | covered | pass | 6 |
| A problem that no fix solves | crates/mu-cli/tests/doctor.rs: a_problem_that_no_fix_solves | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo tree -p mu-cli --locked -i toml_edit` (round 6)
- exit 0: `cargo nextest run -p mu-server --locked -E 'binary(config_migration) + test(steps) + test(same_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(restore) + test(edited)'` (round 6)
- exit 0: `cargo nextest run -p mu-core -p mu-server --locked -E 'package(mu-core) + binary(config_migration) + binary(store)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(through_the_server) + test(nothing_to_migrate)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(a_reload_after_a_migration)'` (round 6)
- exit 0: `cargo nextest run -p mu-core -p mu-server --locked -E 'test(the_state_of_a) + test(state)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(server_config)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked` (round 6)
- exit 0: `cargo nextest run -p mu-cli --locked -E 'binary(doctor) + test(a_file_in_an_old_form) + test(status)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(fix) + test(no_fix)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(help)'` (round 6)
- exit 0: `mise run lint:changes` (round 6)
- exit 0: `mise run check && mise run lint:specs` (round 6)
- exit 0: `gh issue view 543 --json comments --jq '.comments[-1].body'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/(^|::)a_file_in_an_old_form$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/(^|::)an_old_server_toml_at_start$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(/(^|::)help_for_one_verb$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test cli --locked -E 'test(/(^|::)help_lists_verbs$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(/(^|::)a_reload_after_a_migration$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_bad_client_layer$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_bad_world_file$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_current_journal$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_file_that_is_not_a_journal$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_fix_of_an_old_journal$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_fix_of_an_open_socket_directory$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_flag_that_names_another_directory$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_flag_that_names_the_same_directory$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_journal_of_a_later_format$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_journal_of_an_older_format$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_listener_that_does_not_answer$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_memory_journal_with_no_server$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_pictures_file_that_is_not_a_database$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_private_socket_directory$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_problem_that_no_fix_solves$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_server_of_another_build$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_server_of_the_same_build$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_server_with_a_memory_journal$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)an_installation_with_no_fault$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)an_open_socket_directory$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)an_open_socket_directory_stays_as_it_is$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)an_unknown_flag$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)doctor_changes_nothing$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)each_bad_file_at_once$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)no_server$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)one_problem$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)the_directory_of_the_server$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)a_flag_that_names_another_journal$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)a_held_journal_of_an_older_format$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)a_journal_of_the_format_1$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)a_journal_that_does_not_check$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)a_pending_journal_migration$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)no_server_is_started$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)nothing_pending$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)the_verb_with_nothing_to_restore$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_names_of_the_steps$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_bad_file_in_no_old_form$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_comment_stays$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_copy_of_other_bytes_stops_the_run$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_failed_run_keeps_an_earlier_copy$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_failed_run_puts_back_each_file$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_file_edited_after_the_migration$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_file_in_an_old_form$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_file_of_another_kind$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_hand_edit_during_a_run$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_migration_through_the_server$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_restore_after_a_migration$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_restore_through_the_server$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_restore_with_no_apply$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_server_with_nothing_to_migrate$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_start_keeps_the_old_file$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)a_step_that_gives_a_bad_file$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)an_old_client_layer_at_start$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)an_old_world_file_at_start$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)the_copy_of_a_migrated_file$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-server --test config_migration --locked -E 'test(/(^|::)two_steps_on_one_file$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)the_variables_of_the_journal_with_a_server$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)the_variables_of_the_paths_with_a_server$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test doctor --locked -E 'test(/(^|::)a_failed_fix_lets_the_next_fix_run$/)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test migrate --locked -E 'test(/(^|::)a_failed_directory_keeps_the_line_of_the_journal$/)'` (round 6)

## Dropped

None.

## Lens notes

- verify: Every task of apply.json is done, and tasks.md has no Post-merge group, so no open-task finding.
- verify: Read check of task 5.1 holds: stored-data.md states the named step with toml_edit, the list STEPS as the place, the test in config_migration.rs that migrates an old file and shows that it loads, and that SQLite files keep rusqlite_migration.
- verify: Read checks of task 5.2 hold: configuration-ownership.md states the writer with and without a server, the copy, the undo of a failed run and the restore; telemetry.md names the two attributes of config.migration and that it holds no path.
- verify: Read check of task 5.3 holds: guides/doctor.md states each check, the two fixes of --fix, that mu migrate writes only with --apply, where the copies go and how a file goes back.
- verify: D1 holds at head: DoctorArgs and MigrateArgs flatten ConfigArgs and JournalArgs, with --fix, --apply and --restore.
- verify: The Test of each invariant I1 to I9 exists at head under the path that design.md names.
- verify: Prior row R-26 belongs to the requirement mu migrate --apply runs each pending migration, which another batch grades.
- verify: Batch 2 graded only 'An old form names the migration' and 'The server never migrates a configuration file by itself'. All tasks in apply.json are done; batch 2 reads no read checks.
- verify: The old-form note reaches each place that the sentence covers: world errors at a start (store.rs:1238) and at a reload (world_notices with noted), client layers and layout files at both (with_old_forms on State::Bad), and server.toml at a start (server.rs:333) and at a reload (the ServerCheck at server.rs:390). Only the Store::open of tests runs with no steps.
- verify: I4 holds: in mu-server, apply runs only in migrate.rs (same_text_twice, the in-memory chain of plan, migrate_file), and only Store::migrate, which the MigrateConfig handler at service.rs:1331 calls, writes. The store calls only old_forms, which runs find. a_start_keeps_the_old_file exists and checks the bytes and that no copy exists after a start and a ReloadConfig.
- verify: Waits: an_old_client_layer_at_start and a_start_keeps_the_old_file wait in Serving::start until a UnixStream connect succeeds. That shows the socket of the host is listening, which is the state that the next RPC needs. The notices are reported synchronously inside builder.open(), before the wait. No unproven wait.
- verify: unlisted-edge: a world error whose place is a world id and not a file path, such as the field error 'no layer sets it' from resolve.rs:561, gets no old-form note, because old_form_note looks up error.path() in the snapshot. A step that changes only a value can cause this; a renamed key fails earlier in the parse, with the file as its place. The sentence covers the error 'for that file', and this error is for the world, so this is no defect.
- verify: R-26 is gone: migrate_verb prints run.out through print_filtered before done? returns the error of the directory (migrate_verb.rs:231-232), and a_failed_directory_keeps_the_line_of_the_journal asserts the line of the journal on stdout with exit 1.
- verify: mu migrate --restore with no --apply names a file that it cannot put back through crate::warn and exits 0 (migrate_verb.rs:432-436). The sentence of the restore requirement that asks for status 1 reads as a part of the put-back, as the guide doctor.md says, so this is no finding; a reader who reads it for the list too would want run.failure there.
- verify: A refusal of a restore through the server prints its path twice: service.rs:417 writes the notice text as '<path>: <reason>', and show in migrate_verb.rs:507 puts '<dir>/<path>: ' in front of that text.
- verify: The waits of the new tests hold: Serving::start of config_migration.rs waits for a connect that succeeds, which proves the listen of the host; ServerBuilder::start of the mu-cli tests waits for the serving line.
- verify: A running server runs the migration of its configuration: the handler migrate_config (service.rs:1324) runs Store::migrate, which takes the write lock, runs migrate::run or migrate::restore and reloads (store.rs:1932, write_locked at 1895), then calls store.apply as ReloadConfig does. The verb calls MigrateConfig with a server (migrate_verb.rs:388 and 439) and runs migrate::run with STEPS in its own process with none (migrate_verb.rs:402). The verb path with a server has no binary test, because STEPS ships empty, which Not covered of design.md lists.
- verify: If the caller of MigrateConfig goes away while the handler awaits store.migrate, the spawned write still writes the files and runs reload_locked, but store.apply (service.rs:1339) never runs, so no world edit reaches the portal until the next reload. A migrated world file holds the same meaning as before, so no wrong result was found; no finding.
- verify: A refused file of a restore through the server prints its path twice: service.rs:417 puts the path into the text of the notice, and show in migrate_verb.rs:507 prefixes the path again. The local restore prints it once. This belongs to the restore requirement of another batch and changes no grade here.
- verify: The release list of steps: STEPS is empty at head (migrate.rs:70), so the second assertion of the_names_of_the_steps holds trivially today, but it fails as soon as a bad step joins STEPS, and the first assertion proves check_names on the bad list with its exact text. mu server gives STEPS to the host (crates/mu-cli/src/server.rs:399).
- verify: unlisted-edge: a server whose binary mark or the mark of mu cannot be read gives Build::Unknown, and the check server prints a note (doctor_verb.rs:402). No scenario covers it, and the requirement names only the same build and another build.
- verify: unlisted-edge: an error of a fix of a migration in mu doctor --fix goes to stderr through Run::failure of migrate_verb.rs, so it starts with 'mu migrate:' and not 'mu doctor:'. No scenario names the prefix.
- verify: Outside this batch: snapshot() of migrate_verb.rs:282 has the same is_dir filter as ver-1, so mu migrate with --config naming a regular file prints 'nothing to migrate' where the server refuses the path. The batch that grades the mu migrate requirements owns that grade.
- verify: Waits: the tests with a server wait for the serving line through ServerBuilder::start, and the verb under test reads the files of the directory itself after the connection, so no step of these tests depends on a state that the wait does not prove. a_listener_that_does_not_answer binds the listener before it spawns mu. No unproven wait found.
- verify: Invariants I1 and I9 name tests that exist at head: doctor_changes_nothing, a_pending_journal_migration, the_directory_of_the_server, a_flag_that_names_another_directory and a_flag_that_names_the_same_directory.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Scenario: A reload after a migration"],"**THEN** stderr holds neither copy, and the exit status is 0"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? should-fix 0.67 | Under clients/ the store counts every file, so a copy such as clients/global.toml.before-echo-mode is a bad layer with a notice, and mu config reload exits 1. No decision changes that, and the design's fact that other names are ignored is false for clients/. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Scenario: A failure at the second file"],"`<dir>/clients/devices/laptop.toml` holds `echo_mode = \\"show\\"` and has no right to write for the user"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | pap-2: A file with no write right is still replaced by write_whole: it writes a temporary file in the directory and renames it over the file. So the second file of the scenario migrates, and the run does not fail.; ped-1: A read-only file does not make write_whole fail, because it renames a new file over it, so the planned failure at the second file never happens. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/installation-doctor/spec.md","Scenario: The directory of the server"],"with `MU_CONFIG` set to the empty directory `<dir>/other`"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D2 reuses the resolution code of mu server, whose clap field merges MU_CONFIG into --config (and MU_JOURNAL_FILE into --journal-file). With MU_CONFIG set to another directory the verb sees a named directory unlike the server's and exits 2. |
| R-4 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/installation-doctor/spec.md","Requirement: The check of the configuration reports each bad file and each old form"],"It SHALL print one `problem` line for each bad file, with the path of the file and the reason that the server gives."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? should-fix 0.64 | D3 runs Store::open, which stops at the first world error before it reads the client layers and never runs the check of server.toml. So two bad world files give one line, a bad world hides each bad client layer, and a bad server.toml gives none. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/config-store/spec.md","Requirement: An old form names the migration"],"an old world file or `server.toml` stops the start, and an old client layer is skipped."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D9 puts the old-form text into the store, but at a start the error of server.toml comes from server_config::check in mu-cli, outside the store. So an old server.toml stops the start with no step and no mu migrate --apply. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Scenario: The copy of a migrated file"],"**THEN** `<dir>/clients/global.toml.before-echo-mode` holds `echo_mode = \\"hide\\"` and has the mode 0640"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D7 writes the copy with write_new and the mode of the file, but write_new takes no mode and leaves the mode of its temporary file, 0600. The copy of a 0640 file gets 0600. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/installation-doctor/spec.md","Requirement: The check of the journal reports its migration state"],"A current file or a missing one SHALL be `ok`, and a memory journal SHALL be `ok`."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The requirement makes a memory journal ok, and no planned test runs mu doctor against a server whose status gives the journal `memory`. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Requirement: A migration of a file keeps a copy of the old file"],"The server SHALL count no such copy as a file of the configuration."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The snapshot keeps every file under clients/, and the store marks a non-layer file bad, so a copy of a client layer gives a notice; no task changes that. |
| R-9 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/data-migration/spec.md","Requirement: A failed run puts back each file that it changed"],"The directory SHALL then hold the bytes that it held before the run."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | No test runs a failed run with an equal copy that existed before it, so an undo that removes that copy too passes every planned test. |
| R-10 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"Test: `the_names_of_the_steps` in `crates/mu-server/src/migrate.rs`."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The test of I6 reads STEPS, which this change ships empty, so it passes with no name check at all and never sees a bad name. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"which runs each step of `STEPS` on the old files of its own test"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The test of I3 runs each step of STEPS, which is empty here, so it passes without any run of apply; the test steps never pass through it. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The files that the verbs look at"],"The paths compare after each symbolic link is resolved, as `config_dir` is."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | Only the unequal side of the path compare is tested; the same directory given through a link or an unresolved path, which must not exit 2, has no test. |
| R-13 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/installation-doctor/spec.md","Requirement: mu doctor checks the files of a running server"],"WHERE no server answers, it SHALL take `--config`, then `--journal-file`, then the environment and the defaults, as `mu server` does."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | D2 resolves the journal with no MU_JOURNAL_KIND, which every verb test sets to memory; a test with no --journal-file reaches the default journal of the developer, and --fix can migrate it. |
| R-14 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Requirement: A step of the configuration finds an old form by the content of a file"],"A step SHALL name the kind of file that it reads"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | No test puts an old form in a file of another kind than the step names, so a runner that ignores the kind of a step passes every planned test. |
| R-15 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D10: The API call"],"`MigrateConfigRequest` \| `bool restore = 1`"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  |  | The call MigrateConfig with restore = true, the path of --restore --apply with a server, has no test; task 2.2 tests only the apply. |
| R-16 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The checks of mu doctor and the report"],"with a new function `state` in `crates/mu-server/src/images/store.rs`, in the shape of `journal::migrate::state`"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? suggestion 0.66 | The new images::store::state re-writes the SQLite header read of journal::migrate::state (magic, user_version at 60, application_id at 68) for a second file kind. |
| R-17 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D3: The checks of mu doctor and the report"],"The check `server` uses the build compare of `mu server status`."] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? suggestion 0.68 | The build compare and control-character filter that D3 says doctor 'uses' are inline in the private Running::lines of server_control.rs, so a new doctor_verb.rs can only copy them unless the design extracts them. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["tasks.md","4. The verb mu doctor"],"Change the expected list of `help_lists_the_verbs` in `crates/mu-cli/tests/cli.rs` to the ten verbs"] | resolved | resolved in round 3 from fixed a46bd27746faa1bd17af2c6199e5bdd07d2b6459 | 1 |  | severity? should-fix 0.65 | Task 4.3 names the test help_lists_the_verbs, but the test at head is help_lists_verbs. |
| R-19 | 3 | 4 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: `doctor_changes_nothing` and `migrate_lists_and_writes_nothing` in `crates/mu-cli/tests/doctor.rs`."] | resolved | resolved in round 4 from fixed 9f4fe7fc389d6eee9d9f572d6b9ff6d097f5a48a | 3 |  | severity? should-fix 0.76 | ver-1.1: I1 names the test migrate_lists_and_writes_nothing in crates/mu-cli/tests/doctor.rs, and no test of that name exists at head. The no-write half of I1 for mu migrate lives in crates/mu-cli/src/migrate_verb.rs, not in the Enforced path doctor_verb.rs, and its test is a_pending_journal_migration in crates/mu-cli/tests/migrate.rs.; ver-3.1: I1 names the test migrate_lists_and_writes_nothing in crates/mu-cli/tests/doctor.rs, and no such test exists at head. The dry run of mu migrate is enforced in crates/mu-cli/src/migrate_verb.rs, not in the Enforced path doctor_verb.rs. The test that does prove the dry run of the journal is a_pending_journal_migration in crates/mu-cli/tests/migrate.rs.; ver-5.3: I1 names the test migrate_lists_and_writes_nothing in crates/mu-cli/tests/doctor.rs, and no test of that name exists anywhere at head. The no-write of mu migrate is enforced in crates/mu-cli/src/migrate_verb.rs and tested by a_pending_journal_migration in crates/mu-cli/tests/migrate.rs, not at the Enforced path that I1 names. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/data-migration/spec.md","Requirement: mu migrate starts no server and uses the files of a running server"],"WHEN a server answers, it SHALL use the directory and the journal of that server, and SHALL ignore the variables of the paths."] | resolved | resolved in round 4 from fixed b122d63ebc699f68f7953d4ed25e0e462b85e57d | 3 |  |  | With a server that answers, look still calls journal.choice(), which reads MU_JOURNAL_KIND. With MU_JOURNAL_KIND=memory in the environment and `mu migrate --journal-file <the server's journal>`, choice gives FILE_WITH_MEMORY and the verb exits 2, so the variable is not ignored and a flag that names the server's own path is refused. |
| R-21 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-cli/src/migrate_verb.rs",142] | resolved | resolved in round 4 from fixed b122d63ebc699f68f7953d4ed25e0e462b85e57d | 3 |  |  | look() computes the journal choice from the flags and their variables before it knows whether a server answers. With a server, MU_JOURNAL_KIND=memory and MU_JOURNAL_FILE=<path> in the environment (no flag) give the usage error FILE_WITH_MEMORY and exit 2, so the variables of the paths are not ignored and mu doctor never checks the files of the server. The same holds for MU_JOURNAL_KIND=memory with a --journal-file that names the journal of the server. |
| R-22 | 3 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-cli/src/doctor_verb.rs",140] | resolved | resolved in round 5 from fixed 2b3f5f6e2eec545fbabac46f73d839306e9ba7e2 | 4 |  | severity? should-fix 0.69 | In fix mode, an error of pending() ends mu doctor through ?, so the socket fix does not run, the checks do not run again, and no second report prints. pending() takes the configuration snapshot before it migrates the journal, so a configuration directory whose root cannot be read (for example mode 0000) together with a journal of the format 1 and a socket directory of mode 0755 leaves the journal unmigrated, the mode 0755, and prints only an error. A failed MigrateConfig call through a server ends the run the same way (call(target, false)?). |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu migrate starts no server and uses the files of a running server"] | resolved | resolved in round 4 from fixed b122d63ebc699f68f7953d4ed25e0e462b85e57d | 3 |  |  | the requirement 'mu migrate starts no server and uses the files of a running server' is PARTIAL: The sentence 'WHEN a server answers, it SHALL use the directory and the journal of that server, and SHALL ignore the variables of the paths' breaks on this input: a server answers with journal file F, MU_JOURNAL_KIND=memory is set, and the user runs mu migrate --journal-file F. look calls journal.choice() before it knows a server answers, which gives FILE_WITH_MEMORY, so the verb exits 2 instead of using F (ver-2). The scenarios themselves hold and are tested, but the test helper clears MU_JOURNAL_KIND. |
| R-24 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu doctor checks the files of a running server"] | resolved | resolved in round 4 from fixed b122d63ebc699f68f7953d4ed25e0e462b85e57d | 3 |  |  | the requirement 'mu doctor checks the files of a running server' is PARTIAL: The code breaks "WHEN a server answers, `mu doctor` SHALL check the directory and the journal of that server, and SHALL ignore the variables of the paths." Input: a server answers, and the environment holds MU_JOURNAL_KIND=memory and MU_JOURNAL_FILE=<path> with no flag. look() calls journal.choice() before the server branch, gets FILE_WITH_MEMORY and exits 2, so the variables decide the result and no check of the server's files runs (ver-1). The three scenarios hold and have tests. |
| R-25 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu doctor --fix runs each fix that it can"] | resolved | resolved in round 5 from fixed 2b3f5f6e2eec545fbabac46f73d839306e9ba7e2 | 4 |  |  | the requirement 'mu doctor --fix runs each fix that it can' is PARTIAL: The code breaks "It SHALL then run each check again and print the lines of the second run." Input: mu doctor --fix with a journal of the format 1, a --config directory of mode 0000 and a socket directory of mode 0755. pending() fails at the snapshot before it migrates the journal, and the ? at doctor_verb.rs:140 ends the run: no journal migration, no mode 0700, no second report (ver-2). The three scenarios hold and have tests. |
| R-26 | 5 | 6 | blocker | in-change | wrong-behaviour | ["artifact",["specs/data-migration/spec.md","Requirement: mu migrate --apply runs each pending migration"],"and print one line for each migration that ran."] | resolved | resolved in round 6 from fixed cfd68261b0a3a60cf09297ae2a4bced1920892d8 | 5 |  | severity? should-fix 0.87 | The fix of R-22 makes pending() migrate the journal before it returns the error of an unreadable configuration directory. mu migrate --apply then returns that error through the ? at migrate_verb.rs:228 before it prints run.out, so the journal migration runs but its line never prints. This breaks 'print one line for each migration that ran'. Input: a journal of the format 1, --config naming a directory of mode 0000, and mu migrate --apply with no server. The journal moves to the format 3 and gets its copy j.db.format-1, but stdout is empty and stderr has only the error of the directory. |
| R-27 | 6 | 6 | blocker | in-change | wrong-behaviour | ["path","crates/mu-server/src/migrate.rs",520] | fixed | 5b4e35a7d8c9734143356daaa869ef6e32f792b4 | 6 |  |  | The restore finds no copy under a linked directory. copies_in walks the directory with DirEntry::file_type, which does not follow a link, so a link to a directory (such as <dir>/clients linked to another directory, which config-store counts as a directory) is never entered. The run of the migration takes its plan from DirSnapshot, which follows such a link, and writes the file and its copy through it. So after a migration of clients/global.toml through a linked clients/, mu migrate --restore and --restore --apply (and MigrateConfig with restore) print nothing to restore and put nothing back, though the copy clients/global.toml.before-<step> exists. |
| R-28 | 6 | 6 | blocker | in-change | wrong-behaviour | ["path","crates/mu-cli/src/doctor_verb.rs",261] | fixed | 5b4e35a7d8c9734143356daaa869ef6e32f792b4 | 6 |  | severity? should-fix 0.81 | The check configuration treats any path that is not a directory as a missing directory and reports ok. With --config naming a regular file, mu server stops at DirSnapshot::take with 'Not a directory', but mu doctor prints 'configuration: ok: <path>: no directory' and exits 0. The same happens for a path whose metadata cannot be read (is_dir() is false on an error), where the server stops with the error of the read. So the check does not load the directory as the server does. |
| R-29 | 6 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D3: The checks of mu doctor and the report"],"The check `socket` calls `checked_dir` of `crates/mu-cli/src/socket.rs` with no change of the directory."] | fixed | 5b4e35a7d8c9734143356daaa869ef6e32f792b4 | 6 |  |  | D3 says the check socket calls checked_dir of socket.rs. The code does not call it: socket() repeats the rule of checked_dir (symlink_metadata, is_dir, owner, mode & 0o077) in doctor_verb.rs. The two copies of the rule of a private socket directory can change apart, and then mu doctor reports ok for a directory that mu server refuses. design.md records no deviation. |
| R-30 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"mu migrate --restore puts back a migrated file"] | fixed | 5b4e35a7d8c9734143356daaa869ef6e32f792b4 | 6 |  |  | the requirement 'mu migrate --restore puts back a migrated file' is PARTIAL: The code breaks "WHERE the user gives `--restore`, `mu migrate` SHALL list each file that has a copy `<file>.before-<step>` and that it can put back". Input: <dir>/clients is a symbolic link to another directory, which config-store counts as a directory; a migration through the link changed clients/global.toml and left clients/global.toml.before-<step>. copies_in does not enter the linked clients/, so mu migrate --restore prints nothing to restore and --apply puts nothing back (ver-1). The four scenarios hold and have tests. |
| R-31 | 6 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The check of the configuration reports each bad file and each old form"] | fixed | 5b4e35a7d8c9734143356daaa869ef6e32f792b4 | 6 |  |  | the requirement 'The check of the configuration reports each bad file and each old form' is PARTIAL: The code breaks "The check `configuration` SHALL load the configuration directory as the server does, with no write." Input: mu doctor --config <dir>/conf where <dir>/conf is a regular file. The server stops at DirSnapshot::take with 'Not a directory', but the is_dir filter at doctor_verb.rs:261 makes the check print 'configuration: ok: <dir>/conf: no directory' and exit 0 (ver-1). The four scenarios hold and have tests. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261220-095915.551.yaml | d5c3fc215b41e4c2f80227e04410f6a071cde131 | sha256:af8cd08de4c1eca477715e10c95c32c2e6aaeabab217293d3b3225ba4ccac707 |
| crates/mu-cli/src/bootstrap.rs | 259428731de7bc046cb260364deac07a0741cbc0 | sha256:a7f57b1730936b96226188fafa6ccaa864587ae91b6fd0ef05d1bc0cd59350a8 |
| crates/mu-cli/src/doctor_verb.rs | 2da7c73909f8c556a102643989faf3a801101b71 | sha256:ea8a43668969522397604a1f8290b3a753a40fc3370690af1974630ea35429c7 |
| crates/mu-cli/src/journal.rs | 8557d39b83886379114ca82e6d28cbd33b4a4687 | sha256:70e493f01217b673f3deaa778f773badca86db65e924f89ccf8feb67de28b4c2 |
| crates/mu-cli/src/lib.rs | 4f79efcad5f4b6cc2813dfd9387d9c374467f740 | sha256:6819a4fa6cc0755360bdd2e2a667971f4a858d8a7f00ea0cc8c86e582126ed12 |
| crates/mu-cli/src/main.rs | d3bf1fca958aa6f339fd6fd192abb0cf70827fea | sha256:f03309e1be57eb09dd74335103c43ed7c7404667514ff0116b0e77a15892779d |
| crates/mu-cli/src/migrate_verb.rs | a61c73ff60ea07eff974d09b015b119502e3363f | sha256:f037524a00e6232bb58aee9637be1ff884d5a67c984582b4bee9015f495d9c43 |
| crates/mu-cli/src/server.rs | c8fbba53db04e6da2e1085514e4e1a0868f6619a | sha256:87a1cc264306870e5a9649514b99a631e030e6af88dfd386876fae97bae93bf4 |
| crates/mu-cli/src/server_config.rs | 6afb1659a1583433176905a3caa75514ab1e2715 | sha256:509e693dc22355ff72ff3058f1d2bbcd21963a38376612012811e3d4012cfc8e |
| crates/mu-cli/src/server_control.rs | 7e76174d1f2106919d4f92ab309805eb8198b298 | sha256:457960e9158e06c313d59ef92daf1a5743a4d522753f527d31322b8d2f4c6df6 |
| crates/mu-cli/tests/cli.rs | 9b8b750d8777e31535cc83837c5384f4bf3f3604 | sha256:3197f9d0f02f7c69002c562cb0b69c86875c9de2e4fa388f176fe869f083a67d |
| crates/mu-cli/tests/config_store.rs | a9e6771072d632a1d7ae38fee118225dd7c646bd | sha256:b816227ef99241b7ad41c1060cc8f6f44496dd5ec4b2cdecca11b370a693a02f |
| crates/mu-cli/tests/doctor.rs | 2f76e016cce26ddef6e2d83990498fee1607d9d1 | sha256:0d45a2c9aff4ee7d9b571e0859e6fa2c4d0794416b4cd778545e3f83252c50a9 |
| crates/mu-cli/tests/migrate.rs | 4e7df46c8bb5ef645940ff6253e7037aedfb3775 | sha256:434636523881b993615516393baf5ed05627c9b5b6bc93b6b564776d6a4548b9 |
| crates/mu-client/src/client.rs | ca3f8cd24b5c5b762c8d1a1dcfa30eac27b60ebf | sha256:4cd61f8b3dbe0badf18b4fbe3736a04e9c8cbfa011836ba33a4e9240f4c78a0f |
| crates/mu-core/src/journal/migrate.rs | 22efd75f396b28c7a06528cad4e863ffd88536de | sha256:a6fcd309a935af056507366795368a80ff4dfa4bd8a267645687872f61e1c851 |
| crates/mu-core/src/lib.rs | edaf45cd98a4f6a6b555b8a95447db7f9ee2fa66 | sha256:031b4b05479dbf8934f30c026ab7968c22ab68564bb759f34a3a446ed11a092c |
| crates/mu-core/src/sqlite.rs | c0c19cf8c3401b9b545c42808990ab2cfabe1bea | sha256:db320dfca8b4165aeb5482d00eb8e3d3229adb00773ef8f981983c4f854e007a |
| crates/mu-core/src/world/error.rs | 7fc6faa3166c17269d3861780e16d6de35a51a61 | sha256:e6d5b13b85853d06eef8d6492befbea3ddde05b62cb49942580884b50863f4dc |
| crates/mu-core/src/world/snapshot.rs | 11b71edc3480312e238255b7bc00e555091cb172 | sha256:b6931ec1b550d0d4797e9325f2160830097cb5af2393fb2f7e416a45e0d744b7 |
| crates/mu-proto/proto/mu/v1/portal.proto | ec0b54a8f7f804008a2fdd1c5626f1178426014d | sha256:02367be735db407d327987b41c84377c2393e72ab0e9a392695138ba722e0df3 |
| crates/mu-server/src/host.rs | bee46d9a994092a24671f7ecdddd1839406712d6 | sha256:8d8a6e3bd61fb65576a3222a3db25474c24f9739aa619c80da064d3897c2fd39 |
| crates/mu-server/src/images/store.rs | d0836452de29dfa1be53a46f2ab7f0d422dec3cf | sha256:34a08aac515aa5768436060b27d2a26514515ffa73de230f02068c66984de74e |
| crates/mu-server/src/lib.rs | 69eb4194c9dfa4e44f2a82ec3894c1dc8822eb41 | sha256:cefd2b18552e046db46ad76275ac649f332242c6eb8134324442192c59659e5f |
| crates/mu-server/src/migrate.rs | 40fa1b79a6282245e60aece4623a20efbf802933 | sha256:2ffe07c5bb9d46fcf83e225c20e6a3e0060c6420cd865366ca644497bffd7d48 |
| crates/mu-server/src/service.rs | 809264734d57df8c7ae86e57a7a8c01d1dde675c | sha256:63f20dfb00b748b0d72395e9bb6cabd1c6dd7d6d91a009eaffc6a553b5009da7 |
| crates/mu-server/src/store.rs | 5722e56c8b4e95ee6c670d9a6db736ae720e53d3 | sha256:a90ccb5d8ee9b55c7152c811c7007e3172cf0ed5887036a75c716d6a42c4e1d1 |
| crates/mu-server/src/write.rs | a13cb8152e41939fb0aa1491aae13da9bc8912b7 | sha256:103a8ac0f197b009ba1fed8fc8343c8739563fe7c40d23c3b1b73df3c68be5c5 |
| crates/mu-server/tests/config_migration.rs | 1792877d4d401ffab972a2255aef0d80c7828ca3 | sha256:12790d77be6b7ef02812ac40c49529f8b740dc31c0087725a25bfa5f37b83ec7 |
| docs/src/content/docs/contributing/stored-data.md | e7d6cd16f0b991cb753fe2523af2840e42451f6b | sha256:26701ec1f21474593447573320cc283b0e6ac2efd27e04102b1a946fa37ae00a |
| docs/src/content/docs/decisions/configuration-ownership.md | 5eb725b564b2cb6666fe059a58f4268466fd1579 | sha256:22883444d9e54a1e234fb4673811d7f9bf9fa1a89904d1904c9e0776052b0826 |
| docs/src/content/docs/decisions/telemetry.md | 7b60b0107eb0dcdf4e21644d620262ba2d7c5387 | sha256:832760fb840f21c219a553e72f2ec7348cfbd403f7270d8560ff82890ea6a0f2 |
| docs/src/content/docs/guides/doctor.md | db5ff86b03cfdb640d20375d38d6fb580f33e0a3 | sha256:5398c07dbe8b4928a97932bc537b8c410d3b19968177aedfd30d2ada8091cd6a |
| openspec/changes/doctor/.openspec.yaml | 8f4116dd8cb9234ff7f841a74c21125299386b86 |  |
| openspec/changes/doctor/clarify.md | 33ef1b2c68bdaa708636d70830caf43739ac8145 |  |
| openspec/changes/doctor/design.md | 201b82b159e97d71a000045174b2a3dc37c15fac |  |
| openspec/changes/doctor/explore.md | 6b21f3744ce52be3bce426062e28c3e8e9903464 |  |
| openspec/changes/doctor/proposal.md | 37f66aa89611dae2455967d36326bbbff70147f5 |  |
| openspec/changes/doctor/specs/cli-entrypoint/spec.md | 56a5d8267e7a2b7d7a477037f04f87a7267781b2 |  |
| openspec/changes/doctor/specs/config-store/spec.md | 31f0cf8b7dadbd6331aa328c9abf25a8066fa61b |  |
| openspec/changes/doctor/specs/data-migration/spec.md | e69370fa526565239293197d203c96c5352d67a9 |  |
| openspec/changes/doctor/specs/installation-doctor/spec.md | fbf5100b47e1224c8c2db3643a072d8b5bafce27 |  |
| openspec/changes/doctor/tasks.md | sha256:ee9fab44bbf38e0b4bd91726be6de2447f67da669b64720d62f4750a50209ebe |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-20)

Verdict approve at head 8f0e8a378024c4bf861c9bb139be666e6225ffcc.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
