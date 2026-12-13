import assert from 'node:assert/strict';
import { copyFile, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { before, describe, test } from 'node:test';
import sharp from 'sharp';
import ico from 'sharp-ico';
import { MU_AT, buildAll, contrast, passesAA } from '../build.mjs';
import { DOCS, SRC, editPalette, listFiles, run, snapshot, srcCopy, tempDir } from './helpers.mjs';

// The exports that the spec names, by their path under the output folder.
const SPEC_EXPORTS = [
	'brand/masters/app-icon-1024.png',
	'brand/masters/mark.svg',
	'brand/masters/social.png',
	'brand/masters/social.svg',
	'brand/masters/wordmark.svg',
	'public/apple-touch-icon.png',
	'public/favicon.ico',
	'public/favicon.svg',
	'public/icon-192.png',
	'public/icon-512.png',
	'public/site.webmanifest',
	'public/social.png',
	'src/assets/brand/hero.png',
	'src/assets/brand/logo-dark.svg',
	'src/assets/brand/logo-light.svg',
	'src/styles/brand.css',
];
const COMMITTED = ['brand/masters', 'public', 'src/assets/brand', 'src/styles'];
const committedSnapshot = async () => Object.fromEntries(await Promise.all(COMMITTED.map(async (d) => [d, await snapshot(path.join(DOCS, d))])));

// Runs the script on a changed copy of the sources and returns the result and the output folder.
async function runWith(change) {
	const src = await srcCopy();
	await change(src);
	const out = await tempDir();
	return { result: run('build.mjs', ['--src', src, '--out', out]), out };
}

async function assertStops(change, ...names) {
	const { result, out } = await runWith(change);
	assert.notEqual(result.status, 0);
	for (const name of names) assert.match(result.stderr, new RegExp(name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
	assert.deepEqual(await listFiles(out), []);
	return result.stderr;
}

describe('the export script', () => {
	test('the sources are in one folder', async () => {
		const files = await listFiles(SRC);
		for (const f of ['door.txt', 'hero.png', 'mu.txt', 'palette.json', 'fonts/JetBrainsMono-ExtraBold.ttf', 'fonts/JetBrainsMono-Regular.ttf', 'fonts/OFL.txt'])
			assert.ok(files.includes(f), f);
		assert.match(await readFile(path.join(SRC, 'fonts/OFL.txt'), 'utf8'), /SIL OPEN FONT LICENSE/);
	});

	test('the script takes its folders', async () => {
		const src = await srcCopy();
		await editPalette(src, (p) => {
			p.dark.mark.step = '#ff70b5';
		});
		// The copy draws the wordmark with the Regular weight, so a script that read the committed fonts would give the committed wordmark, and fail below.
		await copyFile(path.join(src, 'fonts/JetBrainsMono-Regular.ttf'), path.join(src, 'fonts/JetBrainsMono-ExtraBold.ttf'));
		// The copy has another hero, so a script that read the committed hero would fail below.
		await copyFile(path.join(DOCS, 'public/icon-192.png'), path.join(src, 'hero.png'));
		const before = await snapshot(src);
		const committed = await committedSnapshot();
		const out = await tempDir();
		const result = run('build.mjs', ['--src', src, '--out', out]);
		assert.equal(result.status, 0, result.stderr);
		assert.deepEqual(await listFiles(out), SPEC_EXPORTS);
		assert.match(await readFile(path.join(out, 'brand/masters/mark.svg'), 'utf8'), /#ff70b5/);
		const wordmark = (dir) => readFile(path.join(dir, 'brand/masters/wordmark.svg'), 'utf8');
		assert.notEqual(await wordmark(out), await wordmark(DOCS));
		const hero = (dir) => readFile(path.join(dir, 'src/assets/brand/hero.png'));
		assert.deepEqual(await hero(out), await readFile(path.join(src, 'hero.png')));
		assert.notDeepEqual(await hero(out), await hero(DOCS));
		assert.deepEqual(await snapshot(src), before);
		assert.deepEqual(await committedSnapshot(), committed);
	});

	test('a bad grid stops the script', async () => {
		await assertStops(async (src) => {
			const file = path.join(src, 'door.txt');
			const rows = (await readFile(file, 'utf8')).split('\n');
			rows[4] = `..x${rows[4].slice(3)}`;
			await writeFile(file, rows.join('\n'));
		}, 'door.txt', 'row 5', 'column 3');
		await assertStops(async (src) => {
			const file = path.join(src, 'mu.txt');
			await writeFile(file, (await readFile(file, 'utf8')).replace('X...X.', 'X...Y.'));
		}, 'mu.txt', 'row 1', 'column 5');
		// The first cell of the second row of the mu stands on row 8, column 6 of the door.
		await assertStops(async (src) => {
			const file = path.join(src, 'door.txt');
			const rows = (await readFile(file, 'utf8')).split('\n');
			rows[7] = `${rows[7].slice(0, 5)}o${rows[7].slice(6)}`;
			await writeFile(file, rows.join('\n'));
		}, 'mu.txt', 'row 2, column 1', 'light cell');
	});

	test('a missing token stops the script', async () => {
		await assertStops((src) => editPalette(src, (p) => delete p.light.tokens['gray-7']), 'gray-7', 'light');
	});

	test('a pair below AA stops the script', async () => {
		// #6c6151 on #17141f is 3.00:1.
		await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['gray-3'] = '#6c6151')), 'muted on bg', 'dark', '2.998:1');
	});

	test('a pair at exactly 4.5:1 passes', () => {
		assert.equal(passesAA(4.5), true);
		assert.equal(passesAA(4.4999), false);
	});

	test('a pair just below 4.5:1 stops the script', async () => {
		// #887d6d on #17141f is 4.498:1, which rounds to 4.50 at two places.
		assert.ok(contrast('#887d6d', '#17141f') < 4.5);
		await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['gray-3'] = '#887d6d')), 'muted on bg', 'dark');
	});

	test('a link color is a text pair', async () => {
		await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['accent-high'] = '#6c6151')), 'link on bg', 'dark');
	});

	test('text on inline code is a text pair', async () => {
		await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['gray-5'] = '#8a8a8a')), 'text on inline code', 'dark');
	});

	test('the text of an aside is a text pair', async () => {
		await assertStops((src) => editPalette(src, (p) => (p.light.tokens['blue-low'] = '#6c6151')), 'note aside text', 'light');
		await assertStops((src) => editPalette(src, (p) => (p.dark.tokens['red-high'] = '#5a3a40')), 'danger aside title', 'dark');
	});

	test('the committed palette passes', async () => {
		await assert.doesNotReject(buildAll(SRC));
	});
});

describe('the exported images', () => {
	let files;
	let palette;
	let door;
	let mu;
	before(async () => {
		files = await buildAll(SRC);
		palette = JSON.parse(await readFile(path.join(SRC, 'palette.json'), 'utf8'));
		door = (await readFile(path.join(SRC, 'door.txt'), 'utf8')).trim().split('\n');
		mu = (await readFile(path.join(SRC, 'mu.txt'), 'utf8')).trim().split('\n');
	});

	const raw = async (png) => {
		const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
		return { data, width: info.width, height: info.height };
	};
	const hexAt = ({ data, width }, x, y) => {
		const i = (y * width + x) * 4;
		return { hex: `#${[...data.subarray(i, i + 3)].map((v) => v.toString(16).padStart(2, '0')).join('')}`, alpha: data[i + 3] };
	};
	const icoImages = () => Object.fromEntries(ico.decode(files.get('public/favicon.ico')).map((e) => [e.width, e]));
	const isMu = (r, c) => mu[r - MU_AT.row]?.[c - MU_AT.col] === 'X';

	test('each PNG has its size', async () => {
		const sizes = {
			'public/apple-touch-icon.png': [180, 180],
			'public/icon-192.png': [192, 192],
			'public/icon-512.png': [512, 512],
			'public/social.png': [1280, 640],
			'brand/masters/social.png': [1280, 640],
			'brand/masters/app-icon-1024.png': [1024, 1024],
		};
		for (const [rel, [w, h]] of Object.entries(sizes)) {
			const m = await sharp(files.get(rel)).metadata();
			assert.deepEqual([m.width, m.height], [w, h], rel);
		}
	});

	test('the ICO holds two sizes', () => {
		const entries = ico.decode(files.get('public/favicon.ico'));
		assert.deepEqual(entries.map((e) => [e.width, e.height, e.type]), [
			[16, 16, 'png'],
			[32, 32, 'png'],
		]);
	});

	test('no mu at 16 px', async () => {
		const img = await raw(Buffer.from(icoImages()[16].data));
		door.forEach((row, r) =>
			[...row].forEach((ch, c) => {
				if (ch === 'l') assert.equal(hexAt(img, c, r).hex, palette.light.mark.light, `cell ${r},${c}`);
			}),
		);
	});

	test('the mu at 32 px', async () => {
		const img = await raw(Buffer.from(icoImages()[32].data));
		const { frame, light } = palette.light.mark;
		let muPixels = 0;
		door.forEach((row, r) =>
			[...row].forEach((ch, c) => {
				if (ch !== 'l') return;
				const want = isMu(r, c) ? frame : light;
				for (const [dx, dy] of [[0, 0], [1, 0], [0, 1], [1, 1]]) {
					assert.equal(hexAt(img, c * 2 + dx, r * 2 + dy).hex, want, `cell ${r},${c}`);
					if (isMu(r, c)) muPixels++;
				}
			}),
		);
		assert.equal(muPixels, mu.join('').match(/X/g).length * 4);
	});

	test('each pixel has a palette color', async () => {
		const img = await raw(Buffer.from(icoImages()[16].data));
		const { frame, light, step } = palette.light.mark;
		const want = { o: frame, l: light, s: step };
		for (let y = 0; y < 16; y++)
			for (let x = 0; x < 16; x++) {
				const px = hexAt(img, x, y);
				const ch = door[y][x];
				if (ch === '.') assert.equal(px.alpha, 0, `pixel ${x},${y}`);
				else assert.deepEqual(px, { hex: want[ch], alpha: 255 }, `pixel ${x},${y}`);
			}
	});

	test('the favicon has both color sets', () => {
		const svg = files.get('public/favicon.svg').toString();
		const vars = (m) => `--frame:${m.frame};--light:${m.light};--step:${m.step}`;
		const media = svg.indexOf('@media (prefers-color-scheme: dark)');
		assert.ok(media > 0);
		const light = svg.indexOf(vars(palette.light.mark));
		assert.ok(light >= 0 && light < media);
		assert.ok(svg.indexOf(vars(palette.dark.mark), media) > media);
	});

	test('no transparent pixel in the master', async () => {
		const { data } = await raw(files.get('brand/masters/app-icon-1024.png'));
		for (let i = 3; i < data.length; i += 4) assert.equal(data[i], 255);
	});

	test('no text element in the wordmark', () => {
		for (const rel of ['brand/masters/wordmark.svg', 'src/assets/brand/logo-light.svg', 'src/assets/brand/logo-dark.svg', 'brand/masters/social.svg']) {
			const svg = files.get(rel).toString();
			assert.doesNotMatch(svg, /<text/, rel);
			assert.doesNotMatch(svg, /font-family/, rel);
			assert.match(svg, /<path fill="#[0-9a-f]{6}" d="M/, rel);
		}
	});
});

describe('a full run', () => {
	test('a fresh run writes each export', async () => {
		const out = await tempDir();
		const result = run('build.mjs', ['--out', out]);
		assert.equal(result.status, 0, result.stderr);
		assert.deepEqual(await listFiles(out), SPEC_EXPORTS);
	});

	test('a second run changes nothing', async () => {
		const out = await tempDir();
		assert.equal(run('build.mjs', ['--out', out]).status, 0);
		const first = await snapshot(out);
		assert.equal(run('build.mjs', ['--out', out]).status, 0);
		assert.deepEqual(await snapshot(out), first);
	});
});
