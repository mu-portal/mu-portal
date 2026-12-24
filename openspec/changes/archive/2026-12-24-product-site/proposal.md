# Proposal

## Why

The home page of the site is an overview for contributors, and the first-run guide is the only page for a new player. A player of MU* games who lands on the site does not see what `mu` does, and has no path from the install to a first game. The pictures of the site exist now, so the product pages can be built. Issue #797 tracks this change. It is the first of three stages of the site, after the exploration of issue #258.

## What Changes

- A folder `start/` holds the start path, with one page for each step: Install, First run, Your first world, The client.
- The first-run guide moves from `/guides/first-run/` to `/start/first-run/`. Its build steps go to the page Install. Its part "Use the client" becomes the page The client.
- The page Your first world is new. It adds one real world with `mu world add`, and logs in.
- The sidebar gets a group "Start here" on top. The groups Decisions, Architecture and Contributing are closed by default.
- The build of the site fails for a broken link inside the site. The plugin `starlight-links-validator` does this, as a dev dependency of `docs/`.
- The home page becomes a product page, in the order that the page [The site](../../../docs/src/content/docs/contributing/site.md) gives: the headline with a recording of the client, what the server does, one picture for each further claim, what comes next, what `mu` does not do yet, the install commands, the state of the project and the links for contributors.
- The requirement "The site uses the brand" of the capability `brand` changes. The hero of the home page holds the headline, the tagline and a link to the install commands of the page. The picture of the hero is below the hero, because the recording takes the first screen.

Choices that the owner notices in use:

| Choice | Value |
|---|---|
| The address of the first-run guide | `/start/first-run/`. The old address gives no page. The site is not public yet, so the change adds no redirect |
| The sidebar | "Start here", then Guides and Glossary, then Decisions, Architecture and Contributing, each closed. The entry "Overview" goes, because the logo leads to the home page |
| The headline of the home page | "Close the client. Stay in the room." |
| The first button of the hero | "Get mu". It goes to the install commands lower on the page |
| The picture of the door | A band lower on the home page, and no longer in the hero |
| The recording | It starts by itself, with no sound, and it repeats. It has controls. If the visitor asked the system for less motion, it does not start by itself |
| The games that the home page names | TinyMUX, AresMUSH and Evennia only |
| Other clients | The home page says nothing about another client. The sentence on TinyFugue, MUSHclient and BeipMU goes |
| What comes next | A Mac app, an iPad app and an iPhone app, each with the word "planned" and no date |
| The link to the tour, and the part "The latest changes" | Not on the home page yet. The pull requests that add the tour and the changelog page add them |
| The install page | It leads with the build from the source. One short part names the release page for the test versions, and links to the guide Check a download. It gives no version number |
| The commands of the start path | Each page writes `mu`. The install page says that a build gives `target/local/mu`, and how to put it on the `PATH` |
| A broken link inside the site | `mise run docs:check` fails, and so does the job `docs` of CI. The message names the page and the link |
| A link to another site | No check |
| Untested | The home page in Safari and on a real phone. The checks use one browser on a desktop, at the size of a laptop and at the width of a phone |

Where the change differs from the convention of the field: a product page usually leads with a download. This one leads to build commands, because the project publishes test versions only. A product page usually does not list what the product lacks. This one does, so that a player learns it before the install.

Not in the change:

- The tour, the changelog page, the pages for each kind of game and the pages on other clients. Issue #798 tracks them.
- The workflow that publishes the site, the DNS records and GitHub Pages. Issue #799 tracks them.
- A new picture or a new recording. The pages use the files that the task `docs:pictures` made.
- A change of `mu`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `brand`: the requirement "The site uses the brand" changes what the hero of the home page holds, and where the picture of the hero is.

## Impact

- `docs/src/content/docs/`: the new folder `start/`, the home page, the links to the first-run guide, and the pages `contributing/site.md` and `decisions/site.md`.
- `docs/astro.config.mjs`, `docs/package.json` and `docs/pnpm-lock.yaml`: the sidebar and the plugin.
- `docs/src/components/` and `docs/src/styles/`: the components and the style of the home page.
- `docs/brand/test/site.test.mjs`: the test of the hero.
- No Rust code, no stored data and no command of `mu` changes. No Rust test reads one of these files.
