---
verdict: approve
phase: plan
reviewed_at: 2026-12-23T01:37:38+00:00
head: e09504af396ef59c70d3caf8d098eb2082be272b
round: 2
next_id: 28
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

- osr-plan-approach: Which name does the link give the server: the host name of the machine, or a name that the owner sets with a flag of mu pair?
- osr-plan-edges: Does a refusal for a taken name use up the link? The error names --device, so a person will run mu join again with the same link. The spec takes the first device that brings the token, and no artifact says whether the pairing stays open or how mu pair ends.

## Intent

| item | source | requirements |
|---|---|---|
| The change gives the server a key | goal | The server keeps its keys and its devices in one private file; Both sides prove their keys on each connection |
| a store of paired devices | goal | The server keeps its keys and its devices in one private file; A device file that the server cannot use |
| the command `mu pair` | goal | mu pair opens one pairing; The owner answers on the host; A link pairs one device within five minutes; The scope of a paired device |
| a way for the terminal client on a far machine to attach | goal | A joined server needs no socket; A URL names a joined server; A joined server is the default; A device keeps up with its server |
| pairing via that dynamic 'hostless' endpoint and QR code, with no presumed ssh access | goal | The link and the QR code; mu join reads the link from stdin; The server uses iroh only for a device or a pairing |
| The owner then chose iroh first, and direct TLS as the next change | goal | The server uses iroh only for a device or a pairing; The table [iroh] of server.toml |
| The server gets a key of its own and a store of paired devices. Both are in one private file beside the journal. | what-changes | The server keeps its keys and its devices in one private file; A device file that the server cannot use |
| `mu pair` runs on the host of the server. It shows a QR code and a link, and it asks the owner to compare a code before it stores the device. | what-changes | mu pair opens one pairing; The link and the QR code; Both sides show the same code; The owner answers on the host; A link pairs one device within five minutes; A pairing needs iroh and a journal file; The name of a paired device; The scope of a paired device; The calls that only the host can make; A call with no rule is refused |
| `mu join` runs on the other device. It reads the link, makes the key of the device and keeps the server in one private file. | what-changes | mu join reads the link from stdin; Both sides show the same code; A device keeps its key and its servers in one private file; The name of a joined server |
| The server listens over iroh. iroh is a library that connects two devices by their keys, through home routers. If no direct path exists, a relay carries the encrypted bytes. | what-changes | The server uses iroh only for a device or a pairing; The table [iroh] of server.toml; A device keeps up with its server; Limits for handshakes; An error of iroh does not stop the server |
| Inside iroh, both sides prove their ML-DSA-65 keys with the TLS of `mu`. Only a paired device reaches the API, and it has the scope of its pairing. | what-changes | Both sides prove their keys on each connection; A pairing connection reaches no call; A paired device has the scope of its pairing; The scope of a paired device |
| `mu device list` shows the paired devices. `mu device revoke` removes one and ends its connections at once. | what-changes | mu device list shows the paired devices; mu device revoke removes a device; A revoke ends the connections of the device; The calls that only the host can make |
| The verbs that only call the API work on a joined server: `mu client`, `mu world`, `mu layout`, `mu config`, `mu secret` and `mu journal`. | what-changes | A URL names a joined server; A joined server is the default; A joined server needs no socket; The server URL; A URL names a Unix socket; The connect_wait option; The verbs of the host refuse a joined server; The server verbs find the server by its URL |
| A device that the server does not accept says so, and it names the repair. It does not try again with no end. | what-changes | A refused device names the repair; A device that the server does not accept stops its tries; An error names its kind; A lost stream names its cause; The configuration fetch tries again |
| The warnings of refused calls get a limit, and an error of the policy engine gets a log line of its own. | what-changes | The warnings of refusals have a limit; A call that the server refuses for its scope leaves a span and a warning; A check that fails is an error |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | eeb487bf78517198f98edc5ea7aba31b7b92a296 | ba54fa5139f1709de32a679d1cebe7ee3d2362fc52ada63388a723550d31f2a8 | d7644c638fee | changes-requested | 27 | 0 | 0 | 0 |  |
| 2 | plan | check | e09504af396ef59c70d3caf8d098eb2082be272b | a2e93561e59cc4b0bd7040cdd69e7e3c8cffe65014ead3790e6a76123df41725 | b17defe709c6 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/api-access/spec.md","Requirement: The calls that only the host can make"],"IF a caller over another listener makes one of them, THEN the server SHALL refuse it with the code `permission_denied` and the message `this works only on the host of the server`."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | pap-1: D9 gives the host sentence only to a device with the scope owner. A device with play or read gets another message, but the requirement gives the sentence to each caller over another listener.; ped-3: The host-only message has no enforcement for a device with the scope play or read. D9 gives the host sentence only to the scope owner, so a play device reads that it needs the scope owner, which would not help. The planned test uses the scope owner alone. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: An error of iroh does not stop the server"],"IF iroh cannot start, or loses its relay, THEN the server SHALL log a warning and keep its worlds and its Unix socket."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.66 | The requirement asks for a warning when iroh loses its relay. D5 warns only for a start that fails, no task covers a lost relay, and D13 drops the lines that iroh writes itself. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: The link and the QR code"],"a way to reach it, a random token of 128 bits and the name of the server."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.70 | The link must hold the name of the server, and mu join uses it as the default name. No decision says where that name comes from, and mu pair has no flag for a host name that breaks the name rule. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A link pairs one device within five minutes"],"IF the time is over, or the token is used or wrong, THEN `mu join` SHALL exit with status 1, and stderr SHALL say that the link is too old or was used"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.71 | pap-4: When the first pairing expires or stops with no device paired, D5 stops iroh. mu join then gets no answer, so it cannot say that the link is too old or was used. The scenario avoids this case with a paired device.; ped-1: On the first pairing of a server, an expired or stopped link cannot give the required text. With no paired device the end of the pairing stops iroh, so mu join gets no answer and reports a server that cannot be reached. |
| R-5 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-bootstrap/spec.md","Requirement: A joined server needs no socket"],"The verbs `mu client`, `mu world`, `mu layout`, `mu config`, `mu secret` and `mu journal` SHALL work on a joined server, each within the scope of the device."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | mu world import checks the configuration directory of the server on the local disk. On a joined server it reads the disk of the device, so it can skip a world that the server lacks, or miss a game file that the server has. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A device keeps its key and its servers in one private file"],"**GIVEN** the pairing file has the mode 0644"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | No task runs a verb with a pairing file of the mode 0644. The tasks that cover this requirement test the kept key, the names, two processes and format 1. Only the shared open has a mode test, in a task that covers nothing. |
| R-7 | 1 | 1 | should-fix | deviates-design | wrong-behaviour | ["artifact",["clarify.md","Q2: Which relays does the server use?"],"The owner wants to make a relay of their own the default later, or to turn relays off entirely."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | With relays = [] a device still dials the default relays of n0. The owner wants a way to turn relays off entirely, and no artifact records why the device ignores it. The tests with relays = [] also contact n0. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/device-pairing/spec.md","Requirement: A pairing connection reaches no call"],"Such a connection SHALL reach no call of the API, also after the owner said yes."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The spec closes a pairing connection to the API also after the yes, and this is the edge where the key becomes known. The scenario and the planned test cover only an open pairing before the answer. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A pairing needs iroh and a journal file"],"**THEN** stderr holds a warning that names the relay, and stdout holds a link that `mu join` on the same machine can use"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The test for a relay that does not answer is a unit test with a relay status that the test sends. It does not show that the warning names the relay on stderr, or that mu join can use the link on the same machine. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: An error of iroh does not stop the server"],"**THEN** `ListWorlds` on the Unix socket answers, and the log holds one warning"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The planned test of a failed bind proves the second try and one warning. The task names no assertion that ListWorlds answers on the Unix socket during the failure, or that the device connects after the second try. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The registry and the revoke"],"Then wait until each connection is gone, for at most 5 seconds."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The wait of a revoke ends after 5 seconds, and the design does not say what the revoke then returns. I2 and the spec allow no open connection after the return, and no planned test passes the bound. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The warnings of refusals have a limit"],"The server SHALL write at most 10 warnings in one minute about refused calls, and at most 10 about refused handshakes."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? blocker 0.66 | The limit of 10 warnings in one minute depends on a quota that the design does not name. A governor quota per minute of 10 gives a new cell each 6 seconds, so it lets about 20 warnings through in the first minute. The planned test sends all 25 calls at one time and does not see this. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/telemetry/spec.md","Requirement: No key and no link in the telemetry"],"SHALL hold a private key, an iroh key, the link of a pairing, its token, its code, or the network address of a device"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The telemetry requirement also forbids an iroh key and the network address of a device. I9 and the search of the planned test leave both out, so a warning that prints either one passes. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The pairing"],"`AnswerPairing` brings the yes or the no. On a yes, the server stores the device and tells it."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | No planned test sends a yes when no question is open. D8 does not say how AnswerPairing names its question, so a late yes of an ended pairing can store the device of the next one. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-cli/src/socket.rs",121] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | private_file in mu-identity writes the private-path rule (link, owner, group and other bits, new directory 0700) that private_dir of mu-cli already holds, and the design does not name it. mu-identity and mu-remote cannot call mu-cli, so a second copy results. |
| R-16 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-core/src/sqlite.rs",24] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | private_file reads application_id and user_version itself, although mu_core::sqlite::sqlite_header reads both with no lock and no write. The pragma form of this check is already in journal/file.rs and images/store.rs, and D1 keeps mu-identity from mu-core. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-cli/src/journal.rs",90] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The path of mu/pairing.db follows the data directory rule (XDG_DATA_HOME, else ~/.local/share) that default_journal in mu-cli already writes. The design names neither it nor xdg_base, and mu-remote cannot call mu-cli. |
| R-18 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D13: Telemetry"],"One limiter counts the refused calls, and one the refused handshakes."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | scope? deviates-design 0.62 | The limit of warnings with a count of the unwritten refusals is planned twice, once for refused calls in access.rs and once for refused handshakes in devices/listener.rs, with no shared type. |
| R-19 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D11: The relays"],"`mu-identity/src/relays.rs` holds the default relays of the build in one list. Today it is the list of n0."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | relays.rs keeps its own list of the n0 relays, while iroh gives it as defaults::prod::default_relay_map. A copied list stays old after an iroh upgrade, and a new build can then dial relays that are gone. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The registry and the revoke"],"A pairing with a known key uses the same steps: it replaces the row and ends the old connections."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | A device that pairs again while its client runs has its old connection closed by the steps of a revoke, with the code not-accepted. The running client then says that the server does not accept it and stops for good. |
| R-21 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D13: Telemetry"],"`governor` limits the warnings, as it limits the fetches of `crates/mu-server/src/images.rs`."] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.70 | D13 names governor but no quota. The usual quota of 10 per minute refills one place every 6 seconds, so refusals spread over a minute give up to 19 warnings. The test sends all calls at once and does not see this. |
| R-22 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: One task for each connection"],"An accept task takes each iroh connection and gives it a task of its own"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | D6 puts the handshake limit, the TLS accept and the registration inside the accept of iroh connections. The next change, direct TLS on TCP, must then move them out to use them again. |
| R-23 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"mu leave forgets a server"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'mu leave forgets a server' carries no item of the proposal's What Changes and no part of the goal |
| R-24 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"mu server status reports iroh"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'mu server status reports iroh' carries no item of the proposal's What Changes and no part of the goal |
| R-25 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"No key and no link in the telemetry"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'No key and no link in the telemetry' carries no item of the proposal's What Changes and no part of the goal |
| R-26 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"Metrics of the devices"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'Metrics of the devices' carries no item of the proposal's What Changes and no part of the goal |
| R-27 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"An API span names its listener and its scope"] | fixed | e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'An API span names its listener and its scope' carries no item of the proposal's What Changes and no part of the goal |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/device-pairing/.openspec.yaml | f34f53ece10283bdc718d615bd5364ad9d5970c0 |  |
| openspec/changes/device-pairing/clarify.md | 3354bd905e61622c93e9d7f05cd593a84e87e808 |  |
| openspec/changes/device-pairing/design.md | 4855038b06ac59112d04b247bca2ed8fed8c7f63 |  |
| openspec/changes/device-pairing/explore.md | ded9169e40ae632039db01a1d000b7bc31683620 |  |
| openspec/changes/device-pairing/proposal.md | 8803079612ab0e0e5c164f989c8790b7921bbc69 |  |
| openspec/changes/device-pairing/specs/api-access/spec.md | 66ca3fe7a34f4267b0fe5268cf4e13ec77765924 |  |
| openspec/changes/device-pairing/specs/client-bootstrap/spec.md | f4abd40c54b0c3c0b40d8662e42309a16003c5f5 |  |
| openspec/changes/device-pairing/specs/client-connection/spec.md | b507f120697e10c62aa79da2ad1c38bbd87d27c4 |  |
| openspec/changes/device-pairing/specs/device-pairing/spec.md | 31addf8a862dad70bc418df16fda1b0612a5fe52 |  |
| openspec/changes/device-pairing/specs/server-process/spec.md | a5728c59639fa60c057e3aaa45025c9a4398fbdd |  |
| openspec/changes/device-pairing/specs/telemetry/spec.md | 436369ba7d320a0860199bf5da7ca2dabef8ee8c |  |
| openspec/changes/device-pairing/tasks.md | sha256:c68742fee8140ae1a214c7ca61ee11be0085c1399004616b08dcf1630f34f35a |  |
