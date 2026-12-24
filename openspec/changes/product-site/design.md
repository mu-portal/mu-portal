# Design

## Context

See `proposal.md` for the reason. The record of the exploration is `explore.md`. It holds the direction of the home page, mockup A, and the rules that the page [The site](../../../docs/src/content/docs/contributing/site.md) now states.

Starlight builds the site from `docs/`. The sidebar of `docs/astro.config.mjs` fills each group from a folder. The home page is `index.md` with the template `splash`. The task `docs:pictures` made four recordings in `docs/public/recordings/` and nine stills in `docs/src/assets/pictures/`. The mockups of the exploration are not in the repository, and they stay out.

`mise run docs:check` builds the site and runs the tests of `docs/brand/test/`. One of them reads the hero of the built home page. No step checks a link.

## Goals / Non-Goals

**Goals:**

- A new player reads the start path in order, and each page holds one step.
- The recording is in the first screen of the home page on a laptop.
- A link inside the site that leads to no page fails the build.

**Non-Goals:**

- A redirect from the old address of the first-run guide. The site is not public.
- A layout of the home page for each screen size. Two sizes get a check: a laptop and a phone.
- A check of the links to other sites.

## Decisions

### The start path is a folder that fills the sidebar

`start/` holds `install.md`, `first-run.md`, `first-world.md` and `client.md`. Each page sets `sidebar.order`, so the group shows the steps in order. The group is `{ label: 'Start here', items: [{ autogenerate: { directory: 'start' } }] }`, as the other groups are. A later page of the path needs no change of the configuration.

`git mv` moves the first-run guide. The page changes much in the same commit, so git shows the old file as removed and the new file as added. The page loses two parts. The build steps go to `install.md`. The part "Use the client" becomes `client.md`. No text is on two pages.

Alternative: a list of links in the configuration. It needs an edit for each new page, and it can name a page that is gone.

### The pages of the start path write `mu`

A reader who installed a package has `mu` on the `PATH`. A reader who built it has `target/local/mu`. The install page says both, and how to put the built file on the `PATH`. Each later page writes `mu`.

Alternative: `target/local/mu` on each page, as the first-run guide does now. It is wrong for a reader who installed a package.

### The home page is an MDX file with three components

`index.md` becomes `index.mdx`, because the page needs components. `docs/src/components/site/` holds three:

- `Clip.astro`: a recording. It is a `video` with a WebM and an MP4 source, a poster, controls and a label. If the visitor asked the system for less motion, it does not start by itself.
- `Shot.astro`: a still, through the image service of Astro, with a caption.
- `Beat.astro`: one claim. The text is on one side and the picture on the other, and on a narrow screen the picture is below the text.

The cards, the tabs and the badges are components of Starlight. One style file in `docs/src/styles/` makes the hero short, because the hero has no picture. The home page imports it. So the style does not reach the hero of another page, such as the page for an address that does not exist.

Alternative: plain Markdown with images. It cannot hold a video with two sources and the rule for less motion.

### The door stays on the page, below the hero

The picture of the hero is a source of the brand. The hero has no room for it beside the recording, so it becomes a band between the install commands and the links for contributors. The spec delta keeps it on the home page.

### The plugin `starlight-links-validator` checks the links

The plugin runs in the build of Starlight and fails the build for a link to a page or a heading that the site does not have. `mise run docs:check` and the job `docs` of CI run that build, so no new step is needed.

Checked on 2026-12-24 in the npm registry: the newest version is 0.27.2, with the MIT license. It needs Astro 7.2.10 or later and Starlight 0.42.0 or later. The lockfile of `docs/` holds Astro 7.5.2 and Starlight 0.43.3. The documentation of the plugin says the rest. The plugin goes into the list `plugins` of the Starlight configuration. It checks each link inside the site in a Markdown or MDX page, with the part of the page that the link names, and the links of the components `LinkButton` and `LinkCard`. A relative link, such as `../configuration/`, is an error, so each link starts with `/`. The option `exclude` leaves out a link. One build with a broken link in the hero showed that the plugin checks that link too. By default, the plugin does not look at a link that holds the address of the site. The configuration sets `sameSitePolicy: 'error'`, so the build refuses such a link and asks for the short form.

Alternative: a script of the project that reads the built pages. The rule of the project is to reuse open source first.

### The start pages name the games with a live test

The page [Build and test](../../../docs/src/content/docs/contributing/build.md) names the kinds of game that a live test connects to. The start path and the home page name TinyMUX, AresMUSH and Evennia only, as the page The site asks.

### What enforces each rule

| Rule | Enforced by |
|---|---|
| The home page holds the picture of the hero, with alt text, below the hero | The test "the home page shows the picture of the hero" in `docs/brand/test/site.test.mjs` |
| The files of the recording on the home page are in the built site | The test "the recording of the home page is built" in `docs/brand/test/site.test.mjs`. The link plugin does not read the address of a video |
| The hero holds a headline and a tagline | Review alone. Only a test of the text of a page could decide it |
| The link `#get-mu` of the hero leads to a part of the page | The build of the site, because the link plugin also checks the part of a page that a link names |
| A link inside the site leads to a page | The build of the site, in `mise run docs:check` and in the job `docs` of CI |
| Each statement on a page is true today, or has the word "planned" | Review alone |
| The home page says nothing about another client, and names only the three kinds of game | Review alone |
| The prose follows the brand voice | The skill `brand-compliance` and review |
| The recording does not start by itself for a visitor who asked for less motion | Review alone, with one look in a browser. A test of it is a test of the browser |

The old scenario "The home page shows the hero" had one test for the picture, the words of the tagline and the address of a link. The change splits it. The picture is a file of the brand, so its scenario keeps a test of the built site. The words of the hero are the text of a page, so review alone covers them, and the test of the tagline goes.

## Risks / Trade-offs

- [The recording is below the first screen on a small laptop] → One look at 1280 by 800 before the pull request. If it does not fit, the tagline gets shorter.
- [A claim of the mockup is not true today] → A task checks each sentence of the home page against a guide, a spec or the built `mu`. A claim with no proof goes, or it gets the word "planned".
- [Between the pull request of the start path and the pull request of the home page, the hero links to `/start/first-run/`, which neither the old scenario nor the new one names] → The test follows the page in each pull request. The spec changes one time, at the archive.
- [The change `no-rust-for-text` writes the key tables of the client guide from a file] → The page The client holds the short table of the old first-run guide, with the keys that a new player needs first. That change names only the four tables of the client guide, so the two changes edit different files.
- [The link plugin stops the build for a link that is right] → Its option `exclude` leaves out a link.

## Migration Plan

The site is not public, so no visitor has an old address. Each pull request leaves the site in a state that builds and passes `mise run docs:check`. To go back, revert the pull request.
