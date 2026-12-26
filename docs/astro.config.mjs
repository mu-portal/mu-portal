// @ts-check
import { defineConfig } from 'astro/config';
import react from '@astrojs/react';
import starlight from '@astrojs/starlight';
import starlightAeo from 'astro-aeo/starlight';
import { LikeC4VitePlugin } from 'likec4/vite-plugin';
import starlightChangelogs, { makeChangelogsSidebarLinks } from 'starlight-changelogs';
import starlightImageZoom from 'starlight-image-zoom';
import starlightLinksValidator from 'starlight-links-validator';
import starlightScrollToTop from 'starlight-scroll-to-top';
import starlightSidebarTopics from 'starlight-sidebar-topics';

const site = 'https://mu-portal.org';

export default defineConfig({
	site,
	integrations: [
		starlight({
			title: 'mu-portal',
			logo: {
				light: './src/assets/brand/logo-light.svg',
				dark: './src/assets/brand/logo-dark.svg',
				replacesTitle: true,
			},
			favicon: '/favicon.svg',
			head: [
				{ tag: 'link', attrs: { rel: 'icon', href: '/favicon.ico', sizes: '32x32' } },
				{ tag: 'link', attrs: { rel: 'apple-touch-icon', href: '/apple-touch-icon.png' } },
				{ tag: 'link', attrs: { rel: 'manifest', href: '/site.webmanifest' } },
				{ tag: 'meta', attrs: { property: 'og:image', content: `${site}/social.png` } },
			],
			customCss: ['./src/styles/brand.css', './src/styles/plugins.css'],
			// The build fails for a relative link, for a link with the address of the site, and for a link
			// from `/` or `#` that leads to no page or to no heading.
			// The changelog plugin makes the page `/changelog/` outside the docs content, so the link check
			// does not know it. A test of the site makes sure that the page is built.
			plugins: [
				starlightChangelogs(),
				starlightImageZoom(),
				starlightScrollToTop({ smoothScroll: false }),
				// The files for agents: a Markdown copy of each page, `/llms.txt` and `/llms-full.txt`. The
				// sections of `/llms.txt` are the groups of the sidebar, in the same order. A page that fits
				// no section goes under the heading "Pages". The changelog pages get no copy.
				starlightAeo({
					links: { pagination: false },
					aeo: {
						pages: { exclude: ['/changelog', '/changelog/**'] },
						corpus: {
							index: {
								sections: [
									{ title: 'Home', match: '/' },
									{ title: 'Start here', match: '/start/**' },
									{ title: 'Tour', match: '/tour' },
									{ title: 'Guides', match: '/guides/**' },
									{ title: 'Games', match: '/games/**' },
									{ title: 'Other clients', match: '/other-clients/**' },
									{ title: 'Glossary', match: '/glossary' },
									{ title: 'Decisions', match: '/decisions/**' },
									{ title: 'Architecture', match: '/architecture/**' },
									{ title: 'Contributing', match: '/contributing/**' },
								],
							},
						},
					},
				}),
				// The topics replace the option `sidebar`. Each group fills from its folder. The build fails
				// for a page with a sidebar that is in no topic. The changelog pages are in no folder of a
				// group, and the map `topics` puts them into the topic `play`.
				starlightSidebarTopics(
					[
						{
							label: 'Play',
							id: 'play',
							link: '/start/install/',
							icon: 'rocket',
							items: [
								{ label: 'Start here', items: [{ autogenerate: { directory: 'start' } }] },
								{ label: 'Tour', slug: 'tour' },
								{ label: 'Guides', items: [{ autogenerate: { directory: 'guides' } }] },
								{ label: 'Games', items: [{ autogenerate: { directory: 'games' } }] },
								{ label: 'Other clients', items: [{ autogenerate: { directory: 'other-clients' } }] },
								{ label: 'Glossary', slug: 'glossary' },
								...makeChangelogsSidebarLinks([{ type: 'all', base: 'changelog', label: 'Changelog' }]),
							],
						},
						{
							label: 'Contribute',
							id: 'contribute',
							link: '/contributing/build/',
							icon: 'open-book',
							items: [
								{ label: 'Decisions', collapsed: true, items: [{ autogenerate: { directory: 'decisions' } }] },
								{ label: 'Architecture', collapsed: true, items: [{ autogenerate: { directory: 'architecture' } }] },
								{ label: 'Contributing', items: [{ autogenerate: { directory: 'contributing' } }] },
							],
						},
					],
					{ topics: { play: ['/changelog', '/changelog/**/*'] } },
				),
				starlightLinksValidator({ sameSitePolicy: 'error', exclude: ['/changelog/'] }),
			],
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/mu-portal/mu-portal' }],
		}),
		react(),
	],
	vite: {
		plugins: [LikeC4VitePlugin({ workspace: '../architecture' })],
	},
});
