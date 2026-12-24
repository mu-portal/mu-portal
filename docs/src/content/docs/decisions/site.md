---
title: The site and its address
description: One site at mu-portal.org holds the product pages and the documentation, and GitHub Pages hosts it.
sidebar:
  order: 40
---

## Decision

The site of the project has the address `https://mu-portal.org`. One site holds the product pages and the documentation, and Starlight builds it from the folder `docs/`.

- GitHub Pages hosts the site. A workflow builds the site from `main` and publishes it after each merge.
- The address uses a domain of the project, and the DNS of the domain is at Cloudflare.
- The project also has the domain `muportal.org`, for a visitor who types the name with no hyphen. A rule at Cloudflare sends each request for that domain to `mu-portal.org`.
- The site goes public before the project publishes a signed binary. Until then, the install page says how to build `mu` from the source, and the project announces nothing.
- The owner of the project registers the domains, sets the DNS records and turns GitHub Pages on.

This page states the target. Today, the configuration of the site holds the address, and the owner registered both domains. No DNS record points to the site yet, no rule sends `muportal.org` to it yet, and no workflow publishes the site yet. The landing page shows the recording. Its link to the tour and its part with the latest changes are planned, because the tour page and the changelog page do not exist yet.

## Reason

A new player goes from the landing page to the install page and then to the guides. With one site, that path has no step to another site, and one search covers each page.

With no domain, the address of the site is `mu-portal.github.io/mu-portal/`. Each page is then under the path `/mu-portal/`, but the site names its icons by a path from the root. A domain of the project keeps the root. If the site moves to another host later, the domain also keeps each address.

The ending `.org` fits an open source project that sells nothing.

The repository is on GitHub, so GitHub Pages needs no account and no secret of another service, and it costs nothing. A browser that plays a video asks for one part of the file at a time. GitHub Pages answers with that part. The landing page shows a recording of the client, so the host must do this.

The DNS at Cloudflare leaves a move to Cloudflare open. Such a move changes one DNS record and no address.

A visitor who can build a Rust program can use `mu` today, so the site does not wait for the binary. Most players need a binary, so the announcement waits.

## Alternatives

| Alternative | Why not |
|---|---|
| Cloudflare Workers with static assets | It gives a preview for each pull request, headers of the project and a count of the visitors. But it answers a request for a part of a file with the whole file. When Safari plays a video, it needs the part. A Worker script can repair this, and the project then keeps that script |
| The address `mu-portal.github.io/mu-portal/` | The site then needs a base path in each link. A domain later changes each address |
| The ending `.app` | It suggests a web application. `mu` runs in a terminal |
| The ending `.dev` | It suggests a tool for developers. `mu` is a program for players |

## Consequences

- GitHub Pages gives no preview for a pull request. A reviewer builds the site on a local machine.
- GitHub Pages sets no headers of the project, and it does not count the visitors.
- GitHub Pages limits the size of a site and its traffic in a month. The documentation of GitHub gives the numbers. The recordings of the site are short, so the files are small.
- Each domain has a yearly fee, and a lapsed domain can go to another person. So the renewal of each domain stays automatic.
- The address is in each link from outside, in the sitemap and in the social picture. A change of the address breaks those links.

## Source

The documentation of each host states its limits: [the limits of GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/github-pages-limits) and [the limits of static assets on Cloudflare Workers](https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/).

The documentation of GitHub does not say how GitHub Pages answers a request for a part of a file. The project sent such a request to a site on GitHub Pages, and the answer held only that part.
