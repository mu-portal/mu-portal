# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The owner answered these questions on 2026-12-23. explore.md holds each choice with its options.

## Questions

### Q1: Whose read position does the server keep?

**Answer:** One for the person and one for each device. The mark `*` uses the one of the person, so the removal of a device never brings a mark back. Nothing reads the position of a device yet.

### Q2: When does a line count as seen?

**Answer:** When its pane shows its newest row, the terminal window has the focus, and the client was used within the idle time. The owner asked for both rules and for settings. The idle time is 10 minutes by default, and a person can change it. Each rule can be turned off, also for one device.

### Q3: What does a visit to a world do to a line that no pane showed?

**Answer:** It clears the mark on this client, as today. Each other device keeps the mark until a pane showed the line.

### Q4: What is one record, and where does a person see it?

**Answer:** One record for each device, and two clients of one device share it. `mu device list` shows the paired devices and the clients on the host in one list. There is no verb `mu presence`.

### Q5: How does an old record go?

**Answer:** Only on request. The owner refused a limit of the count and asked for a verb with patterns, or all, and a question before it removes anything. The verb is `mu device forget`.

The plan review asked what the verb does if one match can go and another one is attached. The owner accepted the recommendation on 2026-12-23: it removes what can go, names what stays with the reason, and exits with status 1.
