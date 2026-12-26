---
title: The plugins of the site
description: Which Starlight plugins the site uses, the bar for a new one, and the plugins that the project left out.
sidebar:
  order: 41
---

## Decision

A Starlight plugin goes into the site only after it passes each of these conditions:

- The package is on npm, and its peer ranges fit the Astro and the Starlight of the site.
- Its first release is at least three months old, and it has more than one release.
- A security read of the exact version finds nothing that the project cannot accept.
- The whole site builds with the plugin, the link check passes, and the text of each page stays the same.

The site uses these plugins. The file `docs/package.json` gives the version of each one.

| Plugin | Job |
|---|---|
| `starlight-links-validator` | It fails the build for a link that leads to no page or to no heading |
| `starlight-changelogs` | It builds the changelog pages from the file `CHANGELOG.md` |
| `starlight-image-zoom` | A click on a picture opens the picture large |
| `starlight-scroll-to-top` | On a long page, a button goes back to the top |
| `starlight-sidebar-topics` | It splits the sidebar into the topics "Play" and "Contribute" |
| `astro-aeo` | It writes the files for agents. The page [Files for agents](/decisions/site-agents/) gives the decision |

The search stays the built-in search of Starlight.

## Reason

- A plugin is the code of another person. It runs in the build of the site, and some plugins also run in the browser of a reader. A package with some age and more than one release had time to show its faults, and a security read shows what the exact version does.
- Each plugin answers a need of the site. The guides are long, so a reader needs a way back to the top. The text of a terminal is small in a picture, so a still must open large.
- The site has pages for players and pages for contributors. In one list, a player sees many pages that a player never needs. With two topics, each reader sees the pages for one task.
- The built-in search needs no account, no key and no crawler. The build makes its index, so the index is never older than the pages.

## Alternatives

The project looked at these plugins and left them out. If a reason no longer holds, the plugin can come in after it passes the bar.

| Plugin | Why the site does not use it |
|---|---|
| `@astrojs/starlight-docsearch`, `starlight-docsearch-typesense` | Each needs an account at a search service. The first needs an application and a logo beside the results, and the second needs a server key in CI. The built-in search does the job |
| `starlight-telescope` | It does a part of the job of the search |
| `starlight-llms-txt`, `starlight-md-txt` | `astro-aeo` writes the files for agents, so the site needs neither. The first also writes no Markdown copy of one page |
| `starlight-page-actions`, `starlight-page-context-action` | Each adds a button that sends a page to an outside AI chat |
| `starlight-agentready`, `starlight-to-skills`, `ondocs` | The first had one release, the peer range of the second did not fit the Starlight of the site, and the third was younger than the bar asks |
| `starlight-sidebar-swipe` | After the menu of a phone closes, the plugin leaves a transform on the frame of the page. The bar "On this page" then scrolls away with the page. If a later release removes that fault, the plugin can come in |
| `starlight-copy-button` | It was not on npm |
| `@inox-tools/star-warp` | Its peer range did not fit the Starlight of the site |
| `starlight-markdown-blocks` | It throws with the Markdown processor of the site |
| `starlight-plugin-icons` | It brings a CSS engine and a wrapper around the configuration, and its build fetches icons from the network |
| `starlight-ui-tweaks` | It replaces several components, and it overlaps the brand of the site |
| `starlight-codeblocks`, `starlight-seo`, `starlight-annotations`, `starlight-static-glossary` | Each was younger than the bar asks |
| `starlight-versions` | The site documents one version of `mu`. If the site must document more than one, this plugin is the first candidate |
| `starlight-announcement` | The site had nothing to announce, and a page can already show a banner |
| `starlight-tags` | The folders already sort the pages |
| `starlight-kbd` | The key tables of the guides are generated Markdown, and the plugin needs MDX |

## Consequences

- Two plugins replace a component of Starlight: the topics replace `Sidebar`, and the zoom replaces `MarkdownContent`. If the project wants its own version of one of these components, that version must wrap the component of the plugin.
- The zoom turns on raw HTML in Markdown. Each page comes from the repository, so no outside person can use that.
- A still of the client is zoomable only through the component `Shot`. The zoom also wraps a picture that is a link or that is only decoration, so such a picture gets the attribute `data-zoom-off`. The page [The site](/contributing/site/) states both rules.
- A new folder at the top of the site needs a group in one topic. The build fails for a page with a sidebar that is in no topic.
- Navigation by kind of reader has known faults: a reader does not know which group to choose, and a reader fears that the other group holds more. So no page is in both topics, the name of a topic is a task, and the switch is on each page that has a sidebar.
- An update of Starlight can break a plugin. If the build fails, the site keeps its last published version. The build does not show a fault that only a browser shows.
- The button to the top sets white for its arrow, and white is hard to see on the accent color of the dark mode. The file `docs/src/styles/plugins.css` sets a color of the brand for the arrow. The button also moves to the top in one step, because the plugin does not read the setting of a reader for less motion.
- Each plugin has an exact version. Renovate opens a pull request for a new version. It merges a minor or a patch update without a person after the checks pass, so nobody reads the code of such an update. A major update waits for a person.

## Source

The Starlight documentation lists the plugins of its community: [Plugins and integrations](https://starlight.astro.build/resources/plugins/).

The Nielsen Norman Group describes the faults of navigation by kind of reader and the conditions that make it work: [Audience-Based Navigation: 5 Reasons to Avoid It](https://www.nngroup.com/articles/audience-based-navigation/).
