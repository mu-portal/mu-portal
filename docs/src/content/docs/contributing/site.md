---
title: The site
description: What goes where on the site of mu-portal, who reads each part, and the rules for its text and its pictures.
sidebar:
  order: 11
---

The site holds the product pages and the documentation of mu-portal. This page says what goes where, and why. If a pull request changes the structure of the site, it changes this page too.

The table of the parts gives the state of each part. If a pull request adds a part, it adds the row of the part there.

## The readers

The site has four readers.

| Reader | Knows | Wants |
|---|---|---|
| A new player | MU* games and another client, but not `mu` | To see what `mu` does, and to get into a first game |
| A player who uses `mu` | The start path | To do one task, or to look up one fact |
| A contributor | The code or the plan | The rules of the project, and the reasons for its design |
| An agent | Nothing of the project | The text of a page without its layout, and a list of the pages |

Each page is for one reader. A new player does not need the reasons for the design, and a contributor does not need the install steps. A page for both makes each of them read text for the other.

An agent is a program that reads the site for a person or for a search service, such as the crawler of an AI service. No page is for an agent. The build gives an agent a Markdown copy of each page other than the changelog pages, and the page [Files for agents](/decisions/site-agents/) gives the reason.

## The parts

| Part | Address | Reader | State |
|---|---|---|---|
| Landing page | `/` | A new player | Exists |
| Start here | `/start/` | A new player | Exists |
| Tour | `/tour/` | A new player | Exists |
| Other clients | `/other-clients/` | A new player | Exists |
| Guides | `/guides/` | A player who uses `mu` | Exists |
| Games | `/games/` | A player who uses `mu` | Exists |
| Glossary | `/glossary/` | A player who uses `mu` | Exists |
| Changelog | `/changelog/` | A player who uses `mu` | Exists |
| Decisions | `/decisions/` | A contributor | Exists |
| Architecture | `/architecture/` | A contributor | Exists |
| Contributing | `/contributing/` | A contributor | Exists |

This table says what each part holds:

| Part | Holds | Does not hold |
|---|---|---|
| Landing page | One claim, a recording of the client, one picture for each further claim, a link to the tour, what comes next, what `mu` does not do yet, the install commands, the latest changes, and the state of the project | The reasons for the design, or a statement about another client |
| Start here | The path from the install to the first game, in order, with one page for each step | Each option of a command. A guide holds those |
| Tour | The large features. Each one has a recording, a few sentences and a link to its guide | Steps to follow |
| Other clients | A comparison, and one page for each client that a player comes from. The page says what you keep, what you gain and what you lose today | A statement with no source |
| Guides | One page for one task or one subject, with each option and each key | The reason for a design. A decision page holds that |
| Games | One page for each kind of game. The page says how to add a world of that kind, what `mu` does for it, and what a test showed on a live game | A kind of game that no live test connects to |
| Glossary | One meaning for each term that `mu` and the pages of the site use, with a link to the page that explains it | A term for a part that is not built. The change that builds the part adds its entry |
| Changelog | The changes of each version, from the file `CHANGELOG.md` | Text that is not in a change note |
| Decisions | One decision on each page, with its reason and its alternatives | Steps for a player |
| Architecture | The model of the system and its views | A decision or a rule |
| Contributing | The rules of the project | Steps for a player |

## Where a new page goes

Answer these questions in order, and stop at the first yes.

1. Is the page a step between the install and the first game? It goes into `start/`. Keep that path short, because each page there is one more page before the first game.
2. Does the page show a new player what `mu` does? It is a part of the landing page or of the tour, and no page of its own.
3. Is the page about one other client? It goes into `other-clients/`.
4. Is the page about one kind of game? It goes into `games/`.
5. Does the page tell a player how to do one task? It goes into `guides/`.
6. Does the page record a choice of the project and its reason? It goes into `decisions/`.
7. Does the page show the model of the system, or a view of it? It goes into `architecture/`.
8. Does the page state a rule for contributors? It goes into `contributing/`.

If no question fits, do not add a folder at the top of the site. Change this page first.

## The landing page

The landing page has these parts, in this order:

1. The headline with one claim, and a recording of the client in the first screen.
2. What the server does.
3. One picture for each further claim, and then a link to the tour.
4. What comes next. Each item there has the word "planned" and no date.
5. What `mu` does not do yet.
6. The install commands.
7. The latest changes, with a link to the changelog.
8. The state of the project, and the links for contributors.

These rules hold for the landing page:

- One claim leads the page. A visitor reads the headline and the first picture, and often no more.
- The page has no sidebar, so the buttons below the headline are the way into the site. They lead to the install commands, to the tour and to the first page of the part "Start here". The icon in the header leads to the source.
- Each claim of part 3 has a picture of the real client. The picture shows that the feature exists, and a sentence alone does not.
- The page says nothing about another client. A comparison needs its sources and more room than this page has, so the part "Other clients" holds each comparison.
- The list of what `mu` does not do yet stays on the page. A player who needs one of those things learns it here, and not after the install.
- The state of the project and the links for contributors come last, because the page is for a new player.

## The rules of the text

The page [The brand](/contributing/brand/) holds the rules for the voice and for the name. These rules are about the facts.

- A page says what `mu` does today. If a thing is not built, the text has the word "planned" beside it, and it gives no date. A visitor tries what a page says, so a wrong statement costs that visitor.
- If no live test connects to a kind of game, the pages for a new player and the pages in `games/` do not name that kind. The part [Test against real games](/contributing/build/#test-against-real-games) names those kinds. If another page names a kind that no live test connects to, it says so. Without a live test, the project does not know how `mu` works with that kind of game today.
- Each statement about another client links to a source that somebody opened. Other clients change, and a statement from memory can be old or wrong.
- The pages of the part "Other clients" repeat what `mu` does and what it does not do yet. No command writes these texts. After a change to a thing that they name, such as the keys, the reconnect, `mu world add` or the list of what `mu` does not do yet, correct them by hand.
- The source of a page holds no text that the page does not show, other than a marker of a tool. The build publishes a Markdown copy of each page for agents. The copy of a Markdown page is its source text, so a comment in that source is public.
- A link to another page of the site starts with `/`, such as `/guides/client/`. The build of the site fails for a relative link, such as `../client/`, and for a link that leads to no page or to no heading.
- A page names no GitHub issue, discussion, project or commit. A player cannot use such a link. When the work ends, the link loses its meaning.
- A page gives no version number in its text. It names the command that shows the value. A number in the text is wrong after the next release. The changelog is the exception, and so is the part of the landing page that shows its newest version. The build reads both from the file `CHANGELOG.md`, so nobody types a number.
- The site shows each version of the file `CHANGELOG.md` with the text of its change notes, and nobody edits that text for the site. The link check does not read it. A change note records what a version did when it came out, so the other rules of this part do not apply to its text. The page [Changelog and versions](/contributing/changelog/) holds the rules for a change note.

## The rules of the pictures

- A tape makes each picture of the client. A tape is a script that drives the real client against a test game, and one task of the repository runs each tape. Nobody takes a picture by hand. So a picture shows what `mu` does, and each contributor can make it again.
- Each name in a picture is made up: the game, the players and the text. The players of a real game did not agree to be on the site.
- One picture shows one claim. A reader then knows what to look at.
- If the look of the client changes, run the task and commit the new pictures. An old picture is a wrong statement.
- A recording is a video with a still picture in its place before it plays. The site holds no GIF, because a GIF is large and has no controls. When a recording comes onto the screen, it starts. When it leaves the screen, it stops. So the recordings of one page do not all play at the same time. A recording that the visitor stopped stays stopped. If a visitor asked the system for less motion, no recording starts or stops by itself.
- A still of the client goes through the component `Shot`. A click on the still opens it large, because the text of a terminal is small in the column of a page. A picture in the Markdown of a page opens large too.
- A picture that is a link, and a picture that is only decoration, gets the attribute `data-zoom-off`. Without it, a picture in a link gets a second button inside the link.
- The terminal of a tape uses the colors of the brand. The theme of the client stays its default, so that a picture shows the client as a new player gets it.

### Make the pictures again

The task `docs:pictures` makes each recording and each still again:

```sh
mise run docs:pictures
```

The task builds `mu`, and mise installs VHS for it. The machine must have `ffmpeg`. Nobody tested the task on Linux, so run it on macOS.

For each recording, the task starts a made-up game and a `mu server` of its own. No program of a run gets your environment. The server, the client, VHS and the shell of the tape get a temporary home directory. The server also gets its own socket, configuration and journal, and it keeps its secrets in memory. So a run does not reach your server, your configuration or your Keychain.

After each recording, the task makes sure that the client of the run started, that no client ended with an error and that each game got a connection. If one of these is not true, the task copies no file and prints the folder that holds the logs. To keep the files of a good run too, add `--keep`:

```sh
mise run docs:pictures -- --keep
```

| Folder | Holds |
|---|---|
| `docs/pictures/` | The sources: the game `game.py`, the text of its scenes in `scenes.json`, the layout of the client, the tapes, the runner `make.py`, its helper `relay.py` and its tests `test_make.py` |
| `docs/public/recordings/` | Each recording as WebM and as MP4, and its still picture |
| `docs/src/assets/pictures/` | The stills |

If the look of the client or the text of a scene changes, run the task and commit the files. Do not run it for another reason. The timing of each run differs, so each run changes each file a little.

The tests of the runner need no VHS, no `ffmpeg` and no build of `mu`. `mise run docs:check` runs them, and the page [Scripts and their tests](/contributing/scripts/) shows their form.

The runner holds a size limit for a recording. If a file is larger, the task stops and names the file.

To add a picture, put its tape into `docs/pictures/tapes/`. Then add the name of the tape and its stills to the list `RECORDINGS` in `make.py`. In a tape, type `mu` as a plain command. A child shell, such as `bash -c`, does not find `mu`.

If a text is missing on the screen, the VHS command `Sleep` does not fail. So before a tape takes a still, let it wait with the VHS command `Wait` for a text that the still must show. Then the task stops for a client that did not start.

#### A recording of two machines

A recording can show a host and a device. Such a recording has two tapes, `<name>-host.tape` and `<name>-device.tape`, and its entry in `RECORDINGS` has `machines`. The task gives each machine a home directory and a terminal of its own, and it starts the two tapes at the same time. Then `ffmpeg` joins the two videos, and each pair of stills, side by side. The host is on the left.

Both machines are your machine. The server of a run uses no relay, and the device reaches it through a socket of `127.0.0.1`. So a recording needs no network.

- The two tapes do not see each other. If a tape must wait for the other machine, use the VHS command `Wait` with a text that the other machine causes on this screen. Use a short text that a line break cannot split, because a long line wraps in the narrow terminal.
- The terminal of one machine is narrow, so its client has the default layout with one pane.
- In a tape of the device, `mu join` gets the link of `mu pair` from the tape of the host. The helper `relay.py` pastes it. Type the verb `pair` or `join` as the first word after `mu`. If another word comes first, the helper does not run.
- If the entry has `paired`, the task pairs the device before the tapes start.
- Both tapes take each still, with the same name.

## The sidebar

The sidebar has two topics, and a switch at its top changes between them. A reader sees the groups of one topic only. The page [The plugins of the site](/decisions/site-plugins/) gives the reason.

- The topic "Play" holds the pages for both kinds of player. The group "Start here" is first, and the tour follows it. Then come the guides, the pages on games and on other clients, the glossary and the changelog.
- The topic "Contribute" holds the decisions, the architecture and the Contributing pages. A new player then sees only the pages for players. The sidebar closes the decisions and the architecture by default, so the Contributing pages are in view.
- No page is in both topics. The name of a topic is a task and not a kind of reader, so a reader knows which topic to choose.
- Each group fills from its folder. A new page then needs no change to the configuration of the site.
- A new folder at the top of the site needs a group in one topic, in the file `docs/astro.config.mjs`. The build fails for a page with a sidebar that is in no topic.
- The same folder needs a section in the list for agents, in the same file. Without it, its pages go under the heading "Pages" of the file `/llms.txt`, and the test of the built site fails.
- The landing page has no sidebar, so it shows no topic.

## The addresses

The page [The site and its address](/decisions/site/) gives the address of the site and its host.

The site is public, so the address of a page stays, because other sites and search engines link to it. The host cannot redirect an address. So if a page must move, a page stays at the old address and sends the reader to the new one.

The build also writes addresses for agents. A page has its Markdown copy at the address of the page with the ending `.md`. The list `/llms.txt` names each copy, and the file `/llms-full.txt` holds the text of all copies. The changelog pages have no copy. These addresses are public too, so they stay. The test of the built site checks the two files and the copy of three pages.

## How the site goes out

The workflow `.github/workflows/site.yml` publishes the site to GitHub Pages. It runs after each push to `main`, so the text of a merged pull request is on the site some minutes later.

- The job `build` runs `mise run docs:check`, which is also the task of the job `docs` in CI. If a check fails, the workflow publishes nothing, and the site keeps its last version.
- The job `deploy` sends the built pages to GitHub Pages. Only this job has the right to publish, and it runs only for `main`.
- The rules for `main` do not require this workflow. If the site does not show your change after a merge, look at the run of this workflow.
- To publish again with no new commit, start the workflow by hand:

  ```sh
  gh workflow run site.yml --ref main
  ```

A pull request gets no preview of the site. To read your change before the merge, run `pnpm dev` in `docs/`, as the part [Check the documentation site](/contributing/build/#check-the-documentation-site) says.
