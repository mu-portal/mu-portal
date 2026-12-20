# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of the owner. The record `explore.md` holds each choice of the exploration, and this file does not ask them again. The questions below are the ones whose answer the owner gave in own words, so the specs follow those words.

## Questions

### Q1: When does the client fill the history of a world?

The session recommended a fill at the start of the client and at a new journal, and no fill at a resume, because a resume gives the missed events.

**Answer:** The owner: "to clarify, I want the input history filled/working all the time. fresh client connect, world reconnect, server restart, client restart, client re-attach". The session then showed how each case is covered: a fill at a start or a re-attach of the client and at a new journal, and the resumed stream for a reconnect of a world and a restart of the server, with each typed text of any client joining the history live. The owner accepted that.

### Q2: Is there one history for each world, or one for each device or pane?

The session named the decision of 2026-12-16, one history for each world for all editors and surfaces.

**Answer:** The owner asked: "why aren't we managing input history per device, perhaps per pane, and allow for search across them?" In the next round the owner said: "that was about game history, not _necessarily_ about -input- history. I think the UX and use cases are differnt. That said I'm not going to think too hard about if it should be one or the other." So the question of a history for each device or pane was about the game history. For the input history, the decision of 2026-12-16 stands: one history for each world, shared by all editors and surfaces.

### Q3: Does a client command stay in the history after a restart?

The session recommended that a client command is gone after a restart, because the journal does not hold it.

**Answer:** The owner chose "Server keeps them", and then "Journal event kind" over a separate store on the server.

### Q4: Does the journal keep the text that the game got, or the text that the player typed?

The session described how the fill converts a sent line back: the line break of the world to a line feed, `/x` to `//x`, and the text after a hook as the journal holds it.

**Answer:** The owner: "hrm, why wouldn't we store the original input line? use a different data type/kind/row?" The session proposed one kind `typed` for each text that the player sends or runs as a command, exactly as the editor held it, with a fallback to the sent lines for a journal from before the change. The owner chose "Typed kind + fallback".

### Q5: How does the history tell a quote group from a typed line?

**Answer:** The owner first chose a mark in the journal as the goal: "3 feels right to me, though I'm not sure how we're going to get there. may be that we should start with 1". With the kind `typed` of Q4, a quote never gets a `typed` event, so it never enters the history, and no mark and no follow-up issue are needed. Only the fallback of an old journal can give a quote group as an entry.
