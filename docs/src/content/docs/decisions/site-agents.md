---
title: Files for agents
description: The site gives each page to AI crawlers and agents as a Markdown file, with a list of all pages. It adds no button and no outside service.
sidebar:
  order: 42
---

## Decision

An agent is a reader of the site. An agent is a program that reads pages for a person or for a search service, such as the crawler of an AI service.

The build of the site writes these files for agents:

- A Markdown copy of each page, at the address of the page with the ending `.md`. The copy of `/start/install/` is `/start/install.md`.
- The file `/llms.txt`. It lists each copy with its title and its description, under the headings of the sidebar.
- The file `/llms-full.txt`. It holds the text of all copies in one file.

The copy of a page that is written in Markdown holds the source text of the page. The copy of a page that is written in MDX comes from the built page, because such a page holds components.

Each page with a copy names the copy in its head, with a link of the type `text/markdown`. Such a page also holds a block of structured data with the name of the site and with the title, the description and the address of the page.

The plugin `astro-aeo` writes the files. It does this work in the build, and it adds no script to a page.

The site does not do these things:

- No page has a button that sends the page to an AI service.
- The site uses no outside service for agents, and it sends no data about a reader.
- The changelog pages have no copy, because the copy of such a page holds only its heading.
- The site has no `robots.txt`, so each crawler can read each page.

## Reason

- People ask an AI service about a tool, and the service answers from the pages that its crawler read. A Markdown copy holds the text of a page without its layout, so the crawler gets the facts with less text around them.
- Sites that measured their server logs in 2026 saw that the crawlers of AI services fetch Markdown copies. The share of such requests differs much from crawler to crawler. Where a site looked at the way to a copy, the crawler found it through a link from the page. The same sites saw few requests for `/llms.txt` from such a crawler, or none.
- The benefit is not certain. No site showed that a copy changes what an AI service answers, and one of the authors saw no clear benefit yet. The files cost one plugin and no service, and the project accepts that cost.
- A file needs no account, no key and no script in the browser. A button sends the reader to the service of one company, and the reader can paste an address without it.
- The project wants its pages read, by a person or by a program. A `robots.txt` that names crawlers also goes out of date, because new crawlers appear.

## Alternatives

| Alternative | Why the site does not use it |
|---|---|
| `starlight-llms-txt` | It writes `/llms.txt` and files with the text of all pages. It writes no Markdown copy of one page and no link in the head. In the logs, the crawlers fetched the copies much more often than `/llms.txt` |
| `starlight-md-txt` | The site needs one writer for the copies, and `astro-aeo` also writes the link and the list |
| A button on each page | The plugins `starlight-page-actions` and `starlight-page-context-action` add a button that opens an AI chat with the page. A button sends the reader to the service of one company |
| A service that answers questions about the documentation | Such a service needs an account, and some bill each question. The search of the site and the files for agents need neither |
| A host that answers by the header `Accept` | An assistant that fetches one page for one person often asks for Markdown with that header. GitHub Pages cannot answer by a header, so such an assistant gets the HTML page. A host in front of GitHub Pages can change this, and the project did not want a second host for it |

## Consequences

- The addresses for agents are public, so they stay, like the address of a page. The test of the built site checks the two files and the copy of three pages: the landing page, a page in a folder and the first page of a folder. If a later version of the plugin moves one of them, the check fails.
- A comment in the source of a Markdown page is public, because the copy holds the source text. The page [The site](/contributing/site/) states the rule for that.
- The copy of an MDX page holds the text of the built page. A card or a badge is plain text there. A thing that only the browser draws is not in the copy. So the copy of an architecture page lacks each view of the model, and the HTML page shows the views.
- A new folder at the top of the site needs a section in the list, in the file `docs/astro.config.mjs`. Without it, its pages go under the heading "Pages", and the test of the built site fails.
- The build also writes `/sitemap.xml`, which is a copy of the sitemap that Starlight writes.
- `astro-aeo` has one maintainer and few users. The project read the code of the version that came in first. Renovate brings each later version, and the page [The plugins of the site](/decisions/site-plugins/) says which of them a person sees. The project uses only the plugin of the package. The features that reach an outside service stay off: its analytics, its messages to search engines about a changed page, and its `robots.txt`. The test of the built site fails for a `robots.txt`.
- An assistant that asks with the header `Accept` still gets the HTML page.

## Source

The proposal for the file `/llms.txt`: [llmstxt.org](https://llmstxt.org/).

The plugin and its options: [astro-aeo on npm](https://www.npmjs.com/package/astro-aeo).

The measurements of server logs:

- [Do AI agents read llms.txt?](https://agentdrives.com/research/do-ai-agents-read-llms-txt)
- [Does llms.txt work?](https://visibleorigin.com/does-llms-txt-work/)
- [Markdown, llms.txt and AI crawlers](https://dri.es/markdown-llms-txt-and-ai-crawlers)
- [Do AI crawlers read llms.txt?](https://aivisibilitycensus.com/do-ai-crawlers-read-llms-txt/)
- [The llms.txt study of Ahrefs](https://ahrefs.com/blog/llmstxt-study/)
