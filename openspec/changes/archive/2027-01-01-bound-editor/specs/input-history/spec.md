# Spec Delta

## ADDED Requirements

### Requirement: A typed record keeps the destination
WHEN the core records a text of a bound editor, the call SHALL give the target of the editor: the names of the conversation, or the tab `all`. The server SHALL keep it with the `typed` event and give it back with that event. It SHALL change no `input` event and no line of the game. A `typed` event with no destination SHALL belong to the history of the editors with no binding.

#### Scenario: A reply leaves two records
- **GIVEN** an editor bound to an output of pages of `alpha/aria` has the tab `Bob` in front
- **WHEN** the user sends `yes` from it
- **THEN** the journal holds the `input` event `page Bob=yes`, and a `typed` event `yes` with the destination `Bob`

#### Scenario: The history after a restart
- **GIVEN** the journal holds a `typed` event `look` with no destination, and after it a `typed` event `yes` with the destination `Bob`
- **WHEN** the client starts, the fill ends and the user presses Up in an editor with no binding
- **THEN** that editor holds `look`

## MODIFIED Requirements

### Requirement: The fill keeps the rules of the history
The fill SHALL keep at most 1000 texts, the newest ones. It SHALL drop an empty text, and a text equal to the text that the read kept last for the same destination. It SHALL stop at 1000 kept texts or at the oldest event of the world.

#### Scenario: More than 1000 texts
- **GIVEN** the journal holds 1001 `typed` events `t1` to `t1001` for `alpha/aria`
- **WHEN** the fill ends
- **THEN** the history of `alpha/aria` holds `t2` to `t1001`

#### Scenario: A repeated text
- **GIVEN** the journal holds the `typed` events `a`, `a` and `b` for `alpha/aria`, in this order
- **WHEN** the fill ends
- **THEN** the history of `alpha/aria` holds `a` and then `b`

#### Scenario: The same text to two persons
- **GIVEN** the journal holds the `typed` events `yes` with the destination `Bob` and then `yes` with the destination `Joe`, and a bound editor has the tab `Bob` in front
- **WHEN** the client starts, the fill ends, and the user presses Up, then clicks the tab `Joe` and presses Up
- **THEN** that editor holds `yes` each time
