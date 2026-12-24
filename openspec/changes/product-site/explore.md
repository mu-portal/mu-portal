---
name: product-site
mode: full
status: adopted
recall: done
---
# Exploration: product-site

## Problem

Question: What must the public site of mu-portal be, so that a player of MU* games who lands on it wants to try `mu`, and gets from the install to the first game?

Why: The project has no public site. A person who hears of mu-portal finds only the repository. The owner wants "a great site", not only published documentation (owner, 2026-12-23). The visitors are players of MUSH, MUX, AresMUSH and Evennia games who use TinyFugue, MUSHclient, BeipMU, Mudlet or a web client today. Contributors are the second group.

If nothing is done: The documentation builds in CI and nobody reads it. The landing page stays a status report with no pitch and no picture, and no page says how to get the binary.

- K1: One site holds the product page and the documentation. A second site is out of scope unless the exploration finds a strong reason and the owner agrees.
- K2: The site says nothing that the product does not do today, unless the text marks it as planned.
- K3: A page under `docs/` names no GitHub issue, discussion, project or commit (engram rule xd1vy27jtn).
- K4: Prose under `docs/` follows simple-english and the voice of the brand: a player who writes for players, no marketing words, state the fact (`contributing/brand.md`).
- K5: Only the colors of `docs/brand/src/palette.json` and the exported brand files (`contributing/brand.md`).
- K6: Reuse an open source tool before writing one (engram rule 5rk42v8qs1). This binds the picture tooling.
- K7: The release process belongs to the change `release-tooling`. The install page waits on it. This exploration does not plan releases.
- K8: This exploration publishes nothing, registers nothing and changes no setting. The owner decides: the direction of the landing page, the host and the domain, public before binaries or not, the pictures, and the shape of the work.

## Parts

- The landing page: the pitch, the pictures, the status.
- The path of a new user: install, first run, one real world, then the client guide.
- The site structure: how Guides, Decisions, Architecture and Contributing stay apart from that path.
- The pictures: which ones, the tool that makes them from a script, and where the files live.
- The host, the domain and the publish workflow.
- The parts around it: social cards, search, a comparison page, a page for each kind of game, a changelog page.
- The shape of the work: one OpenSpec change, several, or documentation work with a decision page.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The site is a Starlight site under `docs/`. `mise run docs:check` builds it. No workflow publishes it. | `docs/astro.config.mjs`, `mise.toml` task `docs:check`, `ls .github/workflows` |
| F2 | GitHub Pages is off, and the repository has no homepage URL and no topics. | `gh api repos/mu-portal/mu-portal --jq '{homepage,has_pages,topics}'` on 2026-12-23 |
| F3 | The repository has no release on GitHub. The release tooling (dist) is merged. The decision page says that the binaries have no signature yet, and that the project publishes test versions only. | `gh release list` (empty) on 2026-12-23; `docs/src/content/docs/decisions/releases.md` |
| F4 | The landing page uses the splash template with the brand hero and one action. Its text is a status report. It says "a laptop, a phone and a tablet" with no planned mark, and no phone or tablet client exists. | `docs/src/content/docs/index.md`; `architecture/target.mdx` |
| F5 | The Astro configuration sets no `site` and no `base`. The meta tag `og:image` holds the root path `/social.png`, which is no absolute URL. The site has no sitemap. | `docs/astro.config.mjs` |
| F6 | The built `mu` of this branch is version 0.2.0. Its verbs are client, config, device, join, journal, layout, leave, doctor, migrate, pair, secret, server, version and world. | `target/debug/mu --help`, `mu --version` in this worktree on 2026-12-23 |
| F7 | True today: you quit the client and the worlds stay connected on the server; the client attaches again and shows the lines that came in between. | recording `evening.tape` in the scratchpad of this session, frames 3 to 5; `guides/first-run.md` row Ctrl+C |
| F8 | True today: the built-in rules `mux-page` and `mux-channel` give pages and channel lines streams of their own, and a layout shows them in panes of their own. | the same recording with the layout `evening`; `guides/configuration.md` part "The line rules of the built-in types"; `guides/layouts.md` part "An output for each channel" |
| F9 | True today: the journal keeps every line on disk, and Ctrl+F finds a line in it. | the same recording, frame 6; `guides/first-run.md` row Ctrl+F |
| F10 | True today: a second machine pairs with `mu pair` and `mu join`, a link and six digits, with no open port and no VPN. | `guides/devices.md` |
| F11 | True today: no password is a value in a file. The stores are an environment variable, the macOS Keychain and 1Password. Linux has no default store. | `guides/secrets.md`, `guides/configuration.md` |
| F12 | True today: `mu world import beipmu` adds the worlds of BeipMU. An import of triggers and an import from TinyFugue are planned. | `guides/configuration.md` part "Import the worlds of BeipMU"; `decisions/importers.md` |
| F13 | Not there today: highlights, gags, aliases and triggers of the player; a build for Windows; a form in the client that adds a world; a native Mac, iPad or iPhone app. Lua has input and idle hooks only. | report of the pitch agent of this session, from `guides/`, `openspec/specs/lua-scripts`, `decisions/releases.md`, `architecture/target.mdx` |
| F14 | A laptop that sleeps drops the game if the server runs on that laptop. The claim "close the laptop" is true only with the server on another machine. | `decisions/where-the-server-runs.md`; `guides/configuration.md` part reconnect |
| F15 | A new user today needs mise and the Rust toolchain: `mise install`, `mise run build`, then `target/local/mu`. The guide "First run" uses a hidden test flag and fake worlds. The step to a real world, `mu world add`, is far down the configuration guide. | `guides/first-run.md`; `guides/configuration.md` part "Add and remove a world" |
| F16 | Starlight gives: the splash template, the `hero` frontmatter (title, tagline, an image as a file, a light and dark pair or raw HTML, actions), the components Card, CardGrid, LinkCard, Badge, Tabs and Steps, a custom page with `StarlightPage` under `src/pages/`, component overrides that can act on the home page alone, a `banner`, and the Pagefind search, which indexes custom pages too and does not run in the dev server. | Context7 `/withastro/starlight` (frontmatter reference, guides pages and overriding-components, configuration reference `pagefind`, `Search.astro`) on 2026-12-23 |
| F17 | VHS 2.0.1 drives the real client from a tape file and writes PNG stills, WebM and MP4 from one script. A hero recording of 16 seconds is about 0.5 MB. VHS has no key name for Alt with an arrow or a digit. | `vhs --version`; `hero.tape` and `evening.tape` in the scratchpad of this session |
| F18 | The fake worlds of `--fake-world` only echo. A good picture needs a game that plays a scene. A script of about 90 lines of Python does this over TCP, with made-up names. | `game.py` in the scratchpad of this session |
| F19 | Of the sites of MU* clients that the survey opened, none says that the connection stays when the client closes. Most show no current date and no picture. Mudlet has a new site and sells MUD features. | report of the site survey agent of this session, pages opened 2026-12-23 |
| F20 | Free to register on 2026-12-23, at cost at Cloudflare Registrar: mu-portal.org (8.50 USD, then 11.20 a year), mu-portal.dev (8.20, then 12.20), mu-portal.app, mu-portal.net. Taken: mu-portal.com (registered 2026-06-28, no site), muportal.com, getmu.dev. A lookup can be stale. | report of the host agent of this session: `cf registrar registrations check`, RDAP, whois |
| F21 | GitHub Pages costs nothing, needs no secret, and has no preview for a pull request, no headers and no analytics. Its project address is `mu-portal.github.io/mu-portal/`, which needs a `base` and breaks the root paths of F5. Cloudflare Workers static assets cost nothing, give previews, headers, redirects and Web Analytics, need the domain as a Cloudflare zone, and answer a Range request with the whole file, which affects video in Safari. | report of the host agent of this session, with docs.github.com, developers.cloudflare.com and docs.astro.build pages opened 2026-12-23 |
| F23 | A production build of the site with the three mockup pages passes. Pagefind indexes 72 pages. The sitemap integration skips its work, because the configuration has no `site`. | `pnpm build` in `docs/` of this worktree on 2026-12-23 |
| F24 | The stock splash hero with no picture leaves the first screen almost empty, so a recording below it falls under the fold. A few lines of CSS on the home page correct this. The three mockups use only the splash template, the `hero` and `banner` frontmatter, the built-in components and four small components of their own. | screenshots `a-fold.png` before and after `Tight.astro`, in the scratchpad of this session |
| F22 | The issue 258 has the label `kind:docs`, the milestone Phase 2 and the status Parked. | `gh issue view 258 --json labels,milestone,projectItems` |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The players who can use mu today play on macOS or Linux, many of them with TinyFugue, Atlantis or Potato. Players on Windows with BeipMU or MUSHclient cannot run mu. | A landing page that speaks to Windows players sends most visitors to a dead end. | tested | F13; `decisions/releases.md` lists the three platforms |  none: a fact of the repository |
| A2 | The claim "close the client and stay in the game" is the one that no other MU* client site makes. | The headline of direction A is not special. | tested | F19: the survey opened the sites of nine clients on 2026-12-23. It did not read each manual. | none: a survey result, not a decision |
| A3 | A scripted fixture game with made-up names is an honest source for the pictures. | The pictures need a real game, with players who agree. | accepted | the owner chose "Tapes and a made-up game" on 2026-12-23 (C4) | none: C4 is no hard choice |
| A4 | A Mac that can run the picture task is at hand when a tape or the look of the client changes. | The pictures go stale until somebody tests the render on Linux. | accepted | C11: the owner chose the task on a Mac. macOS is tested (F17). A render on Linux is not tested, and no part of the work depends on it | none: C11 is no hard choice |
| A5 | The address of the site stays the same after the first public day. | Each link, the search index and each social card break, or need redirects. | accepted | C9: a domain of the project keeps each URL through a change of host. The owner chose the domain on 2026-12-23 | none: the decision page for the host and the address will hold it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which direction does the landing page take? | A is the landing page: one claim, "Close the client. Stay in the room.", with the recording in the first screen. B becomes a tour page later. The tabs of C become later pages "Coming from", first for TinyFugue, Atlantis and Potato. The owner chose this on 2026-12-23 | operator | no | yes | yes |
| C2 | Which host? | GitHub Pages, with the DNS of the domain at Cloudflare. The owner chose this on 2026-12-23. The owner turns it on, and not an agent | operator | yes | yes | yes |
| C9 | Which address? | The domain `mu-portal.org`. The owner said ".org" on 2026-12-23, after he compared it with `.app` and `.dev`. Nobody has registered it yet, and this exploration does not | operator | yes | yes | yes |
| C3 | Does the site go public before the project publishes binaries? | Yes, with the honest install text "build it from the source", and no announcement before a signed release exists. The owner chose this on 2026-12-23 | operator | no | yes | yes |
| C4 | Which pictures, and how do they stay current? | One recording and about four stills, from VHS tapes and a fixture game with made-up names in the repository. The picture files are committed, and one task makes them again. The owner chose this on 2026-12-23 | operator | no | yes | yes |
| C5 | Is the work one OpenSpec change, several, or documentation work with a decision page? | Documentation work under the issue 258, with no OpenSpec change. Four pull requests, each with a sub-issue: 1 publish (the decision page, the workflow, the site address, the sitemap, the social card), 2 the picture tapes and the fixture game, 3 the landing page, the install page and the start path, 4 the later pages. The owner chose this on 2026-12-23 | operator | no | no | yes |
| C6 | Do the pictures use a terminal palette in the brand colors, or the default look of a terminal? | A palette in the brand colors. The theme of the client itself stays its default. The owner chose this with C4 on 2026-12-23 | operator | no | yes | yes |
| C7 | Does the landing page name PennMUSH and RhostMUSH? | The mockups name only TinyMUX, AresMUSH and Evennia, because CI logs in to those three and to no other | agent | no | yes | yes |
| C10 | Which pages must exist before the first public day? | All of these, besides the landing page, the install page and the start path: a changelog page, a page for each kind of game, the tour page of mockup B, and the comparison with the pages "Coming from". The owner chose all four on 2026-12-23 | operator | no | yes | yes |
| C11 | Who makes the picture files from the tapes? | A person runs one mise task on a Mac and commits the files with the change. CI on Linux can come later, after a test. The owner chose this on 2026-12-23 | operator | no | yes | yes |
| C12 | How does the sidebar keep the path of a new player apart from the project sections? | A group "Start here" on top (Install, First run, Your first world, The client), then Guides and the reference pages. Decisions, Architecture and Contributing stay in the same sidebar below, closed by default. Only what Starlight has. The owner chose this on 2026-12-23 | operator | no | yes | yes |
| C13 | Does the site get a page of recordings for the big features? | Yes, and it is the tour page of C10: one page "Tour" with four parts in the order of an evening, each with one recording: stay connected, the panes and arrange mode, pairing, several devices. The owner named the four and agreed on 2026-12-23 | operator | no | yes | yes |
| C14 | Does the site say what comes next? | Yes. A part on the future names a Mac app, an iPad app and an iPhone app as coming, each marked as planned and with no date. The owner asked for it on 2026-12-23 | operator | no | yes | yes |
| C15 | Does the skill brag-slim make pictures or recordings of the site? | The owner agreed on 2026-12-23: no for the pages, because its video is made by hand one time and no task makes it again; yes for one launch video on the day of the announcement, cut from the recordings of the tapes | operator | no | yes | yes |
| C16 | Does Rex or CleanShot X make the pictures of the site, in place of VHS? | No. The owner agreed on 2026-12-23 that VHS makes each picture of the site. Rex drives panes and captures one pane as text or HTML, and it records nothing. CleanShot X captures a screen area from a URL command, and its documentation names no command that starts or stops a recording or sets the output file; it is paid, closed and for the Mac only, and it records the real screen. Both stay useful by hand: for the launch video, and later for pictures of the native apps, which VHS cannot record | operator | no | yes | yes |
| C17 | In which order do the pull requests go? | First a small one with the decision page and the site address. Then the pictures, the landing page with the start path, and the later pages. The publish workflow is last, because it fails while GitHub Pages is off. The owner agreed on 2026-12-23 | operator | no | no | yes |
| C18 | Which paths do the new pages get? | New folders before the first public day: `start/` (Install, First run, Your first world, The client), `games/` (TinyMUX, AresMUSH, Evennia), `other-clients/` (the comparison and the pages "Coming from"), and `tour` and `changelog` at the top. The owner agreed on 2026-12-23 and wrote "games -> other-clients ?". The agent read that as the name of the comparison folder, and the owner did not yet confirm that reading | operator | yes | yes | yes |
| C19 | Which scene do the pictures show? | "Lantern Harbor" of the mockups, with the second world "Ember Ridge" and the characters `aria` and `bryn`. The owner agreed on 2026-12-23 | operator | no | yes | yes |
| C20 | Which pull request gets the paid review? | None, as `contributing/review.md` says for documentation, unless the owner asks. Each one gets the suite review and the brand check. The owner agreed on 2026-12-23 | operator | no | no | yes |
| C21 | Where do the rules of the site live, so that later changes stay consistent? | A Contributing page "The site" states what goes where and why: the readers, the kinds of pages and their folders, the landing page, the rules of the text and of the pictures, each with its reason. It comes before the landing page. The owner asked for it on 2026-12-23, and the issue is 802 | operator | no | no | yes |
| C22 | Does a CMS, such as EmDash of Cloudflare, hold the content of the site? | open. The owner asked on 2026-12-23. Recommended: no. The content is Markdown in the repository, and the checks of a pull request read it there. A CMS needs a server and a database, and GitHub Pages serves only files | operator | yes | yes | yes |
| C8 | Does the exploration set the status of the issue? | No. The issue stays Parked until the owner says that the work starts | agent | no | no | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C2 | GitHub Pages at the address of the host, `mu-portal.github.io/mu-portal/`: no cost, a `base` path, a move later changes each URL | none | F21 |
| C2 | GitHub Pages with a domain of the project: about 9 USD the first year and 11 to 12 USD after it, no secret, no preview for a pull request, video works | A5 | F20, F21 |
| C2 | Cloudflare Workers static assets with a domain of the project: the same cost, previews, headers and analytics; video in Safari needs extra work | A5 | F21 |
| C18 | New folders `start/`, `games/` and `other-clients/` before the first public day: the address of a page says what it is, and each sidebar group fills from its folder. The first-run guide moves to `/start/first-run/` | none | F2 |
| C18 | Keep each page under `/guides/`: no address moves, and the sidebar lists the pages of the start path by hand | none | F2 |
| C22 | Markdown files in the repository, built by Starlight: each change is a pull request, and the checks read the files | none | F16 |
| C22 | A CMS with a database and an editor in the browser: a person edits with no pull request. The site then needs a server, and the checks of the repository do not see the content | none | F21 |
| C9 | `mu-portal.org`: makes no promise about the form of the product; the ending of mudlet.org; renewal 11.20 USD a year | A5 | F20 |
| C9 | `mu-portal.app`: names an app, and fits the native apps of a later phase; a visitor can expect a web client; renewal 14.20 USD a year | A5 | F20 |
| C9 | `mu-portal.dev`: usual for terminal tools; speaks to developers more than to players; near the unrelated usemu.dev; renewal 12.20 USD a year | A5 | F20 |
| C9 | no domain, the address of the host: no cost, and each URL changes on a later move | none | F21 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | the address of the site (in links, the search index, social cards, the `site` field) | each stored link breaks, unless the old host redirects. GitHub Pages redirects from the host address to a custom domain only while the site stays on GitHub Pages | a move to another host keeps each URL if the domain is of the project | not supported: one site only (K1) | not supported: one site only (K1) | a domain that lapses can go to another person; auto-renew is on |
| N2 | the path of a page, such as `/guides/first-run/` | each link from outside breaks; nothing is public today, so a rename before the first public day is free | the same as renamed | a copy gives two pages with one text; do not copy, link | the path that goes needs a redirect, which GitHub Pages cannot set; a stub page with a link stays | the same path with new text is no problem |
| N3 | the file names of the pictures and of the tapes | pages name them by import, so the build fails on a wrong name | the same | no effect | no effect | the task writes the same names again |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Make terminal pictures and a recording from a script | adopt | "script terminal recording GIF tape", "terminal screenshot from script TUI" | https://github.com/charmbracelet/vhs | VHS: MIT, release 2.0.1 of 2026-12-16, needs ffmpeg only, PNG and WebM and MP4 from one tape, waits for screen text. Run here against the real client (F17). ratatui, mise and lazygit use it |
| P2 | The same, as a fallback with SVG stills | not-searched | none | none | tui-test is the fallback that the tool survey named. Nobody ran it here. Search and test it only if VHS fails on Linux (A4) |
| P3 | A landing page inside Starlight | borrow | "Starlight splash landing custom components" | https://raw.githubusercontent.com/biomejs/website/main/src/content/docs/en/index.mdx | Biome, Knip, Tauri and Ratatui keep the landing page at `/` with the splash template and components of their own. The mockups do the same (F24) |
| P4 | The parts of a landing page for a terminal tool | borrow | the sites themselves | https://zellij.dev/ https://atuin.sh/ https://mise.jdx.dev/ https://superfile.dev/ https://www.mudlet.org/ | install command in the hero and again at the end; the step after the install; one picture for each claim; a statement of who the tool does not fit; the keys of the first day; recent changes on the landing page |
| P5 | Host a static site | adopt | none: the hosts were named | https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/ https://docs.astro.build/en/guides/deploy/github/ | see the options of C2 |

## Walkthrough

A player of a TinyMUX game hears of mu-portal and opens the address of the site.

1. The first screen shows the headline, two sentences, the button "Get mu" and the top of the recording. Mockup: `/mockups/a/` on the dev server of this worktree, and `a-fold.png`.
2. The recording plays: a scene, a pose, the client quits, the client comes back with the lines of the time between. With "reduce motion" set, it does not start by itself.
3. The player scrolls: four cards on what the server does, then one picture for each claim (panes, search, tabs, a second machine).
4. The table "What mu does not do yet" says: no triggers, no Windows, no world form, no native app.
5. "Get mu" shows the build commands of today, then `mu world add` and `mu`. A second tab, marked Planned, says what a release will hold.
6. The cards below lead to Install, Your first world, The client and Coming from BeipMU. Decisions, Architecture and Contributing are under "For contributors".
7. On the install page the player builds `mu`, adds one real world and starts the client. Not decided: the text of that page, which waits on the release tooling (K7).

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A visitor reads "close the client" as "close the laptop", and loses the game when the laptop sleeps | designed-out | the mockups say "close the client", and the table of limits names the sleeping laptop (F14) |
| R2 | The pictures go stale when the client changes | designed-out | the pictures come from tapes, and one task makes them again (C4, F17) |
| R3 | The recording differs between two runs, so each run changes the committed files | accepted | not tested. A tape with waits for screen text reduces it. The owner accepts it with C4, or the files are made only when a tape changes |
| R4 | The site says a thing that the product does not do | designed-out | each claim of the mockups names a fact row (F7 to F15), and planned things carry a badge. The pull request of each page runs the skill `brand-compliance` |
| R5 | Statements about other clients are wrong or go stale | designed-out | C1: the landing page states what mu has and lacks, and nothing about another client. A later page "Coming from" needs an opened source for each statement |
| R7 | A pull request that commits picture and video files fails a required check, because a review bot cannot read binary files | tested | `gh api repos/mu-portal/mu-portal/rulesets/27294169` on 2026-12-23: the only required check on `main` is `ci-ok`. The brand pull request held PNG files, the check "Octopus Review" failed on it, and it merged. The engram record wj79f9rgvs still calls that check required |
| R8 | With all four later pages in the first version (C10), the first public day is far away, and the repository has no homepage until then | accepted | C10: the owner chose all four with the question "Which pages must exist before the site goes public the first time?" |
| R6 | The first public day wastes the attention of players, because no binary exists | accepted | C3: the owner publishes with no announcement until a signed release exists |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1 to C12, the options of C2 and C9, N1 to N3, the three mockup pages | O1, O2 |
| old-data | N2, `docs/src/content/docs/index.md`, the sidebar in `docs/astro.config.mjs` | none |
| evidence | F7 to F15 against the recording and the guides; A1, A2; each row that says operator, against the two rounds of answers and the message ".org" | O3 |
| cells | C1 to C12 | none |
| undecided | the walkthrough, the parts, R1 to R8 | O4 |
| unasked | the parts against the issue 258 and the task text | none |
| prior-art | P1 to P5 and their sources | none |
| contradiction | K2 against the mockups; C3 against K7; C2 against C1; C4 against the engram record wj79f9rgvs (see R7); C3 against C10 (see R8) | O5 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | Direction C speaks to players of BeipMU and MUSHclient, who are on Windows and cannot run mu. Two of its five tabs lead to a dead end | fixed | A1. The tabs of C move to later pages "Coming from", and the first ones are for TinyFugue, Atlantis and Potato. The recommendation of C1 says so | yes |
| O2 | C1 | The mockups named PennMUSH and RhostMUSH as games that mu knows. No live game has checked those two types | fixed | C7. The three mockup pages now name TinyMUX, AresMUSH and Evennia only | yes |
| O3 | C1 | Mockup B shows the step "on the other machine" with a picture from one machine | accepted | a real page needs a recording with two machines. The mockup says nothing false in its text, and the owner sees this note | yes |
| O4 | C4 | No choice says where the fixture game lives, in which language it is, and whether CI or a person runs the tapes | fixed | moved to "Not yet specified"; A4 must be tested first | yes |
| O5 | C2 | Direction A has a video as its hero. Cloudflare Workers static assets do not answer a Range request in part, which Safari needs for video | fixed | the options of C2 name it, and the recommendation is GitHub Pages | yes |

## Not yet specified

- The order of the four pull requests, and the day when the owner turns on GitHub Pages, registers `mu-portal.org` and sets the DNS. With C3 and C10, the publish step comes after the pages.
- The fourth pull request holds four kinds of pages now (C10). It can split into more pull requests, each with its sub-issue.
- Where the fixture game lives and in which language it is. The house rule asks for Python under uv with a test.
- How the tour page gets its recording with two machines: two homes on one Mac with `mu pair` and `mu join` is one way, and it needs the public relays.
- The text of the install page after the first release waits on the release tooling (K7). Until then it says how to build from the source.
- The paths of the new pages. A rename is free before the first public day (N2).
- The words about other clients on the comparison page and on each page "Coming from" need an opened source for each one (R5).
- Social cards for each page, a 404 page, a FAQ and a link check: not chosen for the first version, and not refused.
- Analytics: GitHub Pages has none. Not asked.
- Whether to register `mu-portal.app` too and point it at the `.org` address: offered, no answer.
- The three mockup pages and their four components are untracked files in the worktree `explore-product-site`. The third pull request can start from mockup A.
