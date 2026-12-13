# Tasks

## 1. Notice and held send

- [ ] 1.1 Write the tests of each scenario in `crates/mu-tui/tests/update.rs` and see them fail. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: A notice says that a catch-up dropped text; The first send after dropped text is held
- [ ] 1.2 Remember dropped text in the catch-up, warn at the live point and hold the next send, then make sure that the tests pass. Verify with `cargo nextest run -p mu-tui --test update --locked`. Covers: A notice says that a catch-up dropped text; The first send after dropped text is held; The client reads its input during a catch-up
- [ ] 1.3 Say it in `docs/src/content/docs/guides/client.md`, then make sure that the site builds. Verify with `mise run docs:check`. Covers: none
