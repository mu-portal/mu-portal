# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the task. The owner answered these questions together on 2026-12-26, before the proposal, and accepted each recommendation. explore.md holds each choice.

## Questions

### Q1: Which words and which form does each row have?

**Answer:** One row over the width of the pane, as the headings of the help: `── Sat 26 Dec ─────` and `── reconnected 09:41, away 13 h ─────`. The time away has one unit, rounded down. The year shows only if it changed, and a reconnect on another day names its day. The source bar marks the row.

### Q2: Can a person turn the two kinds off one by one?

**Answer:** Yes, with the table `[time-dividers]` and its fields `date` and `reconnect`, both true by default. A change also applies to the lines on the screen.

### Q3: Which time zone and which side decide the date?

**Answer:** The local zone of the client, read one time at the start. The core finds each boundary one time, when the line comes, and keeps it with the line in memory. So the rows also show in the scrollback, and each tab of an output with `group = "player"` has its own.

### Q4: What shows if both boundaries lie between the same two lines?

**Answer:** One row with both. In a narrow pane the time away goes first, and then the reconnect.

### Q5: Which loss is too short for a row?

**Answer:** One under 5 minutes, with no setting. The time counts from the first loss, and several losses between the same two lines add up.
