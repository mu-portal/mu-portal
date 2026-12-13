import assert from 'node:assert/strict';
import { cp, mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { describe, test } from 'node:test';
import sharp from 'sharp';
import ico from 'sharp-ico';
import { EXPORTS } from '../build.mjs';
import { DOCS, editPalette, run, snapshot, srcCopy, tempDir } from './helpers.mjs';

// A copy of the committed exports, which a test can change.
async function exportsCopy() {
	const dir = await tempDir();
	for (const rel of EXPORTS) {
		await mkdir(path.dirname(path.join(dir, rel)), { recursive: true });
		await cp(path.join(DOCS, rel), path.join(dir, rel));
	}
	return dir;
}

// Exports built on this machine, so the letters of social.png have this rasterizer's smoothing and no other difference.
async function freshExports() {
	const dir = await tempDir();
	const result = run('build.mjs', ['--src', await srcCopy(), '--out', dir]);
	assert.equal(result.status, 0, result.stderr);
	return dir;
}

async function check(exportsDir, ...args) {
	const src = await srcCopy();
	return run('check.mjs', ['--src', src, '--exports', exportsDir, ...args]);
}

// Changes pixels of a PNG: change(data, width, height) edits the raw RGBA bytes in place.
async function editPng(png, change) {
	const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
	change(data, info.width, info.height);
	return sharp(data, { raw: { width: info.width, height: info.height, channels: 4 } }).png().toBuffer();
}

// Moves the red channel of `count` pixels of social.png by `step`, away from the end of its range.
async function shiftSocial(dir, count, step) {
	const file = path.join(dir, 'public/social.png');
	await writeFile(
		file,
		await editPng(await readFile(file), (data) => {
			for (let i = 0; i < count; i++) data[i * 4] = data[i * 4] >= 128 ? data[i * 4] - step : data[i * 4] + step;
		}),
	);
}

const SOCIAL_PIXELS = 1280 * 640;
const LIMIT = Math.floor(SOCIAL_PIXELS * 0.01);

describe('the drift check', () => {
	test('the check takes its folders', async () => {
		const src = await srcCopy();
		const dir = await exportsCopy();
		const before = [await snapshot(src), await snapshot(dir)];
		const result = run('check.mjs', ['--src', src, '--exports', dir]);
		assert.equal(result.status, 0, result.stderr);
		assert.deepEqual([await snapshot(src), await snapshot(dir)], before);
	});

	test('a stale export fails the check', async () => {
		const src = await srcCopy();
		await editPalette(src, (p) => {
			p.dark.mark.step = '#ff70b5';
			p.dark.second = '#ff70b5';
		});
		const result = run('check.mjs', ['--src', src, '--exports', await exportsCopy(), '--only', 'drift']);
		assert.equal(result.status, 1);
		for (const rel of ['brand/masters/mark.svg', 'public/icon-192.png', 'public/favicon.svg']) assert.match(result.stderr, new RegExp(rel));
		assert.doesNotMatch(result.stderr, /favicon\.ico/);
	});

	test('an image of another size fails', async () => {
		const dir = await exportsCopy();
		const file = path.join(dir, 'public/icon-192.png');
		await writeFile(file, await sharp(await readFile(file)).resize(96, 96, { kernel: 'nearest' }).png().toBuffer());
		const result = await check(dir, '--only', 'drift');
		assert.equal(result.status, 1);
		assert.match(result.stderr, /public\/icon-192\.png: size 96x96, want 192x192/);
	});

	test('a missing export fails the check', async () => {
		const dir = await exportsCopy();
		await rm(path.join(dir, 'public/icon-192.png'));
		const result = await check(dir, '--only', 'drift');
		assert.equal(result.status, 1);
		assert.match(result.stderr, /public\/icon-192\.png: missing/);
	});

	test('font rendering at the tolerance passes', async () => {
		const dir = await freshExports();
		await shiftSocial(dir, LIMIT, 8);
		const result = await check(dir, '--only', 'drift');
		assert.equal(result.status, 0, result.stderr);
	});

	test('one pixel past the tolerance fails', async () => {
		const dir = await freshExports();
		await shiftSocial(dir, LIMIT + 1, 8);
		const result = await check(dir, '--only', 'drift');
		assert.equal(result.status, 1);
		assert.match(result.stderr, /public\/social\.png: 8193 of 819200 pixels differ/);
	});

	test('one channel past the tolerance fails', async () => {
		const dir = await freshExports();
		await shiftSocial(dir, 1, 9);
		const result = await check(dir, '--only', 'drift');
		assert.equal(result.status, 1);
		assert.match(result.stderr, /public\/social\.png: a channel differs by 9 of 255/);
	});

	test('a grid image one step off fails', async () => {
		const dir = await exportsCopy();
		const file = path.join(dir, 'public/favicon.ico');
		const [i16, i32] = ico.decode(await readFile(file)).map((e) => Buffer.from(e.data));
		// Pixel 7,7 is a light cell: one step off in its green channel.
		const off = await editPng(i16, (data, width) => {
			data[(7 * width + 7) * 4 + 1] -= 1;
		});
		await writeFile(file, ico.encode([off, i32]));
		const result = await check(dir, '--only', 'drift');
		assert.equal(result.status, 1);
		assert.match(result.stderr, /public\/favicon\.ico: image 1/);
	});
});

describe('the color check', () => {
	async function withEdit(rel, edit) {
		const dir = await exportsCopy();
		const file = path.join(dir, rel);
		await writeFile(file, edit(await readFile(file, 'utf8')));
		return check(dir, '--only', 'colors');
	}
	const firstFill = (svg, value) => svg.replace(/fill="#[0-9a-f]{6}"/, `fill="${value}"`);

	test('a stray color fails the check', async () => {
		const result = await withEdit('src/styles/brand.css', (css) => `${css}:root { --x: #ff0000; }\n`);
		assert.equal(result.status, 1);
		assert.match(result.stderr, /src\/styles\/brand\.css: #ff0000 is not a palette color/);
	});

	test('a stray color in a gray token fails the check', async () => {
		const result = await withEdit('src/styles/brand.css', (css) => css.replace(/--sl-color-gray-2: #[0-9a-f]{6};/, '--sl-color-gray-2: #ff0000;'));
		assert.equal(result.status, 1);
		assert.match(result.stderr, /src\/styles\/brand\.css: #ff0000 is not a palette color/);
	});

	test('another color form fails the check', async () => {
		for (const value of ['#F00', 'rgb(255, 0, 0)', 'hsl(0, 100%, 50%)', 'red']) {
			const result = await withEdit('brand/masters/mark.svg', (svg) => firstFill(svg, value));
			assert.equal(result.status, 1, value);
			assert.ok(result.stderr.includes(`brand/masters/mark.svg: ${value} is not a palette color`), result.stderr);
		}
	});

	test('a var() fallback color fails the check', async () => {
		const dir = await exportsCopy();
		const file = path.join(dir, 'src/styles/brand.css');
		await writeFile(file, `${await readFile(file, 'utf8')}:root { --x: var(--y, #ff0000); }\n`);
		const result = await check(dir, '--only', 'colors');
		assert.equal(result.status, 1);
		assert.match(result.stderr, /#ff0000 is not a palette color/);
	});

	test('a palette color in upper case passes', async () => {
		const result = await withEdit('brand/masters/mark.svg', (svg) => svg.replace(/fill="(#[0-9a-f]{6})"/, (_, c) => `fill="${c.toUpperCase()}"`));
		assert.equal(result.status, 0, result.stderr);
	});

	test('a shape with no fill fails the check', async () => {
		const result = await withEdit('brand/masters/mark.svg', (svg) => svg.replace('</svg>', '<path d="M0 0h1v1z"/></svg>'));
		assert.equal(result.status, 1);
		assert.match(result.stderr, /brand\/masters\/mark\.svg: a shape has no fill: <path/);
	});

	test('the colors half ignores a stale export', async () => {
		const dir = await exportsCopy();
		await shiftSocial(dir, 1, 9);
		assert.equal((await check(dir, '--only', 'colors')).status, 0);
	});
});
