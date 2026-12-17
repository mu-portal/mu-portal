---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-17T19:53:23+00:00
head: 3c78cd9b87164a9f8edf953ab1a1b055ee4f5777
round: 5
next_id: 71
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
| R-43 | verify | blocker | in-change | Failure::of now names a refused certificate, but each other error of the TLS handshake still falls through to Failure::Connection, with can_retry true. Input: a host that answers the handshake with TLS 1.0. The connection is open and the host answered, and the server itself refuses the version. So this is no lost or refused connection, but the answer says that a later call can work. A host that sends bytes that are no TLS on port 443 gets the same answer. | crates/mu-server/src/images.rs:411 — "if let Some(rustls::Error::InvalidCertificate(_)) = error.downcast_ref() {" | In Failure::of, give a failure with can_retry false for each rustls::Error that is no alert of the host, such as PeerIncompatible and InvalidMessage, and keep Connection for a lost or refused connection. Add a case with a host that sends no TLS to the tests of call.rs. If the owner wants a retry here, name a failed handshake in the list of the requirement and in D2 instead. | regression | scope? beyond-scope 0.83; severity? should-fix 0.80 | unmet-requirement |
| R-63 | verify | blocker | in-change | the requirement 'A picture has a size limit after the decode' is PARTIAL: The code holds, and the tests now prove one decode at a time, also after the first caller went away. The scenarios 'A small file with a huge picture' and 'A picture at the limit' ask for a failure that names the limit. No test fails if the text of Failure::TooManyPixels names no limit or a wrong one (ver-1). One more case in the table of each_failure_says_if_a_later_call_can_work closes this. | review > requirement — "A picture has a size limit after the decode" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-67 | verify | blocker | in-change | the requirement 'A failure says whether a later call can work' is PARTIAL: "For each other failure it SHALL say that a later call cannot work." Input: a host that answers the TLS handshake with TLS 1.0. The connection is neither lost nor refused, the server itself refuses the version, and the answer says that a later call can work (ver-1). The two inputs of the earlier round, a refused certificate and a server with no HTTP client, now give the right answer and have tests. The four scenarios hold and have tests. | review > requirement — "A failure says whether a later call can work" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |
| R-70 | verify | should-fix | in-change | No test holds the text of the failure for a picture of more than 128 MiB after the decode. The tests compare only with Failure::TooManyPixels, and the table of the call has no such case. So the reason can lose '128 MiB', or keep it after a change of DECODED_MAX, with every test green. The scenarios 'A small file with a huge picture' and 'A picture at the limit' ask for a failure that names the limit. | crates/mu-server/src/images/tests.rs:722 — "assert_eq!(fetched(bytes.to_vec()).await, Err(Failure::TooManyPixels));" | Add a case with the PNG of 30000 by 30000 pixels to each_failure_says_if_a_later_call_can_work in crates/mu-server/src/images/tests/call.rs, with the literal text "the picture takes more than 128 MiB after the decode" and can_retry false. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | c17bc9ba461c87a9fdcc6c9e3873d7c0ea975ae1 | 624c2ba6532f5a6569c9a7825747b019be334fc45cf5564c7c7f79bfffd7d078 | b4fba685b78c | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | pass | b821791e2d179c343924e8371f39b8286713320c | 437c94afa64d39c645273884ac2f0fe51a31063c305133385987d7fe67643d27 | fbec7e5eebea | changes-requested | 17 | 0 | 0 | 17 | the cache got a part on the disk after the first pass |
| 3 | plan | check | 52e29398c6fb270b8d4296ceaae31d7bbc9b4b61 | f20269586ee5e1d4fff290a3b29e611a0a94b594ec59bd26671f27a09314b356 | 507bf0961366 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | 99056de67a001cb50b3466271bf80b87c2cedc36 | 9004dc3a58755f023dadce882362dd856e82259bcce88b3e22f29ef78c348219 | 4584a3663984 | changes-requested | 35 | 0 | 1 | 16 |  |
| 5 | implementation | retry | 3c78cd9b87164a9f8edf953ab1a1b055ee4f5777 | bd6835f9b1a982f137504876f8fc90613003cb888ac7bb333999a0f1fabd8846 | 4584a3663984 | changes-requested | 1 | 0 | 3 | 33 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A line has a kind and no part of the theme | MET | crates/mu-model/src/edge.rs:106 — "Image {"; crates/mu-model/src/state/lines.rs:334 — "let owner = owner.world().filter(\|_\| pane.key.owner == Owner::All);"; crates/mu-model/tests/pictures.rs:99 — "[game("look"), image(7, A), image(7, B)]"; crates/mu-model/tests/lines.rs:171 — "(LineKind::Notice(Level::Warning), "unknown command /nosuch")"; crates/mu-model/tests/lines.rs:188 — "assert_eq!((line.text.as_str(), line.runs), ("ab", vec![red]));"; crates/mu-model/tests/lines.rs:208 — "(Some(ARIA), "hi")" |  | 4 |
| Each other change names its parts | MET | crates/mu-model/src/state.rs:611 — "StatePart::Pictures => a.pictures != b.pictures,"; crates/mu-model/tests/pictures.rs:286 — "assert_eq!(rig.changed(), [parts(&[StatePart::Pictures])]);"; crates/mu-model/tests/changes.rs:154 — "[parts(&[StatePart::Worlds, StatePart::Focus])]"; crates/mu-model/tests/changes.rs:162 — "assert_eq!(rig.changed(), [parts(&[StatePart::Pane(rig.main(ARIA))])]);"; crates/mu-model/tests/changes.rs:175 — "assert_eq!(rig.changed(), [parts(&[StatePart::Configuration])]);"; crates/mu-model/tests/changes.rs:192 — "assert_eq!((rig.changed(), rig.alert()), (vec![], warning));" |  | 4 |
| A picture gets an image line under its text line | MET | crates/mu-model/src/server.rs:218 — "self.push_to(key, &owner, LineKind::Image { event: event.seq }, url);"; crates/mu-model/src/server.rs:204 — "let images: Vec<StyledText> = if self.pictures.draws() {"; crates/mu-model/tests/pictures.rs:99 — "[game("look"), image(7, A), image(7, B)]"; crates/mu-model/tests/pictures.rs:107 — "assert_eq!(kinds(&rig, rig.main(ARIA)), [game("look")]);"; crates/mu-model/tests/pictures.rs:116 — "assert_eq!(lines, [want.clone(), want]);"; crates/mu-model/tests/pictures.rs:136 — "(None, vec![game("look"), image(1, A), game("end")])" |  | 4 |
| The core asks for a picture only when the client asks | MET | crates/mu-model/src/core.rs:186 — "state.outbox.effect(Effect::AskPicture { event, url });"; crates/mu-model/src/state/pictures.rs:49 — "} else if self.asked.len() + self.answers.len() >= PLACES {"; crates/mu-model/tests/pictures.rs:159 — "assert_eq!(asked(&rig), Vec::<String>::new());"; crates/mu-model/tests/pictures.rs:167 — "assert_eq!(pictures_of(&rig.take().0), [(7, A.to_owned())]);"; crates/mu-model/tests/pictures.rs:181 — "assert_eq!(asked(&rig), FIVE[..4]);"; crates/mu-model/tests/pictures.rs:196 — "assert_eq!(asked(&rig), ["5"]);" |  | 4 |
| The client takes each answer one time | MET | crates/mu-model/src/state/pictures.rs:70 — "std::mem::take(&mut self.answers)"; crates/mu-model/src/calls.rs:329 — "Ok(Err(failure)) => PictureResult::Failure(PictureFailure {"; crates/mu-model/src/calls.rs:333 — "Err(error) => PictureResult::Failure(PictureFailure {"; crates/mu-model/tests/pictures.rs:218 — "[vec![answer(A, picture())], vec![]]"; crates/mu-cli/tests/images.rs:293 — "PictureResult::Failure(expected)"; crates/mu-cli/tests/images.rs:279 — "PictureResult::Picture(expected)"; crates/mu-model/tests/pictures.rs:268 — "assert_eq!((reason.is_empty(), *can_retry), (false, true));"; crates/mu-model/tests/pictures.rs:279 — "(1, vec![answer(A, picture())])" |  | 5 |
| An event names the pictures of its line | MET | crates/mu-server/src/images.rs:149 — "if event.kind != EventKind::Line \|\| event.source != Source::Game \|\| !is_shown {"; crates/mu-server/src/service.rs:773 — "Some(ImagesMode::Fetch) => images.of_event(event),"; crates/mu-cli/tests/images.rs:110 — "assert_eq!(world.line(&text).await.image_urls, [URL]);"; crates/mu-server/src/images/tests.rs:85 — "assert_eq!(find(line), Vec::<String>::new(), "{line}");" |  | 4 |
| The pictures of one line have a limit | MET | crates/mu-server/src/images.rs:158 — "let start = &visible[..visible.floor_char_boundary(TEXT_MAX)];"; crates/mu-server/src/images.rs:169 — "if found.len() == PER_LINE {"; crates/mu-server/src/images/tests.rs:92 — "assert_eq!(find(&urls.join(" ")), urls[..4]);"; crates/mu-server/src/images/tests.rs:127 — "assert_eq!(find(&line), Vec::<String>::new(), "{rest} {over}");" |  | 4 |
| A client gets a picture by the event that names it | MET | crates/mu-server/src/service.rs:1350 — "let event = page.events.first().filter(\|event\| event.seq == seq);"; crates/mu-server/src/service.rs:1361 — "match self.portal.images(world) {"; crates/mu-server/src/images/tests/call.rs:154 — "assert_eq!(image.content_id, hex::encode(Sha256::digest(&image.png)));"; crates/mu-server/src/images/tests/call.rs:303 — "(ErrorCode::FailedPrecondition, 0)"; crates/mu-cli/tests/images.rs:237 — "("failed_precondition", "alpha/aria: images.mode is \\"off\\"")" |  | 5 |
| The server fetches only on a request of a client | MET | crates/mu-server/src/service.rs:1370 — "let result = match self.images.get(world, request.url).await {"; crates/mu-server/src/images/tests/call.rs:375 — "assert_eq!((named, host.connections()), (vec![url], 1));" |  | 5 |
| A fetch reaches only a public address | MET | crates/mu-server/src/images.rs:136 — ".deny_ip_when(is_reserved);"; crates/mu-server/src/images.rs:228 — ".dns_resolver(Resolver(self.acl.clone()))"; crates/mu-server/src/images.rs:230 — ".no_proxy()"; crates/mu-server/src/images/tests.rs:367 — "assert_eq!(check(host), Err(Failure::Address), "{host}");"; crates/mu-cli/tests/images.rs:226 — "assert!(proxy.accept().is_err(), "the server connected to the proxy");" |  | 5 |
| A redirect follows the rules of the first URL | MET | crates/mu-server/src/images.rs:214 — "if attempt.previous().len() > REDIRECTS_MAX {"; crates/mu-server/src/images.rs:217 — "if !rules.allowed(attempt.url()) {"; crates/mu-server/src/images/tests.rs:413 — "(Err(Failure::Redirects), 0)"; crates/mu-server/src/images/tests/call.rs:258 — ""the host gives too many redirects".to_owned()," |  | 5 |
| A request tells the host little | MET | crates/mu-server/src/images.rs:217 — ".referer(false)"; crates/mu-server/src/images.rs:218 — ".user_agent("mu")"; crates/mu-server/src/images/tests.rs:453 — "let expected = vec![("accept", "*/*"), ("user-agent", "mu")];"; crates/mu-server/src/images/tests.rs:454 — "assert_eq!(names, vec![expected; 3]);" |  | 4 |
| A fetch has a size limit and a time limit | MET | crates/mu-server/src/images.rs:729 — "if file.len() + chunk.len() > BODY_MAX {"; crates/mu-server/src/images.rs:697 — "timeout(FETCH_TIME, async {"; crates/mu-server/src/images/tests.rs:549 — "assert_eq!(widths, [Ok(3), Err(Failure::TooLarge)]);"; crates/mu-server/src/images/tests/call.rs:248 — ""the file is larger than 8 MiB".to_owned(),"; crates/mu-server/src/images/tests/call.rs:355 — "("the fetch took longer than 20 seconds".to_owned(), true)" |  | 5 |
| The content decides the type | MET | crates/mu-server/src/images.rs:677 — ".with_guessed_format()"; crates/mu-server/src/images.rs:636 — "if !status.is_success() {"; crates/mu-server/src/images/tests.rs:663 — "host(\|_\| ready(([(CONTENT_TYPE, "text/html")], png(3, 2)).into_response()));"; crates/mu-server/src/images/tests.rs:675 — "Err(Failure::NotAPicture)"; crates/mu-server/src/images/tests.rs:701 — "(Err(Failure::NotAPicture), Ok(300))" |  | 4 |
| A picture has a size limit after the decode | PARTIAL | crates/mu-server/src/images.rs:766 — "if decoder.total_bytes() > DECODED_MAX {"; crates/mu-server/src/images.rs:744 — "let _place = place;"; crates/mu-server/src/images/tests.rs:832 — "assert_eq!(images.decodes.available_permits(), 0, "{goes_away}");"; crates/mu-server/src/images/tests.rs:722 — "assert_eq!(fetched(bytes.to_vec()).await, Err(Failure::TooManyPixels));" | The code holds, and the tests now prove one decode at a time, also after the first caller went away. The scenarios 'A small file with a huge picture' and 'A picture at the limit' ask for a failure that names the limit. No test fails if the text of Failure::TooManyPixels names no limit or a wrong one (ver-1). One more case in the table of each_failure_says_if_a_later_call_can_work closes this. | 5 |
| The server gives a clean and small picture | MET | crates/mu-server/src/images.rs:692 — "picture = picture.thumbnail(SIDE_MAX, SIDE_MAX);"; crates/mu-server/src/images.rs:695 — "picture.apply_orientation(orientation);"; crates/mu-server/src/images.rs:703 — ".write_to(&mut png, ImageFormat::Png)"; crates/mu-server/src/images/tests.rs:765 — "(960, 480, 960, 480)"; crates/mu-server/src/images/tests.rs:777 — "(200, 400, true, false)"; crates/mu-server/src/images/tests.rs:785 — "assert_eq!(*pixels(&picture).into_rgba8().get_pixel(1, 1), RED);"; crates/mu-server/src/images/tests.rs:884 — "assert_eq!((before, count(&picture.png)), (2, 0));"; crates/mu-server/src/images/tests/call.rs:157 — "assert_eq!((image.width, image.height), (960, 960));" |  | 4 |
| The server keeps a picture in memory and on the disk | MET | crates/mu-server/src/images/store.rs:153 — "unless_busy(mark(conn, url, now_ms))?;"; crates/mu-server/src/images.rs:512 — "Self::Picture { fetched_ms, .. } => now_ms - fetched_ms < AGE_MAX_MS,"; crates/mu-server/src/images/tests.rs:1188 — "(second.unwrap(), cache.host.requests_for("/1.png")),"; crates/mu-server/src/images/tests.rs:1214 — "assert_eq!(requests, [1, 1, 2], "with no restart");"; crates/mu-server/src/images/tests.rs:941 — "assert_eq!(requests, [1, 1, 2]);" |  | 5 |
| The kept pictures have a fixed size | MET | crates/mu-server/src/images.rs:493 — ".eviction_policy(EvictionPolicy::lru())"; crates/mu-server/src/images.rs:550 — "self.in_file(move \|file\| file.used(&url, now_ms)).await;"; crates/mu-server/src/images/store.rs:397 — "ORDER BY content_id = ?1 DESC, used_ms DESC, content_id"; crates/mu-server/src/images/tests.rs:964 — "assert_eq!((holds(9), holds(0), holds(1)), (true, true, false));"; crates/mu-server/src/images/tests.rs:1222 — "(1, vec!["/1.png".to_owned(), "/3.png".to_owned()])"; crates/mu-server/src/images/tests.rs:1240 — "["/1.png", "/3.png", "/4.png"].map(str::to_owned).to_vec()," |  | 4 |
| The file of the pictures is private and can go | MET | crates/mu-server/src/images/store.rs:247 — ".mode(0o600)"; crates/mu-server/src/images/store.rs:191 — "Err(Fault::Bad) if !state.is_replaced => {"; crates/mu-server/src/images/store.rs:202 — "state.is_off = true;"; crates/mu-cli/tests/images.rs:124 — "assert_eq!(files, 0);"; crates/mu-server/src/images/tests.rs:1259 — "assert_eq!((modes.is_empty(), modes), (false, vec![0o600; 3]));"; crates/mu-server/src/images/tests.rs:1272 — "assert_eq!(cache.after_a_fault().await, (true, 1), "damaged pages");"; crates/mu-server/src/images/tests.rs:1296 — "assert_eq!(cache.after_a_fault().await, (true, 1));"; crates/mu-server/src/images/tests.rs:1380 — "(vec![true, true], 1, 1, false)," |  | 4 |
| The fetches of a world have a rate limit | MET | crates/mu-server/src/images.rs:683 — ".check_key(world)"; crates/mu-server/src/images.rs:514 — "!failure.is_refusal() && (0..FAILURE_MS).contains(&(now_ms - at_ms))"; crates/mu-server/src/images/tests.rs:995 — "(vec![(Failure::Limited, true)], 30)"; crates/mu-server/src/images/tests.rs:1009 — "(true, Err(Failure::Limited), 0)" |  | 5 |
| The server runs few fetches at the same time | MET | crates/mu-server/src/images.rs:679 — "let Ok(Ok(_place)) = timeout(PLACE_TIME, self.places.acquire()).await else {"; crates/mu-server/src/images.rs:514 — "!failure.is_refusal() && (0..FAILURE_MS).contains(&(now_ms - at_ms))"; crates/mu-server/src/images/tests.rs:1073 — "assert_eq!((early, fifth.await.is_ok()), (0, true));"; crates/mu-server/src/images/tests.rs:1090 — "(failure, failure.can_retry(), host.connections())," |  | 5 |
| A failure says whether a later call can work | PARTIAL | crates/mu-server/src/images.rs:389 — "Self::Status(status) => status == 429 \|\| (500..600).contains(&status),"; crates/mu-server/src/images.rs:420 — "Self::Connection"; crates/mu-server/src/service.rs:1380 — "can_retry: failure.can_retry(),"; crates/mu-server/src/images/tests/call.rs:264 — "(reason, can_retry),"; crates/mu-server/src/images/tests/call.rs:340 — "(Failure::Address.to_string(), false)" | "For each other failure it SHALL say that a later call cannot work." Input: a host that answers the TLS handshake with TLS 1.0. The connection is neither lost nor refused, the server itself refuses the version, and the answer says that a later call can work (ver-1). The two inputs of the earlier round, a refused certificate and a server with no HTTP client, now give the right answer and have tests. The four scenarios hold and have tests. | 5 |
| An image falls back to its URL | MET | crates/mu-tui/src/pane.rs:634 — "let link = shown.link.as_ref().filter(\|_\| caps.graphics)?;"; crates/mu-tui/src/pane.rs:644 — "Some(format!("{owner}no picture, {reason}: {url}"))"; crates/mu-tui/src/pane.rs:435 — "(link.start, text.len())"; crates/mu-tui/src/window.rs:89 — "let text = clean(&line.text);"; crates/mu-tui/tests/pane.rs:540 — "assert_eq!(rows(&render(&mut pane, 40, 3)), [MAP, "", ""]);"; crates/mu-tui/tests/pane.rs:553 — "["https://x/\\u{FFFD}[2J\\u{FFFD}"]"; crates/mu-tui/tests/pane.rs:568 — "assert_eq!(pane.release().as_deref(), Some(MAP));"; crates/mu-tui/tests/pane.rs:580 — "(vec![MAP.to_owned(), String::new(), String::new()], (2, 5))"; crates/mu-tui/tests/pane.rs:599 — ""no picture, the host answered with the status 404: {MAP}""; crates/mu-tui/tests/pane.rs:727 — "(vec![format!("alpha/aria: {MAP}")], url.clone(), (1, 5), url)" |  | 4 |
| A picture that comes does not move the place of the reader | MET | crates/mu-tui/src/pane.rs:289 — "&& self.pictures.image(&link.url) != pictures.image(&link.url)"; crates/mu-tui/src/pane.rs:291 — "anchor.byte = 0;"; crates/mu-tui/src/pane.rs:506 — "return Some((anchor.line, row_index(&rows, anchor.byte)));"; crates/mu-tui/src/model.rs:610 — "self.panes.set_pictures(self.album.pictures());"; crates/mu-tui/tests/pane.rs:648 — "("10", "\\u{10EEEE}\\u{0312}\\u{0305}")"; crates/mu-tui/tests/pane.rs:676 — "(&["first".to_owned(), MAP.to_owned()][..], "first")"; crates/mu-tui/tests/pane.rs:692 — "(top.as_str(), after[0].as_str(), back.as_str()),"; crates/mu-tui/tests/pane.rs:745 — "assert_eq!((before, pane.copy_text()), (want.clone(), want));" |  | 4 |
| A span and a metric for each fetch of a picture | MET | crates/mu-server/src/images.rs:605 — "let record = Record::start(world);"; crates/mu-server/src/images.rs:376 — "self.span.record("otel.status_code", "ERROR");"; crates/mu-server/src/images.rs:383 — ""monotonic_counter.mu.image.fetches" = 1_u64,"; crates/mu-server/src/images/tests.rs:1443 — "spans[0].contains("image.fetch{mu.world=alpha/aria mu.image.result=\\"ok\\"}"),"; crates/mu-server/src/images/tests.rs:1463 — "spans[0].contains("mu.image.result=\\"blocked\\" otel.status_code=\\"ERROR\\""),"; crates/mu-server/src/images/tests.rs:1477 — "assert_eq!((spans.len(), counts.len()), (1, 1));" |  | 4 |
| No URL of a picture in the telemetry | MET | crates/mu-server/src/images.rs:259 — "tracing::dispatcher::with_default(&tracing::Dispatch::none(), \|\| {"; crates/mu-server/src/images.rs:210 — ".with_custom_certificate_verifier(Arc::new(Silent(roots?)))"; crates/mu-server/src/images.rs:714 — "let mut response = sent.map_err(\|error\| Failure::of(&error))?;"; crates/mu-cli/tests/telemetry.rs:1344 — "assert!(!text.contains(part), "{part}: {text}");"; crates/mu-server/src/images/tests.rs:1580 — "assert!(!logs.text().contains("localhost"), "{}", logs.text());" |  | 5 |
| The client asks for the pictures on the screen | MET | crates/mu-tui/src/run.rs:302 — "if model.wants_pictures() {"; crates/mu-tui/src/run.rs:171 — "if outcome.graphics {"; crates/mu-tui/src/model/album.rs:142 — "if !core.ask_picture(*event, url.clone()) {"; crates/mu-tui/tests/pictures.rs:246 — "assert_eq!((before, rig.asked), (0, vec![A.to_owned()]));"; crates/mu-tui/tests/pictures.rs:271 — "assert_eq!((frames, wants, first.as_slice()), (1, false, &urls[..4]));" |  | 4 |
| The terminal gets a picture before the frame that shows it | MET | crates/mu-tui/src/run.rs:318 — "screen::send_image(out, restore, image, &png)?;"; crates/mu-tui/src/update.rs:234 — "effects.extend(model.take_pictures());"; crates/mu-tui/src/model/album.rs:176 — ".position(\|held\| held.content == picture.content_id);"; crates/mu-tui/tests/pictures.rs:302 — "(comes_before_its_frame(&rig, from), rig.ids()),"; crates/mu-tui/tests/pictures.rs:346 — "assert_eq!((rig.written(b"\\x1b_Ga=T"), rig.ids()), (1, vec![256, 256]));" |  | 4 |
| A picture has a size in cells | MET | crates/mu-tui/src/pictures.rs:34 — "(width.div_ceil(cell_width), height.div_ceil(cell_height))"; crates/mu-tui/src/model/album.rs:89 — "self.cell = cell.unwrap_or(CELL);"; crates/mu-tui/src/pictures.rs:157 — "[(10, 3), (40, 10), (20, 20), (40, 1), (10, 5)]"; crates/mu-tui/tests/screen.rs:40 — "assert_eq!(sizes.map(\|size\| cell_pixels(&size)), [None; 3]);" |  | 4 |
| An error of the terminal shows | MET | crates/mu-tui/src/model/album.rs:265 — "pub(crate) fn refuse(&mut self, id: u32, message: &str) {"; crates/mu-tui/src/model/album.rs:271 — "} else if let Some((_, content)) = deleted.and_then(\|at\| self.deleted.remove(at)) {"; crates/mu-tui/src/model/album.rs:174 — "if let Some((_, reason)) = refused.find(\|(content, _)\| *content == picture.content_id) {"; crates/mu-tui/src/pane.rs:656 — "let (reason, _) = profile.cut(reason, room.max(REASON_MIN), false);"; crates/mu-tui/src/model/late_replies.rs:141 — "if body.chars().count() < GRAPHICS_KEYS {"; crates/mu-tui/tests/pictures.rs:385 — "let row = format!("no picture, the terminal refused it (ENOMEM:no space): {A}");"; crates/mu-tui/tests/pictures.rs:437 — "shown.contains(&format!("x: {A}")),"; crates/mu-tui/tests/pictures.rs:535 — "rig.written(b"\\x1b_Ga=T") - sent" |  | 5 |
| The client asks again only if that can help | MET | crates/mu-tui/src/pictures.rs:123 — "Some(State::Failed { retry_at, .. }) => retry_at.is_some_and(\|at\| now_ms >= at),"; crates/mu-tui/src/pictures.rs:100 — "if numbers().count() > FAILURES_MAX"; crates/mu-tui/tests/pictures.rs:377 — "assert_eq!((early, rig.asked.len()), (1, 2));"; crates/mu-tui/tests/pictures.rs:589 — "assert_eq!(&rig.asked[before..], &[url(0)]);" |  | 4 |
| The terminal holds few pictures | MET | crates/mu-tui/src/model/album.rs:193 — "if self.held.len() >= HELD_MAX {"; crates/mu-tui/src/model/album.rs:236 — ".filter(\|(_, held)\| held.seen < self.frame)"; crates/mu-tui/src/screen.rs:227 — "out.write_all(&kitty::delete(id))?;"; crates/mu-tui/tests/pictures.rs:559 — "(64, true, 0, 65)"; crates/mu-tui/tests/pictures.rs:603 — "assert!(delete.is_some() && delete < screen, "{left:?}");" |  | 4 |
| The images of a world are off by default | MET | crates/mu-core/src/world/layer.rs:269 — "pub mode: Option<ImagesMode>,"; crates/mu-core/src/world/resolve.rs:306 — "mode: Some(defaults.images_mode),"; crates/mu-core/src/world/mod.rs:107 — "images_mode: ImagesMode::Off,"; crates/mu-cli/src/world.rs:616 — ""images.mode" => toml::Value::try_from(world.images).ok()?,"; crates/mu-cli/tests/world_config.rs:1224 — "let line = "mode = \\"off\\" # default";"; crates/mu-cli/tests/world_config.rs:1235 — "("alpha/aria", "mode = \\"fetch\\" # global.toml"),"; crates/mu-cli/tests/world_config.rs:1251 — "&["games/alpha.toml", "images.mode"]," |  | 4 |
| A shared plugin layer cannot turn on the images | MET | crates/mu-core/src/world/check.rs:89 — "("images.mode", images.mode.is_some()),"; crates/mu-core/src/world/check.rs:47 — "if layer.trust == Trust::SharedPlugin"; crates/mu-core/tests/world_config.rs:319 — "plugin_cannot_set("images.mode", fields);" |  | 4 |
| A reload applies the images to an open session | MET | crates/mu-core/src/session.rs:348 — "self.images = *images;"; crates/mu-core/src/world/mod.rs:705 — "\|\| *images != old.images"; crates/mu-server/src/service.rs:772 — "move \|event\| match portal.images(&event.world) {"; crates/mu-server/src/service.rs:1361 — "match self.portal.images(world) {"; crates/mu-cli/tests/images.rs:178 — "(world.line(URL).await.image_urls, world.game.connects())," |  | 4 |
| The tables and arrays of a layer | MET | crates/mu-core/src/world/layer.rs:319 — "images: Option<ImagesFields>,"; crates/mu-core/src/world/layer.rs:295 — "#[serde(deny_unknown_fields)]"; crates/mu-core/src/world/parse.rs:58 — "ConfigError::field(place, path, error.inner().message())"; crates/mu-cli/tests/world_config.rs:526 — "fails_naming(&config.list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:1135 — "fails_naming(&config.list(), &["games/alpha.toml", "keepalive.command"]);"; crates/mu-cli/tests/world_config.rs:485 — "has_line(tls, "enabled = true # global.toml");"; crates/mu-cli/tests/world_config.rs:1600 — "fails_naming(&config.list(), &["games/alpha.toml", "scripts"]);"; crates/mu-cli/tests/world_config.rs:894 — "fails_naming(&with_names(line).list(), &["games/alpha.toml", field]);"; crates/mu-cli/tests/world_config.rs:1450 — "fails_naming(&config.list(), &["games/alpha.toml", "rules: "]);"; crates/mu-cli/tests/world_config.rs:1498 — "fails_naming(&config.list(), &["games/alpha.toml", field]);" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A notice | crates/mu-model/tests/lines.rs: a_notice_has_its_kind | covered | pass | 4 |
| A line with a color of the game | crates/mu-model/tests/lines.rs: a_game_color_is_a_run | covered | pass | 4 |
| A pane of all worlds | crates/mu-model/tests/lines.rs: a_line_names_its_owner | covered | pass | 4 |
| The focus moves | crates/mu-model/tests/changes.rs: a_move_of_the_focus_names_its_parts | covered | pass | 4 |
| A prompt changes | crates/mu-model/tests/changes.rs: a_prompt_names_its_pane | covered | pass | 4 |
| The theme changes | crates/mu-model/tests/changes.rs: a_theme_names_the_configuration | covered | pass | 4 |
| A notice goes after its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 4 |
| A notice shows until its time | crates/mu-model/tests/changes.rs: an_expired_notice_names_the_notices | covered | pass | 4 |
| A picture comes | crates/mu-model/tests/pictures.rs: a_picture_names_its_part | covered | pass | 4 |
| Two pictures | crates/mu-model/tests/pictures.rs: two_pictures_get_two_lines | covered | pass | 4 |
| A client that draws no pictures | crates/mu-model/tests/pictures.rs: a_client_without_pictures_gets_the_text_alone | covered | pass | 4 |
| Two panes | crates/mu-model/tests/pictures.rs: an_image_line_in_two_panes | covered | pass | 4 |
| A line that no pane shows | crates/mu-model/tests/pictures.rs: a_hidden_stream_gets_no_image_line | covered | pass | 4 |
| A load of the journal | crates/mu-model/tests/pictures.rs: a_load_holds_the_image_lines | covered | pass | 4 |
| No request | crates/mu-model/tests/pictures.rs: no_request_makes_no_call | covered | pass | 4 |
| Two requests for one URL | crates/mu-model/tests/pictures.rs: two_requests_make_one_call | covered | pass | 4 |
| Five requests | crates/mu-model/tests/pictures.rs: a_fifth_request_is_refused | covered | pass | 4 |
| A request after an answer | crates/mu-model/tests/pictures.rs: an_answer_frees_a_place | covered | pass | 4 |
| A picture | crates/mu-server/src/images/tests/call.rs: a_call_gives_the_picture | covered | pass | 5 |
| A failure | crates/mu-cli/tests/images.rs: the_core_gives_the_reason_of_the_server | covered | pass | 5 |
| The server is gone | crates/mu-model/tests/pictures.rs: a_lost_server_can_be_asked_again | covered | pass | 5 |
| A snapshot before the client reads the change | crates/mu-model/tests/pictures.rs: a_snapshot_loses_no_answer | covered | pass | 5 |
| A URL in a line | crates/mu-cli/tests/images.rs: an_event_names_its_picture | covered | pass | 4 |
| Punctuation around a URL | crates/mu-server/src/images/tests.rs: punctuation_around_a_url | covered | pass | 4 |
| A color inside a URL | crates/mu-server/src/images/tests.rs: a_color_inside_a_url | covered | pass | 4 |
| URLs that are no pictures | crates/mu-server/src/images/tests.rs: urls_that_are_no_pictures | covered | pass | 4 |
| The setting is off | crates/mu-cli/tests/images.rs: no_picture_with_the_mode_off | covered | pass | 4 |
| A line that the player sent | crates/mu-cli/tests/images.rs: a_sent_line_names_no_picture | covered | pass | 4 |
| A row of the hidden list of players | crates/mu-cli/tests/images.rs: a_row_of_the_hidden_list_names_no_picture | covered | pass | 4 |
| A replay after a change of the setting | crates/mu-cli/tests/images.rs: a_replay_uses_the_setting_of_now | covered | pass | 4 |
| Five URLs | crates/mu-server/src/images/tests.rs: four_pictures_at_most | covered | pass | 4 |
| The same URL two times | crates/mu-server/src/images/tests.rs: one_url_two_times | covered | pass | 4 |
| A long URL | crates/mu-server/src/images/tests.rs: a_long_url | covered | pass | 4 |
| A URL after 8 KiB | crates/mu-server/src/images/tests.rs: a_url_after_8_kib | covered | pass | 4 |
| A URL over the end of the 8 KiB | crates/mu-server/src/images/tests.rs: a_url_over_the_end_of_the_8_kib | covered | pass | 4 |
| The longest URL | crates/mu-server/src/images/tests.rs: the_longest_url | covered | pass | 4 |
| A picture | crates/mu-server/src/images/tests/call.rs: a_call_gives_the_picture | covered | pass | 4 |
| A URL that the event does not name | crates/mu-server/src/images/tests/call.rs: an_unknown_url_is_not_found | covered | pass | 5 |
| An event that the journal does not hold | crates/mu-server/src/images/tests/call.rs: an_unknown_event_is_not_found | covered | pass | 5 |
| An event that the journal dropped | crates/mu-server/src/images/tests/call.rs: an_unknown_event_is_not_found | covered | pass | 5 |
| A URL of a line that names no picture | crates/mu-server/src/images/tests/call.rs: a_url_of_a_sent_line_is_not_found | covered | pass | 5 |
| The setting went off after the event | crates/mu-cli/tests/images.rs: a_call_after_the_mode_went_off | covered | pass | 5 |
| A line with no request | crates/mu-server/src/images/tests/call.rs: a_line_alone_causes_no_fetch | covered | pass | 5 |
| A local address in the URL | crates/mu-cli/tests/images.rs: the_binary_refuses_a_local_address | covered | pass | 5 |
| Each kind of address | crates/mu-server/src/images/tests.rs: each_refused_network | covered | pass | 5 |
| The addresses beside a refused network | crates/mu-server/src/images/tests.rs: each_refused_network | covered | pass | 5 |
| A name with a local address | crates/mu-cli/tests/images.rs: the_binary_refuses_a_local_name_and_uses_no_proxy | covered | pass | 5 |
| A redirect to a local address | crates/mu-server/src/images/tests.rs: a_redirect_to_a_private_address_is_refused | covered | pass | 5 |
| A proxy in the environment | crates/mu-cli/tests/images.rs: the_binary_refuses_a_local_name_and_uses_no_proxy | covered | pass | 5 |
| Three redirects | crates/mu-server/src/images/tests.rs: three_redirects_work | covered | pass | 5 |
| Four redirects | crates/mu-server/src/images/tests.rs: four_redirects_fail | covered | pass | 5 |
| A redirect to http | crates/mu-server/src/images/tests.rs: a_redirect_to_http_is_refused | covered | pass | 5 |
| A redirect to another port | crates/mu-server/src/images/tests.rs: a_redirect_to_another_port_is_refused | covered | pass | 5 |
| A redirect with a user name | crates/mu-server/src/images/tests.rs: a_redirect_with_a_user_name_is_refused | covered | pass | 5 |
| The headers of a request | crates/mu-server/src/images/tests.rs: the_headers_tell_little | covered | pass | 4 |
| A length over the limit | crates/mu-server/src/images/tests/call.rs: each_failure_says_if_a_later_call_can_work | covered | pass | 5 |
| A body with no length | crates/mu-server/src/images/tests.rs: a_body_with_no_end | covered | pass | 5 |
| A slow host | crates/mu-server/src/images/tests.rs: a_slow_host | covered | pass | 5 |
| A wait for the decode | crates/mu-server/src/images/tests.rs: a_fetch_that_waits_for_the_decode_ends_in_time | covered | pass | 5 |
| Slow redirects | crates/mu-server/src/images/tests.rs: slow_redirects_share_one_limit | covered | pass | 5 |
| A body at the limit | crates/mu-server/src/images/tests.rs: a_body_at_the_limit | covered | pass | 5 |
| A false header | crates/mu-server/src/images/tests.rs: a_false_header_does_not_matter | covered | pass | 4 |
| A page in place of a picture | crates/mu-server/src/images/tests.rs: a_page_is_no_picture | covered | pass | 4 |
| A status that is no success | crates/mu-server/src/images/tests.rs: a_status_that_is_no_success | covered | pass | 4 |
| A cut file | crates/mu-server/src/images/tests.rs: a_cut_file_fails_alone | covered | pass | 4 |
| A small file with a huge picture | crates/mu-server/src/images/tests.rs: a_huge_picture_is_not_decoded | partial | pass | 5 |
| Two decodes | crates/mu-server/src/images/tests.rs: one_decode_at_a_time | covered | pass | 5 |
| A picture at the limit | crates/mu-server/src/images/tests.rs: a_picture_at_the_decode_limit | partial | pass | 5 |
| A large picture | crates/mu-server/src/images/tests.rs: a_large_picture_gets_smaller | covered | pass | 4 |
| A picture on its side | crates/mu-server/src/images/tests.rs: the_orientation_turns_the_picture | covered | pass | 4 |
| An animation | crates/mu-server/src/images/tests.rs: an_animation_gives_its_first_frame | covered | pass | 4 |
| The worst case fits one answer | crates/mu-server/src/images/tests/call.rs: the_worst_case_fits_one_answer | covered | pass | 4 |
| Two clients | crates/mu-server/src/images/tests.rs: two_calls_make_one_request | covered | pass | 5 |
| A restart | crates/mu-server/src/images/tests.rs: a_picture_outlives_a_restart | covered | pass | 5 |
| A picture that the memory lost | crates/mu-server/src/images/tests.rs: the_file_gives_what_the_memory_lost | covered | pass | 5 |
| A failure stays | crates/mu-server/src/images/tests.rs: a_failure_stays_ten_minutes | covered | pass | 5 |
| A picture gets old | crates/mu-server/src/images/tests.rs: a_picture_stays_thirty_days | covered | pass | 5 |
| A picture gets old after a restart | crates/mu-server/src/images/tests.rs: a_picture_stays_thirty_days | covered | pass | 5 |
| Nobody asks for an old picture | crates/mu-server/src/images/tests.rs: a_picture_stays_thirty_days | covered | pass | 5 |
| More pictures than the memory holds | crates/mu-server/src/images/tests.rs: the_memory_has_a_limit | covered | pass | 4 |
| More pictures than the file holds | crates/mu-server/src/images/tests.rs: the_longest_unused_picture_goes | covered | pass | 4 |
| One picture at many URLs | crates/mu-server/src/images/tests.rs: one_picture_at_many_urls | covered | pass | 4 |
| No pictures | crates/mu-cli/tests/images.rs: no_pictures_make_no_file | covered | pass | 4 |
| The permissions | crates/mu-server/src/images/tests.rs: the_file_has_private_permissions | covered | pass | 4 |
| A damaged file | crates/mu-server/src/images/tests.rs: a_damaged_file_is_replaced | covered | pass | 4 |
| A damaged page in the file | crates/mu-server/src/images/tests.rs: a_damaged_file_is_replaced | covered | pass | 4 |
| A damaged picture in the file | crates/mu-server/src/images/tests.rs: a_damaged_picture_is_fetched_again | covered | pass | 4 |
| A directory with no write permission | crates/mu-server/src/images/tests.rs: a_file_that_cannot_be_written_stops_no_picture | covered | pass | 4 |
| Many URLs | crates/mu-server/src/images/tests.rs: thirty_fetches_at_once | covered | pass | 5 |
| A few seconds after the limit | crates/mu-server/src/images/tests.rs: one_more_fetch_each_two_seconds | covered | pass | 5 |
| After the limit | crates/mu-server/src/images/tests.rs: the_limit_ends_after_a_minute | covered | pass | 5 |
| Another world | crates/mu-server/src/images/tests.rs: another_world_has_its_own_limit | covered | pass | 5 |
| A kept picture | crates/mu-server/src/images/tests.rs: a_kept_picture_needs_no_fetch | covered | pass | 5 |
| A fifth fetch waits | crates/mu-server/src/images/tests.rs: a_fifth_fetch_waits | covered | pass | 5 |
| A fifth fetch waits too long | crates/mu-server/src/images/tests.rs: a_fifth_fetch_waits_too_long | covered | pass | 5 |
| A busy host | crates/mu-server/src/images/tests/call.rs: each_failure_says_if_a_later_call_can_work | covered | pass | 5 |
| A lost connection | crates/mu-server/src/images/tests/call.rs: each_failure_says_if_a_later_call_can_work | covered | pass | 5 |
| A name with only local addresses | crates/mu-server/src/images/tests/call.rs: a_refused_address_cannot_work_later | covered | pass | 5 |
| A missing picture | crates/mu-server/src/images/tests/call.rs: each_failure_says_if_a_later_call_can_work | covered | pass | 5 |
| No kitty graphics | crates/mu-tui/tests/pane.rs: image_url_fallback | covered | pass | 4 |
| A URL with control characters | crates/mu-tui/tests/pane.rs: url_with_control_characters | covered | pass | 4 |
| The copy of an image | crates/mu-tui/tests/pane.rs: image_copies_its_url | covered | pass | 4 |
| An image that the terminal does not hold yet | crates/mu-tui/tests/pane.rs: a_line_shows_its_url_until_the_picture_comes | covered | pass | 4 |
| An image that failed | crates/mu-tui/tests/pane.rs: a_failed_line_shows_the_reason_first | covered | pass | 4 |
| An image in a pane of all worlds | crates/mu-tui/tests/pane.rs: an_image_line_in_a_pane_of_all_worlds | covered | pass | 4 |
| A pane at the bottom | crates/mu-tui/tests/pane.rs: a_pane_at_the_bottom_stays_there | covered | pass | 4 |
| A scrolled pane | crates/mu-tui/tests/pane.rs: a_scrolled_pane_keeps_its_top_line | covered | pass | 4 |
| The image line is the top line | crates/mu-tui/tests/pane.rs: the_image_line_at_the_top_stays_at_the_top | covered | pass | 4 |
| A selection over an image line | crates/mu-tui/tests/pane.rs: a_selection_keeps_its_copy_text | covered | pass | 4 |
| A fetch | crates/mu-server/src/images/tests.rs: a_fetch_has_a_span_and_a_count | covered | pass | 4 |
| A refused address | crates/mu-server/src/images/tests.rs: a_refused_address_marks_the_span | covered | pass | 4 |
| A kept picture | crates/mu-server/src/images/tests.rs: a_kept_picture_has_no_span | covered | pass | 4 |
| The URL stays out | crates/mu-cli/tests/telemetry.rs: the_url_of_a_picture_stays_out_of_the_telemetry | covered | pass | 5 |
| The URL stays out of an error of the connection | crates/mu-cli/tests/telemetry.rs: the_url_of_a_picture_stays_out_of_the_telemetry | covered | pass | 5 |
| A line on the screen | crates/mu-tui/tests/pictures.rs: a_line_on_the_screen_asks | covered | pass | 4 |
| A line above the screen | crates/mu-tui/tests/pictures.rs: a_line_above_the_screen_does_not_ask | covered | pass | 4 |
| Five pictures on one screen | crates/mu-tui/tests/pictures.rs: five_pictures_on_one_screen | covered | pass | 4 |
| A terminal without the protocol | crates/mu-tui/tests/pictures.rs: a_terminal_without_graphics_asks_nothing | covered | pass | 4 |
| A picture comes | crates/mu-tui/tests/pictures.rs: a_picture_goes_to_the_terminal_before_its_frame | covered | pass | 4 |
| The client lost a change | crates/mu-tui/tests/pictures.rs: a_lost_change_loses_no_picture | covered | pass | 4 |
| One picture at two URLs | crates/mu-tui/tests/pictures.rs: one_picture_at_two_urls_goes_one_time | covered | pass | 4 |
| A small picture | crates/mu-tui/src/pictures.rs: the_size_in_cells | covered | pass | 4 |
| A wide picture | crates/mu-tui/src/pictures.rs: the_size_in_cells | covered | pass | 4 |
| A high picture | crates/mu-tui/src/pictures.rs: the_size_in_cells | covered | pass | 4 |
| A thin picture | crates/mu-tui/src/pictures.rs: the_size_in_cells | covered | pass | 4 |
| No cell size | crates/mu-tui/src/pictures.rs: the_size_in_cells | covered | pass | 4 |
| A refused picture | crates/mu-tui/tests/pictures.rs: an_error_of_the_terminal_shows_the_url | covered | pass | 5 |
| An accepted picture | crates/mu-tui/tests/pictures.rs: an_accepted_picture_stays | covered | pass | 5 |
| Two pictures in a row | crates/mu-tui/tests/pictures.rs: two_pictures_wait_for_two_answers | covered | pass | 5 |
| A key between two answers | crates/mu-tui/tests/pictures.rs: a_key_between_two_answers_is_typed | covered | pass | 5 |
| A long answer | crates/mu-tui/tests/pictures.rs: a_long_answer_of_the_terminal_types_nothing | covered | pass | 5 |
| The refused picture at another URL | crates/mu-tui/tests/pictures.rs: a_refused_picture_is_not_sent_again | covered | pass | 5 |
| An answer for an unknown picture | crates/mu-tui/tests/pictures.rs: an_error_for_an_unknown_picture_does_nothing | covered | pass | 5 |
| A failure that stays | crates/mu-tui/tests/pictures.rs: a_final_failure_is_not_asked_again | covered | pass | 4 |
| A failure that can pass | crates/mu-tui/tests/pictures.rs: a_passing_failure_is_asked_after_a_minute | covered | pass | 4 |
| One more picture | crates/mu-tui/tests/pictures.rs: the_picture_seen_the_longest_time_ago_goes | covered | pass | 4 |
| More than 64 pictures on one screen | crates/mu-tui/tests/pictures.rs: a_65th_picture_on_one_screen_makes_no_loop | covered | pass | 4 |
| Back to a deleted picture | crates/mu-tui/tests/pictures.rs: a_deleted_picture_is_asked_again | covered | pass | 4 |
| The end of the client | crates/mu-tui/tests/pictures.rs: the_end_deletes_each_picture | covered | pass | 4 |
| The default | crates/mu-cli/tests/world_config.rs: images_are_off_by_default | covered | pass | 4 |
| The global layer | crates/mu-cli/tests/world_config.rs: images_come_from_the_global_layer | covered | pass | 4 |
| A bad value | crates/mu-cli/tests/world_config.rs: a_bad_images_mode_names_the_field | covered | pass | 4 |
| A plugin sets the mode | crates/mu-core/tests/world_config.rs: a_shared_plugin_cannot_turn_on_images | covered | pass | 4 |
| The images turn on | crates/mu-cli/tests/images.rs: a_reload_turns_the_images_on | covered | pass | 4 |
| An unknown mode | crates/mu-cli/tests/world_config.rs: unknown_mode | covered | pass | 4 |
| A keepalive command | crates/mu-cli/tests/world_config.rs: a_keepalive_command_is_an_error | covered | pass | 4 |
| A pin from the game and TLS from the global layer | crates/mu-cli/tests/world_config.rs: pin_from_the_game_and_tls_from_the_global_layer | covered | pass | 4 |
| A scripts array in a layer file | crates/mu-cli/tests/world_config.rs: a_scripts_array_in_a_layer_file | covered | pass | 4 |
| A wrong names table | crates/mu-cli/tests/world_config.rs: a_wrong_names_table | covered | pass | 4 |
| An array of rules | crates/mu-cli/tests/world_config.rs: an_array_of_rules | covered | pass | 4 |
| A wrong disable table | crates/mu-cli/tests/world_config.rs: a_wrong_disable_table | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-model -p mu-cli --locked -E 'binary(pictures) + binary(workspace_boundary) + binary(changes)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_failure_gives_its_reason$/)'`
- exit 0: `cargo deny check && cargo nextest run -p mu-cli --test workspace_boundary --locked`
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(images)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/images::/)'`
- exit 0: `cargo nextest run -p mu-cli --test images --locked`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(the_cache_file_follows_xdg) + test(no_pictures_make_no_file)'`
- exit 0: `cargo nextest run -p mu-server -p mu-client --locked`
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo nextest run -p mu-model --locked`
- exit 0: `cargo nextest run -p mu-model -p mu-cli --locked -E 'binary(pictures) + binary(workspace_boundary) + binary(source_rules) + binary(images) + binary(changes)'`
- exit 0: `cargo nextest run -p mu-tui --locked && cargo build -p mu-tui --examples --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `mise run lint:changes`
- exit 0: `mise run check && mise run docs:check`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_notice_has_its_kind$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_game_color_is_a_run$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_line_names_its_owner$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_move_of_the_focus_names_its_parts$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_prompt_names_its_pane$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_theme_names_the_configuration$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)an_expired_notice_names_the_notices$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_picture_names_its_part$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)two_pictures_get_two_lines$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_client_without_pictures_gets_the_text_alone$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)an_image_line_in_two_panes$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_hidden_stream_gets_no_image_line$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_load_holds_the_image_lines$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)no_request_makes_no_call$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)two_requests_make_one_call$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_fifth_request_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)an_answer_frees_a_place$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)an_answer_comes_one_time$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_lost_server_can_be_asked_again$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_snapshot_loses_no_answer$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)an_event_names_its_picture$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)punctuation_around_a_url$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_color_inside_a_url$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)urls_that_are_no_pictures$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)no_picture_with_the_mode_off$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_sent_line_names_no_picture$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_row_of_the_hidden_list_names_no_picture$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_replay_uses_the_setting_of_now$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)four_pictures_at_most$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)one_url_two_times$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_long_url$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_url_after_8_kib$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_url_over_the_end_of_the_8_kib$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_longest_url$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_call_gives_the_picture$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)an_unknown_url_is_not_found$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)an_unknown_event_is_not_found$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_url_of_a_sent_line_is_not_found$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_call_after_the_mode_went_off$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_line_alone_causes_no_fetch$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_binary_refuses_a_local_address$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)each_refused_network$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_binary_refuses_a_local_name_and_uses_no_proxy$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_to_a_private_address_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)three_redirects_work$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)four_redirects_fail$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_to_http_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_to_another_port_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_with_a_user_name_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_headers_tell_little$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_length_over_the_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_body_with_no_end$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_slow_host$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_fetch_that_waits_for_the_decode_ends_in_time$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)slow_redirects_share_one_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_body_at_the_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_false_header_does_not_matter$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_page_is_no_picture$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_status_that_is_no_success$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_cut_file_fails_alone$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_huge_picture_is_not_decoded$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)one_decode_at_a_time$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_picture_at_the_decode_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_large_picture_gets_smaller$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_orientation_turns_the_picture$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)an_animation_gives_its_first_frame$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_worst_case_fits_one_answer$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)two_calls_make_one_request$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_picture_outlives_a_restart$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_file_gives_what_the_memory_lost$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_failure_stays_ten_minutes$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_picture_stays_thirty_days$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_memory_has_a_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_longest_unused_picture_goes$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)one_picture_at_many_urls$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)no_pictures_make_no_file$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_file_has_private_permissions$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_damaged_file_is_replaced$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_damaged_picture_is_fetched_again$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_file_that_cannot_be_written_stops_no_picture$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)thirty_fetches_at_once$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)one_more_fetch_each_two_seconds$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_limit_ends_after_a_minute$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)another_world_has_its_own_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_kept_picture_needs_no_fetch$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_fifth_fetch_waits$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_fifth_fetch_waits_too_long$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)each_failure_says_if_a_later_call_can_work$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_refused_address_cannot_work_later$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)image_url_fallback$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)url_with_control_characters$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)image_copies_its_url$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_line_shows_its_url_until_the_picture_comes$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_failed_line_shows_the_reason_first$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)an_image_line_in_a_pane_of_all_worlds$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_pane_at_the_bottom_stays_there$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_scrolled_pane_keeps_its_top_line$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)the_image_line_at_the_top_stays_at_the_top$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_selection_keeps_its_copy_text$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_fetch_has_a_span_and_a_count$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_refused_address_marks_the_span$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_kept_picture_has_no_span$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_url_of_a_picture_stays_out_of_the_telemetry$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_line_on_the_screen_asks$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_line_above_the_screen_does_not_ask$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)five_pictures_on_one_screen$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_terminal_without_graphics_asks_nothing$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_picture_goes_to_the_terminal_before_its_frame$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_lost_change_loses_no_picture$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)one_picture_at_two_urls_goes_one_time$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)the_size_in_cells$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)an_error_of_the_terminal_shows_the_url$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)an_accepted_picture_stays$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)two_pictures_wait_for_two_answers$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_key_between_two_answers_is_typed$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_long_answer_of_the_terminal_types_nothing$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_refused_picture_is_not_sent_again$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)an_error_for_an_unknown_picture_does_nothing$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_final_failure_is_not_asked_again$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_passing_failure_is_asked_after_a_minute$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)the_picture_seen_the_longest_time_ago_goes$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_65th_picture_on_one_screen_makes_no_loop$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_deleted_picture_is_asked_again$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)the_end_deletes_each_picture$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)images_are_off_by_default$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)images_come_from_the_global_layer$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_bad_images_mode_names_the_field$/)'`
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(/(^|::)a_shared_plugin_cannot_turn_on_images$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_reload_turns_the_images_on$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)unknown_mode$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_keepalive_command_is_an_error$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)pin_from_the_game_and_tls_from_the_global_layer$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_scripts_array_in_a_layer_file$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_wrong_names_table$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)an_array_of_rules$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_wrong_disable_table$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_core_gives_a_picture_of_the_server$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_core_gives_the_reason_of_the_server$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)an_answer_comes_one_time$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_core_gives_the_reason_of_the_server$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_lost_server_can_be_asked_again$/)'`
- exit 0: `cargo nextest run -p mu-model --locked -E 'test(/(^|::)a_snapshot_loses_no_answer$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_call_gives_the_picture$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)an_unknown_url_is_not_found$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)an_unknown_event_is_not_found$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_url_of_a_sent_line_is_not_found$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)a_call_after_the_mode_went_off$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_line_alone_causes_no_fetch$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_binary_refuses_a_local_address$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)each_refused_network$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_binary_refuses_a_local_name_and_uses_no_proxy$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_to_a_private_address_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)three_redirects_work$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)four_redirects_fail$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_to_http_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_to_another_port_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_redirect_with_a_user_name_is_refused$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)each_failure_says_if_a_later_call_can_work$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_body_with_no_end$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_slow_host$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_fetch_that_waits_for_the_decode_ends_in_time$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)slow_redirects_share_one_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_body_at_the_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_huge_picture_is_not_decoded$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)one_decode_at_a_time$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_picture_at_the_decode_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)two_calls_make_one_request$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_picture_outlives_a_restart$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_file_gives_what_the_memory_lost$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_failure_stays_ten_minutes$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_picture_stays_thirty_days$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)thirty_fetches_at_once$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)one_more_fetch_each_two_seconds$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)the_limit_ends_after_a_minute$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)another_world_has_its_own_limit$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_kept_picture_needs_no_fetch$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_fifth_fetch_waits$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_fifth_fetch_waits_too_long$/)'`
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/(^|::)a_refused_address_cannot_work_later$/)'`
- exit 0: `cargo nextest run -p mu-cli --locked -E 'test(/(^|::)the_url_of_a_picture_stays_out_of_the_telemetry$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)an_error_of_the_terminal_shows_the_url$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)an_accepted_picture_stays$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)two_pictures_wait_for_two_answers$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_key_between_two_answers_is_typed$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_long_answer_of_the_terminal_types_nothing$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)a_refused_picture_is_not_sent_again$/)'`
- exit 0: `cargo nextest run -p mu-tui --locked -E 'test(/(^|::)an_error_for_an_unknown_picture_does_nothing$/)'`

## Dropped

None.

## Lens notes

- verify: Rows R-35 and R-57 are gone: the two new tests of crates/mu-cli/tests/images.rs run both Ok arms of picture_of through the driver against the binary, and fail if the reason is lost or can_retry is fixed to true.
- verify: Rows R-37, R-41, R-48 and R-49 are gone: I5 to I8 of design.md name the files that hold the checks and tests that exist, and the Verify command of task 6.2 names binary(source_rules).
- verify: Row R-38 is gone: the table of the decision page has a row for the fetch only on a call and one for the bytes of the host.
- verify: Rows R-40 and R-50 are gone: World::change waits for the line SETTINGS_APPLIED, which the session records in on_replace after apply_open published the new mode.
- verify: Row R-36 is gone: the test now uses an anti-idle line, whose text marks nothing, so a mark by the image line changes unseen to true and fails the test.
- verify: Each read check of tasks.md holds in the document at head.
- verify: The fixed rows that belong to the requirements of this batch are gone at head: R-29, R-39, R-40, R-44, R-50, R-51, R-52, R-53, R-54, R-58, R-59, R-60, R-61, R-62, R-64 and R-65. The defect that R-63 names is gone too, but its requirement stays PARTIAL for another reason (ver-1).
- verify: unlisted-edge: The rules accept each block in 2000::/3 that no registry gave out yet, such as 3ffe::/16, which each_refused_network lists as accepted. D5 takes 2000::/3 as the block with public addresses. I did not check how IANA marks these blocks.
- verify: The rows R-42, R-55 and R-66 are gone at head: Failure::NoClient has can_retry false with a test, and a_fifth_fetch_waits_too_long reads can_retry of Failure::Busy.
- verify: The certificate part of R-43 is gone: Failure::Certificate has can_retry false, and a_certificate_of_another_authority_cannot_work_later covers it through the API. ver-1 is the part of that row that stays.
- verify: This batch did not judge the retry rows that belong to the requirements of the other batches.
- verify: R-45 and R-68 are gone: Silent runs the certificate check of the system under Dispatch::none(). tracing-log 0.2.0 sends a record of the log crate through dispatcher::get_default, so the scoped dispatcher also drops the log::error! line of rustls-platform-verifier.
- verify: The test a_refused_certificate_names_no_host logs with tracing and not with the log crate. Both take the same dispatcher, so the test fails when the wrapper Silent is removed.
- verify: The defects of R-46, R-47, R-56 and R-69 are gone: text_of cuts the reason so that the URL fits, Album keeps the ids of the last 64 deleted pictures, and the test of the long answer asserts the URL.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: The fetches of a world have a rate limit"],"The server SHALL start at most 30 fetches in one minute for each world."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | pap-1: A governor limiter of 30 in a minute lets about 60 fetches start in the first minute, because it allows a burst of 30 and gives one more place each 2 seconds. No governor quota meets both the requirement and its scenario of 30 requests in one second.; ped-1: The planned governor limiter does not hold 'at most 30 fetches in one minute'. A quota of 30 per minute allows a burst of 30 and then gives one more every 2 seconds, so a world can start 59 fetches in the first 60 seconds. The planned tests look only at second 1 and after one minute, so they pass. |
| R-2 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Scenario: A request after an answer"],"**WHEN** one answer comes, the client takes it, and the client asks for the fifth URL"] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | With more than 4 pictures to ask for on one screen, D10 loops without end: a URL that ask_picture refused still needs a request, so each frame queues Msg::Drawn and each Msg::Drawn causes a frame. The loop reads its sources only with an empty queue, so it never takes an answer or a key. |
| R-3 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D10: The terminal client holds the state of each picture"],"The change with `StatePart::Pictures` comes. `update` takes the answers."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | D10 takes the answers when the change with StatePart::Pictures comes, but the client skips a change that a snapshot already includes, and a full queue drops it. The answer then stays in the core and holds one of the 4 places, and D9 names no field of the snapshot that shows it. |
| R-4 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: An image falls back to its URL"],"The copy text of an image line SHALL be the URL in every terminal."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | In a pane of all worlds, the drawn text of a line starts with its owner, and the window keeps neither the kind nor the URL. With the field images gone, the pane cannot look up the URL of an image line there, and the copy text is the owner and the URL. |
| R-5 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Context"],"`Journal::read` gives one event by its number."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | Journal::read does not give one event by its number: for a number that the journal dropped, it gives the oldest kept event. GetImage of D2 then checks the URL against another event, and it can fetch a URL that the named event does not hold. |
| R-6 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: A picture has a size limit after the decode"],"The server SHALL decode at most one picture at a time."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | The requirement says that the server decodes at most one picture at a time, and D6 uses this as the bound of the memory. No scenario and no test of task 4.3 runs two decodes, so a missing semaphore stays green, and 4 fetches can then each take 128 MiB or more. |
| R-7 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: A client gets a picture by the event that names it"],"The server SHALL fetch no URL that the event does not name."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  | severity? blocker 0.68 | D2 checks a call only with `images::find`, which D1 describes as a function of the visible text. The filter on the kind and the streams of the event is a separate sentence with no place. If it sits only in `event_stream`, `GetImage` fetches a URL of a line that the player sent or of a hidden row, which the event does not name. No planned test calls `GetImage` for such an event. |
| R-8 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/journal.rs",205] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | `Journal::read` starts at the larger of the asked number and the first kept event. So a `GetImage` with a number below the first kept event reads the oldest event, possibly of another world, and not nothing. The design says that the read gives one event by its number, and the scenario and the test cover only a number past the last event. |
| R-9 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/telemetry/spec.md","Requirement: No URL of a picture in the telemetry"],"**WHEN** a client calls `GetImage` for it, the fetch fails, and the server gets SIGTERM"] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | The only test of I4 asks for `https://10.77.88.99/...`, which `Acl::validate_url` refuses before a request. So no `reqwest` error exists in the test, and it passes with `without_url()` missing. The path that holds the URL in its error, such as a failed resolve, connect, redirect or read, stays unproven. |
| R-10 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D5: A fetch has one set of rules"],"The rules add `198.18.0.0/15`, the three documentation networks, `2001:db8::/32` and `168.63.129.16/32`, which the crate leaves open on purpose."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | D5 adds five networks because the crate leaves them open, and the test list holds an address of only one of them, `198.18.0.1`. The three documentation networks, `2001:db8::/32` and `168.63.129.16` can be missing from `Rules` with every test green. The IPv6 forms 6to4, Teredo and IPv4-compatible have no case either, though the requirement covers each IPv6 address that holds a private IPv4 address. |
| R-11 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/image-fetch/spec.md","Requirement: A redirect follows the rules of the first URL"],"IF the target of a redirect is not `https`, has a port other than 443, or holds a user name or a password, THEN the server SHALL NOT follow it."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | The rule that a redirect to another port or with a user name is refused has no scenario and no test. The one test of a refused target uses `http`, which `https_only(true)` refuses alone. So the redirect policy can leave out `allowed` and every planned test still passes. |
| R-12 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: An error of the terminal shows"],"No part of the answer SHALL act as a key."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | A terminal answer of more than 256 keys still acts as keys. At key 257 `LateReplies` gives Alt+`_` and that key to the player, and then each later key of the answer goes to the editor. D12 keeps this limit, and task 7.3 keeps the present tests with no change, one of which fixes this behaviour. The limit on the probe was harmless, because the probe caused one fixed answer. |
| R-13 | 1 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: The terminal holds few pictures"],"WHEN such a line is on the screen again, the client SHALL ask for the picture again."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | With more than 64 different pictures on the screen at once, the limit makes an endless loop. The client deletes a picture that the frame shows, its line shows the URL, the next frame asks again, the cache of the server answers with no rate limit, and the client deletes the next one. A game can cause it with tiny pictures of one row: 17 lines with 4 URLs take 85 rows, in one tall pane or two panes side by side. The planned test has only one of the 64 on the screen. |
| R-14 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: An error of the terminal shows"],"The client SHALL NOT send that picture again."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  |  | No scenario or test proves 'The client SHALL NOT send that picture again'. The refusal is by content id, but the map of D10 is by URL and forgets the oldest failure at 512. So a second URL with the same content, or the same URL after its failure went, can bring the refused bytes back, and nothing says where the refused content ids stay. |
| R-15 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D1: The server finds the URLs and names them in the event"],"The module `images::find` works on the visible text, which `mu_config::ansi` gives."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  | severity? suggestion 0.61 | D1 takes the visible text from `mu_config::ansi`, which only has `walk` and a `Sink`. The repo already has `mu_core::rules::plain`. A fresh Sink in `images::find` would repeat it. |
| R-16 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"the player never sees a byte that is no picture. The guide names it."] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  | severity? should-fix 0.72 | The risk of a host in the network of the player with a public address says that the guide names it, but no task or read check puts that into a guide. |
| R-17 | 1 | 2 | suggestion | in-change |  | ["artifact",["tasks.md","8. The pages"],"`docs/src/content/docs/decisions/client-layers.md` where they speak of images"] | resolved | resolved in round 2 from fixed fe9356fea1feff992453f5ea337d574921c44668 | 1 |  | severity? should-fix 0.67 | Task 8.1 changes client-layers.md where it speaks of images, but a search of that page finds no image and no picture. |
| R-18 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Scenario: More pictures than the file holds"],"the dropped one is the picture that nobody used for the longest time"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | A read that the memory answers never reaches the file, and D8 names no step that then moves `used_ms`. So a picture that is used again and again from the memory keeps its old `used_ms`, and the file drops it first. The planned test calls the store directly, so it does not see this. |
| R-19 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: The server keeps a picture in memory and on the disk"],"It SHALL keep a picture for at most 30 days after the fetch, also over a restart."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | pap-2: No decision carries the limit of 30 days. D8 stores `fetched_ms` but never says what happens at 30 days, and it drops rows only for size and count. A picture that nobody asks for again then stays in the file past 30 days, and the scenario tests only a new request.; ped-5: D8 does not say that an entry in memory keeps the time of the fetch. A picture that the memory loads from the file on day 29 can then start a new 30 days there. The scenario asks only after 31 days with no load from the file in between, so a limit that counts from the load passes it. |
| R-20 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: The server keeps a picture in memory and on the disk"],"The server SHALL keep each picture in a file on the disk, and the ones that it used last also in memory."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | D8 names the limit and the weight of the `moka` cache but no eviction policy. The default of `moka` is TinyLFU, which can refuse a new entry that is not popular and keep an older one. So the memory does not hold the pictures used last, and the one unused for the longest time does not go first. |
| R-21 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/terminal-client/spec.md","Requirement: The terminal gets a picture before the frame that shows it"],"the client SHALL send it to the terminal before the first frame with its placeholders"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | D10 lets `Model::sync` take the pictures and says that each caller gives the effects to the loop. `view` also calls `sync` inside the draw while a journal loads, and it returns nothing. If the load ends in that call, the same frame draws the panes with placeholders of a picture that the terminal did not get. |
| R-22 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The fetch"],"Add the tests `the_cache_file_follows_xdg` beside the tests of `default_journal`, and `no_pictures_make_no_file` to `crates/mu-cli/tests/images.rs`."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | No planned test proves that the built server uses the cache file at all. `no_pictures_make_no_file` passes when `mu-cli` never gives the path, gives another one, or the server keeps memory alone, and `the_cache_file_follows_xdg` tests only the path function. The store tests run below the binary. |
| R-23 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: A failure says whether a later call can work"],"a lost or refused connection, a name that does not resolve, and the status 429 or 500 to 599."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | The requirement puts seven causes on the side that can pass, and its scenarios hold only the status 503, a lost connection and the status 404. Task 5.1 names one test for all and no case. So 429, both ends of 500 to 599, a refused connection, the time limit and a name that does not resolve have no stated proof. The resolver also fails for a name whose addresses are all refused, and that one must not say that a later call can work. |
| R-24 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Scenario: More pictures than the file holds"],"**GIVEN** a full file, whose oldest picture was used again a moment ago"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | A use of a picture that the memory answers does not reach the file. D8 reads the memory first and sorts the eviction by `used_ms` of the file, and it does not say that a hit in memory updates `used_ms`. So the picture that the players use the most looks the oldest in the file and goes first, against the scenario whose oldest picture was used a moment ago. The store tests read the store directly, so they stay green. |
| R-25 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: The kept pictures have a fixed size"],"the server SHALL drop the pictures or URLs that nobody used for the longest time first."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  | severity? blocker 0.60 | D8 names no eviction policy for `moka`, and the default is TinyLFU. It refuses a new entry whose frequency is not higher than the one of its victims. So a full memory drops the picture that just came and keeps older ones, against the rule that the longest unused one goes first. A failure can be refused in the same way, and then D2's one request in 10 minutes does not hold. `the_memory_has_a_limit` looks only at the size. |
| R-26 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: The file of the pictures is private and can go"],"IF the file is damaged or has a format that the server does not know, THEN the server SHALL make a new one."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | The file can be damaged in a way that no rule of D8 meets: a good header with a broken page or a cut end. Such a file opens, and a later query fails with a corruption error. D8 replaces the file only for bytes that are no database, another application id or a later format. A corrupt page falls under the fault that turns the file off until the next start, and it comes back at each start. So the disk part is gone for good, though the requirement asks for a new file. |
| R-27 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D10: The terminal client holds the state of each picture"],"While the last frame shows 64 pictures, the client asks for nothing, and it drops an answer that still comes."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | When the 64th picture shows, up to 3 other calls can still run, and the client drops their answers. D10 does not say what the state `asked` of such a URL becomes. If it stays, the line shows its URL for the rest of the run, also after a scroll that leaves it alone on the screen. The scenario of 65 pictures starts with 64 in the terminal and no call under way, so no planned test drops an answer. |
| R-28 | 2 | 4 | should-fix | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: A fetch has a size limit and a time limit"],"IF a fetch needs more than 20 seconds, with each redirect, the read and the decode in that time, THEN the server SHALL stop it and answer with a failure."] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | The 20 seconds have to hold for the redirects, the read and the decode together, and the only test is a host that sends slowly. A timeout of the HTTP client alone passes it. Then the wait for the one place of the decode, and the decode itself, have no limit, and a call can pass the 30 seconds of the client. |
| R-29 | 2 | 5 | blocker | in-change | false-test | ["artifact",["specs/image-fetch/spec.md","Requirement: A picture has a size limit after the decode"],"The server SHALL decode at most one picture at a time."] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  | repeat? R-6 0.73 | D6 says that one decode at a time also holds after a caller went away, because the place goes into the task of the decode. The scenario and `one_decode_at_a_time` run two decodes whose callers stay. A place held in the async function passes that test, and is free again as soon as a caller leaves or the 20 seconds end, while the decode still runs. Then many decodes of 128 MiB can run together. |
| R-30 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/image-fetch/spec.md","Requirement: A picture has a size limit after the decode"],"IF the header of a file names a picture of more than 128 MiB after the decode, THEN the server SHALL NOT decode it"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | No test stands at the limit of 128 MiB. The one test uses 30000 by 30000 pixels, about 27 times the limit. D7 also gives the same number to `Limits::max_alloc`, so a decoder that needs a buffer of its own can refuse a picture that the requirement allows, and a wrong unit or a compare with the number of pixels stays green. |
| R-31 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The local TLS host of the tests: the certificates of `crates/mu-fake-server/src/certificates.rs` and `axum-server`"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | The tests of groups 4 and 5 run in `mu-server` with the certificates of `mu-fake-server` and with `axum-server`. The boundary test lets `mu-server` use neither, and task 1.3 adds neither, so the tests of these tasks break `workspace_boundary`. |
| R-32 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","D8: The cache has a fixed part in memory and a fixed part on the disk"],"if the application id is not `0x6d75696d` (`muim`), or if the format is later than the one that the server knows, the server deletes the file"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | D8 writes a second SQLite file opener (0600 create, application_id check, user_version check, delete on mismatch) beside the one in the journal. The design reuses only the crates, not the open code. |
| R-33 | 2 | 4 | should-fix | in-change | next-change | ["artifact",["review","intent"],"A span and a metric for each fetch of a picture"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | the requirement 'A span and a metric for each fetch of a picture' carries no item of the proposal's What Changes and no part of the goal |
| R-34 | 2 | 4 | should-fix | in-change | next-change | ["artifact",["review","intent"],"No URL of a picture in the telemetry"] | resolved | resolved in round 4 from fixed 0a2b5bf4fbcf2e507f14a78f1bead97d44ce98fe | 2 |  |  | the requirement 'No URL of a picture in the telemetry' carries no item of the proposal's What Changes and no part of the goal |
| R-35 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-model/tests/pictures.rs",216] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  |  | a_failure_gives_its_reason puts a finished PictureFailure into the core and expects the same value back. The code that makes this value from the answer of the server is picture_of, and no test runs its two Ok arms. With can_retry fixed to true there, or with the reason lost, every test still passes, and the client asks for a refused address each minute. |
| R-36 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-model/tests/pictures.rs",146] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  | severity? should-fix 0.67 | an_image_line_marks_nothing cannot fail when an image line marks its world again. The world is unseen already, so the mark changes no value, and the function differs of state.rs drops a marked part whose value is the same. The comment of the test, that a second mark would name the worlds, is wrong. |
| R-37 | 4 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"Test: the source rule in `crates/mu-cli/tests/workspace_boundary.rs`."] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  | severity? should-fix 0.65 | I7 names the source rule in crates/mu-cli/tests/workspace_boundary.rs as its test, and that file holds no such rule. The rule is the test the_interface_of_mu_model_holds_owned_values in crates/mu-cli/tests/source_rules.rs. The filter of the Verify command of task 6.2 also names only workspace_boundary, so that command does not run the rule. |
| R-38 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. The pages"],"which address it refuses, each limit, and what enforces each rule"] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  | severity? should-fix 0.66 | The decision page does not say what enforces each rule. Its table has no row for two rules that the page states: the server fetches only for a call that names a URL of its event, and a client gets no byte of the file of the host. |
| R-39 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/image-fetch/spec.md","Requirement: A fetch reaches only a public address"],"IF an address of the host is private, loopback, link-local, shared, multicast or reserved, THEN the server SHALL NOT connect to it."] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  | severity? should-fix 0.62 | The server accepts an IPv6 address from the blocks that IANA lists as 'Reserved by IETF', such as https://[4000::1]/a.png or https://[200::1]/a.png. Neither the guard crate nor REFUSED_NETWORKS holds 200::/7, 400::/6, 800::/5, 1000::/4, 4000::/3 or 6000::/3 and the blocks above it up to fc00::/7. No public host lives there, but a private overlay can use such a block (Yggdrasil uses 200::/7), and then the server connects into it. |
| R-40 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/images.rs",76] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  |  | World::change waits only for the end of `mu config reload`, but the session task holds the mode that the next step reads. The reload puts Request::Replace into the queue of the session and answers without a wait. Order that fails with correct code: the reload answers, the test opens its stream or calls GetImage, portal.images still gives the old mode, then the session publishes the new one. a_replay_uses_the_setting_of_now then finds no URL. a_call_after_the_mode_went_off gets no error, and the server asks the real example.com. |
| R-41 | 4 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I8: A call fetches only a URL that its own event names. Enforced: `crates/mu-server/src/images.rs`."] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  | severity? should-fix 0.68 | I8 names crates/mu-server/src/images.rs as the place that enforces it, but that file does not. Images::get takes any world and any URL and fetches it. The checks of the number and of the URL live in get_image in crates/mu-server/src/service.rs. |
| R-42 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/images.rs",632] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  | severity? should-fix 0.61 | If the server cannot make its HTTP client, such as on a Linux system with no root certificate, each call gives Failure::Connection, which says that a later call can work. No connection was tried, and the OnceLock keeps the missing client until the server stops, so no later call of this run can work. |
| R-43 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/images.rs",340] |  | regressed from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  | scope? beyond-scope 0.83; severity? should-fix 0.80 | Failure::of turns each error of reqwest that is not one of our own into Failure::Connection, with can_retry true. So a host whose certificate the system does not trust gives "the connection to the host failed" and says that a later call can work. The host accepted the connection and the server refused the certificate, so this is none of the causes that the requirement lists. |
| R-44 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/images/store.rs",151] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  | severity? should-fix 0.75 | Store::get loses a good picture when only the write of its use fails as busy. If another server of the user holds the write lock for more than 1 second, read gives the picture, mark gives Fault::Busy, run gives None, and the server fetches a URL whose picture the file holds. D8 leaves out only the write in this case. |
| R-45 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/images.rs",189] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  | severity? should-fix 0.77 | On Linux, a picture host whose trusted certificate is for another name puts its host name on stderr. The fetch uses the platform verifier, which logs each refused certificate with log::error!, and the rustls text of a wrong name quotes the expected host. try_init sends log records to the subscriber, and the stderr layer passes WARN and above of every target. Dropping the reqwest error text does not stop this line. |
| R-46 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A long answer"],"the line shows its URL and the start of the error, and the editor gets no text"] | resolved | resolved in round 5 from fixed 63e9c348d50c868f89006270912089e10ca33ae5 | 4 |  | severity? should-fix 0.77 | After a long error of the terminal, the image line shows no URL in a pane of 80 columns. The reason comes first and takes up to 104 columns with its fixed words, and the one row is clipped at the right edge. So the row ends inside the error. The scenario 'A long answer' says that the line shows its URL and the start of the error. |
| R-47 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: An error of the terminal shows"],"The client SHALL remember the last 512 refused pictures and SHALL NOT send one of them again."] | resolved | resolved in round 5 from fixed 63e9c348d50c868f89006270912089e10ca33ae5 | 4 |  | severity? should-fix 0.77 | The client forgets a refusal if it deleted the picture before the error came. Order: the client sends picture X, X is off the screen, the 63 other pictures show or come after it, one more picture deletes X, and then the error for X arrives. Album::refuse finds no held picture with that id and returns, so the content id is not remembered. The next frame with the line of X asks for it, and the client sends the refused picture again. |
| R-48 | 4 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I6: The terminal holds at most 64 pictures of one client. Enforced: `crates/mu-tui/src/pictures.rs`."] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  | severity? should-fix 0.80 | I6 names crates/mu-tui/src/pictures.rs as the place that holds the limit of 64 pictures. That file has no such limit: it holds the states by URL and the limit of 512 failures. The check lives in crates/mu-tui/src/model/album.rs. |
| R-49 | 4 | 5 | blocker | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I5: A frame shows placeholders only for a picture that an earlier effect sent. Enforced: `crates/mu-tui/src/pictures.rs`."] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  |  | I5 names crates/mu-tui/src/pictures.rs as the place that keeps placeholders behind the effect that sent the picture. Pictures::show there takes any image with no check. The rule lives in Album::take_picture, which pairs the shown image with Effect::TransmitImage, and in Pending::settle, which writes the effects before the frame. |
| R-50 | 4 | 5 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/images.rs",165] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  |  | The helper `World::change` waits only for the exit of `mu config reload`. The reload puts the new settings into the queue of the session and answers, and the session publishes `images.mode` later, in its own task. `a_replay_uses_the_setting_of_now` and `a_call_after_the_mode_went_off` then read the published mode with nothing that orders them after the session. Order that fails with correct code: the reload queues `Request::Replace` and answers; another worker thread serves the new stream, or the `GetImage` call, and `Portal::images` still gives the old mode; only then the session runs `apply_open` and `publish`. The replayed event then has no URL, and the call gives a result of the fetch in place of `failed_precondition`. |
| R-51 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-server/src/images/tests.rs",500] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | No test holds the text of the failures for the size, the time and the redirects. The tests of the fetch compare the variant, and the tests of the call compare the reason with failure.to_string(), which is the same code. So the reason can lose '8 MiB', '20 seconds' or 'too many redirects', or keep '8 MiB' after a change of BODY_MAX, with every test green. The scenarios ask for a failure that names the limit. |
| R-52 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/images.rs",218] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | The test of a call after the mode went off checks the code and the message, but not that no host gets a request. If get_image checks the mode after images.get, the server asks the host with the mode off, and the test still passes. |
| R-53 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-server/src/images/tests/call.rs",309] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | a_line_alone_causes_no_fetch reads the count of the connections at once after the event comes. A fetch that the server starts in a task when it sends the event still has to look up the name and connect, so the count is still 0 and the test passes with the behavior broken. |
| R-54 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-server/src/images/tests.rs",984] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | The tests of the limit of a world compare only with Failure::Limited. No test reads can_retry of it, so each test still passes if Limited moves to the arm that gives false. The scenarios say that the answer says that a later call can work. |
| R-55 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-server/src/images/tests.rs",1077] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | a_fifth_fetch_waits_too_long compares only with Failure::Busy. No test reads can_retry of it, so each test still passes if Busy gives false. The scenario says that the answer says that a later call can work. |
| R-56 | 4 | 5 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/pictures.rs",436] | resolved | resolved in round 5 from fixed 63e9c348d50c868f89006270912089e10ca33ae5 | 4 |  |  | The test of the long answer compares only the first 68 characters of the row, which end inside the error. It never looks for the URL, though the scenario names it. The test runs at 80 columns, where the URL is not on the screen, and it passes. |
| R-57 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client takes each answer one time"] | resolved | resolved in round 5 from fixed 3365de5d462fe35a74c6c1792ddc6d5c0b923284 | 4 |  |  | the requirement 'The client takes each answer one time' is PARTIAL: The code holds. The scenario 'A failure' has no test that fails without its behavior: a_failure_gives_its_reason expects the value that it put into the core, and no test runs the Ok arms of picture_of, which take the reason and can_retry from the answer of the server. |
| R-58 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A client gets a picture by the event that names it"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'A client gets a picture by the event that names it' is PARTIAL: The code holds. In the scenario 'The setting went off after the event', no test fails if the server asks the host before it refuses the call, so 'no host gets a request' has no proof (ver-5). |
| R-59 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server fetches only on a request of a client"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'The server fetches only on a request of a client' is PARTIAL: The code holds: only get_image calls Images::get. The one test of the scenario reads the count of the connections before a fetch that the event started could connect, so it passes with the behavior broken (ver-6). |
| R-60 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A fetch reaches only a public address"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'A fetch reaches only a public address' is PARTIAL: Each scenario holds and has a test. The sentence 'IF an address of the host is private, loopback, link-local, shared, multicast or reserved, THEN the server SHALL NOT connect to it' does not hold for https://[4000::1]/a.png: IANA lists 4000::/3 as 'Reserved by IETF', and the rules accept it (ver-1). |
| R-61 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A redirect follows the rules of the first URL"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'A redirect follows the rules of the first URL' is PARTIAL: The code holds. In the scenario 'Four redirects', the answer has to say that there are too many redirects, and no test fails if its text says something else (ver-4). |
| R-62 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A fetch has a size limit and a time limit"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'A fetch has a size limit and a time limit' is PARTIAL: The code holds, and the tests prove that the fetch stops at 8 MiB and at 20 seconds. Each scenario also asks for a failure that names the limit, and no test fails if the text of the failure names no limit or a wrong one (ver-4). |
| R-63 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A picture has a size limit after the decode"] |  | regressed from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'A picture has a size limit after the decode' is PARTIAL: The code holds. The scenario "Two decodes" also covers a first client that went away, and one_decode_at_a_time passes there when the place is freed with the caller (ver-1). |
| R-64 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server keeps a picture in memory and on the disk"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'The server keeps a picture in memory and on the disk' is PARTIAL: "While it keeps a picture, it SHALL NOT fetch its URL again." Input: the file holds the picture, the memory does not, and another server of the user holds the write lock for more than 1 second. The read works, but the failed write of the use drops its result, and the host gets a second request (ver-4). Each scenario has a test that proves it. |
| R-65 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The fetches of a world have a rate limit"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'The fetches of a world have a rate limit' is PARTIAL: The code holds. "Many URLs" and "A few seconds after the limit" end with an answer that says that a later call can work, and no test fails if can_retry of Failure::Limited is false (ver-5). |
| R-66 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The server runs few fetches at the same time"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'The server runs few fetches at the same time' is PARTIAL: The code holds. "A fifth fetch waits too long" ends with an answer that says that a later call can work, and no test fails if can_retry of Failure::Busy is false (ver-6). |
| R-67 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A failure says whether a later call can work"] |  | regressed from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'A failure says whether a later call can work' is PARTIAL: "For each other failure it SHALL say that a later call cannot work." Input 1: a server with no root certificate has no HTTP client for its whole run, and its answer says that a later call can work (ver-2). Input 2: a host with a certificate that the system does not trust gets the same answer (ver-3). The four scenarios hold and have tests. |
| R-68 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"No URL of a picture in the telemetry"] | resolved | resolved in round 5 from fixed 0ab962e786beacd13c26bdaa361278d655fdcedd | 4 |  |  | the requirement 'No URL of a picture in the telemetry' is PARTIAL: The sentence says 'No span, attribute, event, metric or log line of the server SHALL hold the URL of a picture, or the host of it.' Input that breaks it: on Linux, a picture URL whose public host sends a trusted certificate for another name. The platform verifier logs 'failed to verify TLS certificate' with 'certificate not valid for name' and the host, and the server writes that line to stderr. Both scenarios hold and have a test, but both fail before the TLS handshake, so no test sees this line. See ver-1. |
| R-69 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An error of the terminal shows"] | resolved | resolved in round 5 from fixed 63e9c348d50c868f89006270912089e10ca33ae5 | 4 |  |  | the requirement 'An error of the terminal shows' is PARTIAL: The spec says 'each image line of that picture SHALL show its URL with the error as the reason'. With an error text of 600 characters in a pane of 80 columns, the row ends inside the error and shows no URL. The test of 'A long answer' does not assert the URL. The spec also says that the client 'SHALL NOT send one of them again': a picture that the client deleted before its error came is sent again. |
| R-70 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-server/src/images/tests.rs",722] |  |  |  |  |  | No test holds the text of the failure for a picture of more than 128 MiB after the decode. The tests compare only with Failure::TooManyPixels, and the table of the call has no such case. So the reason can lose '128 MiB', or keep it after a change of DECODED_MAX, with every test green. The scenarios 'A small file with a huge picture' and 'A picture at the limit' ask for a failure that names the limit. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261217-142013.207.yaml | 173c7bdd84a8eeeed8f9bd13517333c47419cf23 | sha256:b877cf41eb8e4b88102cca878d9db209d82689cbe3ec94f48704ade95a48a4cf |
| Cargo.lock | 37bd51951ca3e93555c326e2ef4a4fbe84fe3a7f | sha256:033a0877ef55e7cad7b7528e11ebc87bc856e0af1a85f13e93375e3ba9d75f14 |
| Cargo.toml | b70a8857b5ae4e7014a825f5d57587783283f5d1 | sha256:630680dd68b4a450075e3fd348dec26f280498028a72a7e608f58d25ce51077e |
| architecture/model.c4 | b2108fe601876c5801bdade6a5b2290f9d73a36e | sha256:e220a9d7542bd680fc063df18ca41e57eeab8fbfb8612a16870db91fa715ba92 |
| architecture/target.c4 | 3e18b8fe71b638f6981881e2c93f267ad164c922 | sha256:b4b75bafae0ff6c516a491d3eafc7327ab62affbd3e7493479496e90369feba6 |
| crates/mu-cli/src/journal.rs | 1e6088465202016eb8435a419e92d4d1787e23f6 | sha256:726f48ae75915d6ac1a35aff25de54e7c44d17f9af23ba37cda70384e2d7ae3e |
| crates/mu-cli/src/server.rs | 4ab0ae68b60efc4d1eca4846a5051eebaf7036d1 | sha256:bce85a39066425aa164c833e2b5dd719c9932ef412b0b9221e20e5af8a85a091 |
| crates/mu-cli/src/world.rs | 715a53398519a5c20c012d5629bb05d0fc3ecb20 | sha256:9d0025828240dc476da1b3d7bc03d99137675b1d779582ba5902e87bb6d6ddf7 |
| crates/mu-cli/tests/client_library.rs | eb4b439fd9f565e94b52ce4d86f79962b4486097 | sha256:2b37b1523e594079efb64f14507651d247582e56988075f938f489e43e7c0d85 |
| crates/mu-cli/tests/images.rs | 84832f5fb925c64359103397099c1c137835d0bc | sha256:bdf8e9ee104a8d571a1f6f1374eb6b04df81e25c49a97095b58672be6cfba4f2 |
| crates/mu-cli/tests/support/mod.rs | 68d0b27c23e0b1a7420ef87fff6875d1628bf18c | sha256:98db3e4dc1e4b9a80bed94462703d9c870a63d21cb64578f1d8ad0b4be94c3a4 |
| crates/mu-cli/tests/telemetry.rs | 44568b65aea90e33d8a62d9050919a87d4514298 | sha256:619e38e9395135d8f989030eb12ef2526b70a9ce9ddca87987d3ac99c5f80598 |
| crates/mu-cli/tests/telemetry_engine.rs | bbe6aa22ada4922125f19153cf665476d63d96d1 | sha256:23b27d74befe05d345dd784dc2b1b32851ccd8f4409e7af794cdae52fd4ecd67 |
| crates/mu-cli/tests/workspace_boundary.rs | 34ba380f28638a3a58a0bdf6fb14044da8a70392 | sha256:68b17da2d7d60851cf23d9b71c1a4d5f8dbf94aa1caf9e9d77da8a1c94ad5b43 |
| crates/mu-cli/tests/world_config.rs | 63827820478ad94d8c3d2d8bbb9430308ddb9ad7 | sha256:62ca926371728fde68e842aee516c5eb9b85c9c2a4cd257696dc945e8adaf7ce |
| crates/mu-client/src/client.rs | 34708d02a42f6420a3006fb2b714e265ceac6e55 | sha256:20b38102b0a425b544d8d9d6c3c75c82dc3a47a7f84d45dcd4fbcae367ddd54f |
| crates/mu-core/src/lib.rs | bae7cb3a4e71670b53a49ebd705ffba0ac0e1540 | sha256:a3bef0e342b1bd2f3a23176ea82b00a3fc33c967002a66539148c68380ed6a6e |
| crates/mu-core/src/portal.rs | 7b60c7150f10fb32f3c856c6a0111e59d6361310 | sha256:a2264000a97d96b48f840df54554f388596460d0a8976e8b27b3c67b096bb366 |
| crates/mu-core/src/session.rs | 76753551896b7c05a1c9f1b1a97c4e33d8a73a21 | sha256:bbdf72f4b4cc0064b832f62e638771924d639fe89952422436f802a8351238dc |
| crates/mu-core/src/world/check.rs | 4d50b1a1298fb79c1142e94556c11d56adac1f6f | sha256:4b91b2d05f4431c115472852cbeac24e0d17d4da466fcd040e55019c6ee9f331 |
| crates/mu-core/src/world/layer.rs | 4544ed9fefffa643c8805ee2a8b6137ba24a52f8 | sha256:1cadfa137e5b4bc853eefb8e8d2bcb9cd6b11ce562cbdb2d219965efdbd7c528 |
| crates/mu-core/src/world/mod.rs | 5038ea3f6243b2c25949ca5076b9e07ae03e7eab | sha256:185cb028f95a07beec24771e5c018dbffa8da06ccd1592f26448334b831f72f5 |
| crates/mu-core/src/world/resolve.rs | 47c76361d39bcf1108a964ed5ab9f3fffa33bd4c | sha256:4e1b738e633df40c301490caa236ef4b0be5472ff357f742843f94338cb30823 |
| crates/mu-core/tests/world_config.rs | 2ff9d09b9b6095360fe53146f11f1be422da9425 | sha256:5e9d9c6839ce83066b55d155cb3dc59cb41c35b6b8d4aa9e0f4e5be17e71cb3c |
| crates/mu-model/src/calls.rs | 2d8b3982e2ebf9e63bf17ba53854c27b4052b449 | sha256:d590e09c59e7cacb6ff3f7ea2f91f2d9c5abedfdfcba6777e48823915ed1db15 |
| crates/mu-model/src/core.rs | 34d61d8de22e1f549e7212dba23bee17d4437b5b | sha256:b49feccc81b4e1d35928aab7402786548c2385b29f5f6abd270ea1d29db0a054 |
| crates/mu-model/src/edge.rs | 91c0f4a841f27173ed21db86305da4bd4adc13d1 | sha256:9d9daee911dc4a1060697b8ccd5f0070bef1687c1fa40d368f0c98432ad29259 |
| crates/mu-model/src/input.rs | 73320eafa078fee46ca028eed3736fda3ee6171b | sha256:04bf7dc23d37f6d01814611f35e041f058278a55b8e1c8cb96c7a6e9d7676879 |
| crates/mu-model/src/lib.rs | 01667877be320f686ef8cfa1a6d910bbf0bd3590 | sha256:34f9269525f7eba857d7477fb8bc7afda34403ad703b58df73aaeb5c9e40f233 |
| crates/mu-model/src/server.rs | 13748281bc59c241d544c29c4a194451bad06773 | sha256:1692225a16fd5a5f95faebcf6f09e1621470633f0721c24bbe645a61aba07551 |
| crates/mu-model/src/state.rs | 94beaf3605399ced58d15643eec72ebecc49f796 | sha256:b35a8764d9bdc05a4eb10d61a27e4a3f2a30b3ec29e5bdfa337f59d095ff0464 |
| crates/mu-model/src/state/pictures.rs | 333bd762774a0d1f3c86fd744034cf5df8f84e17 | sha256:aaf9e8ffaf521a2a13c18000c533100169f3a789f440ebf4f9e815571dc78da8 |
| crates/mu-model/tests/changes.rs | bf8a0670258ea251563b41cbd8ade589a7519e65 | sha256:10bf999409902b101121f2141daddb14b55e4472d8012185032f665df7e2663d |
| crates/mu-model/tests/pictures.rs | 47db5b200362b681740aa5a5b99a6045f08b288e | sha256:24138db5643c1a3825b7d0b537f6a2c46c3f931f9a5402d0008bbc0c984446bc |
| crates/mu-model/tests/support/mod.rs | 8c0642e4d4434d53d977ff0e68d27ba11eb6d546 | sha256:5412ea889269464ce25b8d1a1327c6b1e2febc5844a8e43ef4dcbbc2fbcf18c9 |
| crates/mu-proto/proto/mu/v1/portal.proto | 713cd62d7931c7a63ae864e92c1aed64a8ef19e0 | sha256:77160c4d6449ddb469ea19066f4328c09ef76e71c9e1510b146614b76dd58019 |
| crates/mu-server/Cargo.toml | 39d5d4880262494791a799bc7076e7611b34661d | sha256:2848c2d28eac225210a6f1fc46353f489377f6fbd8aa28976342f8dbd8ae2370 |
| crates/mu-server/src/convert.rs | 7b3328f9206dc51e093d36e7e80cee4776ef9e8b | sha256:d1e29e97bf6b281cde6bed72350bc88cc054e3947d1a3009b76e78fb722d035b |
| crates/mu-server/src/host.rs | c573ae674ed83356c3be93080e919ee03f15fd4a | sha256:c918a192d304827758a4bcac841ade4d987b48713a8a506d334f43291008f6a7 |
| crates/mu-server/src/images.rs | afbd862bc7490b1f00c9a284248b4a5596f25a10 | sha256:48a15a42592376448189d4f57b31062ea6d2d626aa23012ddf2705dde9c098ae |
| crates/mu-server/src/images/store.rs | fc272c60192ae25d612d3bf3302d510cb44a7faa | sha256:1c74b7bcdba7b04efad028e982575e1a84a2e359b2cc0d41c1710ef2a656532f |
| crates/mu-server/src/images/tests.rs | 0a3042bdbd598020d112b0de6f24cce86869dfb3 | sha256:a40cadda8fcf3147a32d5a64ba9fc622b7bafacbed342ab1e11eadf1b633c308 |
| crates/mu-server/src/images/tests/call.rs | 4c0071c98088cb23986055abba3e86061f35bc74 | sha256:39bb2a700404fa17fc337d3ec16fca2f12104aaa0f663b2edfa7c47f9f94dbbd |
| crates/mu-server/src/lib.rs | 68f99aef7089f400bd0333065180cfd02ad7dcb4 | sha256:b2517c6fb7339137dacaf0067adafad638c42f0bc300a212f8c743ff45d9c477 |
| crates/mu-server/src/serve.rs | 45927e2cc9217900befe794932d2902a16044f45 | sha256:dc1c962feaa944fdd1500704d18c9f8681178ae242440136e009b4113bdce596 |
| crates/mu-server/src/service.rs | 4d7f14d04b1f09091956e67fed829a6b43074d47 | sha256:f6ea9105113700c592a43252f4a93fb0a5aa31feaf44515ced5b55b6e9711972 |
| crates/mu-tui/examples/image-pane.rs | 564332ed1617854d45ff992092950eb6b9910f95 | sha256:9157a1b44974c55204d6a4b08923ad20d1035f5b35d153af36045427fefecb71 |
| crates/mu-tui/src/kitty.rs | a6d45c9ed539b89051cf5bc12996be1489c5abb6 | sha256:2741654c741415a0d9824b0dc29fcdf4ff7756eeb88507ca93f63ba66fe3190f |
| crates/mu-tui/src/lib.rs | 2d189752b3cd830d9c4e586dc22ce76ec2e95f17 | sha256:801ef14d98a1239899dd8e1162741148c17d675a70d12879e25e1250e7840056 |
| crates/mu-tui/src/model.rs | e6c178168ae0ba98ec9bdce4a7d51f9fa99d1d3e | sha256:10d4a221548b1b451fa79765de98f74171bb31f4419aa201f016d6b4159a7009 |
| crates/mu-tui/src/model/album.rs | f5880853e82dafd5bf75214e14d5e451dc76e352 | sha256:c84755346fe1aa65daa34b0f356b6a9a2fd1481df6d4d46c5539c60c782a5649 |
| crates/mu-tui/src/model/late_replies.rs | 3120e47197b7a1a19e92478054e9b127e7de7829 | sha256:49fd22b754d6d61b6b2e690c97ca91fc21ce1a723a3ca9640cf42e6fe9417529 |
| crates/mu-tui/src/model/panes.rs | d6eb5d89c6cb0391b20ddf2d4942a16e13f9d70e | sha256:dfba8ce512418795b9d2ee0e0a07ebbf578e6ac622399e8bd8d89cfa328a2364 |
| crates/mu-tui/src/model/tests.rs | 2246f9dbee5bb728159578069d4eb32278d15af3 | sha256:a462c076fe8973bc043d07e1acba66ccf8618d37930a19363d5a3de4732f413b |
| crates/mu-tui/src/pane.rs | f7b27bcf38b33b561cef0370011439f2811240c2 | sha256:0404f2d15704a46db27c57aa163554a274fd1558fe5b738773a549023a11f016 |
| crates/mu-tui/src/pictures.rs | 0138152aa119dd78cbc590695ef8be20f2e3c78d | sha256:48d3928e74e1b0d9ef895e111752667626a8afdfb74fac33bcad4d5a9b16e880 |
| crates/mu-tui/src/probe.rs | ee1c20625efea0853d282fed0e2f2f2937a15f40 | sha256:b03c45e946c083c199b0bd2afc54f8a83fb69e9b945298aac7eda1dc380652e2 |
| crates/mu-tui/src/run.rs | f868b2d698ed0ef5dda1cee5c5fd2c2615f077a6 | sha256:b5f77d1147f44e1b34a6cf6555a56d5d45b15d8abae6f0e58e0dd780318d4889 |
| crates/mu-tui/src/screen.rs | 28ebffd54a97d3da1ab050427080fad9a6f14451 | sha256:6febaf4fdb2fd1361cccffe6922ff3e27eef4214fec33909f7af3bf11f43503e |
| crates/mu-tui/src/update.rs | ff42a3fa4b4f21fc6d25d6240fe784d11aa8f79d | sha256:c477e300923387ba255faa9717a19e46a69c887f7de7583f726848e052f70d19 |
| crates/mu-tui/src/view.rs | ced3d808c9987b949fd16da4e2e49b420dc20304 | sha256:e5709de7e4209e70d429f62ae356aa203603330892229fca743c6e7f1b8522d0 |
| crates/mu-tui/src/window.rs | 9c72c74a29fd2d2cef684a70be632e320c339d23 | sha256:805c3dfcee5031f869ebf4ae386d3c31ab5a51496cc08bb299aae11a1463bed4 |
| crates/mu-tui/tests/kitty.rs | 5b430ace747975078dbd285730813f0dfdf3e985 | sha256:69245c2d0db18030ccc9a6a4cf8f7aa82e8b09bbb9a55f6405776e1a10be2789 |
| crates/mu-tui/tests/pane.rs | 3a2b6f9336d59aaeecaf242380c06c66547591aa | sha256:a8584a79bba5e8887ebdeacd6bea0bfde1ce942ca551bfbec37cbec67db8e111 |
| crates/mu-tui/tests/pictures.rs | b0214006a8d8cad2ad9dac06ce4983d390cf011c | sha256:b5c3697f05d8760817bc61dee970aa1e804a9802b80bc34034887b1a13b6b3a8 |
| crates/mu-tui/tests/support/client.rs | 656409d381fbd9a11d5d0751388467b79c87b879 | sha256:e952b88d17a7843aabfb71d5dbcef6c77d5399917fe05f4175ce3234d0f669b0 |
| deny.toml | 03ff2cae815f210ce4c8b01712429f830cea8c15 | sha256:6645515e0bd9685586728520ed2c4055137fe19c0256ef8159ab010d3856d4ab |
| docs/src/assets/diagrams/target-state.dark.svg | c7b3b00f5958d1e542551699e95b5f29bc3df357 | sha256:9bde7c76be39911b3ec499936482cb87920787c8b184237fa591a3dd748baf0f |
| docs/src/assets/diagrams/target-state.json | 361d27f435ce953359152c450d96402da09ebe5f | sha256:b268b5e430f31db01ba4f43d5ee49c5432d528064f4aa74027f89690b41492d6 |
| docs/src/assets/diagrams/target-state.light.svg | 8b63d4b22c83b3d16288c655286cf63d2ec9e402 | sha256:9bde7c76be39911b3ec499936482cb87920787c8b184237fa591a3dd748baf0f |
| docs/src/content/docs/architecture/server-and-clients.mdx | 5c42678c00bb0784b3797255338a1eb99f3bec2a | sha256:d0df506b56dc65a97db39e7722b7940c830619f95b426eeeff81c364a14fe10a |
| docs/src/content/docs/architecture/target.mdx | a7664547740a809ab620ea338a1ffbb840e7fd12 | sha256:c60ae0d4b9057cc7ae59b813ca26cdd0b1a485b19f7f0e955151fd03e02a292a |
| docs/src/content/docs/contributing/stored-data.md | d1832ee3818167ac7c0135fab44e2354bd751c8a | sha256:586652b8ac43301b8a45ab137de04a2e77de18811fb31dec5927b431d0e1b0b5 |
| docs/src/content/docs/decisions/inline-images.md | bc522823cde5ef92de10fc9c827369ce19d46019 | sha256:99010da5f78a4e3144f071ff6d4b6752f48c487e5cd886a267a6c6807fac2bf4 |
| docs/src/content/docs/decisions/output-pane.md | f2abe77c83eadbd26739aeea66c89bfa61ab3205 | sha256:61fe4b2f1ec17119ba55d70e1bba6a8b081db1fee5aad3381193a8dfe9d759bd |
| docs/src/content/docs/decisions/telemetry.md | cc43d25e97512eb6255e4329c3216dda279d19e2 | sha256:2de665592c3f8cde463502857f0592f51a1dab8cdc68870149d773b7e9dfca2f |
| docs/src/content/docs/guides/client.md | 568f37b5c696a1cd6554a34149a297a73e2a18ed | sha256:00e06bd10d279272c61f13a81aaf5abc759b23522f284f30666144fe5eb8f777 |
| docs/src/content/docs/guides/configuration.md | 0efee5d87149bf0d1ac3a9581fa94b30d66af19e | sha256:3dc2be580daa42906e9fa9dbb534697e94c9f57018ff32075e4410072f81affe |
| docs/src/content/docs/guides/server.md | 151d2e4f561739b78cca0145e9b483bf4b31af3a | sha256:7116c106309c3600d4aa3b7a73d5bfdfb5bb340a2d6bc1120360a555f9ef052d |
| openspec/changes/inline-images/.openspec.yaml | bc50a867cc42c92bb01b3c41dd6838627860d479 |  |
| openspec/changes/inline-images/clarify.md | 48f8504aae5355677fc314c90116974b13cca282 |  |
| openspec/changes/inline-images/design.md | 2511099a3e940376c0e11947e7818d1713f14f18 |  |
| openspec/changes/inline-images/proposal.md | 913d72da0faee23f743549eff660fabef4f24a72 |  |
| openspec/changes/inline-images/specs/client-model/spec.md | b21aeff95e17cb109073a78a897b43c7bacbaa2a |  |
| openspec/changes/inline-images/specs/image-fetch/spec.md | b8faf3ff321c1580397bfce5ae005b8be3d3cf23 |  |
| openspec/changes/inline-images/specs/output-pane/spec.md | 3f76d0a6eca936a847a30592b98cb38706259c58 |  |
| openspec/changes/inline-images/specs/telemetry/spec.md | 8aa6421db83386f28a078f0c619ca52a30d6e0e0 |  |
| openspec/changes/inline-images/specs/terminal-client/spec.md | 03d1195b400246f795d6ab69cced5345333f4176 |  |
| openspec/changes/inline-images/specs/world-config/spec.md | e5c48aed5de24d260dcf68f9a779b9ddf7f0cb21 |  |
| openspec/changes/inline-images/tasks.md | sha256:4a7b36d0ab17b27d0cedee53c896c2fff85e04f3b192b74b0469ae39f542b3d0 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-17)

Verdict approve at head 52e29398c6fb270b8d4296ceaae31d7bbc9b4b61.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
