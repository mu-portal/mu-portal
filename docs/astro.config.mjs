// @ts-check
import { defineConfig } from 'astro/config';
import react from '@astrojs/react';
import starlight from '@astrojs/starlight';
import { LikeC4VitePlugin } from 'likec4/vite-plugin';
import starlightLinksValidator from 'starlight-links-validator';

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
			customCss: ['./src/styles/brand.css'],
			// The build fails for a relative link, for a link with the address of the site, and for a link
			// from `/` or `#` that leads to no page or to no heading.
			plugins: [starlightLinksValidator({ sameSitePolicy: 'error' })],
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/mu-portal/mu-portal' }],
			sidebar: [
				{ label: 'Start here', items: [{ autogenerate: { directory: 'start' } }] },
				{ label: 'Tour', slug: 'tour' },
				{ label: 'Guides', items: [{ autogenerate: { directory: 'guides' } }] },
				{ label: 'Games', items: [{ autogenerate: { directory: 'games' } }] },
				{ label: 'Other clients', items: [{ autogenerate: { directory: 'other-clients' } }] },
				{ label: 'Glossary', slug: 'glossary' },
				{ label: 'Decisions', collapsed: true, items: [{ autogenerate: { directory: 'decisions' } }] },
				{ label: 'Architecture', collapsed: true, items: [{ autogenerate: { directory: 'architecture' } }] },
				{ label: 'Contributing', collapsed: true, items: [{ autogenerate: { directory: 'contributing' } }] },
			],
		}),
		react(),
	],
	vite: {
		plugins: [LikeC4VitePlugin({ workspace: '../architecture' })],
	},
});
