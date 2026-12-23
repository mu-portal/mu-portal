---
verdict: approve
phase: implementation
reviewed_at: 2026-12-23T14:01:23+00:00
head: 9f43666d9aaa3030426e293a379b8810bb278c9c
round: 5
next_id: 47
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Escalation

Round 5 is retry 2 of 2, and these still fail:

- R-41: the requirement 'A device file that the server cannot use' is PARTIAL: The three scenarios hold and have tests, and so does an unusable file at the start with iroh off. The sentence 'THEN the server SHALL leave it as it is, log one warning that names it, and take no device' does not hold for a file that becomes unusable after the start. Input: enabled = false, no device file at the start, then a <journal>.devices with the mode 0644 comes, and the user runs mu device list. The verb exits with status 1 and names the file, but the log holds no warning. With iroh on and idle, mu pair gives the same result. See ver-1. Either the code logs the warning there too, or the requirement or Not covered says that the warning belongs to the start.
- R-46: A device file that becomes unusable after the start can stay without a warning in the log. The requirement asks for one warning and names no time. Case 1: enabled = false, no device file at the start, then a file with the mode 0644 comes, for example from a backup. serve() looked one time and returned, so nothing waits on `changed`. mu device list and mu pair exit with status 1, and the log holds no line. Case 2: iroh is on and idle, and the same file comes. open_pairing returns the error of the file and wakes no Runner, and an idle Runner has no timer. So mu pair fails and the log holds no line until mu device list or mu device revoke runs.

For each one, decide whether the spec, the code or the test is wrong. Change the delta spec, which starts a new pass, or fix the code or the test and run a pass with --full --reason.

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-41 | verify | blocker | in-change | the requirement 'A device file that the server cannot use' is PARTIAL: The three scenarios hold and have tests, and so does an unusable file at the start with iroh off. The sentence 'THEN the server SHALL leave it as it is, log one warning that names it, and take no device' does not hold for a file that becomes unusable after the start. Input: enabled = false, no device file at the start, then a <journal>.devices with the mode 0644 comes, and the user runs mu device list. The verb exits with status 1 and names the file, but the log holds no warning. With iroh on and idle, mu pair gives the same result. See ver-1. Either the code logs the warning there too, or the requirement or Not covered says that the warning belongs to the start. | review > requirement — "A device file that the server cannot use" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-46 | verify | blocker | in-change | A device file that becomes unusable after the start can stay without a warning in the log. The requirement asks for one warning and names no time. Case 1: enabled = false, no device file at the start, then a file with the mode 0644 comes, for example from a backup. serve() looked one time and returned, so nothing waits on `changed`. mu device list and mu pair exit with status 1, and the log holds no line. Case 2: iroh is on and idle, and the same file comes. open_pairing returns the error of the file and wakes no Runner, and an idle Runner has no timer. So mu pair fails and the log holds no line until mu device list or mu device revoke runs. | crates/mu-server/src/devices.rs:351 — "if let Err(error) = self.has_devices() {" | In open_pairing, call changed.notify_one() when the read of the file fails, as list and revoke do. With iroh off, let serve() look at the file again on each `changed` until the stop, with the same has_warned guard as Runner::need. Add a test that puts a file with the mode 0644 there after the start and reads one warning, with iroh off and with iroh idle. If the owner wants the warning only at the start, say so in the requirement or in Not covered of design.md instead. |  | severity? should-fix 0.89 | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-41 | blocker | accepted | The owner accepts that a device file that becomes unusable after the start can stay without a warning in the log. The verb still exits with status 1 and names the file, no device gets in, and each scenario of the requirement covers the start. |  |
| R-46 | blocker | accepted | The owner accepts that a device file that becomes unusable after the start can stay without a warning in the log. The verb still exits with status 1 and names the file, no device gets in, and each scenario of the requirement covers the start. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | eeb487bf78517198f98edc5ea7aba31b7b92a296 | ba54fa5139f1709de32a679d1cebe7ee3d2362fc52ada63388a723550d31f2a8 | d7644c638fee | changes-requested | 27 | 0 | 0 | 0 |  |
| 2 | plan | check | e09504af396ef59c70d3caf8d098eb2082be272b | a2e93561e59cc4b0bd7040cdd69e7e3c8cffe65014ead3790e6a76123df41725 | b17defe709c6 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 7338efbbcdd06b586edf57a5cbec76cded97541c | 95511533267a3ca928431c52e2d50fd82e965f4fd72a601299bc3d137291d5be | ca63934af458 | changes-requested | 15 | 0 | 0 | 27 |  |
| 4 | implementation | retry | 95dfec7b0a243a7d9ac69f1750d318e2d168cf85 | 4119a24d91a865a076fd4dd4a3056736d4f209fa71219c6d264aef8e8b691e17 | ca63934af458 | changes-requested | 3 | 0 | 1 | 14 |  |
| 5 | implementation | retry | 9f43666d9aaa3030426e293a379b8810bb278c9c | 2731a9a459663b8445eed5f0f3b81cbef4e7cf9153831ffb6d11e3fe7f57dcc4 | ca63934af458 | changes-requested | 1 | 0 | 1 | 3 | escalated: the operator picks spec, code or test |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A paired device has the scope of its pairing | MET | crates/mu-server/src/devices/registry.rs:151 — "let device = match inner.device(hash) {"; crates/mu-server/src/devices/listener.rs:302 — "let caller = Caller::device_over_iroh(device.name.clone(), device.scope);"; crates/mu-server/tests/devices.rs:464 — "assert_eq!(refused.code, ErrorCode::PermissionDenied);"; crates/mu-server/tests/devices.rs:471 — "assert_eq!(unknown.code, ErrorCode::NotFound);" |  | 3 |
| The calls that only the host can make | MET | crates/mu-server/src/access/policy.cedar:39 — "principal.listener == "unix""; crates/mu-server/src/access.rs:210 — "None if self.allows(ListenerKind::Unix, Scope::Owner, service) => {"; crates/mu-server/src/access/tests.rs:178 — "Some("this works only on the host of the server")"; crates/mu-server/src/access/tests.rs:192 — "assert_eq!(answer.into_owned().devices, []);" |  | 3 |
| A secret reference comes only from the host | MET | crates/mu-server/src/service.rs:1611 — "if is_from_device && has_reference(&request) {"; crates/mu-server/tests/devices.rs:504 — "assert_eq!(error.code, ErrorCode::PermissionDenied, "{secret}");"; crates/mu-server/tests/devices.rs:508 — "assert!(!files.exists());"; crates/mu-server/tests/devices.rs:514 — "assert_eq!(stored.expose(), "s3cret-pw");"; crates/mu-server/tests/devices.rs:518 — "assert!(files.join("alpha/bryn.toml").exists());" |  | 3 |
| A new game of a device inherits no login | MET | crates/mu-server/src/store/worlds.rs:683 — "if !worlds.any(\|world\| world.id == *id && world.login.is_none()) {"; crates/mu-server/src/store/worlds.rs:678 — "only_character(&full, id)?;"; crates/mu-server/src/store/rename.rs:293 — "if is_from_device && plan.game.is_some() {"; crates/mu-server/tests/devices.rs:551 — "assert!(!config.join("games").exists());"; crates/mu-server/tests/devices.rs:566 — "assert!(!config.join("games/beta.toml").exists());"; crates/mu-server/tests/devices.rs:574 — "bounded("the add to a game of the host", call)" |  | 3 |
| A check that fails is an error | MET | crates/mu-server/src/access.rs:178 — "Err(error) => return Answer::Failed(error.to_string()),"; crates/mu-server/src/access.rs:184 — "if let Some(error) = answer.diagnostics().errors().next() {"; crates/mu-server/src/access.rs:231 — "let error = ConnectError::internal("the server could not check this call");"; crates/mu-server/src/access.rs:236 — ""the server could not check a call: service {service}, method {method}: {reason}""; crates/mu-server/src/access/tests.rs:226 — "ErrorCode::Internal,"; crates/mu-server/src/access/tests.rs:231 — "assert_eq!(errors.len(), 1, "{}", logs.text());"; crates/mu-server/src/access/tests.rs:232 — "assert!(errors[0].contains("`missing`"), "{errors:?}");"; crates/mu-server/src/access/tests.rs:233 — "assert_eq!(logs.with("WARN"), Vec::<String>::new());" |  | 4 |
| A refusal names both scopes | MET | crates/mu-server/src/access.rs:206 — ""this needs the scope {}, and this client has the scope {}","; crates/mu-server/src/access/tests.rs:273 — "Some("this needs the scope play, and this client has the scope read")"; crates/mu-server/src/access/tests.rs:285 — "Some("this needs the scope owner, and this client has the scope play")" |  | 3 |
| A call with no rule is refused | MET | crates/mu-server/src/access.rs:213 — "None => "no scope allows this call".to_owned(),"; crates/mu-server/src/access.rs:266 — "let error = ConnectError::unimplemented(format!("method not found: {path}"));"; crates/mu-server/src/access/tests.rs:138 — "assert_eq!(served, named);"; crates/mu-server/src/access/tests.rs:161 — "Some("no scope allows this call")"; crates/mu-server/src/access/tests.rs:387 — "assert!(answer.contains(r#""code":"unimplemented""#), "{answer}");" |  | 3 |
| A URL names a joined server | MET | crates/mu-cli/src/bootstrap.rs:399 — "if url.port().is_some() \|\| !url.username().is_empty() \|\| url.password().is_some() {"; crates/mu-cli/src/bootstrap.rs:344 — "return Err("the server URL is a link of mu pair: give the link to mu join".to_owned());"; crates/mu-cli/src/joined.rs:64 — "return Err(unknown(name, &servers));"; crates/mu-cli/tests/bootstrap.rs:432 — "fails_naming(&output, &["mu://attic", "desk"]);"; crates/mu-cli/tests/bootstrap.rs:446 — "fails_naming(&output, &[url, reason]);"; crates/mu-cli/tests/bootstrap.rs:455 — "assert!(!stderr(&output).contains("7d1c"), "{}", stderr(&output));"; crates/mu-cli/tests/pairing.rs:392 — "shows(&device, &["--server", "mu://attic"]).await;" |  | 3 |
| A joined server is the default | MET | crates/mu-cli/src/bootstrap.rs:259 — "return joined::only_server()?.map_or_else("; crates/mu-cli/src/joined.rs:42 — "if servers.len() > 1 {"; crates/mu-cli/tests/bootstrap.rs:464 — "hides_for(&show_on(&device, &[]).await, "laptop");"; crates/mu-cli/tests/bootstrap.rs:473 — "for part in ["desk", "attic", "--server"] {"; crates/mu-cli/tests/bootstrap.rs:484 — "hides_for(&show_on(&device, &["--server", &url]).await, "laptop");" |  | 3 |
| A joined server needs no socket | MET | crates/mu-cli/src/client.rs:206 — "Place::Joined(_) => None,"; crates/mu-cli/src/remote.rs:35 — "if let Place::Local(socket) = &server.place {"; crates/mu-cli/src/world_import.rs:192 — "let config_dir = config_dir.filter(\|_\| !is_joined).map(PathBuf::from);"; crates/mu-cli/tests/remote.rs:80 — "shows(&client, "You say, \\"hello\\"").await;"; crates/mu-cli/tests/remote.rs:95 — "ok(&device.mu(verb).await);"; crates/mu-cli/tests/remote.rs:124 — "fails_naming(&output, &["mu://desk", "1 s"]);"; crates/mu-cli/tests/remote.rs:179 — "assert!(shown.contains("alpha/cora: added"), "{shown}");" |  | 3 |
| The server URL | MET | crates/mu-cli/src/bootstrap.rs:308 — "url.filter(\|url\| !url.is_empty())"; crates/mu-cli/src/bootstrap.rs:313 — "let socket = SocketArgs::default().resolve();"; crates/mu-cli/tests/bootstrap.rs:89 — "succeeds(&output);"; crates/mu-cli/tests/bootstrap.rs:147 — "fails_naming(&output, &[default.to_str().unwrap()]);"; crates/mu-cli/tests/world_edit.rs:970 — "assert_eq!(stdout(&output), "alpha/aria: removed\\n");" |  | 3 |
| A URL names a Unix socket | MET | crates/mu-cli/src/bootstrap.rs:348 — "if !matches!(url.scheme(), LOCAL \| JOINED) {"; crates/mu-cli/src/bootstrap.rs:392 — "url.to_file_path().map_err(\|()\| "the path is not absolute")"; crates/mu-cli/tests/bootstrap.rs:37 — "&[&format!("{url}: {reason}")],"; crates/mu-cli/tests/bootstrap.rs:183 — "refused_url("unix://host/tmp/s.sock", "a server URL has no host").await;"; crates/mu-cli/tests/bootstrap.rs:213 — "refused_url("unix:s.sock", "write unix:// and an absolute path").await;" |  | 3 |
| The connect_wait option | MET | crates/mu-cli/src/bootstrap.rs:33 — "pub(crate) const JOINED_WAIT: Duration = Duration::from_secs(15);"; crates/mu-cli/src/client.rs:36 — "pub(crate) const DEFAULT_WAIT: Duration = Duration::from_secs(5);"; crates/mu-cli/src/client.rs:41 — "if !seconds.is_finite() \|\| seconds < 1e-9 {"; crates/mu-cli/src/bootstrap.rs:371 — "return Err(refused(&format!("{CONNECT_WAIT} is there twice")));"; crates/mu-cli/tests/bootstrap.rs:494 — "fails_naming(&default, &["mu://desk", "within 15 s"]);"; crates/mu-cli/tests/bootstrap.rs:296 — "fails_naming(&output, &[socket.to_str().unwrap(), "0.2"]);"; crates/mu-cli/tests/bootstrap.rs:233 — "refused_query("connect_wait=0", &bad_wait("0")).await;" |  | 3 |
| A device that the server does not accept stops its tries | MET | crates/mu-client/src/client.rs:1072 — "if let Some(refused) = self.refused.get() {"; crates/mu-client/src/client.rs:1089 — "not_accepted(refused.get_or_init(\|\| error).clone())"; crates/mu-client/src/events.rs:174 — "let is_last = matches!(event, ClientEvent::NotAccepted(_));"; crates/mu-client/src/client.rs:1131 — "assert_eq!(error, ClientError::NotAccepted(refused.clone()));"; crates/mu-client/src/client.rs:1136 — "assert_eq!(opens.load(Ordering::SeqCst), 1);"; crates/mu-cli/tests/resume.rs:507 — "[ClientEvent::Lost(_), ClientEvent::NotAccepted(_)]"; crates/mu-cli/tests/resume.rs:511 — "assert_eq!(opens.load(Ordering::SeqCst), 2);" |  | 3 |
| An error names its kind | MET | crates/mu-client/src/error.rs:86 — "return Self::NotAccepted(refused);"; crates/mu-client/src/error.rs:91 — "Some(refusal) => Self::Refused { refusal, message },"; crates/mu-client/src/client.rs:765 — "Err(error) => Err(conflict.unwrap_or(SaveError::Call(error))),"; crates/mu-client/src/error.rs:292 — "assert_eq!(refusals, expected);"; crates/mu-client/src/error.rs:312 — "assert_eq!(error.to_string(), "not_found: no world alpha/zed");"; crates/mu-client/src/client.rs:1144 — "assert_eq!(error.to_string(), "run mu pair");"; crates/mu-cli/tests/layout.rs:1864 — ""the layout mine changed first, so nothing is saved".to_owned()" |  | 3 |
| A lost stream names its cause | MET | crates/mu-client/src/events.rs:304 — "if !std::mem::replace(&mut self.lost, true) {"; crates/mu-client/src/events.rs:345 — "Err(ClientError::NotAccepted(refused)) => return Err(refused),"; crates/mu-cli/tests/resume.rs:358 — "matches!(lost, ClientEvent::Lost(LostCause::Failed(_))),"; crates/mu-cli/tests/resume.rs:371 — "assert_eq!(lost, ClientEvent::Lost(LostCause::Ended));"; crates/mu-cli/tests/resume.rs:457 — "assert_eq!(losses, 1, "{seen:?}");"; crates/mu-cli/tests/client_library.rs:481 — "memory.sum("mu.client.stream.losses", ("mu.stream.end", "failed"))," |  | 3 |
| The configuration fetch tries again | MET | crates/mu-client/src/config.rs:123 — "if self.waiting \|\| matches!(error, ClientError::NotAccepted(_)) {"; crates/mu-client/src/config.rs:126 — "let wait = backoff().nth(self.failures).unwrap_or(LONGEST_WAIT);"; crates/mu-client/src/config.rs:180 — "assert_eq!(millis(follow.failed(&refused)), (true, None));"; crates/mu-client/src/config.rs:231 — "assert_eq!(failures, want);"; crates/mu-client/src/config.rs:291 — "assert_eq!(millis(follow.failed(&down())), (false, Some(200)));"; crates/mu-model/src/server.rs:760 — "assert_eq!(state.take_out().effects, []);" |  | 3 |
| mu pair opens one pairing | MET | crates/mu-cli/src/pair_verb.rs:93 — "let (reached, ()) = Reached::on(host.server, async \|_\| Ok(()))?;"; crates/mu-server/src/devices/pairing.rs:137 — "self.pairings.end(self.number, STOPPED);"; crates/mu-server/src/devices.rs:122 — "#[error("a pairing is open")]"; crates/mu-cli/tests/pairing.rs:74 — "assert_eq!(row[1], "play");"; crates/mu-cli/tests/pairing.rs:85 — "fails_naming(&on(&server, &["pair"]).await, &["a pairing is open"]);"; crates/mu-cli/tests/pairing.rs:104 — "assert!(socket.exists());"; crates/mu-cli/tests/pairing.rs:120 — "assert_eq!(devices(&server).await, NO_DEVICES);" |  | 3 |
| The link and the QR code | MET | crates/mu-cli/src/pair_verb.rs:160 — "if width > columns \|\| lines.len() + 2 > rows {"; crates/mu-identity/src/link.rs:69 — "Ok(format!("{START}{VERSION}/{}", URL_SAFE_NO_PAD.encode(bytes)).into())"; crates/mu-cli/tests/pairing.rs:179 — "assert_eq!(pair.out_lines(), [link]);"; crates/mu-cli/tests/pairing.rs:225 — "assert_eq!(code_on(screen), Some(link_on(screen)));"; crates/mu-cli/tests/pairing.rs:236 — "assert!(text.contains("the terminal is too small"), "{text}");" |  | 3 |
| mu join reads the link from stdin | MET | crates/mu-cli/src/join_verb.rs:76 — "let link = Link::parse(&SecretString::from(text)).map_err(\|error\| error.to_string())?;"; crates/mu-cli/src/join_verb.rs:73 — "say("paste the link of mu pair, and press Enter");"; crates/mu-cli/tests/pairing.rs:250 — "fails_naming(&output, &["the text is no link of mu pair"]);"; crates/mu-cli/tests/pairing.rs:256 — "fails_naming(&join_with("mu://pair/2/abc"), &["a newer mu"]);"; crates/mu-cli/tests/pairing.rs:261 — "assert_eq!(mu(&["join", "mu://pair/abc"]).status.code(), Some(2));" |  | 3 |
| Both sides show the same code | MET | crates/mu-identity/src/code.rs:68 — ".export_keying_material([0; 8], LABEL, Some(&context))"; crates/mu-cli/tests/pairing.rs:272 — "assert_eq!(digits(&question), digits(&join.err("the code is").await));"; crates/mu-identity/tests/handshake.rs:292 — "assert_eq!(of_client, of_server);"; crates/mu-identity/tests/handshake.rs:297 — "assert_ne!(codes[0], codes[1]);" |  | 3 |
| The owner answers on the host | MET | crates/mu-cli/src/pair_verb.rs:205 — "message = tokio::select! {"; crates/mu-server/src/devices/pairing.rs:376 — "Ok(None) => (Ending::Gone(name), FromServer::Refused(Refusal::Stopped)),"; crates/mu-cli/tests/pairing.rs:345 — "assert!(error.contains("laptop went away"), "{error}");"; crates/mu-cli/tests/pairing.rs:299 — "assert!(error.contains("the host refused this device"), "{error}");"; crates/mu-server/src/devices/pairing.rs:594 — "assert_eq!(ending(&mut opened).await, Ending::NoAnswer(name("laptop")));" |  | 4 |
| A link pairs one device within five minutes | MET | crates/mu-server/src/devices/pairing.rs:280 — "return Err(Refusal::Busy);"; crates/mu-remote/src/join.rs:71 — "Refusal::Token \| Refusal::Busy => Self::OldLink,"; crates/mu-remote/src/join.rs:149 — ".map_err(old)?;"; crates/mu-cli/tests/pairing.rs:330 — "assert!(error.contains("too old or used"), "{error}");"; crates/mu-cli/tests/pairing.rs:317 — "assert!(error.contains("too old or used"), "{error}");"; crates/mu-server/src/devices/pairing.rs:537 — "assert_eq!(device.read().await, FromServer::Refused(Refusal::Token));" |  | 4 |
| A pairing needs iroh and a journal file | MET | crates/mu-server/src/devices.rs:116 — "#[error("iroh is off in server.toml, so no device can pair")]"; crates/mu-server/src/devices.rs:119 — "#[error("the server keeps its journal in memory, and a pairing needs a journal file")]"; crates/mu-server/src/devices.rs:615 — "let is_silent = tokio::time::timeout(RELAY_MAX, reachable).await.is_err();"; crates/mu-cli/tests/pairing.rs:322 — "fails_naming(&output, &["iroh", "server.toml"]);"; crates/mu-cli/tests/pairing.rs:330 — "fails_naming(&output, &["journal"]);"; crates/mu-cli/tests/pairing.rs:134 — "assert!(warning.contains(&relay), "{warning}");" |  | 3 |
| The name of a paired device | MET | crates/mu-server/src/devices/pairing.rs:326 — "match self.registry.is_taken(&name, &peer.hash()) {"; crates/mu-server/src/devices/pairing.rs:156 — "open.state = State::Waiting;"; crates/mu-cli/tests/pairing.rs:344 — "row(&server, &offered).await;"; crates/mu-server/src/devices/pairing.rs:617 — "assert_eq!(device.read().await, FromServer::NameInUse);"; crates/mu-server/src/devices/pairing.rs:635 — "assert_eq!(question(&mut opened).await.1, name("tablet"));" |  | 3 |
| A device that pairs again | MET | crates/mu-server/src/devices/registry.rs:188 — "inner.end(&device.key.hash(), Close::PairedAgain)"; crates/mu-server/src/devices/registry.rs:375 — "assert_eq!(closes.seen(), [Close::PairedAgain]);"; crates/mu-cli/tests/pairing.rs:363 — "assert_eq!(row(&server, "laptop").await[1], "read");"; crates/mu-cli/tests/remote.rs:197 — "shows(&client, "You say, \\"hello\\"").await;" |  | 3 |
| The name of the server in the link | MET | crates/mu-server/src/devices.rs:305 — "file.set_name(&name)?;"; crates/mu-cli/src/pair_verb.rs:156 — "Ok(request(scope, Some(&name), is_offered))"; crates/mu-server/tests/devices.rs:834 — "assert_eq!(link.name.as_str(), "brave-otter");"; crates/mu-cli/src/pair_verb.rs:298 — "assert_eq!(of("my desk!", "blue-fox\\n"), ("blue-fox".to_owned(), true));"; crates/mu-cli/tests/pairing.rs:150 — "assert_eq!(device.server_names(), ["desk"]);" |  | 4 |
| The offer of a name | MET | crates/mu-cli/src/name_offer.rs:61 — "Err(error) => say(&error.to_string()),"; crates/mu-config/src/names.rs:131 — "const NAME_RULE: &str = "1 to 64 characters from a to z, 0 to 9, -, _ and .";"; crates/mu-cli/src/name_offer.rs:120 — "assert!(said[2].contains("a to z, 0 to 9, -, _ and ."), "{said:?}");"; crates/mu-cli/src/name_offer.rs:111 — "assert!(error.contains("--device"), "{input:?}: {error}");"; crates/mu-cli/tests/pairing.rs:375 — "row(&server, &offered).await;" |  | 4 |
| The scope of a paired device | MET | crates/mu-cli/src/pair_verb.rs:69 — "#[arg(long, value_enum, default_value_t)]"; crates/mu-server/src/devices/pairing.rs:382 — "scope: claim.scope,"; crates/mu-cli/tests/remote.rs:106 — "let text = "this needs the scope owner, and this client has the scope play";"; crates/mu-cli/tests/remote.rs:115 — "assert_eq!(stdout(&output), "alpha/aria: removed\\n");"; crates/mu-cli/tests/pairing.rs:397 — "assert_eq!(mu(&["pair", "--scope", "admin"]).status.code(), Some(2));" |  | 3 |
| The server keeps its keys and its devices in one private file | MET | crates/mu-server/src/devices/store.rs:99 — "let conn = private_file::open_or_create(path, &KIND)?;"; crates/mu-server/src/devices/registry.rs:113 — "inner.file = Some(DeviceFile::open_or_create(path)?);"; crates/mu-cli/src/server.rs:497 — "path.push(".devices");"; crates/mu-cli/tests/pairing.rs:75 — "has_mode(&device_file(&server), 0o600);"; crates/mu-server/tests/devices.rs:429 — "assert!(!server.setup.file().exists());"; crates/mu-cli/tests/pairing.rs:539 — "restart(server.socket()).await;" |  | 3 |
| A device file that the server cannot use | PARTIAL | crates/mu-server/src/devices.rs:351 — "if let Err(error) = self.has_devices() {"; crates/mu-server/src/devices.rs:430 — "if !std::mem::replace(&mut self.has_warned, true) {"; crates/mu-cli/tests/pairing.rs:603 — "warns_once(&server).await;"; crates/mu-cli/tests/pairing.rs:614 — "fails_naming(&on(&server, &words).await, &["j.db.devices", "0644"]);"; crates/mu-cli/tests/pairing.rs:639 — "fails_naming(&on(&server, &["pair"]).await, &["j.db.devices"]);" | The three scenarios hold and have tests, and so does an unusable file at the start with iroh off. The sentence 'THEN the server SHALL leave it as it is, log one warning that names it, and take no device' does not hold for a file that becomes unusable after the start. Input: enabled = false, no device file at the start, then a <journal>.devices with the mode 0644 comes, and the user runs mu device list. The verb exits with status 1 and names the file, but the log holds no warning. With iroh on and idle, mu pair gives the same result. See ver-1. Either the code logs the warning there too, or the requirement or Not covered says that the warning belongs to the start. | 5 |
| A device keeps its key and its servers in one private file | MET | crates/mu-remote/src/store.rs:88 — "private_file::private_dir(dir, private_file::current_uid())?;"; crates/mu-cli/src/joined.rs:16 — "Some(dir.join("pairing.db"))"; crates/mu-identity/src/private_file.rs:225 — "if !metadata.is_file() {"; crates/mu-cli/tests/pairing.rs:77 — "has_mode(&device.data.path().join("mu"), 0o700);"; crates/mu-cli/tests/bootstrap.rs:502 — "fails_naming(&show_on(&device, &[]).await, &["pairing.db", "0644"]);"; crates/mu-cli/tests/pairing.rs:591 — "row(&desk, "laptop").await[4]," |  | 3 |
| The name of a joined server | MET | crates/mu-cli/src/join_verb.rs:83 — "let mut name = wanted.unwrap_or_else(\|\| link.name.clone());"; crates/mu-cli/src/join_verb.rs:90 — "name = offer(&why, "--name", input, &mut say)?;"; crates/mu-remote/src/store.rs:145 — "ON CONFLICT (key_hash) DO UPDATE"; crates/mu-cli/tests/pairing.rs:380 — "let expected = if server.key == desk { "desk" } else { &offered };"; crates/mu-cli/tests/pairing.rs:392 — "shows(&device, &["--server", "mu://attic"]).await;"; crates/mu-remote/src/store.rs:325 — "assert_eq!(file.servers().unwrap(), [new.clone()]);" |  | 3 |
| mu leave forgets a server | MET | crates/mu-cli/src/join_verb.rs:160 — "&& file.remove(name).map_err(\|error\| error.to_string())?"; crates/mu-cli/src/join_verb.rs:151 — "crate::print(LEAVE, &format!("{}: left\\n", args.name))"; crates/mu-cli/tests/pairing.rs:405 — "assert_eq!(stdout(&output), "desk: left\\n");"; crates/mu-cli/tests/pairing.rs:412 — "shows(&device, &[]).await;"; crates/mu-cli/tests/pairing.rs:418 — "fails_naming(&device.mu(&["leave", "attic"]).await, &["attic", "desk"]);" |  | 3 |
| mu device list shows the paired devices | MET | crates/mu-cli/src/device_verb.rs:101 — "let _ = writeln!(text, "{name:width$}  {scope:5}  {day}  {state:13}  {hash}");"; crates/mu-server/src/devices/store.rs:206 — "let query = format!("SELECT {COLUMNS} FROM devices ORDER BY name");"; crates/mu-cli/tests/pairing.rs:442 — "assert_eq!(row[3], "connected");"; crates/mu-cli/tests/pairing.rs:451 — "assert_eq!(devices(&server).await, NO_DEVICES);" |  | 3 |
| mu device revoke removes a device | MET | crates/mu-server/src/devices/registry.rs:205 — "file.remove(&device.key.hash())?;"; crates/mu-server/src/devices/api.rs:117 — ""no paired device has the name {name:?}""; crates/mu-cli/tests/pairing.rs:462 — "assert_eq!(stdout(&output), "laptop: revoked\\n");"; crates/mu-cli/tests/pairing.rs:466 — "fails_naming(&device.mu(&show).await, &["mu pair", "mu join"]);"; crates/mu-cli/tests/pairing.rs:473 — "fails_naming(&output, &["tablet"]);" |  | 3 |
| A revoke ends the connections of the device | MET | crates/mu-server/src/devices/registry.rs:248 — "(open.close)(reason);"; crates/mu-server/src/devices/registry.rs:153 — "Ok(None) => return Err(Unregistered { close, error: None }),"; crates/mu-server/src/devices/listener.rs:287 — "close(Close::NotAccepted);"; crates/mu-server/tests/devices.rs:410 — "assert!(!matches!(end, Ok(Some(_))));"; crates/mu-server/tests/devices.rs:416 — "assert_eq!(event.text, "after the revoke");"; crates/mu-server/src/devices/registry.rs:306 — "assert!(refused.unwrap().error.is_none());"; crates/mu-server/src/devices/registry.rs:325 — "assert_eq!(of_tablet.seen(), []);" |  | 3 |
| Both sides prove their keys on each connection | MET | crates/mu-identity/src/tls.rs:185 — "kx_groups: vec![kx_group::X25519MLKEM768],"; crates/mu-identity/src/tls.rs:205 — "config.send_tls13_tickets = 0;"; crates/mu-identity/src/tls.rs:242 — "let verifier = KeyVerifier::new(&provider, Box::new(move \|hash\| Ok(*hash == server)));"; crates/mu-server/tests/devices.rs:380 — "assert_eq!(closed(&dialed.connection).await, Some(Close::NotAccepted));"; crates/mu-cli/tests/remote.rs:225 — "fails_naming(&output, &["the key of the server is not the key of desk"]);"; crates/mu-identity/tests/handshake.rs:161 — "Error::AlertReceived(AlertDescription::CertificateRequired)"; crates/mu-identity/tests/handshake.rs:220 — "Error::PeerIncompatible(PeerIncompatible::NoKxGroupsInCommon)"; crates/mu-identity/tests/handshake.rs:235 — "client.resumption = Resumption::in_memory_sessions(8);" |  | 3 |
| A pairing connection reaches no call | MET | crates/mu-server/src/devices/listener.rs:248 — "let pairing = \|\| self.pairings.is_open().then(\|\| Arc::clone(&self.pairing));"; crates/mu-server/src/devices/listener.rs:225 — "self.pairings.run(accepted, claim, name).await;"; crates/mu-server/tests/devices.rs:814 — "assert_eq!(http2_answer(&mut stream).await, b"");"; crates/mu-server/tests/devices.rs:852 — "assert_eq!(http2_answer(device).await, b"");"; crates/mu-server/tests/devices.rs:865 — "assert!(dialed.stream.is_err());"; crates/mu-cli/tests/pairing.rs:315 — "assert!(error.contains("too old or used"), "{error}");" |  | 3 |
| The server uses iroh only for a device or a pairing | MET | crates/mu-server/src/devices.rs:447 — "if need != Some(true) {"; crates/mu-server/src/devices.rs:551 — "if self.need() == Some(false) {"; crates/mu-server/tests/devices.rs:428 — "assert_eq!(server.starts.load(Ordering::SeqCst), 0);"; crates/mu-server/tests/devices.rs:435 — "bounded("the end of iroh", endpoint.closed()).await;"; crates/mu-cli/tests/pairing.rs:480 — "assert_eq!(iroh_of(&server).await, "idle");"; crates/mu-cli/tests/pairing.rs:484 — "iroh_becomes(&server, "idle").await;" |  | 3 |
| The table [iroh] of server.toml | MET | crates/mu-cli/src/server_config.rs:60 — "Ok(table.enabled.unwrap_or(true).then_some(relays))"; crates/mu-identity/src/relays.rs:93 — ".map(\|url\| url.parse::<RelayUrl>().ok().filter(is_https).ok_or(NoRelay))"; crates/mu-cli/src/server_config.rs:447 — "assert_eq!(urls, ["https://relay.example.org/"]);"; crates/mu-cli/tests/pairing.rs:78 — "shows(&device, &[]).await;"; crates/mu-cli/tests/pairing.rs:600 — "fails_naming(&output, &["iroh.relays"]);"; crates/mu-cli/tests/pairing.rs:532 — "assert_eq!(iroh_of(&server).await, "off");" |  | 3 |
| A device keeps up with its server | MET | crates/mu-server/src/devices/listener.rs:298 — "message::write(&mut accepted.stream, &(self.hello)())"; crates/mu-remote/src/transport.rs:247 — "PairingFile::open(&path)?.map_or(Ok(()), \|file\| file.set_reach(&key, &reach))"; crates/mu-identity/src/relays.rs:125 — "RelayChoice::Off => RelayMode::Disabled,"; crates/mu-identity/src/endpoint.rs:68 — "Some(port) => match start(port).await {"; crates/mu-remote/tests/transport.rs:265 — "assert_eq!(servers.first().map(\|server\| &server.reach), said.as_ref());"; crates/mu-server/tests/devices.rs:792 — "assert_eq!(device.hello.reach.relays, relays);"; crates/mu-identity/src/relays.rs:213 — "assert!(built_in.iter().all(\|url\| dialed.contains(url)));"; crates/mu-identity/src/relays.rs:218 — "assert_eq!(dialed(&reach(RelayChoice::Named, vec![relay()])), [relay()]);"; crates/mu-identity/src/relays.rs:226 — "assert!(matches!(reach.mode(), RelayMode::Disabled));"; crates/mu-identity/src/endpoint.rs:243 — "assert_eq!(port(&same), Some(wanted));"; crates/mu-cli/tests/remote.rs:238 — "ok(&device.mu(&["config", "show"]).await);" |  | 3 |
| A refused device names the repair | MET | crates/mu-remote/src/transport.rs:263 — "Mismatch::OwnKey => format!("the server {name} does not accept this device"),"; crates/mu-server/src/devices/registry.rs:206 — "(inner.end(&device.key.hash(), Close::NotAccepted), device)"; crates/mu-model/src/server.rs:580 — "self.notice(Level::Warning, &refused.to_string());"; crates/mu-client/src/client.rs:1072 — "if let Some(refused) = self.refused.get() {"; crates/mu-remote/tests/transport.rs:176 — "assert_eq!(refused(&desk.transport(LONG)).await, REFUSED);"; crates/mu-remote/tests/transport.rs:202 — "assert_eq!(desk.connections.load(Ordering::SeqCst), 1);"; crates/mu-cli/tests/remote.rs:135 — "fails_naming(&output, &["mu://desk", "mu pair", "mu join"]);"; crates/mu-cli/tests/remote.rs:144 — "shows(&client, "does not accept this device").await;"; crates/mu-cli/tests/remote.rs:225 — "fails_naming(&output, &["the key of the server is not the key of desk"]);"; crates/mu-model/src/server.rs:758 — "assert_eq!(notices, [(Level::Warning, text.to_owned())]);" |  | 3 |
| Limits for handshakes | MET | crates/mu-server/src/devices/listener.rs:199 — "let Ok(permit) = self.handshakes.try_acquire() else {"; crates/mu-server/src/devices/listener.rs:242 — "result = tokio::time::timeout_at(ends, step) => result.map_err(\|_\| Outcome::Timeout),"; crates/mu-server/src/devices.rs:565 — "tasks.spawn(async move { door.admit(opened(incoming)).await });"; crates/mu-server/src/devices/listener.rs:377 — "assert_eq!(start.elapsed(), HANDSHAKE_MAX);"; crates/mu-server/src/devices/listener.rs:427 — "assert!(knocks.iter().all(\|knock\| !knock.task.is_finished()));"; crates/mu-server/tests/devices.rs:596 — "assert_eq!(connection.close_reason(), None);" |  | 3 |
| An error of iroh does not stop the server | MET | crates/mu-server/src/devices.rs:478 — "tracing::warn!("iroh does not start, so no device can connect: {error}");"; crates/mu-server/src/devices.rs:483 — "let delay = delays.next().filter(\|_\| !is_final);"; crates/mu-server/src/devices.rs:640 — "tracing::warn!("the server lost its iroh relay {relay}, and it tries again");"; crates/mu-server/tests/devices.rs:684 — "assert_eq!(log.count("iroh does not start"), 1);"; crates/mu-server/tests/devices.rs:687 — "assert_eq!(server.starts.load(Ordering::SeqCst), 2);"; crates/mu-server/tests/devices.rs:710 — "assert_eq!(log.count(relay.as_str()), 2);"; crates/mu-server/src/devices.rs:676 — "assert_eq!(logs.with("https://relay.example.org/").len(), 2);" |  | 3 |
| The verbs of the host refuse a joined server | MET | crates/mu-cli/src/bootstrap.rs:300 — "(Target::Name(_), _) => Err(HostError::Joined(format!("; crates/mu-cli/src/server_control.rs:187 — "let server = bootstrap.host_server()?;"; crates/mu-cli/src/migrate_verb.rs:97 — "HostError::Joined(text) => LookError::Failed(text),"; crates/mu-cli/src/pair_verb.rs:91 — "let host = host_server_of(args.server.as_deref())?;"; crates/mu-cli/src/device_verb.rs:64 — "let server = host_server_of(host.server.as_deref())?.server;"; crates/mu-cli/tests/server_control.rs:1084 — "assert!(text.contains("only on the host"), "{verb:?}: {text}");" |  | 3 |
| mu server status reports iroh | MET | crates/mu-server/src/devices.rs:233 — "if self.relays.is_none() \|\| !self.has_file {"; crates/mu-cli/src/server_control.rs:339 — "let _ = writeln!(text, "iroh:    {}", iroh(&self.server));"; crates/mu-cli/tests/pairing.rs:482 — "assert_eq!(iroh_of(&server).await, "on, 1 paired device, 0 connected");"; crates/mu-cli/tests/pairing.rs:500 — "assert_eq!(iroh_of(&server).await, "off");"; crates/mu-cli/tests/pairing.rs:521 — "assert_eq!(iroh_of(&server).await, "failed");"; crates/mu-server/tests/devices.rs:678 — "while server.status().await.0 != proto::IrohState::Failed {" |  | 3 |
| The server verbs find the server by its URL | MET | crates/mu-cli/src/bootstrap.rs:296 — "return Ok(default_server());"; crates/mu-cli/src/bootstrap.rs:313 — "let socket = SocketArgs::default().resolve();"; crates/mu-cli/src/lib.rs:134 — "#[command(args_conflicts_with_subcommands = true)]"; crates/mu-cli/tests/server_control.rs:1097 — "exits(&status, 3);"; crates/mu-cli/tests/server_control.rs:237 — "exits(&output, 3);"; crates/mu-cli/tests/server_control.rs:251 — "exits(&output, 2);" |  | 3 |
| No key and no link in the telemetry | MET | crates/mu-cli/src/telemetry/pipeline.rs:49 — "const IROH_TARGETS: [&str; 5] = ["iroh", "n0_", "netlink_", "netwatch", "noq"];"; crates/mu-cli/src/telemetry/pipeline.rs:468 — ".with_targets(IROH_TARGETS.map(\|target\| (target, LevelFilter::OFF)))"; crates/mu-identity/src/endpoint.rs:26 — "#[error("no UDP socket for iroh could be opened")]"; crates/mu-cli/tests/pairing.rs:749 — "assert!(!holds(stderr.as_bytes(), &form), "the {name}: {stderr}");"; crates/mu-cli/tests/pairing.rs:751 — "assert!(!holds(&request.body, &form), "the {name}: {}", request.path);"; crates/mu-cli/src/telemetry/pipeline.rs:602 — "assert_eq!(shows, is_shown, "{target}");" |  | 3 |
| Metrics of the devices | MET | crates/mu-server/src/devices/registry.rs:219 — ""gauge.mu.devices.connected" = self.open.len() as u64,"; crates/mu-server/src/devices/listener.rs:151 — ""monotonic_counter.mu.device.handshakes" = 1_u64,"; crates/mu-server/src/devices/listener.rs:143 — "Self::Timeout => ("timeout", true),"; crates/mu-server/src/devices/pairing.rs:252 — ""monotonic_counter.mu.pairings" = 1_u64,"; crates/mu-server/src/devices/pairing.rs:73 — "Self::NoAnswer(_) \| Self::Expired => "expired","; crates/mu-server/tests/devices.rs:916 — "assert_eq!(log.last("mu.devices.connected="), "1");"; crates/mu-server/tests/devices.rs:919 — "format!("mu.handshake.outcome=\\"{outcome}\\" monotonic_counter.mu.device.handshakes=1");"; crates/mu-server/tests/devices.rs:963 — "assert_eq!(log.count(count), 1);" |  | 4 |
| The warnings of refusals have a limit | MET | crates/mu-server/src/warnings.rs:47 — ".filter(\|open\| now.duration_since(open.start) < WINDOW)"; crates/mu-server/src/warnings.rs:49 — "if open.lines == LINES_MAX {"; crates/mu-server/src/access.rs:248 — "self.warnings.refusal(\|end\| {"; crates/mu-server/src/devices/listener.rs:311 — "self.warnings.refusal(\|end\| {"; crates/mu-server/src/access/tests.rs:468 — "assert_eq!(logs.with("WARN").len(), lines, "{}", logs.text());"; crates/mu-server/src/access/tests.rs:472 — "assert!(last.ends_with("no line: 15"), "{last}");"; crates/mu-server/src/access/tests.rs:473 — "assert_eq!(logs.with("close").len(), 26, "{}", logs.text());"; crates/mu-server/src/devices/listener.rs:368 — "assert_eq!(closed.count(), 26, "{}", logs.text());" |  | 3 |
| An API span names its listener and its scope | MET | crates/mu-server/src/service.rs:645 — "mu.listener = caller.map(Caller::listener),"; crates/mu-server/src/service.rs:647 — "mu.device = caller.and_then(Caller::device),"; crates/mu-cli/tests/telemetry.rs:984 — "assert_eq!(attribute(&span, "mu.listener").as_deref(), Some("unix"));"; crates/mu-cli/tests/telemetry.rs:1036 — "assert_eq!(attribute(&subscribe, "mu.scope").as_deref(), Some("owner"));"; crates/mu-cli/tests/telemetry.rs:1512 — "assert_eq!(value("mu.listener").as_deref(), Some("iroh"));"; crates/mu-cli/tests/telemetry.rs:1514 — "assert_eq!(value("mu.device").as_deref(), Some("laptop"));" |  | 3 |
| A call that the server refuses for its scope leaves a span and a warning | MET | crates/mu-server/src/access.rs:243 — "failed(&span, &error);"; crates/mu-server/src/access.rs:250 — ""the server refused a call for its scope: service {service}, method {method}, listener {}, scope {}{device}{end}","; crates/mu-server/src/access/tests.rs:410 — "r#"rpc.connect_rpc.error_code="permission_denied""#,"; crates/mu-server/src/access/tests.rs:430 — "service mu.v1.PlayService, method Send, listener unix, scope read""; crates/mu-server/src/access/tests.rs:436 — "assert!(!log.contains("marker-4b7d"), "{log}");"; crates/mu-server/src/access/tests.rs:471 — "assert!(last.contains("scope read, device laptop"), "{last}");"; crates/mu-server/src/access/tests.rs:453 — "assert_eq!(logs.with("WARN"), Vec::<String>::new());" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Two devices with two scopes | crates/mu-server/tests/devices.rs: two_devices_have_two_scopes | covered | pass | 3 |
| A device with the scope owner | crates/mu-server/src/access/tests.rs: no_device_can_manage_devices | covered | pass | 3 |
| A device with a lower scope | crates/mu-server/src/access/tests.rs: no_device_can_manage_devices | covered | pass | 3 |
| The Unix socket | crates/mu-server/src/access/tests.rs: the_unix_socket_can_list_devices | covered | pass | 3 |
| A device names a secret of the server | crates/mu-server/tests/devices.rs: a_secret_reference_comes_only_from_the_host | covered | pass | 3 |
| A device gives a password | crates/mu-server/tests/devices.rs: a_secret_reference_comes_only_from_the_host | covered | pass | 3 |
| The host names a secret of the server | crates/mu-server/tests/devices.rs: a_secret_reference_comes_only_from_the_host | covered | pass | 3 |
| A type holds a login | crates/mu-server/tests/devices.rs: a_new_game_of_a_device_inherits_no_secret | covered | pass | 3 |
| A character file is left in the new game | crates/mu-server/tests/devices.rs: a_new_game_of_a_device_inherits_no_secret | covered | pass | 3 |
| A game that the host added | crates/mu-server/tests/devices.rs: a_new_game_of_a_device_inherits_no_secret | covered | pass | 3 |
| A send with the scope read | crates/mu-server/src/access/tests.rs: a_refusal_names_both_scopes | covered | pass | 3 |
| A stop with the scope play | crates/mu-server/src/access/tests.rs: a_refusal_names_both_scopes | covered | pass | 3 |
| Each call is in a table | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A service with no rule | crates/mu-server/src/access/tests.rs: a_service_with_no_rule_is_refused | covered | pass | 3 |
| An unknown path | crates/mu-server/src/access/tests.rs: an_unknown_path_is_unimplemented | covered | pass | 3 |
| A joined server | crates/mu-cli/tests/pairing.rs: a_server_name_from_the_flag | covered | pass | 3 |
| An unknown name | crates/mu-cli/tests/bootstrap.rs: an_unknown_joined_server | covered | pass | 3 |
| A port | crates/mu-cli/tests/bootstrap.rs: a_joined_url_with_a_port | covered | pass | 3 |
| A link as the server | crates/mu-cli/tests/bootstrap.rs: a_link_as_the_server | covered | pass | 3 |
| One joined server | crates/mu-cli/tests/bootstrap.rs: one_joined_server_is_the_default | covered | pass | 3 |
| Two joined servers | crates/mu-cli/tests/bootstrap.rs: two_joined_servers_need_the_flag | covered | pass | 3 |
| The local server of a joined device | crates/mu-cli/tests/bootstrap.rs: the_local_server_of_a_joined_device | covered | pass | 3 |
| A client on a joined server | crates/mu-cli/tests/remote.rs: a_client_on_a_joined_server | covered | pass | 3 |
| A joined server that does not run | crates/mu-cli/tests/remote.rs: a_joined_server_that_does_not_run | covered | pass | 3 |
| An import into a joined server | crates/mu-cli/tests/remote.rs: an_import_into_a_joined_server | covered | pass | 3 |
| The server flag wins | crates/mu-cli/tests/bootstrap.rs: the_server_flag_wins | covered | pass | 3 |
| The server variable | crates/mu-cli/tests/bootstrap.rs: the_server_variable | covered | pass | 3 |
| An empty server variable | crates/mu-cli/tests/bootstrap.rs: an_empty_server_variable | covered | pass | 3 |
| The default | crates/mu-cli/tests/bootstrap.rs: the_default | covered | pass | 3 |
| MU_SOCKET does not count | crates/mu-cli/tests/bootstrap.rs: mu_socket_does_not_count | covered | pass | 3 |
| The server variable for a world verb | crates/mu-cli/tests/world_edit.rs: a_world_verb_takes_the_server_variable | covered | pass | 3 |
| A path with a space | crates/mu-cli/tests/bootstrap.rs: a_path_with_a_space | covered | pass | 3 |
| Another scheme | crates/mu-cli/tests/bootstrap.rs: another_scheme | covered | pass | 3 |
| A host | crates/mu-cli/tests/bootstrap.rs: a_host | covered | pass | 3 |
| A user | crates/mu-cli/tests/bootstrap.rs: a_user | covered | pass | 3 |
| A password | crates/mu-cli/tests/bootstrap.rs: a_password | covered | pass | 3 |
| A fragment | crates/mu-cli/tests/bootstrap.rs: a_fragment | covered | pass | 3 |
| No double slash | crates/mu-cli/tests/bootstrap.rs: no_double_slash | covered | pass | 3 |
| A relative path | crates/mu-cli/tests/bootstrap.rs: a_relative_path | covered | pass | 3 |
| A wait of zero | crates/mu-cli/tests/bootstrap.rs: a_wait_of_zero | covered | pass | 3 |
| A negative wait | crates/mu-cli/tests/bootstrap.rs: a_negative_wait | covered | pass | 3 |
| A wait that is not a number | crates/mu-cli/tests/bootstrap.rs: a_wait_that_is_not_a_number | covered | pass | 3 |
| An infinite wait | crates/mu-cli/tests/bootstrap.rs: an_infinite_wait | covered | pass | 3 |
| A wait under one nanosecond | crates/mu-cli/tests/bootstrap.rs: a_wait_under_one_nanosecond | covered | pass | 3 |
| An unknown option | crates/mu-cli/tests/bootstrap.rs: an_unknown_option | covered | pass | 3 |
| An option twice | crates/mu-cli/tests/bootstrap.rs: an_option_twice | covered | pass | 3 |
| A short wait | crates/mu-cli/tests/bootstrap.rs: a_short_wait | covered | pass | 3 |
| A refused open | crates/mu-client/src/client.rs: a_refused_open_is_the_last_one | covered | pass | 3 |
| A stream that is refused after a loss | crates/mu-cli/tests/resume.rs: a_stream_reports_a_refusal_one_time | covered | pass | 3 |
| A code of a refusal | crates/mu-client/src/error.rs: each_refusal_code_is_a_refusal | covered | pass | 3 |
| A code of a failed call | crates/mu-client/src/error.rs: each_other_code_is_a_failed_call | covered | pass | 3 |
| The text of an error | crates/mu-client/src/error.rs: the_text_of_an_error_is_code_and_message | covered | pass | 3 |
| A version conflict of a save | crates/mu-cli/tests/layout.rs: a_refused_save_gives_the_existing_version | covered | pass | 3 |
| A save of a layout that is gone | crates/mu-client/src/error.rs: a_detail_with_no_version_says_that_no_file_exists | covered | pass | 3 |
| A client that is not accepted | crates/mu-client/src/client.rs: a_client_that_is_not_accepted_is_a_kind | covered | pass | 3 |
| The connection is cut | crates/mu-cli/tests/resume.rs: a_cut_connection_names_an_error | covered | pass | 3 |
| The server ends the stream | crates/mu-cli/tests/resume.rs: a_clean_end_names_no_error | covered | pass | 3 |
| The server stays away | crates/mu-cli/tests/resume.rs: a_server_that_stays_away_reports_one_loss | covered | pass | 3 |
| The server refuses the stream | crates/mu-cli/tests/client_library.rs: a_server_that_refuses_the_stream_reports_one_loss | covered | pass | 3 |
| A new hash asks for a fetch | crates/mu-client/src/config.rs: a_new_hash_asks_for_a_fetch | covered | pass | 3 |
| Each failure waits longer | crates/mu-client/src/config.rs: each_failure_waits_longer | covered | pass | 3 |
| An apply starts the waits again | crates/mu-client/src/config.rs: an_apply_starts_the_waits_again | covered | pass | 3 |
| A failure of an applied hash | crates/mu-client/src/config.rs: a_failure_of_an_applied_hash_changes_nothing | covered | pass | 3 |
| The hash goes back to the applied one | crates/mu-client/src/config.rs: a_hash_back_to_the_applied_one_stops_the_fetch | covered | pass | 3 |
| A reply of an older hash | crates/mu-client/src/config.rs: a_reply_of_an_older_hash_is_not_applied | covered | pass | 3 |
| One wait at a time | crates/mu-client/src/config.rs: one_wait_at_a_time | covered | pass | 3 |
| A failure during a wait does not count | crates/mu-client/src/config.rs: a_failure_during_a_wait_does_not_count | covered | pass | 3 |
| A failure during a wait after an apply | crates/mu-client/src/config.rs: a_failure_during_a_wait_after_an_apply_is_reported_once | covered | pass | 3 |
| A client that is not accepted asks for no fetch | crates/mu-client/src/config.rs: a_refusal_asks_for_no_fetch | covered | pass | 3 |
| A pairing from start to end | crates/mu-cli/tests/pairing.rs: a_pairing_from_start_to_end | covered | pass | 3 |
| Two pairings at once | crates/mu-cli/tests/pairing.rs: two_pairings_at_once | covered | pass | 3 |
| A pairing that the user stops | crates/mu-cli/tests/pairing.rs: a_pairing_that_the_user_stops | covered | pass | 3 |
| Stdout is no terminal | crates/mu-cli/tests/pairing.rs: a_pipe_gets_the_link_alone | covered | pass | 3 |
| The code holds the link | crates/mu-cli/tests/pairing.rs: a_terminal_shows_the_code_of_the_link | covered | pass | 3 |
| A narrow terminal | crates/mu-cli/tests/pairing.rs: a_narrow_terminal_shows_the_link | covered | pass | 3 |
| A link in a pipe | crates/mu-cli/tests/pairing.rs: a_pairing_from_start_to_end | covered | pass | 3 |
| A text that is no link | crates/mu-cli/tests/pairing.rs: a_text_that_is_no_link_is_not_shown | covered | pass | 3 |
| A link of a later version | crates/mu-cli/tests/pairing.rs: a_link_of_a_later_version_names_a_newer_mu | covered | pass | 3 |
| A link as an argument | crates/mu-cli/tests/pairing.rs: a_link_as_an_argument_is_a_usage_error | covered | pass | 3 |
| The same code | crates/mu-cli/tests/pairing.rs: both_commands_show_the_same_code | covered | pass | 3 |
| Another connection | crates/mu-identity/tests/handshake.rs: each_connection_has_its_own_code | covered | pass | 3 |
| iroh is off | crates/mu-cli/tests/pairing.rs: iroh_is_off | covered | pass | 3 |
| A journal in memory | crates/mu-cli/tests/pairing.rs: a_memory_journal_cannot_pair | covered | pass | 3 |
| No relay answers | crates/mu-cli/tests/pairing.rs: a_relay_that_does_not_answer | covered | pass | 3 |
| A name that is taken | crates/mu-cli/tests/pairing.rs: a_taken_name_gets_an_offer | covered | pass | 3 |
| A taken name and no answer | crates/mu-server/src/devices/pairing.rs: a_device_that_leaves_at_the_name_frees_the_link | covered | pass | 3 |
| The same device again | crates/mu-cli/tests/pairing.rs: the_same_device_gets_the_new_scope | covered | pass | 3 |
| A client that runs during the new pairing | crates/mu-cli/tests/remote.rs: a_client_that_runs_during_a_new_pairing | covered | pass | 3 |
| The default scope | crates/mu-cli/tests/remote.rs: the_default_scope_cannot_remove_a_world | covered | pass | 3 |
| The scope owner | crates/mu-cli/tests/remote.rs: the_scope_owner_can_remove_a_world | covered | pass | 3 |
| An unknown scope | crates/mu-cli/tests/pairing.rs: an_unknown_scope | covered | pass | 3 |
| The file of the first pairing | crates/mu-cli/tests/pairing.rs: a_pairing_from_start_to_end | covered | pass | 3 |
| The devices after a restart | crates/mu-cli/tests/pairing.rs: the_devices_after_a_restart | covered | pass | 3 |
| The file of the first join | crates/mu-cli/tests/pairing.rs: a_pairing_from_start_to_end | covered | pass | 3 |
| A pairing file that others can read | crates/mu-cli/tests/bootstrap.rs: a_pairing_file_that_others_can_read | covered | pass | 3 |
| The same key for two servers | crates/mu-cli/tests/pairing.rs: one_key_for_two_servers | covered | pass | 3 |
| Two servers with one name | crates/mu-cli/tests/pairing.rs: two_servers_with_one_name | covered | pass | 3 |
| A name from the flag | crates/mu-cli/tests/pairing.rs: a_server_name_from_the_flag | covered | pass | 3 |
| A server that is left | crates/mu-cli/tests/pairing.rs: a_server_that_is_left | covered | pass | 3 |
| An unknown server | crates/mu-cli/tests/pairing.rs: leave_names_the_known_servers | covered | pass | 3 |
| A connected device | crates/mu-cli/tests/pairing.rs: a_list_shows_a_connected_device | covered | pass | 3 |
| No device | crates/mu-cli/tests/pairing.rs: a_list_with_no_device | covered | pass | 3 |
| A revoked device | crates/mu-cli/tests/pairing.rs: a_revoked_device_cannot_connect | covered | pass | 3 |
| An unknown device | crates/mu-cli/tests/pairing.rs: a_revoke_of_an_unknown_device | covered | pass | 3 |
| An open stream | crates/mu-server/tests/devices.rs: a_revoke_ends_an_open_stream | covered | pass | 3 |
| A revoke during a handshake | crates/mu-server/src/devices/registry.rs: a_revoke_during_a_handshake | covered | pass | 3 |
| A device that is not paired | crates/mu-server/tests/devices.rs: an_unpaired_device_reaches_no_call | covered | pass | 3 |
| Another server | crates/mu-cli/tests/remote.rs: another_server_at_the_address | covered | pass | 3 |
| Another kind of key | crates/mu-identity/tests/handshake.rs: an_ed25519_device_is_refused | covered | pass | 3 |
| Another key exchange | crates/mu-identity/tests/handshake.rs: another_key_exchange_is_refused | covered | pass | 3 |
| No ticket | crates/mu-identity/tests/handshake.rs: a_revoked_device_cannot_resume | covered | pass | 3 |
| A call over a pairing connection | crates/mu-server/tests/devices.rs: a_call_over_a_pairing_connection | covered | pass | 3 |
| A call after the yes | crates/mu-server/tests/devices.rs: a_call_after_the_yes | covered | pass | 3 |
| No open pairing | crates/mu-server/tests/devices.rs: no_open_pairing_refuses_the_handshake | covered | pass | 3 |
| A server with no device | crates/mu-cli/tests/pairing.rs: the_status_from_the_pairing_to_the_revoke | covered | pass | 3 |
| From the pairing to the last revoke | crates/mu-cli/tests/pairing.rs: the_status_from_the_pairing_to_the_revoke | covered | pass | 3 |
| A pairing with no device | crates/mu-cli/tests/pairing.rs: the_status_after_a_pairing_with_no_device | covered | pass | 3 |
| A relay of the owner | crates/mu-cli/src/server_config.rs: the_relays_of_the_owner | covered | pass | 3 |
| No relay | crates/mu-cli/tests/pairing.rs: a_pairing_from_start_to_end | covered | pass | 3 |
| A relay that is no https URL | crates/mu-cli/tests/pairing.rs: a_relay_that_is_no_https_url_stops_the_start | covered | pass | 3 |
| iroh off with a paired device | crates/mu-cli/tests/pairing.rs: iroh_off_keeps_the_devices | covered | pass | 3 |
| New relays | crates/mu-remote/tests/transport.rs: the_hello_changes_the_pairing_file; crates/mu-server/tests/devices.rs: the_hello_holds_the_relays_of_the_server | covered | pass | 3 |
| A new default relay | crates/mu-identity/src/relays.rs: the_dialed_address_holds_the_stored_and_the_built_in_relays | covered | pass | 3 |
| A server that names its relay | crates/mu-identity/src/relays.rs: a_named_relay_leaves_out_the_built_in_ones | covered | pass | 3 |
| A server with no relay | crates/mu-identity/src/relays.rs: a_server_with_no_relay_gives_an_address_with_none | covered | pass | 3 |
| A restart with no relay | crates/mu-cli/tests/remote.rs: a_restart_with_no_relay | covered | pass | 3 |
| A verb of a revoked device | crates/mu-cli/tests/remote.rs: a_verb_of_a_revoked_device; crates/mu-remote/tests/transport.rs: a_refusal_is_a_refused_open | covered | pass | 3 |
| A client that runs | crates/mu-cli/tests/remote.rs: a_running_client_of_a_revoked_device; crates/mu-remote/tests/transport.rs: a_close_as_not_accepted_is_a_refused_open; crates/mu-model/src/server.rs: a_client_that_is_not_accepted_shows_the_repair | covered | pass | 3 |
| Another server at the address | crates/mu-cli/tests/remote.rs: another_server_at_the_address | covered | pass | 3 |
| A connection that sends nothing | crates/mu-server/src/devices/listener.rs: a_silent_connection_ends_after_ten_seconds | covered | pass | 3 |
| A silent connection and a paired device | crates/mu-server/tests/devices.rs: a_silent_connection_delays_nobody | covered | pass | 3 |
| Too many handshakes | crates/mu-server/src/devices/listener.rs: the_33rd_handshake_is_closed | covered | pass | 3 |
| iroh cannot start | crates/mu-server/tests/devices.rs: a_failed_bind_is_tried_again | covered | pass | 3 |
| A lost relay | crates/mu-server/tests/devices.rs: a_lost_relay_does_not_stop_the_server; crates/mu-server/src/devices.rs: a_lost_relay_gives_one_warning_each_time | covered | pass | 3 |
| A stop of a joined server | crates/mu-cli/tests/server_control.rs: the_host_verbs_refuse_a_joined_server | partial | pass | 3 |
| A variable that names a joined server | crates/mu-cli/tests/server_control.rs: the_host_verbs_refuse_a_joined_server | covered | pass | 3 |
| One paired device | crates/mu-cli/tests/pairing.rs: the_status_from_the_pairing_to_the_revoke | covered | pass | 3 |
| A journal in memory | crates/mu-cli/tests/pairing.rs: the_status_with_a_memory_journal | covered | pass | 3 |
| The server flag names the server | crates/mu-cli/tests/server_control.rs: server_flag_names_server | covered | pass | 3 |
| The socket variable does not count | crates/mu-cli/tests/server_control.rs: socket_variable_does_not_count | covered | pass | 3 |
| No verb serves in the foreground | crates/mu-cli/tests/server_control.rs: no_verb_serves_in_foreground | covered | pass | 3 |
| A flag before a verb | crates/mu-cli/tests/server_control.rs: flag_before_verb | covered | pass | 3 |
| A joined server does not count | crates/mu-cli/tests/server_control.rs: a_joined_server_does_not_change_the_host_verbs | covered | pass | 3 |
| A pairing with an export | crates/mu-cli/tests/pairing.rs: a_pairing_leaves_no_secret_in_the_export | covered | pass | 3 |
| Many refused calls | crates/mu-server/src/access/tests.rs: many_refused_calls_write_eleven_warnings | covered | pass | 3 |
| A call on the Unix socket | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 3 |
| A stream on the Unix socket | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 3 |
| A call of a paired device | crates/mu-cli/tests/telemetry.rs: the_span_of_a_paired_device | covered | pass | 3 |
| The span of a refused call | crates/mu-server/src/access/tests.rs: a_refused_call_leaves_a_span | covered | pass | 3 |
| The warning of a refused call | crates/mu-server/src/access/tests.rs: the_warning_of_a_refusal_holds_no_text | covered | pass | 3 |
| An allowed call writes no warning | crates/mu-server/src/access/tests.rs: an_allowed_call_writes_no_warning | covered | pass | 3 |
| A rule that fails | crates/mu-server/src/access/tests.rs: a_rule_that_fails_is_an_error | covered | pass | 4 |
| The owner says no | crates/mu-cli/tests/pairing.rs: the_owner_says_no | covered | pass | 4 |
| No answer | crates/mu-cli/tests/pairing.rs: an_empty_stdin_stores_nothing | covered | pass | 4 |
| Two minutes with no answer | crates/mu-server/src/devices/pairing.rs: two_minutes_with_no_answer | covered | pass | 4 |
| A device that goes away | crates/mu-cli/tests/pairing.rs: a_device_that_goes_away | covered | pass | 4 |
| A link after five minutes | crates/mu-server/src/devices/pairing.rs: an_old_token_is_refused | covered | pass | 4 |
| A link that was used | crates/mu-cli/tests/pairing.rs: a_used_link | covered | pass | 4 |
| An old link and no paired device | crates/mu-cli/tests/pairing.rs: a_pairing_that_the_user_stops | covered | pass | 4 |
| A second device during the pairing | crates/mu-cli/tests/pairing.rs: a_second_device_during_the_question | covered | pass | 4 |
| A wrong token | crates/mu-server/src/devices/pairing.rs: a_wrong_token_leaves_the_pairing_open | covered | pass | 4 |
| The host name | crates/mu-cli/tests/pairing.rs: the_server_has_the_name_of_its_host | covered | pass | 4 |
| A host name that is no device name | crates/mu-server/tests/devices.rs: an_accepted_server_name_is_in_each_later_link | covered | pass | 4 |
| The user accepts the offer | crates/mu-cli/tests/pairing.rs: a_taken_name_gets_an_offer | covered | pass | 4 |
| The user types another name | crates/mu-cli/src/name_offer.rs: another_name_takes_its_place | covered | pass | 4 |
| The user says no | crates/mu-cli/src/name_offer.rs: a_no_names_the_flag | covered | pass | 4 |
| A bad name as the answer | crates/mu-cli/src/name_offer.rs: a_bad_name_asks_again | covered | pass | 4 |
| A device that connects | crates/mu-server/tests/devices.rs: the_metrics_of_the_devices | covered | pass | 4 |
| A pairing that is refused | crates/mu-server/tests/devices.rs: the_metric_of_a_refused_pairing | covered | pass | 4 |
| A file of a later format | crates/mu-cli/tests/pairing.rs: a_device_file_of_a_later_format | covered | pass | 5 |
| A file that others can read | crates/mu-cli/tests/pairing.rs: a_device_file_that_others_can_read | covered | pass | 5 |
| A damaged file | crates/mu-cli/tests/pairing.rs: a_damaged_device_file | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate device-pairing --strict` (round 5)
- exit 0: `cargo deny --locked check` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `pnpm --dir docs model:check` (round 5)
- exit 0: `PR_TITLE="feat: pair a device and reach the server over iroh" mise run lint:change-note` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-identity -p mu-config -p mu-core -p mu-cli --lib --locked` (round 5)
- exit 0: `cargo nextest run -p mu-identity --test handshake --locked` (round 5)
- exit 0: `cargo nextest run -p mu-identity --locked` (round 5)
- exit 0: `cargo nextest run -p mu-identity --lib --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/devices/) or test(=a_device_file_of_format_1_opens)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/devices::registry/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/devices/) or binary(devices)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/access/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/pairing/) or binary(devices)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --lib --locked` (round 5)
- exit 0: `cargo nextest run -p mu-remote --locked` (round 5)
- exit 0: `cargo nextest run -p mu-remote -p mu-cli --test transport --test workspace_boundary --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --test server_control --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/server_config/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --test telemetry --test devices --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/warnings/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/(^|::)a_bad_name_asks_again$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/(^|::)a_no_names_the_flag$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/(^|::)another_name_takes_its_place$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(/(^|::)the_relays_of_the_owner$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_fragment$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_host$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_joined_url_with_a_port$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_link_as_the_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_negative_wait$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_pairing_file_that_others_can_read$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_password$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_path_with_a_space$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_relative_path$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_short_wait$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_user$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_wait_of_zero$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_wait_that_is_not_a_number$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)a_wait_under_one_nanosecond$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)an_empty_server_variable$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)an_infinite_wait$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)an_option_twice$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)an_unknown_joined_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)an_unknown_option$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)another_scheme$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)mu_socket_does_not_count$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)no_double_slash$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)one_joined_server_is_the_default$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)the_default$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)the_local_server_of_a_joined_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)the_server_flag_wins$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)the_server_variable$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test bootstrap --locked -E 'test(/(^|::)two_joined_servers_need_the_flag$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(/(^|::)a_server_that_refuses_the_stream_reports_one_loss$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(/(^|::)a_refused_save_gives_the_existing_version$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_damaged_device_file$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_device_file_of_a_later_format$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_device_file_that_others_can_read$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_link_as_an_argument_is_a_usage_error$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_link_of_a_later_version_names_a_newer_mu$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_list_shows_a_connected_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_list_with_no_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_memory_journal_cannot_pair$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_narrow_terminal_shows_the_link$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_pairing_from_start_to_end$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_pairing_leaves_no_secret_in_the_export$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_pairing_that_the_user_stops$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_pipe_gets_the_link_alone$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_relay_that_does_not_answer$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_relay_that_is_no_https_url_stops_the_start$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_revoke_of_an_unknown_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_revoked_device_cannot_connect$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_server_name_from_the_flag$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_server_that_is_left$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_taken_name_gets_an_offer$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_terminal_shows_the_code_of_the_link$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_text_that_is_no_link_is_not_shown$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_used_link$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)an_empty_stdin_stores_nothing$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)an_offered_server_name_stays$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)an_unknown_scope$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)both_commands_show_the_same_code$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)iroh_is_off$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)iroh_off_keeps_the_devices$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)leave_names_the_known_servers$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)one_key_for_two_servers$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)the_devices_after_a_restart$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)the_owner_says_no$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)the_same_device_gets_the_new_scope$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)the_server_has_the_name_of_its_host$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)the_status_after_a_pairing_with_no_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)the_status_from_the_pairing_to_the_revoke$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)the_status_with_a_memory_journal$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)two_pairings_at_once$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)two_servers_with_one_name$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)a_client_on_a_joined_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)a_client_that_runs_during_a_new_pairing$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)a_joined_server_that_does_not_run$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)a_restart_with_no_relay$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)a_running_client_of_a_revoked_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)a_verb_of_a_revoked_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)an_import_into_a_joined_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)another_server_at_the_address$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)the_default_scope_cannot_remove_a_world$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(/(^|::)the_scope_owner_can_remove_a_world$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(/(^|::)a_clean_end_names_no_error$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(/(^|::)a_cut_connection_names_an_error$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(/(^|::)a_server_that_stays_away_reports_one_loss$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E 'test(/(^|::)a_stream_reports_a_refusal_one_time$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)a_joined_server_does_not_change_the_host_verbs$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)flag_before_verb$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)no_verb_serves_in_foreground$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)server_flag_names_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)socket_variable_does_not_count$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(/(^|::)the_host_verbs_refuse_a_joined_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(/(^|::)span_of_a_send$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(/(^|::)span_of_a_subscribe$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(/(^|::)the_span_of_a_paired_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test world_edit --locked -E 'test(/(^|::)a_world_verb_takes_the_server_variable$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_client_that_is_not_accepted_is_a_kind$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_detail_with_no_version_says_that_no_file_exists$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_failure_during_a_wait_after_an_apply_is_reported_once$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_failure_during_a_wait_does_not_count$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_failure_of_an_applied_hash_changes_nothing$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_hash_back_to_the_applied_one_stops_the_fetch$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_new_hash_asks_for_a_fetch$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_refusal_asks_for_no_fetch$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_refused_open_is_the_last_one$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_reply_of_an_older_hash_is_not_applied$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)an_apply_starts_the_waits_again$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)each_failure_waits_longer$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)each_other_code_is_a_failed_call$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)each_refusal_code_is_a_refusal$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)one_wait_at_a_time$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)the_text_of_an_error_is_code_and_message$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-identity --lib --locked -E 'test(/(^|::)a_named_relay_leaves_out_the_built_in_ones$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-identity --lib --locked -E 'test(/(^|::)a_server_with_no_relay_gives_an_address_with_none$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-identity --lib --locked -E 'test(/(^|::)the_dialed_address_holds_the_stored_and_the_built_in_relays$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-identity --test handshake --locked -E 'test(/(^|::)a_revoked_device_cannot_resume$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-identity --test handshake --locked -E 'test(/(^|::)an_ed25519_device_is_refused$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-identity --test handshake --locked -E 'test(/(^|::)another_key_exchange_is_refused$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-identity --test handshake --locked -E 'test(/(^|::)each_connection_has_its_own_code$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --lib --locked -E 'test(/(^|::)a_client_that_is_not_accepted_shows_the_repair$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-remote --test transport --locked -E 'test(/(^|::)a_close_as_not_accepted_is_a_refused_open$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-remote --test transport --locked -E 'test(/(^|::)a_refusal_is_a_refused_open$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-remote --test transport --locked -E 'test(/(^|::)the_hello_changes_the_pairing_file$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_device_that_goes_away_ends_the_pairing$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_device_that_leaves_at_the_name_frees_the_link$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_lost_relay_gives_one_warning_each_time$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refusal_names_both_scopes$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_call_leaves_a_span$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_revoke_during_a_handshake$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_rule_that_fails_is_an_error$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_second_device_is_refused_during_the_pairing$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_service_with_no_rule_is_refused$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_silent_connection_ends_after_ten_seconds$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_wrong_token_leaves_the_pairing_open$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_allowed_call_writes_no_warning$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_old_token_is_refused$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_unknown_path_is_unimplemented$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)each_call_has_the_scope_of_the_spec$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)many_refused_calls_write_eleven_warnings$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)no_device_can_manage_devices$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_33rd_handshake_is_closed$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_unix_socket_can_list_devices$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_warning_of_a_refusal_holds_no_text$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)two_minutes_with_no_answer$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_call_after_the_yes$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_call_over_a_pairing_connection$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_failed_bind_is_tried_again$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_lost_relay_does_not_stop_the_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_new_game_of_a_device_inherits_no_secret$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_revoke_ends_an_open_stream$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_secret_reference_comes_only_from_the_host$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)a_silent_connection_delays_nobody$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)an_unpaired_device_reaches_no_call$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)no_open_pairing_refuses_the_handshake$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)the_hello_holds_the_relays_of_the_server$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)the_metric_of_a_refused_pairing$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)the_metrics_of_the_devices$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)two_devices_have_two_scopes$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_device_that_goes_away$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(/(^|::)a_second_device_during_the_question$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(/(^|::)an_accepted_server_name_is_in_each_later_link$/)'` (round 5)

## Dropped

None.

## Lens notes

- verify: R-41: the input that it names is repaired. With enabled = false and a file of the mode 0644 at the start, serve() logs the warning, and an_unusable_device_file_with_iroh_off waits for it. ver-1 is another input of the same sentence: a file that becomes unusable after the start.
- verify: R-43: repaired. open_pairing reads the file before it returns PairingError::Off, and an_unusable_device_file_with_iroh_off reads the file name and 0644 in the error of mu pair, mu device list and mu device revoke.
- verify: R-44: repaired. The second call of rename runs after the read of the first one failed, so the device knows that the connection ended and the write itself fails. Without map_err(old) on the write, that call gives Broken, and the assertion fails.
- verify: R-45: repaired. Task 8.3 no longer verifies with a search for the verdict, and verification-runs.txt holds no failed run.
- verify: Task 8.3 is the one open task. Its only step is this review, so it is no finding.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/api-access/spec.md","Requirement: The calls that only the host can make"],"IF a caller over another listener makes one of them, THEN the server SHALL refuse it with the code `permission_denied` and the message `this works only on the host of the server`."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | pap-1: D9 gives the host sentence only to a device with the scope owner. A device with play or read gets another message, but the requirement gives the sentence to each caller over another listener.; ped-3: The host-only message has no enforcement for a device with the scope play or read. D9 gives the host sentence only to the scope owner, so a play device reads that it needs the scope owner, which would not help. The planned test uses the scope owner alone. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: An error of iroh does not stop the server"],"IF iroh cannot start, or loses its relay, THEN the server SHALL log a warning and keep its worlds and its Unix socket."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.66 | The requirement asks for a warning when iroh loses its relay. D5 warns only for a start that fails, no task covers a lost relay, and D13 drops the lines that iroh writes itself. |
| R-3 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: The link and the QR code"],"a way to reach it, a random token of 128 bits and the name of the server."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.70 | The link must hold the name of the server, and mu join uses it as the default name. No decision says where that name comes from, and mu pair has no flag for a host name that breaks the name rule. |
| R-4 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A link pairs one device within five minutes"],"IF the time is over, or the token is used or wrong, THEN `mu join` SHALL exit with status 1, and stderr SHALL say that the link is too old or was used"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.71 | pap-4: When the first pairing expires or stops with no device paired, D5 stops iroh. mu join then gets no answer, so it cannot say that the link is too old or was used. The scenario avoids this case with a paired device.; ped-1: On the first pairing of a server, an expired or stopped link cannot give the required text. With no paired device the end of the pairing stops iroh, so mu join gets no answer and reports a server that cannot be reached. |
| R-5 | 1 | 3 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-bootstrap/spec.md","Requirement: A joined server needs no socket"],"The verbs `mu client`, `mu world`, `mu layout`, `mu config`, `mu secret` and `mu journal` SHALL work on a joined server, each within the scope of the device."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | mu world import checks the configuration directory of the server on the local disk. On a joined server it reads the disk of the device, so it can skip a world that the server lacks, or miss a game file that the server has. |
| R-6 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A device keeps its key and its servers in one private file"],"**GIVEN** the pairing file has the mode 0644"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | No task runs a verb with a pairing file of the mode 0644. The tasks that cover this requirement test the kept key, the names, two processes and format 1. Only the shared open has a mode test, in a task that covers nothing. |
| R-7 | 1 | 3 | should-fix | deviates-design | wrong-behaviour | ["artifact",["clarify.md","Q2: Which relays does the server use?"],"The owner wants to make a relay of their own the default later, or to turn relays off entirely."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | With relays = [] a device still dials the default relays of n0. The owner wants a way to turn relays off entirely, and no artifact records why the device ignores it. The tests with relays = [] also contact n0. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/device-pairing/spec.md","Requirement: A pairing connection reaches no call"],"Such a connection SHALL reach no call of the API, also after the owner said yes."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The spec closes a pairing connection to the API also after the yes, and this is the edge where the key becomes known. The scenario and the planned test cover only an open pairing before the answer. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: A pairing needs iroh and a journal file"],"**THEN** stderr holds a warning that names the relay, and stdout holds a link that `mu join` on the same machine can use"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The test for a relay that does not answer is a unit test with a relay status that the test sends. It does not show that the warning names the relay on stderr, or that mu join can use the link on the same machine. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-pairing/spec.md","Requirement: An error of iroh does not stop the server"],"**THEN** `ListWorlds` on the Unix socket answers, and the log holds one warning"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The planned test of a failed bind proves the second try and one warning. The task names no assertion that ListWorlds answers on the Unix socket during the failure, or that the device connects after the second try. |
| R-11 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The registry and the revoke"],"Then wait until each connection is gone, for at most 5 seconds."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The wait of a revoke ends after 5 seconds, and the design does not say what the revoke then returns. I2 and the spec allow no open connection after the return, and no planned test passes the bound. |
| R-12 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The warnings of refusals have a limit"],"The server SHALL write at most 10 warnings in one minute about refused calls, and at most 10 about refused handshakes."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? blocker 0.66 | The limit of 10 warnings in one minute depends on a quota that the design does not name. A governor quota per minute of 10 gives a new cell each 6 seconds, so it lets about 20 warnings through in the first minute. The planned test sends all 25 calls at one time and does not see this. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/telemetry/spec.md","Requirement: No key and no link in the telemetry"],"SHALL hold a private key, an iroh key, the link of a pairing, its token, its code, or the network address of a device"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The telemetry requirement also forbids an iroh key and the network address of a device. I9 and the search of the planned test leave both out, so a warning that prints either one passes. |
| R-14 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The pairing"],"`AnswerPairing` brings the yes or the no. On a yes, the server stores the device and tells it."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | No planned test sends a yes when no question is open. D8 does not say how AnswerPairing names its question, so a late yes of an ended pairing can store the device of the next one. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["path","crates/mu-cli/src/socket.rs",121] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | private_file in mu-identity writes the private-path rule (link, owner, group and other bits, new directory 0700) that private_dir of mu-cli already holds, and the design does not name it. mu-identity and mu-remote cannot call mu-cli, so a second copy results. |
| R-16 | 1 | 3 | should-fix | in-change | drift | ["path","crates/mu-core/src/sqlite.rs",24] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | private_file reads application_id and user_version itself, although mu_core::sqlite::sqlite_header reads both with no lock and no write. The pragma form of this check is already in journal/file.rs and images/store.rs, and D1 keeps mu-identity from mu-core. |
| R-17 | 1 | 3 | should-fix | in-change | drift | ["path","crates/mu-cli/src/journal.rs",90] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | The path of mu/pairing.db follows the data directory rule (XDG_DATA_HOME, else ~/.local/share) that default_journal in mu-cli already writes. The design names neither it nor xdg_base, and mu-remote cannot call mu-cli. |
| R-18 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D13: Telemetry"],"One limiter counts the refused calls, and one the refused handshakes."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | scope? deviates-design 0.62 | The limit of warnings with a count of the unwritten refusals is planned twice, once for refused calls in access.rs and once for refused handshakes in devices/listener.rs, with no shared type. |
| R-19 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D11: The relays"],"`mu-identity/src/relays.rs` holds the default relays of the build in one list. Today it is the list of n0."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | relays.rs keeps its own list of the n0 relays, while iroh gives it as defaults::prod::default_relay_map. A copied list stays old after an iroh upgrade, and a new build can then dial relays that are gone. |
| R-20 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D7: The registry and the revoke"],"A pairing with a known key uses the same steps: it replaces the row and ends the old connections."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | A device that pairs again while its client runs has its old connection closed by the steps of a revoke, with the code not-accepted. The running client then says that the server does not accept it and stops for good. |
| R-21 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D13: Telemetry"],"`governor` limits the warnings, as it limits the fetches of `crates/mu-server/src/images.rs`."] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  | severity? should-fix 0.70 | D13 names governor but no quota. The usual quota of 10 per minute refills one place every 6 seconds, so refusals spread over a minute give up to 19 warnings. The test sends all calls at once and does not see this. |
| R-22 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: One task for each connection"],"An accept task takes each iroh connection and gives it a task of its own"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | D6 puts the handshake limit, the TLS accept and the registration inside the accept of iroh connections. The next change, direct TLS on TCP, must then move them out to use them again. |
| R-23 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["review","intent"],"mu leave forgets a server"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'mu leave forgets a server' carries no item of the proposal's What Changes and no part of the goal |
| R-24 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["review","intent"],"mu server status reports iroh"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'mu server status reports iroh' carries no item of the proposal's What Changes and no part of the goal |
| R-25 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["review","intent"],"No key and no link in the telemetry"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'No key and no link in the telemetry' carries no item of the proposal's What Changes and no part of the goal |
| R-26 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["review","intent"],"Metrics of the devices"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'Metrics of the devices' carries no item of the proposal's What Changes and no part of the goal |
| R-27 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["review","intent"],"An API span names its listener and its scope"] | resolved | resolved in round 3 from fixed e09504af396ef59c70d3caf8d098eb2082be272b | 1 |  |  | the requirement 'An API span names its listener and its scope' carries no item of the proposal's What Changes and no part of the goal |
| R-28 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Reviews and checks"],"- [ ] 8.1 Pair a second machine on another network with a server of the branch, with the owner."] | resolved | resolved in round 4 from fixed 0fe22ed5263a66bbc307f0fad6e5058c33c39d5f | 3 |  |  | ver-1.1: Task 8.1 is not done. No person paired a second machine on another network with a server of the branch, so the page iroh.md tells only of the throwaway program and not of the finished one. The task is under Reviews and checks, not under a Post-merge heading.; ver-2.1: Task 8.1 is not done: no person paired a second machine on another network with the finished program. The task is under group 8 and not under a Post-merge heading, so it must be done before the archive.; ver-3.1: Task 8.1 is not done: nobody has paired a second machine on another network with the finished program. The task is under group 8 and not under a post-merge heading, so it must close before the merge.; ver-4.3: Task 8.1 is not done, and it is under no Post-merge heading. Nobody has paired a second machine on another network with the finished program yet.; ver-5.3: Task 8.1 is not done: nobody paired a second machine on another network with the finished program yet. The task is not under a Post-merge heading.; ver-6.1: Task 8.1 is not done: no person tried the finished program on two networks yet. The task is not under a Post-merge heading, so it must close before the archive.; ver-7.1: Task 8.1 is not done: nobody has recorded a pairing of a second machine on another network with the finished program. It is under group 8 and not under a Post-merge heading, so it is due before the merge.; ver-8.2: Task 8.1 is not done: nobody paired a second machine on another network with the finished program yet. It is not under a Post-merge heading, so it is no proof task. |
| R-29 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-remote/src/join.rs",146] | resolved | resolved in round 4 from fixed 9af063781393ca9c558b8bd8b156467b68df3552 | 3 |  | severity? should-fix 0.84 | If the five minutes end while mu join waits at the question for another name, mu join does not say that the link is too old. The server sends its refusal, waits at most 5 seconds and drops the connection. The next name of the user then fails in the write of Joining::rename, whose `?` gives JoinError::Broken. Stderr holds `the pairing failed: connection lost`, with no `too old or used` and no `mu pair`. |
| R-30 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/devices.rs",348] | resolved | resolved in round 4 from fixed 81f216e86b482591978a8ab362ccc78056b4f81d | 3 |  | severity? should-fix 0.76 | With enabled = false in [iroh], a server whose device file is damaged, of a later format or open to others logs no warning. Devices::serve returns before the Runner starts, and only the Runner writes the warning. |
| R-31 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/pairing.rs",553] | resolved | resolved in round 4 from fixed 81f216e86b482591978a8ab362ccc78056b4f81d | 3 |  |  | a_device_file_of_a_later_format counts the warning in the stderr lines read so far, but it waits only for a world and for the exit of mu device list. If those answers come from a worker thread before the serving task writes the line, or before the reader task of the test stores it, the count is 0 and the test fails with correct code. |
| R-32 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-server/src/access/tests.rs",230] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | a_rule_that_fails_is_an_error counts one ERROR line and never reads its text. The scenario asks for one error with the text of the engine. The test still passes if the log line drops the reason that Cedar gave. |
| R-33 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/src/name_offer.rs",119] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | The scenario `A bad name as the answer` asks for a text that says which characters a name can have. The test only checks that the line repeats the typed name, so it passes when the offer drops the rule of the characters. |
| R-34 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/remote.rs",135] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | The test a_verb_of_a_revoked_device does not read the message that its scenario names. It also passes when the verb prints the text for another server key, because that text holds mu://desk, mu pair and mu join too. |
| R-35 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-server/tests/devices.rs",899] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | the_metrics_of_the_devices never reads the name mu.device.handshakes or its value. It counts log lines that hold the outcome and then `monotonic_counter.`. If the sum gets another name, or adds 2 for each handshake, the test still passes, and no other test names this sum. |
| R-36 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A check that fails is an error"] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | the requirement 'A check that fails is an error' is PARTIAL: The code holds: the check returns internal, logs the error of Cedar and runs no handler. The test does not prove the whole scenario. It asks for one error with the text of the engine, and the only test counts the ERROR lines and never reads that text, so it passes when the log line drops the reason. |
| R-37 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The owner answers on the host"] | resolved | resolved in round 4 from fixed 81f216e86b482591978a8ab362ccc78056b4f81d | 3 |  |  | the requirement 'The owner answers on the host' is PARTIAL: The code holds, but the scenario `A device that goes away` has no test of its THEN `mu pair exits with status 1`. The unit test stops at Ending::Gone inside the server. No test runs mu pair with a pairing that ends before the answer, so the branch of `answered` that ends while a thread still reads stdin, and the arm for Gone, can break with each test green. Add a test to crates/mu-cli/tests/pairing.rs that kills mu join at the question, and reads the exit status 1 and `went away` of mu pair. |
| R-38 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A link pairs one device within five minutes"] | resolved | resolved in round 4 from fixed 9af063781393ca9c558b8bd8b156467b68df3552 | 3 |  |  | the requirement 'A link pairs one device within five minutes' is PARTIAL: The spec says `IF the time is over [...] Stderr SHALL say that the link can be too old or used, and that mu pair makes a new one.` The input that breaks it: mu join waits at the question for another name, the five minutes end, and the user answers more than 5 seconds later. The server has dropped the connection, so the write in Joining::rename fails, and stderr says `the pairing failed: connection lost`. See ver-1. Also, no test runs mu join against a busy pairing, so the exit status 1 of `A second device during the pairing` has no assertion. |
| R-39 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The name of the server in the link"] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | the requirement 'The name of the server in the link' is PARTIAL: The code holds, but the scenario `A host name that is no device name` has no test that fails without its behavior. an_offered_server_name_stays writes the name into the file itself, and a_host_name_that_is_no_device_name stops at the offer. No test sends OpenPairingRequest with keep_name = true. So if the server drops the set_name of ServerName::Keep, or mu pair sends false, each test passes and the next mu pair asks again. Add a test to crates/mu-server/tests/devices.rs that opens a pairing with keep_name = true, reads the name in its link, and opens the next one with no name. |
| R-40 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The offer of a name"] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | the requirement 'The offer of a name' is PARTIAL: The code holds, but the only test of `A bad name as the answer` does not check that the text says which characters a name can have. It checks that the line repeats the typed name. See ver-2. |
| R-41 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A device file that the server cannot use"] | accepted | ticket: none; reason: The owner accepts that a device file that becomes unusable after the start can stay without a warning in the log. The verb still exits with status 1 and names the file, no device gets in, and each scenario of the requirement covers the start. | 4 | operator override |  | the requirement 'A device file that the server cannot use' is PARTIAL: The three scenarios hold and have tests. The sentence 'THEN the server SHALL leave it as it is, log one warning that names it, and take no device' does not hold for each start. Input: server.toml has enabled = false in [iroh], and <journal>.devices has the mode 0644. Devices::serve returns at line 349 before the Runner starts, so the log holds no warning, although mu device list still uses the file. See ver-1. |
| R-42 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Metrics of the devices"] | resolved | resolved in round 4 from fixed da0b1a3526b12ae6ac2089309fdfe845729e168c | 3 |  |  | the requirement 'Metrics of the devices' is PARTIAL: The code holds: the gauge, both sums and each outcome are there. The scenario "A device that connects" has a weak test. It asks that `mu.device.handshakes` is 1 for `accepted` and 1 for `refused`, but the_metrics_of_the_devices searches only for the outcome and then `monotonic_counter.`. So the test passes with a wrong name or a wrong value of the sum, and no other test names it. A search for `monotonic_counter.mu.device.handshakes=1` repairs it. |
| R-43 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/devices.rs",296] | resolved | resolved in round 5 from fixed d9422a11b1f801ee593d0a24247fb32aab3ac526 | 4 |  | severity? should-fix 0.82 | With enabled = false in [iroh] and a device file that the server cannot use, mu pair does not name the file. open_pairing returns PairingError::Off before it reads the file, so stderr says only that iroh is off in server.toml. The requirement asks mu pair to name the file whenever the file is unusable, and it has no exception for iroh off. |
| R-44 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-remote/tests/join.rs",55] | resolved | resolved in round 5 from fixed 2f9ecddc418e8f66f6f114c2e2cade972339634c | 4 |  | severity? should-fix 0.63 | a_pairing_that_ends_during_the_question_for_a_name still passes when the new map_err(old) on the write of Joining::rename is removed. The test runs on one thread and calls rename directly after the drop, with no await between. So the device has not seen the close yet, and the write into the QUIC stream succeeds. The read then fails, and its own map_err(old) gives OldLink. The failed write of R-29, more than 5 seconds after the end, is never reached. |
| R-45 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"rg -q '^verdict: approve' openspec/changes/device-pairing/review.md"] | resolved | resolved in round 5 from fixed 7dd42317e5fb0e4dc20da3a3e2fe235e0cf5971a | 4 |  |  | a verification run failed and matches no matrix row: exit 1 |
| R-46 | 5 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/devices.rs",351] | accepted | ticket: none; reason: The owner accepts that a device file that becomes unusable after the start can stay without a warning in the log. The verb still exits with status 1 and names the file, no device gets in, and each scenario of the requirement covers the start. |  | operator override | severity? should-fix 0.89 | A device file that becomes unusable after the start can stay without a warning in the log. The requirement asks for one warning and names no time. Case 1: enabled = false, no device file at the start, then a file with the mode 0644 comes, for example from a backup. serve() looked one time and returned, so nothing waits on `changed`. mu device list and mu pair exit with status 1, and the log holds no line. Case 2: iroh is on and idle, and the same file comes. open_pairing returns the error of the file and wakes no Runner, and an idle Runner has no timer. So mu pair fails and the log holds no line until mu device list or mu device revoke runs. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261222-223544.226.yaml | 67fe7aa098129f09c0f0b05e6af4572537a5bfb7 | sha256:a0349b34c9f4263dad7756ee2c921dbc94e739d5eb0d4923c38f5343d98f7dea |
| .changes/unreleased/Changed-20261222-223544.234.yaml | 365a73518516998997630bdf71fb0d8557929a97 | sha256:f0ffa2363dbd0e1bd968c6c9b3787cc4a41164b5df9de63d00f1cc43b5dffa61 |
| .changes/unreleased/Changed-20261222-223544.240.yaml | 39455fb9a07b7bec128a05fb67e85124fadba722 | sha256:3a3b4ff4d1c2c8e4e041a51acdfee3a68ada866a5a1f1e816dd28ede07b5731c |
| Cargo.lock | 0ee52c56ac949a037b479a738ed61f549e524ca9 | sha256:12759af150c7676c1add40002c69a5cd7fee4eca87991f63eefc3f068a3dd397 |
| Cargo.toml | aa426ec2153b5507604a4df4611b588a80c14806 | sha256:b3d968bf7a05e754864d5655c4a21da3f056f239624c8315beeecbe4c846ec69 |
| architecture/model.c4 | be874b70c2f94bd31efcfdde0ffa56913d68da88 | sha256:de0f18ad532318fe21519eace087f18bb5f0c476d943f55a5ab89a3f3ab34eb7 |
| architecture/target-views.c4 | 812311873b145eeef47ca6317510fb5f0dffef75 | sha256:678b0527331fdb9fd1c1a5f98681f2f2e38a35a25e6ca3889a94d35813a54333 |
| architecture/target.c4 | 03b2aa85b7761e24f504372c2b1e30c55f5a6a8e | sha256:b4dd5c5dd62496288d5bdafa1eef142db00b5f1d1a7e5b2ed55afc5eeeda6717 |
| crates/mu-cli/Cargo.toml | 85a3b7109c2e17d2b0e081c591f6a00e5630d5ce | sha256:2bc8bb879ae48d2fcbfe55c75c40207ff648e4853a16dfce3a0798f0e8a9ec2c |
| crates/mu-cli/src/bootstrap.rs | d0b5c8f84649333de470870c54d3d6d736cf900e | sha256:b6f784df6a7c6dda377924959754807bd1fa9087212e927405ead9019814ab56 |
| crates/mu-cli/src/client.rs | 5aadd90240ffe22485295665886b75d21bb04894 | sha256:7739cfced988f2c958099d1ca8797a67395bc919ad7c9bde9c1ed0a8996d9db7 |
| crates/mu-cli/src/device_verb.rs | 12b002ce782cea5299864b285f125d187a586411 | sha256:90828de81f12390c377cb680630cac0f14271148753a52bef82a136b7176e840 |
| crates/mu-cli/src/doctor_verb.rs | 2fcc7e1ab3893cc5a4bbd519668cc5295cf8a192 | sha256:ed27b488388203fe9ea16675446c3a493afd3d511d65fda817aa387342ecd5c1 |
| crates/mu-cli/src/join_verb.rs | 9aaa5be11d247a1f1078369a3dde03d644b10a5c | sha256:4a868a14e4d956d4f31c205a86171dd9b3a20b39993630a07eabe152fa6d1544 |
| crates/mu-cli/src/joined.rs | 0bdd848df0ca0b4f26a71f0140d824e1664110b2 | sha256:5a6577e6f6dbc15691e44630e71c0383436e45a89f128dfc56a9e7e8ec15fd64 |
| crates/mu-cli/src/journal.rs | 7aeae34f6983f257b253c45cbb8c2d77e91f6258 | sha256:d2c206b3e41063aa562b5162b429bbd86165efcdf8f83d6e969b2818cc5b1516 |
| crates/mu-cli/src/journal_verb.rs | 717c299e563909794bd1c7758c8042ba58715e49 | sha256:34498a9248115a2229283b48f06c5e43fcb7fb5b5be97c6f53174fab60aeb118 |
| crates/mu-cli/src/lib.rs | a1ca4ccdab448cc8ebbb6344d18ed0ed21887614 | sha256:7d8d9e88006809de68a39a9f85ccbd428f73331469a8ab96d65ce3f9d04446f7 |
| crates/mu-cli/src/migrate_verb.rs | 6711e36cb6d025f57c8abd9a6aaee0311d19a0fa | sha256:1e8ea82ee986ed1afb7cbe93397fee5c37b15eb16654974b6d7644555a867616 |
| crates/mu-cli/src/name_offer.rs | bbd58cd94c0781a52d661e90153195e33c11886d | sha256:14241a8207bdc462944a289c45ad62b1dfa6136d8d81b3092ec9176670b03b9d |
| crates/mu-cli/src/pair_verb.rs | 2dfd155b717efa9bac18420f26f5955f52696664 | sha256:8927a7d1988f409cad87169696f97c7a0d233b3247086f130dcd23388e79c83b |
| crates/mu-cli/src/password.rs | 6faee499b03d948fbaa6445637cc24d03c537e29 | sha256:e37ca9a1d6bec45c586c47da311be774103c5e7d29faff41ffe08784d77a8ecb |
| crates/mu-cli/src/reached.rs | 2128ef1f35c6f21ab19cb8347be5b33622a810b8 | sha256:8af40c80741190ba2700f98c301d7f02259d56a5c3a799ec3cc8af95eb3c5eea |
| crates/mu-cli/src/remote.rs | 9317fd5f7a7693698bfb55e233a8380b6581ede6 | sha256:56804b592645d52d19e8ebf0337cca665ad1f48a35a4498528ad173f9b29f56e |
| crates/mu-cli/src/server.rs | b57d47a50297cab7c604d9ca7d070a01469160ba | sha256:bac9a14f669fbff9fc464cb784f5b61a6508e26db19abcb10114177199f9edd9 |
| crates/mu-cli/src/server_config.rs | 1c1fcc0e5d31e132da39eb1c1c03c88244870642 | sha256:af483aa08c6495a4b4db1539dd3d18e630e79b344b0406d5b17bd6741d855605 |
| crates/mu-cli/src/server_control.rs | 0b7b1dc01441a8f229ebc157fb0932fc6cec1dbb | sha256:5cdda1c55096731d05c32dc682f60332c7427dcfe842ffe4067abe8809f13c6c |
| crates/mu-cli/src/socket.rs | 5a2cfa73249fc6649ca6c64f499740eb864b39a7 | sha256:fa760979f0dee32b4e8f285552afc1fcdda50dad27c4e496e4d5699ebdb63942 |
| crates/mu-cli/src/telemetry/pipeline.rs | bbb3b85ac53771f8808250c9dd675ee8311ea5e5 | sha256:99abafc7855ccee9e24e760e7166d458daf90dc5c6eeb8d0b539534ab8c2a28d |
| crates/mu-cli/src/world_import.rs | 49b9878470412c55dfb51b917dc7e4c2adac53b9 | sha256:bab33b4db9572dbd46a3471b61a95a03b77a8e6f56f07610e47659fa234ff815 |
| crates/mu-cli/tests/bootstrap.rs | ec610267445fb3ca464113de20b3a841530aaff6 | sha256:a9f8c174a0cf90a74ebb3c03069f0fa1075808567928e3175641cb05a2194b2f |
| crates/mu-cli/tests/cli.rs | 21f92a8a7bf8489c2fe798426085608c7b2af416 | sha256:5d760f9d9c420a6d2cce31e2c7ef9beb0d42496559f4555dcf0a54c426e07a40 |
| crates/mu-cli/tests/pairing.rs | 6a41e1400ec48017715ebb5b896dbe36854f7c37 | sha256:1c1ff17fe14fddc662104dd6e1d6a66b128077c5a3c9ceeb0838bcf5e29dd3f6 |
| crates/mu-cli/tests/remote.rs | 207df9534ea67221e952381e0e6a6ddacb6a281b | sha256:afccf76c94734e51ccb77e8a453b2a451b377fce0f930e33e681975f2330582a |
| crates/mu-cli/tests/resume.rs | f34688589b41cd412f47be4688a3cfda6c15feb7 | sha256:99a510fac163be11e74000f4e947ea509ec151570a6f2bbf15a7a17fabb23de6 |
| crates/mu-cli/tests/server_control.rs | fa1e56220afd446627b9e7c8b0390590f108491b | sha256:62b95884ab1d427dccec500753655e48bc69b2ba07b499b81ac3c48f78165b4a |
| crates/mu-cli/tests/support/collector.rs | e9acae685f25c8e151d17e090c89b0081290dab0 | sha256:8e48b94e6c30cd7d3887f72867652802f1cabfc653c063b5aed0ce88f21afa1e |
| crates/mu-cli/tests/support/mod.rs | 322fde65721bf20c1a2c64793cd3fce327ac6411 | sha256:4b698c9b7f72b81f6d089547e43c464002b20546f057a540f440a6583866cf4b |
| crates/mu-cli/tests/support/pairing.rs | b18020f70abc3f1a00e056aa2a50c0b8f692b417 | sha256:bbf14f9c7b70eab41eeebbaa5f485b56c7309aeb78ae951b80263da1e90cb819 |
| crates/mu-cli/tests/support/process.rs | 4dc4f9575eb06c297353c4c3345f8d5d8ad22750 | sha256:975568f82dc0dec4d412926ae68650f59213db7feaff708f5e6a19eeae039e19 |
| crates/mu-cli/tests/telemetry.rs | 098bcd57180537e920ff8437a731dda4a2308fa0 | sha256:2b5368a29d955435eb3c6ec211dfd06339f2e254be2e39c8ba800ab246667714 |
| crates/mu-cli/tests/workspace_boundary.rs | 0d3f0b0fa2b0b553cf0084e6727b7bb8d46650dc | sha256:517699a2a50db42a2c00530fe0bb2fca7b2059e4d6b990869090f5b786a821be |
| crates/mu-client/src/client.rs | ecd5a2225993cc4facba68fc8e6f708b0b6507d3 | sha256:4a8964fab47317138c4cf2637b1956bc9e6f5fe8966925846b673680a7c8a097 |
| crates/mu-client/src/config.rs | b3f0e5640fd5cb8f3d7d1a12eeb742d0ec7436a7 | sha256:ffa5559eedf1387079c81993bd291f9839c9de132599892a1fedc358c286063a |
| crates/mu-client/src/error.rs | 2c7ef01e0af3f920dd0df33f39863fe849212ff7 | sha256:3174eb31cb604bd1b1d6fbe0fcfc16cfbf92cf7ea146854d4d5122f86e02a970 |
| crates/mu-client/src/events.rs | 4a85680395d3598617c408ce2b543d8e357a23a3 | sha256:6929381ec5823a3c5e37f79fae691f683c64a52f3ab65cb7dddc9895873b5bce |
| crates/mu-client/src/lib.rs | f85b55870ba97682557d395819a55593a26382e2 | sha256:0ee93ae496be62d806a004e306d481b699e62f489cad08fa8cacef86d103b9ec |
| crates/mu-client/src/transport.rs | 601f71ff95c732b6d73755f5ef5e8d9ba39f9790 | sha256:428374cfde538c1771ba2c2945590ef495a29d962ac5766a9b1b3d5d32957d23 |
| crates/mu-config/src/lib.rs | 3be0d3d6174674cf3044c4bf0355db0f635c34ca | sha256:8a7fa7d33da48e5afb5e85fd833ef374db73fff2fb8ba72eed433bf47e8825f8 |
| crates/mu-config/src/sqlite.rs | c0c19cf8c3401b9b545c42808990ab2cfabe1bea | sha256:db320dfca8b4165aeb5482d00eb8e3d3229adb00773ef8f981983c4f854e007a |
| crates/mu-core/src/journal/migrate.rs | 4a7ca1a15b8d8a6c03a794613df882fc2c981b32 | sha256:31bbc385c081b139a7146217ca25a8952deca625e86d3b397681879567a47a84 |
| crates/mu-core/src/lib.rs | e9dd1d93767e99b5159cd273850c75efdac18f63 | sha256:b3f825ba7ef768a79fcdda9d867be51451b09fdfcff7b5fd2b75b3a790aa8ab3 |
| crates/mu-core/src/sqlite.rs | absent | sha256:1d7d6b547799726da9b9b5496c48226d861f7dd2f251fa3d8a40551752d47525 |
| crates/mu-identity/Cargo.toml | e53b96eda0b8b104196ceea57f0af96a1eecb704 | sha256:7ba13038aaf99f4750983c72650bd2f26d6af414a84ace7bfa2ae76f2872efd5 |
| crates/mu-identity/src/code.rs | 348923a2b7d8971d7ef773fce0f5758b3804134e | sha256:7f18da2a7352e6cc0f9ff159d704d784516424a08075b9823cb3089c9cf5ee04 |
| crates/mu-identity/src/endpoint.rs | 8c31fad7d041391df2fdaae76f518b7e858a0292 | sha256:ab819cae2b2aeb7e8c9bd59930aed490a9782e3aaf311fdd4f96e26f6c28a238 |
| crates/mu-identity/src/key.rs | e94d174f21a7ffefe8606d1b85f219dd40173691 | sha256:af8975beed73d0310dad8695f9cf46ac0d5c1dd390b0d010959bbc8cad0ac15a |
| crates/mu-identity/src/lib.rs | 91333eb883bbaf384d2140a35a6595a031f383ea | sha256:66e03f067775997f5a12623b414b99ebb9acf17eb6df147f57b0e12ebed3cad2 |
| crates/mu-identity/src/link.rs | 0aacd16af8a93883a3d0e723a50b93cf86e60943 | sha256:fe42d9dd6b4b0e299034bd1c19229181394e858211eb66d8e47a8c0c304aa1ba |
| crates/mu-identity/src/message.rs | 5b31be74008f3fe58a097e56f343e20cf46d0f51 | sha256:1ae025adaf26895605ecf86693b9edac159f0d84f1cd7c2413adda1aac8ff032 |
| crates/mu-identity/src/private_file.rs | f0d48f0306748d4d85eeab183d4e5631f9ae36a5 | sha256:27503138251964043ef9016d0ea113e46ad287c0d7503369c5cd919192d44263 |
| crates/mu-identity/src/relays.rs | 9f84f8ce5b83a0d32fd760ed59c304ab444ffa52 | sha256:a3845bc6e1d22902bfb8e100e3028a2e41df8e405ae146a2a4e447f46273e6dc |
| crates/mu-identity/src/tls.rs | 6667bc1e2b1ecd900bdcd55d8a228eba009f3d93 | sha256:bec6766f6059d2c53557ed96dc6c4a99f28ba80d35a8aa324f08541fd5fdfd51 |
| crates/mu-identity/src/token.rs | 05a1fdd3f8f0fb94af46d42d123436d6ba339eb4 | sha256:f59455e773bd5b243c4e3413072de4ec72a480433575685f0f5627f0260c8b01 |
| crates/mu-identity/tests/handshake.rs | 8bae6b9c756669b97ce62d9f616c10d994231d67 | sha256:b947dfc2d06959f947296e3b20b4c9d7738c9ddae002c96eada07e050ff1ac6d |
| crates/mu-model/src/calls.rs | 5925801acc0b4b7f64162193c9e630d29cd94e25 | sha256:bd8247d748d90a19fa35314937035732b4a5aebc61c8fcb5cdfff5aace2a8831 |
| crates/mu-model/src/drive.rs | ed590cdc51627d50c0704cd7d32f7468430fd240 | sha256:d2bef55e9115cfa736061599a7ba63c1df712e6b527ba9e132447c6231b7665b |
| crates/mu-model/src/input.rs | 864690fbcaff58aacf535d09b71ae7c5c6dfa3cd | sha256:b25ec609482b920b00ee68f2a266bf7a435732aec8cfbbb5a1fd2a0027d63548 |
| crates/mu-model/src/server.rs | 29237c141beae6ef24e40db98896b447b3dee148 | sha256:77880b7113a03ecfbc54fedbfb104afba5e8384ec8a56eba1555c6bab6e6af40 |
| crates/mu-model/src/state/session.rs | 6b1666a708b1d7d88a924ffbbc6550aba79dd7f2 | sha256:b6cc67d8ec9a078eb734c4c642baf96f6f558ed244169e34639606b84e26fb1b |
| crates/mu-model/tests/changes.rs | 7d825fcf741c0e0b96533ded12df975f967c5ef6 | sha256:728538a2407f7d2baf97de9ca7cca5d0291484331b244e4eff554833058a6130 |
| crates/mu-model/tests/layout_writes.rs | cce23be16331b55841d3c9e776f78dcc95bc756c | sha256:892fc4fd803917380b20e90f7ffc26e69b6f348b9340cc0538bb2a5e858c4374 |
| crates/mu-model/tests/support/mod.rs | 6b98d79cb523c738b8edddea04bad08b0ba00172 | sha256:34712698b2630d31a3dea10c9fd55a86af0ac987469ca220baeaf0f3c482fcb8 |
| crates/mu-proto/proto/mu/v1/portal.proto | 27a87e3b2d7d1e3e6a16d20e3fdc718c7fd4e93a | sha256:30cfaa1e33f21882aefab964ce8480cea5cd681c8684ad8ecd792f01be9e8752 |
| crates/mu-remote/Cargo.toml | 8a1797ee98722a62e8d3f7033bf0caf1d77039ed | sha256:a803a34b35cb3244d16196591f2da58ea04fa52719419ae0edb1f04547467848 |
| crates/mu-remote/src/join.rs | d4e1e73cf95b42e1121803ca28b25366e8f47d39 | sha256:9a67e4a8fd0d3f011f48f3c22d225dc8d7ff25e1e50b6699b3a7eafc8d94a009 |
| crates/mu-remote/src/lib.rs | 5c45f3263921411044b6d0bca0edb3d5b57c76ae | sha256:0c6c1e32933410b318137714fa44a51ef4c6446a55b4ca6b44f9f0be02548652 |
| crates/mu-remote/src/store.rs | b5f3f034637e9ad37fe63f43e050b09a547b489a | sha256:b634e93e5b82c31b00ee5288f1faa88a67e25e47a9179aba3b8fb9cbff1b57fa |
| crates/mu-remote/src/transport.rs | 9c553443d33af305f32c96a47178a69f0370f787 | sha256:1123132e1edcd1297ded300c5891f945a5a3793e9e942ffa8afaa63fc8d13f6f |
| crates/mu-remote/tests/data/pairing-format-1.db | 55ecc76f63db9509f1988d2bf53d53bb14944bb1 |  |
| crates/mu-remote/tests/join.rs | 725e4c044fd32363c3fa327672e0c391c9776594 | sha256:9dca261433a3026570237497153126faa0828a963606752c486b3919c1733fae |
| crates/mu-remote/tests/transport.rs | e1a7496bb4b1f070017e3f40d73ea8003692a2cb | sha256:74d31a72eb8701355ed1a203d565f8e04ff33a9b1825b8bf62db6530b13d1e43 |
| crates/mu-server/Cargo.toml | 7c3263543b6fa55f3aaf3194405a9694cd3dd060 | sha256:d01819db646ff1cb9fc69f13834c9501112e4eee531c6b20fefdabd65067c5a8 |
| crates/mu-server/src/access.rs | 9a6f63254486d2694fe672489965b249d7c9b4af | sha256:4b67e0b5c367f355ea85ed12eec1ed931a7db14cfc3551ad25efddc2659b2616 |
| crates/mu-server/src/access/policy.cedar | a9b34e21afefd13ab0fd5645f3d9dd3b1e87fac0 | sha256:f675838d7ca3dd741d1038020de9c199d60f9c29207631dc5dd641a371835dab |
| crates/mu-server/src/access/schema.cedarschema | f3142ae6a738cfc06867bbcb09ea9170b8a05d01 | sha256:5d36829230c967aaa6b0bea7ab87afc0661ca25accdbff03254f88e30ec19e05 |
| crates/mu-server/src/access/tests.rs | 8f0de660c46a510f14aefcc7eb995ee9f9190613 | sha256:ecf79fcb7585faec2a41aa4560354c209cc153284b8cdf46b866839b72f223cc |
| crates/mu-server/src/devices.rs | f1129bff2ec3310830d22b85bc73a7d846260af0 | sha256:3e79685ea37a1ee20bd646edbb699fe0220cc8b0a15d8222532fb647a004f51a |
| crates/mu-server/src/devices/api.rs | f2cfb1540af3092dea3521d3cac287758b56d36b | sha256:248685734070ba96897f835a98cae3f6cd718765df1911e3644fb0fcda1cf0f5 |
| crates/mu-server/src/devices/listener.rs | 350bf358a92f1deaefdcdda4482411ff7fb5ccbd | sha256:b966ea4177652d786a7f519fab467d1a96a963fffaa7a9d14a22b4c5a1622f67 |
| crates/mu-server/src/devices/pairing.rs | 099c201ac7ead3dfb43dbb99ee4d4b2b37ff5e11 | sha256:1a78d4f9ece3894762d45f30f8d80ff0e76417a09147b3e38ead029f0c942c88 |
| crates/mu-server/src/devices/registry.rs | da6620ec1895ae3b1d87dc9f146ee059d4f95b54 | sha256:16bda5e9c001e7f658e6499074d75246185165790098cd8e68a0753e1ba95e36 |
| crates/mu-server/src/devices/store.rs | 3fc47c905586b2400e2edb6fc9d78ae9c3e9eefd | sha256:3e5acb0c92422dd192e77b43a0a728c10bcabbae1e67fabea8462e44836e3067 |
| crates/mu-server/src/devices/test_door.rs | c18d1ad125462ec931cfcb89edb8bec1153220cb | sha256:8c1c2a77a21e034316e8e8cd7d23f3a1bc0ea5f620505015e45ba5f977cb5a16 |
| crates/mu-server/src/host.rs | ffec38300dd9d6e26f1288d177e5eb67af2c9108 | sha256:b3b9899c8041f4baef2738a7974091d3e793e7aea591f765320d3e712ba0a54a |
| crates/mu-server/src/images/store.rs | 9341070ff9291eb561e647441c3d5e38628f65ae | sha256:a1a3a258b7967380e67e670fcf28e9dee0e4835394ea09c6c877a907f40a88e0 |
| crates/mu-server/src/lib.rs | 74e80e8ddcc83b330d1a4207fc371a9b0eddf9fa | sha256:3d9ce8761104e8205d62068391b424ddbec5bad441deb8621b5856bbffff9b10 |
| crates/mu-server/src/serve.rs | 1efdb57e50f287c9e9ebed7fa881029a87100ee7 | sha256:1137bc7527d1e3329725161dec930e2814d02677fc64801e71cb9cd72ae5d981 |
| crates/mu-server/src/service.rs | 2fab4f836e731ace2d27b6d1726c3bce414929f8 | sha256:3564dd8cdfa89d69541660c3545495171da81456c8b340c7abb3e0994056b55c |
| crates/mu-server/src/store.rs | bf7dc58ab60070724adaeac13889644b6239ced3 | sha256:61686b89e720b6a49beb1939aaf8622a30f7f2b3f9dc35d966dde6693cfffd8a |
| crates/mu-server/src/store/rename.rs | eaa8377c5ae6592cca42b7a33f288dab653dc8bc | sha256:d3d46c137ccbf2662179ba6b464a955389a0890754fda79532212ce75cd00948 |
| crates/mu-server/src/store/worlds.rs | adf4ed65006fba237c7fb82f500db7268746223f | sha256:05f51e613191e81a9912a978a186b96efd67d602536fcda7073165a9f7b1f207 |
| crates/mu-server/src/warnings.rs | 01d2a26be2474a85d04ca76a76636c1a2ccf2894 | sha256:2750646ce8037c6d90f0b549365749544075756ac1e3512c11f607815bdf3441 |
| crates/mu-server/tests/data/devices-format-1.db | 3404da965f509b47d15696ba103872e82a8ec63f |  |
| crates/mu-server/tests/devices.rs | eb9495f87cd21087acbf4fd860b9c139ebd2a221 | sha256:824bc7351534da6ad6e089929957a8ec44851821139064e3171d714eadab1cc9 |
| crates/mu-server/tests/store.rs | 07ef653fdd74de634df976a8a5d19824250ba4e1 | sha256:5ef38e7b7c095dc148581f1bea993dfd7b34f160ee04c11680b89b589a813450 |
| crates/mu-tui/tests/support/client.rs | 64d5a1d1cc8d9b0bbeaefd478a86a5e0efc35d96 | sha256:5f9ad1b03b3d5ba64a9d05f5d45fab8f58f9d34d686b216fdffed4be7040baa7 |
| deny.toml | ed31f8c1f93412e6465b1598f5b46617882126b0 | sha256:aa3d89220635328da69b5db84bbe0b0ce779a3a352bc75464c69302b58045ab6 |
| docs/src/assets/diagrams/target-state.dark.svg | dfe9e938cb81b060cc9aec6fd824d405dfd3b875 | sha256:593ef3fc4d5c7a46f803d6eb2c672efbec4c3401b6982aed4829272dd608dbf7 |
| docs/src/assets/diagrams/target-state.json | bc1d55d66509cfafdcb82c469c2a593216c4aab5 | sha256:10b0c645463d0fab4ed34843c8ca944b3966f173dea7e1d56a6559efce196076 |
| docs/src/assets/diagrams/target-state.light.svg | b49f6095f0f65234e3b2b9ebf814568adb45f430 | sha256:593ef3fc4d5c7a46f803d6eb2c672efbec4c3401b6982aed4829272dd608dbf7 |
| docs/src/content/docs/architecture/crate-layout.mdx | 967c887b340fc8f142bdca3746bb53363c91035c | sha256:e4e6b6a1fba57bd54305c7d15193a43928fcb62106d46c88842838adf13a74e6 |
| docs/src/content/docs/architecture/target.mdx | a009e7a3e1f50b52808c316442d9a7bec2f81b24 | sha256:61e34439c2248af47c3d309c100a3b0d1116f0df8b9082aa6b67181b3a4dc23b |
| docs/src/content/docs/contributing/build.md | f4fc6d2bfbaaecd23ee7d2fcbc96113949c99c50 | sha256:48dc5d58eaa3460cc53fac45cda1ba1fba979b3cc1694a70e049f37f67425e27 |
| docs/src/content/docs/contributing/review.md | 769f8e04de168d689753d35b6542e7bb3f3a6eb5 | sha256:60a45dc317bb5e39876a598cac0497bc324a43b01db8becebac318ed8dab9ade |
| docs/src/content/docs/contributing/stored-data.md | 1686257dfb383c677fa826eb2cf9ad83dca17e09 | sha256:5db6eda54bb67eab15d861fe8cb2d36d5fb90920cd30b91ab7d0427e21662fac |
| docs/src/content/docs/contributing/workspace.md | b615d02d99fc22eeae64cbf66cb9597ef71eb24d | sha256:5625cf24aa416251832341f4658f7a7b182a4ad86fa298fb0a6f76e437155f82 |
| docs/src/content/docs/decisions/api-access.md | 15bfead1598226071044b399ad7a4f9e9d1118d2 | sha256:f2f3c835ff7fbd040e9ea7f5584ceb8573a6ea33c3b64be11296c338fa001028 |
| docs/src/content/docs/decisions/command-names.md | 773e8580e6a9c3d4e0e40850ed4f1e8b71b9e674 | sha256:9167863e780b2eff0db13e72811af20ed7260bcdb9f880990328de6e50e925a8 |
| docs/src/content/docs/decisions/iroh.md | 52e98fae91889e3b04f3a00d41b4f0d24b9d84a8 | sha256:fceb9cf556dc2ad207892584bbacbbe7c702f07e6f655cc4957221554477fd89 |
| docs/src/content/docs/decisions/mldsa-handshake.md | 4c7dbf17925d4527698054c1d8a6530abffb3b07 | sha256:00a8773fbb0b7d07456d35eebdff9d0faeff9547c96df2e231de69ebd7bb7d62 |
| docs/src/content/docs/decisions/pairing.md | c3bec872f6e221f707e4a3f399ce7a256c4e8b63 | sha256:7c473a59a46414799fea1426396a305b161490884f68b4f729bcf8b6c6f798db |
| docs/src/content/docs/decisions/telemetry.md | 13c601e471cda4d814e04573c1dc82c9497479b5 | sha256:187a033a8ed6120f7290fb1e854c3d172bf0050994dd2593b9fa3d3ab314aa8a |
| docs/src/content/docs/decisions/where-the-server-runs.md | b000c623c6e955afc258bc9a40acf2ecdc1a0fd5 | sha256:b8754eb01ad248d211d5f8e7ae027caab1a514409f0d39f7b89ee8ef4ef3d9ec |
| docs/src/content/docs/glossary.md | bf1d270c9012e5b8f0146c6d052f5b9280b76172 | sha256:2e9dc070713cba591e07ccb2cbfb8eefa04b7dccd93bca708f789e98246b4712 |
| docs/src/content/docs/guides/client.md | 71be8b1ffca9e030459d3c46573279a478230e65 | sha256:09fd25a0994c8bd437ce7c931c57dc203b22b944d4c5a19e461eac7473beca0a |
| docs/src/content/docs/guides/commands.md | 26315342007b3d6ab6226782c3ecc83dbf296973 | sha256:41e5eab1bdc00fb619ffd9c433055d512d35ec438068d813638d71189fd7221c |
| docs/src/content/docs/guides/configuration.md | 753e637c08a9a77cdf5a7b090faeb047ce367bb7 | sha256:6b931e7d08416cc1cfe91ffb1e5216377a25c823cd0043d4ae8abba0cd50b047 |
| docs/src/content/docs/guides/devices.md | b2c3be07df983776dde6ce9147f037bf3edf1419 | sha256:a7b5e1d8bf1778e51397e8449c898263fd6fdd4b73220ce22c5971612f0ff32e |
| docs/src/content/docs/guides/doctor.md | ecc24900d826e229e36b8af3822194ac1e303571 | sha256:1081247ad08ebf5f45ddc9eab81d02ac037b684d103c3947b523c1beeed375e4 |
| docs/src/content/docs/guides/first-run.md | 0c00e9b6def68f6e30521bbca2dddefb7b0a578e | sha256:c297c7eae5301c5bd27125fa33b7d19b4471b48655593a5fc271b775df0992b6 |
| docs/src/content/docs/guides/journal-backup.md | 071406395b80f5c421dc6256e59ce634051d27a6 | sha256:9c19128ecf27d77b11cae6c97413f37867036978cf0204a3906d777709980463 |
| docs/src/content/docs/guides/secrets.md | 30566a646de72849bb062a58bb1fecc6e2852d4a | sha256:6690b1f45e743b79f0f3d65e1fb912b2d4ba87baa34265066e97c62f785927dd |
| docs/src/content/docs/guides/server.md | c45a0550813314d4a9f02df54edab6e60ff55e3d | sha256:79d28f40d6cd9bac9d01c7075ee38b484fc0c0eaae806615f7f5439cf605af59 |
| docs/src/content/docs/guides/telemetry.md | af552e43fc7958c3395ad301ccea76f6bc915ac3 | sha256:9edf047b0e2aa66e37ff9691db3badfa42bd798bf9e0e20cd9449228a9542c9b |
| openspec/changes/device-pairing/.openspec.yaml | f34f53ece10283bdc718d615bd5364ad9d5970c0 |  |
| openspec/changes/device-pairing/clarify.md | 3354bd905e61622c93e9d7f05cd593a84e87e808 |  |
| openspec/changes/device-pairing/design.md | 9e03b209a06396b9b6a63b1066046fe94be2f1e2 |  |
| openspec/changes/device-pairing/explore.md | ded9169e40ae632039db01a1d000b7bc31683620 |  |
| openspec/changes/device-pairing/proposal.md | 774c3896e24d4fc4f7584ca53afa46cfb703bd65 |  |
| openspec/changes/device-pairing/specs/api-access/spec.md | d7f691067bcd6e7b08f74cc77c5bcfa183aa72c8 |  |
| openspec/changes/device-pairing/specs/client-bootstrap/spec.md | f4abd40c54b0c3c0b40d8662e42309a16003c5f5 |  |
| openspec/changes/device-pairing/specs/client-connection/spec.md | b507f120697e10c62aa79da2ad1c38bbd87d27c4 |  |
| openspec/changes/device-pairing/specs/device-pairing/spec.md | 31addf8a862dad70bc418df16fda1b0612a5fe52 |  |
| openspec/changes/device-pairing/specs/server-process/spec.md | a5728c59639fa60c057e3aaa45025c9a4398fbdd |  |
| openspec/changes/device-pairing/specs/telemetry/spec.md | 436369ba7d320a0860199bf5da7ca2dabef8ee8c |  |
| openspec/changes/device-pairing/tasks.md | sha256:80687eaeb2b1b32b949dd39a4a2bdc2b653f429f54834b63120644e607e79d20 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-23)

Verdict approve at head e09504af396ef59c70d3caf8d098eb2082be272b.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
