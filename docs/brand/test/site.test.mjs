// Tests of the built docs site. Run `pnpm build` first: they read docs/dist/.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { before, describe, test } from 'node:test';
import { buildAll } from '../build.mjs';
import { DOCS, SRC } from './helpers.mjs';

const DIST = path.join(DOCS, 'dist');
const PAGES = ['index.html', 'contributing/openspec/index.html'];

const read = async (rel) => {
	try {
		return await readFile(path.join(DIST, rel));
	} catch {
		throw new Error(`docs/dist/${rel} is missing: run pnpm build first`);
	}
};
const page = async (rel) => (await read(rel)).toString();
const head = (html) => html.slice(0, html.indexOf('</head>'));

describe('the built site', () => {
	let palette;
	before(async () => {
		palette = JSON.parse(await readFile(path.join(SRC, 'palette.json'), 'utf8'));
	});

	test('the site colors come from the brand CSS', async () => {
		const html = await page('index.html');
		const hrefs = [...html.matchAll(/<link rel="stylesheet" href="\/([^"]+\.css)"/g)].map((m) => m[1]);
		const inline = [...html.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]);
		const sheets = [...inline, ...(await Promise.all(hrefs.map(page)))].join('\n').toLowerCase();
		for (const mode of ['dark', 'light'])
			assert.match(sheets, new RegExp(`--sl-color-accent:\\s*${palette[mode].tokens.accent}`), `${mode} accent`);
	});

	test('the head of a page links the icons', async () => {
		for (const rel of PAGES) {
			const h = head(await page(rel));
			assert.match(h, /<link rel="(shortcut )?icon" href="\/favicon\.svg" type="image\/svg\+xml"\/?>/, rel);
			assert.match(h, /<link rel="icon" href="\/favicon\.ico"[^>]*>/, rel);
			assert.match(h, /<link rel="apple-touch-icon" href="\/apple-touch-icon\.png"\/?>/, rel);
			assert.match(h, /<link rel="manifest" href="\/site\.webmanifest"\/?>/, rel);
		}
	});

	test('the manifest names the app icons', async () => {
		const manifest = JSON.parse((await read('site.webmanifest')).toString());
		assert.deepEqual(
			manifest.icons.map((i) => [i.src, i.sizes]),
			[
				['/icon-192.png', '192x192'],
				['/icon-512.png', '512x512'],
			],
		);
	});

	test('a page names the social image', async () => {
		for (const rel of PAGES) assert.match(head(await page(rel)), /<meta property="og:image" content="https:\/\/[^"\/]+\/social\.png"\/?>/, rel);
	});

	test('the header shows the logo', async () => {
		const html = await page('index.html');
		const header = html.slice(html.indexOf('<header'), html.indexOf('</header>'));
		for (const mode of ['light', 'dark']) {
			const src = header.match(new RegExp(`<img[^>]*src="([^"]*logo-${mode}[^"]*\\.svg)"`))?.[1];
			assert.ok(src, `no ${mode} logo in the header`);
			const svg = (await read(src.replace(/^\//, ''))).toString();
			const { frame, light, step } = palette[mode].mark;
			for (const color of [frame, light, step]) assert.match(svg, new RegExp(`<rect [^>]*fill="${color}"`), `${mode} logo: ${color}`);
			assert.equal((svg.match(/<path fill="#[0-9a-f]{6}" d="M/g) ?? []).length, 2, `${mode} logo: the wordmark paths`);
		}
	});

	test('the home page shows the picture of the hero', async () => {
		const html = await page('index.html');
		const hero = html.indexOf('class="hero"');
		assert.ok(hero >= 0, 'no hero on the home page');
		const below = html.slice(html.indexOf('class="sl-markdown-content"', hero));
		const picture = below.match(/<img [^>]*src="\/_astro\/hero\.[^"]+"[^>]*>/);
		assert.ok(picture, 'no picture of the hero below the hero');
		assert.match(picture[0], / alt="[^"]+"/);
	});

	test('each still of the home page opens large', async () => {
		const html = await page('index.html');
		assert.match(html, /<starlight-image-zoom[ >]/, 'the home page lacks the part that opens a picture large');
		const stills = html.match(/<figure class="site-shot"[^>]*>.*?<\/figure>/gs);
		assert.ok(stills, 'no still on the home page');
		for (const still of stills) assert.match(still, /<starlight-image-zoom-zoomable[^>]*>\s*<img /, 'a still that does not open large');
	});

	test('the list for agents names the copy of the install page under its sidebar group', async () => {
		const list = await page('llms.txt');
		const group = list.match(/^## Start here\n\n((?:- .*\n)+)/m);
		assert.ok(group, 'no heading "Start here" in llms.txt');
		assert.match(group[1], /^- \[Install\]\(\/start\/install\.md\)/m);
		assert.doesNotMatch(list, /^## Pages$/m, 'a page fits no section of llms.txt');
	});

	test('a page has a Markdown copy, and its head names the copy', async () => {
		assert.match(await page('start/install.md'), /^# Install\n/);
		for (const [html, copy] of [
			['index.html', '/index.md'],
			['start/install/index.html', '/start/install.md'],
			['other-clients/index.html', '/other-clients.md'],
		]) {
			await read(copy.slice(1));
			assert.ok(head(await page(html)).includes(`<link rel="alternate" type="text/markdown" href="${copy}">`), html);
		}
		assert.match(await page('llms-full.txt'), /^URL: https:\/\/mu-portal\.org\/start\/install\/$/m);
	});

	test('the copy of the landing page starts with the headline of the hero', async () => {
		const [, headline] = (await page('index.html')).match(/<h1 id="_top"[^>]*>([^<]+)<\/h1>/);
		assert.ok((await page('index.md')).startsWith(`# ${headline.trim()}\n`));
	});

	test('the site has no robots.txt', async () => {
		await assert.rejects(read('robots.txt'), /is missing/);
	});

	test('the changelog pages have no Markdown copy', async () => {
		await assert.rejects(read('changelog.md'), /is missing/);
		assert.doesNotMatch(await page('llms.txt'), /\]\(\/changelog/);
	});

	test('each recording of the home page and of the tour is built', async () => {
		for (const name of ['index.html', 'tour/index.html']) {
			const videos = (await page(name)).match(/<video [^>]*>.*?<\/video>/gs);
			assert.ok(videos, `no recording on ${name}`);
			for (const video of videos) {
				const files = [...video.matchAll(/ (?:src|poster)="\/([^"]+)"/g)].map((m) => m[1]);
				assert.equal(files.length, 3, `a recording on ${name} names a poster and two sources`);
				for (const file of files) await read(file);
			}
		}
	});

	test('the changelog page and the home page show the newest version of CHANGELOG.md', async () => {
		const newest = (await readFile(path.join(DOCS, '..', 'CHANGELOG.md'), 'utf8')).match(/^## (\S+)/m);
		assert.ok(newest, 'CHANGELOG.md holds no version');
		for (const rel of ['changelog/index.html', 'index.html'])
			assert.ok((await page(rel)).includes(`>${newest[1]}<`), `${rel} does not show ${newest[1]}`);
	});

	test('the decision page is built', async () => {
		const html = await page('decisions/brand/index.html');
		const headings = [...html.matchAll(/<h2[^>]*id="([^"]+)"/g)].map((m) => m[1]);
		assert.deepEqual(headings.filter((h) => ['decision', 'reason', 'consequences'].includes(h)), ['decision', 'reason', 'consequences']);
	});

	test('the stock icon is gone', async () => {
		const brand = (await buildAll(SRC)).get('public/favicon.svg');
		assert.ok((await read('favicon.svg')).equals(brand));
	});
});
