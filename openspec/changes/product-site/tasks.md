# Tasks

Each group is one pull request. The pull request of group 1 is a part of issue #797, and the pull request of group 2 ends the work of that issue.

## 1. The start path

- [x] 1.1 Read the documentation of `starlight-links-validator`: how to add it to the Starlight configuration, what it checks, and how to leave out one link. If the documentation contradicts the design, correct the design. Make sure that the design then agrees with the documentation.
- [x] 1.2 Add the plugin as a dev dependency of `docs/`, and name it in `docs/astro.config.mjs`. Make sure that `mise run docs:check` passes, and that it fails for one link that you break by hand and then repair.
- [x] 1.3 Move `guides/first-run.md` to `start/first-run.md` with `git mv`. Take the build steps and the part "Use the client" out of it. Make sure that the page still starts a server with two fake worlds and attaches the client, and that each command of it runs against a built `mu` in a temporary home.
- [x] 1.4 Write `start/install.md`: the build from the source with mise, how to put `target/local/mu` on the `PATH`, and one part on the test versions with a link to the guide Check a download. Make sure that the page gives no version number, and that each command of it runs.
- [x] 1.5 Write `start/first-world.md`: `mu world add` for one world, the prompt for the password, the connect and the login. Make sure that each flag is in the output of `mu world add --help`, that the page names TinyMUX, AresMUSH and Evennia only, and that each command of it runs against a built `mu` in a temporary home.
- [x] 1.6 Write `start/client.md` from the part "Use the client" of the old guide, with links to the client guide and the layout guide. Make sure that no key of the page differs from the client guide.
- [x] 1.7 Give each page of `start/` its `sidebar.order`. In `docs/astro.config.mjs`, add the group "Start here" on top, take the entry "Overview" out, and close the groups Decisions, Architecture and Contributing. Make sure that the built sidebar shows the four pages in the order Install, First run, Your first world, The client.
- [x] 1.8 Change each link to the old address of the first-run guide: the home page, `decisions/input-editor.md`, `glossary.md` and the test of the hero in `docs/brand/test/site.test.mjs`. Make sure that a search of the repository for `guides/first-run` finds only the main spec of `brand`, which the archive changes, and the files of this change.
- [x] 1.9 Change the state of "Start here" in the table of the parts on `contributing/site.md`. Make sure that the table agrees with the built site.
- [x] 1.10 Run the skill `brand-compliance` on the branch, and read each voice row. Make sure that each new and changed page follows the part "The voice" of the brand page.

## 2. The home page

- [x] 2.1 Add `Clip.astro`, `Shot.astro` and `Beat.astro` in `docs/src/components/site/`, and the style of the short hero in `docs/src/styles/`. Make sure that the recording does not start by itself in a browser that asks for less motion, with one look in a browser.
- [x] 2.2 Check each claim of mockup A against a guide, a spec or the built `mu`, before it goes on the page. Make sure that each sentence of the home page has a proof, or the word "planned" and no date.
- [x] 2.3 Write `index.mdx` in the order that `contributing/site.md` gives, with the recording "Stay connected", the four cards, one picture for each further claim, "What comes next", the table of what `mu` does not do yet, the install commands in an element with the id `get-mu`, the picture of the hero, the state of the project and the links for contributors. Remove `index.md`. Make sure that the page names only TinyMUX, AresMUSH and Evennia, says nothing about another client, and holds no link to the tour and no part "The latest changes".
- [x] 2.4 Change the test of the hero in `docs/brand/test/site.test.mjs` to the scenario "The home page shows the picture of the hero": the page holds an image made from `hero.png`, with alt text, below the hero. Review alone covers the scenario "The home page shows the hero", and the link plugin covers its link. Take the image out of the page one time, to see the test fail. Make sure that the test passes with the image back on the page.
- [x] 2.5 Look at the built home page in a browser at 1280 by 800 and at the width of a phone, in light and in dark mode. Make sure that the recording is in the first screen at 1280 by 800, and that no part is cut at the width of a phone.
- [x] 2.6 Change the paragraph on the state in `decisions/site.md`, and the state of the landing page in the table of the parts on `contributing/site.md`. Make sure that both pages say that the tour link and the latest changes are still planned.
- [ ] 2.7 Run the skill `brand-compliance` on the branch, and read each voice row. Make sure that the home page follows the part "The voice" of the brand page.

## Workflow follow-up

- Archive the change in a pull request of its own, after the pull request of group 2 merged. The archive writes the new requirement into `openspec/specs/brand/spec.md`.
- After the archive, run the project skill `tracking-audit`.
