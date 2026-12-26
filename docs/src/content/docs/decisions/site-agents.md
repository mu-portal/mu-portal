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
- The file `/llms-full.txt`. It holds the text of all pages in one file.

Each page names its copy in its head, with a link of the type `text/markdown`. Each page also holds a block of structured data with its title, its description and its address.

The plugin `astro-aeo` writes the files. It does this work in the build, and it adds no script to a page.

The site does not do these things:

- No page has a button that sends the page to an AI service.
- The site uses no outside service for agents, and it sends no data about a reader.
- The changelog pages have no copy, because the copy of such a page holds only its heading.
- The site has no `robots.txt`, so each crawler can read each page.

## Reason

- People ask an AI service about a tool, and the service answers from the pages that its crawler read. A Markdown copy holds the text of a page without its layout, so the crawler gets the facts with less text around them.
- Sites that measured their server logs in 2026 give the same picture. The crawlers of AI services fetched the Markdown copies, and they found a copy through the link in the head of the page. Almost no crawler asked for `/llms.txt`. So the copy and the link do the work, and the two list files cost nothing more.
- A file needs no account, no key and no script in the browser. A button sends the reader to the service of one company, and the reader can paste an address without it.
- The project wants its pages read, by a person or by a program. A `robots.txt` that names crawlers also goes out of date, because new crawlers appear.

## Alternatives

| Alternative | Why the site does not use it |
|---|---|
| `starlight-llms-txt` | It writes `/llms.txt` and files with the text of all pages. It writes no Markdown copy of one page and no link in the head, and the logs show that these two do the work |
| `starlight-md-txt` | The site needs one writer for the copies, and `astro-aeo` also writes the link and the list |
| A button on each page | The plugins `starlight-page-actions` and `starlight-page-context-action` add a button that opens an AI chat with the page. A button sends the reader to the service of one company |
| A service that answers questions about the documentation | Such a service needs an account, and some bill each question. The search of the site and the files for agents need neither |
| A host that answers by the header `Accept` | An assistant that fetches one page for one person often asks for Markdown with that header. GitHub Pages cannot answer by a header, so such an assistant gets the HTML page. A host in front of GitHub Pages can change this, and the project did not want a second host for it |

## Consequences

- The addresses for agents are public, so they stay, like the address of a page. The test of the built site checks them. If a later version of the plugin moves an address, the check fails.
- The copy holds the source text of a page, not the page that a browser shows. So a comment in the source of a page is public. The page [The site](/contributing/site/) states the rule for that.
- A new folder at the top of the site needs a section in the list, in the file `docs/astro.config.mjs`. Without it, its pages go under the heading "Pages", and the test of the built site fails.
- The build also writes `/sitemap.xml`, which is a copy of the sitemap that Starlight writes.
- `astro-aeo` has one maintainer and few users. The project read the code of the version that came in first. Renovate brings each later version, and the page [The plugins of the site](/decisions/site-plugins/) says which of them a person sees. The project uses only the plugin of the package. The features that reach an outside service stay off: its analytics, its messages to search engines about a changed page, and its `robots.txt`.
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
