# Spec Delta

## ADDED Requirements

### Requirement: A change of the rules ends each capture
WHEN a reload changes the line rules of a world with an open session, the server SHALL end each capture, turn each rule on again, and judge the next line from the game by the new rules. This holds also for a rule that another requirement keeps off until the world connects again. A reload that does not change the rules SHALL keep each capture.

#### Scenario: A rule change during a capture
- **GIVEN** a connected world whose rule `who` started a capture
- **WHEN** a reload changes the stream of another rule, and the game sends one more line of the list
- **THEN** that line has the one stream `main`

#### Scenario: Another setting during a capture
- **GIVEN** a connected world whose rule `who` started a capture
- **WHEN** a reload changes only `line_break`, and the game sends one more line of the list
- **THEN** that line has the stream `who`
