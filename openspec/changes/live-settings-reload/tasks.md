# Tasks

Read the `rust-best-practices` skill before a task that changes Rust code.

## 1. Framer

- [x] 1.1 Add `Tune`, make `TelnetSettings` hold it, add `Framer::retune`, and the retune of `TelnetFramer`: character set, window size, CHARSET request, one open request, rejection message. Add the tests of each scenario of the two telnet requirements and the property tests of I3 and I4. Make sure that they pass. Verify with `cargo nextest run -p mu-core --test telnet_framer --locked`. Covers: The telnet framer takes new settings on an open connection; The telnet framer asks the game for a new character set

## 2. Session

- [x] 2.1 Move the fake-game and reload helpers of `world_reload.rs` and `script_watch.rs` to `crates/mu-cli/tests/support/mod.rs`. Make sure that both test files pass. Verify with `cargo nextest run -p mu-cli --test world_reload --test script_watch --locked`. Covers: none
- [x] 2.2 Add `ResolvedWorld::changes_from` and `Rules::same_tables`, and give `Settings` the world. Make sure that the crate tests pass. Verify with `cargo nextest run -p mu-core --locked`. Covers: none
- [x] 2.3 Apply the live fields in `Session::on_replace`: settings, retune, rule reset, timers, reconnect wait, publish, and the journal line. Add the scenarios of `world-sessions` and `line-rules` to `crates/mu-cli/tests/live_settings.rs`, and the three timer scenarios as paused-clock tests in `crates/mu-core/tests/connection.rs`. Update the tests of the old behavior. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test live_settings --locked && cargo nextest run -p mu-core --locked`. Covers: A reload applies the settings of a changed world; A changed idle timer counts from the reload; A reload that turns reconnect off ends the wait; A reload records the applied settings; A change of the rules ends each capture

## 3. Change lines

- [x] 3.1 Carry the result of `changes_from` through `WorldChange`, `AddChange`, the API and `mu`, and update the tests of the old line in `world_reload.rs`, `world_edit.rs` and `script_watch.rs` of `crates/mu-cli/tests`. Make sure that each scenario of the two requirements has a test that passes. Verify with `cargo nextest run -p mu-cli --test world_reload --test world_edit --test script_watch --locked`. Covers: A reload prints each change of a world; An add or a remove of a world that the engine still has

## 4. Documentation

- [ ] 4.1 After the pull request of issue #492 merged, or with no edit of its lines, update the table of `guides/configuration.md`, the store text of `architecture/server-and-clients.mdx` and the part "A reload" of `decisions/configuration-ownership.md`. Make sure that the site builds. Verify with `mise run docs:check`. Covers: none

## 5. Checks

- [ ] 5.1 Rebase onto the branch of issue #447, and run every check. Make sure that it passes. Verify with `mise run check`. Covers: none
