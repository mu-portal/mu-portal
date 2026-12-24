// @ts-check
import { defineConfig } from 'astro/config';
import react from '@astrojs/react';
import starlight from '@astrojs/starlight';
import { LikeC4VitePlugin } from 'likec4/vite-plugin';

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
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/mu-portal/mu-portal' }],
			sidebar: [
				{ label: 'Overview', slug: '' },
				{ label: 'Glossary', slug: 'glossary' },
				{ label: 'Guides', items: [{ autogenerate: { directory: 'guides' } }] },
				{ label: 'Decisions', items: [{ autogenerate: { directory: 'decisions' } }] },
				{ label: 'Architecture', items: [{ autogenerate: { directory: 'architecture' } }] },
				{ label: 'Contributing', items: [{ autogenerate: { directory: 'contributing' } }] },
			],
		}),
		react(),
	],
	vite: {
		plugins: [LikeC4VitePlugin({ workspace: '../architecture' })],
	},
});
