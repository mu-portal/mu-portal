#!/usr/bin/env node
// Writes every export of the brand from the sources in src/ and the fonts in fonts/.
// Usage: node build.mjs [--src <folder>] [--out <folder>]
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import opentype from 'opentype.js';
import sharp from 'sharp';
import ico from 'sharp-ico';

const here = path.dirname(fileURLToPath(import.meta.url));
export const DEFAULT_SRC = path.join(here, 'src');
export const DEFAULT_OUT = path.resolve(here, '..');

// Each export, by its path under the output folder.
export const EXPORTS = [
	'brand/masters/mark.svg',
	'brand/masters/wordmark.svg',
	'brand/masters/social.svg',
	'brand/masters/social.png',
	'brand/masters/app-icon-1024.png',
	'public/favicon.svg',
	'public/favicon.ico',
	'public/apple-touch-icon.png',
	'public/icon-192.png',
	'public/icon-512.png',
	'public/social.png',
	'public/site.webmanifest',
	'src/assets/brand/logo-light.svg',
	'src/assets/brand/logo-dark.svg',
	'src/assets/brand/mark-light.svg',
	'src/assets/brand/mark-dark.svg',
	'src/styles/brand.css',
];

// The color tokens that Starlight reads in each mode.
const HUES = ['orange', 'green', 'blue', 'purple', 'red'];
const BASE_TOKENS = [
	...['white', 'gray-1', 'gray-2', 'gray-3', 'gray-4', 'gray-5', 'gray-6', 'black', 'accent-low', 'accent', 'accent-high'],
	...HUES.flatMap((h) => [`${h}-low`, h, `${h}-high`]),
];
export const TOKENS = { dark: BASE_TOKENS, light: [...BASE_TOKENS, 'gray-7'] };
const MARK_COLORS = ['frame', 'light', 'step'];

// The asides of Starlight and their hues. An aside draws its text in white and its title in the high hue, on the low hue.
const ASIDES = { note: 'blue', tip: 'purple', caution: 'orange', danger: 'red' };
const asidePairs = Object.entries(ASIDES).flatMap(([aside, h]) => [
	[`${aside} aside text`, 'white', `${h}-low`],
	[`${aside} aside title`, `${h}-high`, `${h}-low`],
]);

// The pairs of tokens that Starlight uses to draw text, as [name, text, background].
export const PAIRS = {
	dark: [
		['heading on bg', 'white', 'black'],
		['text on bg', 'gray-2', 'black'],
		['muted on bg', 'gray-3', 'black'],
		['text on nav', 'gray-2', 'gray-6'],
		['link on bg', 'accent-high', 'black'],
		['current page', 'accent-low', 'accent-high'],
		['primary button', 'black', 'accent-high'],
		['text on inline code', 'gray-2', 'gray-5'],
		...asidePairs,
	],
	light: [
		['heading on bg', 'white', 'black'],
		['text on bg', 'gray-2', 'black'],
		['muted on bg', 'gray-3', 'black'],
		['text on nav', 'gray-2', 'gray-7'],
		['link on bg', 'accent', 'black'],
		['current page', 'black', 'accent'],
		['primary button', 'black', 'accent'],
		['text on inline code', 'gray-2', 'gray-6'],
		...asidePairs,
	],
};

export const AA = 4.5;
export const passesAA = (ratio) => ratio >= AA;

// The mu stands at this column and row of the door grid.
export const MU_AT = { col: 5, row: 6 };

export class BrandError extends Error {}

const HEX6 = /^#[0-9a-f]{6}$/;

function luminance(hex) {
	const n = parseInt(hex.slice(1), 16);
	const lin = (v) => {
		v /= 255;
		return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
	};
	return 0.2126 * lin(n >> 16) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
}

export function contrast(a, b) {
	const [x, y] = [luminance(a), luminance(b)];
	return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

function readGrid(text, file, rows, cols, chars) {
	const lines = text.replace(/\n$/, '').split('\n');
	if (lines.length !== rows) throw new BrandError(`${file}: ${lines.length} rows, want ${rows}`);
	lines.forEach((line, r) => {
		if (line.length !== cols) throw new BrandError(`${file}: row ${r + 1} has ${line.length} columns, want ${cols}`);
		[...line].forEach((ch, c) => {
			if (!chars.includes(ch)) throw new BrandError(`${file}: row ${r + 1}, column ${c + 1}: '${ch}' is not one of ${chars}`);
		});
	});
	return lines;
}

function checkPalette(palette) {
	for (const mode of ['dark', 'light']) {
		const m = palette[mode];
		if (!m) throw new BrandError(`palette.json: no ${mode} mode`);
		for (const t of TOKENS[mode]) {
			if (!m.tokens?.[t]) throw new BrandError(`palette.json: token ${t} is missing in ${mode}`);
		}
		for (const k of MARK_COLORS) {
			if (!m.mark?.[k]) throw new BrandError(`palette.json: mark color ${k} is missing in ${mode}`);
		}
		if (!m.second) throw new BrandError(`palette.json: second color is missing in ${mode}`);
		for (const v of [...Object.values(m.tokens), ...Object.values(m.mark), m.second]) {
			if (!HEX6.test(v)) throw new BrandError(`palette.json: ${v} in ${mode} is not a lowercase six-digit hex color`);
		}
	}
	const low = [];
	for (const mode of ['dark', 'light']) {
		const t = palette[mode].tokens;
		for (const [name, fg, bg] of PAIRS[mode]) {
			const r = contrast(t[fg], t[bg]);
			if (!passesAA(r)) low.push(`${name} (${fg} on ${bg}) in ${mode}: ${r.toFixed(3)}:1, below ${AA}:1`);
		}
	}
	if (low.length) throw new BrandError(`palette.json: contrast below WCAG 2 AA:\n  ${low.join('\n  ')}`);
}

export async function readSources(src) {
	const door = readGrid(await readFile(path.join(src, 'door.txt'), 'utf8'), 'door.txt', 16, 16, 'ols.');
	const mu = readGrid(await readFile(path.join(src, 'mu.txt'), 'utf8'), 'mu.txt', 8, 6, 'X.');
	mu.forEach((line, r) =>
		[...line].forEach((ch, c) => {
			if (ch === 'X' && door[MU_AT.row + r][MU_AT.col + c] !== 'l')
				throw new BrandError(`mu.txt: row ${r + 1}, column ${c + 1} is not on a light cell of the door`);
		}),
	);
	const palette = JSON.parse(await readFile(path.join(src, 'palette.json'), 'utf8'));
	checkPalette(palette);
	return { door, mu, palette };
}

// The grid of the mark as characters, with the mu as 'm' when it shows.
export function markGrid(door, mu, withMu) {
	const grid = door.map((line) => [...line]);
	if (withMu)
		mu.forEach((line, r) =>
			[...line].forEach((ch, c) => {
				if (ch === 'X') grid[MU_AT.row + r][MU_AT.col + c] = 'm';
			}),
		);
	return grid;
}

const rgba = (hex) => [parseInt(hex.slice(1, 3), 16), parseInt(hex.slice(3, 5), 16), parseInt(hex.slice(5, 7), 16), 255];
const cellColor = (mark, ch) => ({ o: mark.frame, m: mark.frame, l: mark.light, s: mark.step })[ch];

// Draws the mark into raw RGBA pixels, with no resize and no blend.
function drawMark(grid, mark, cell, margin, background) {
	const size = 16 * cell + 2 * margin;
	const px = Buffer.alloc(size * size * 4);
	if (background) {
		const bg = rgba(background);
		for (let i = 0; i < size * size; i++) px.set(bg, i * 4);
	}
	grid.forEach((row, r) =>
		row.forEach((ch, c) => {
			if (ch === '.') return;
			const color = rgba(cellColor(mark, ch));
			for (let y = 0; y < cell; y++)
				for (let x = 0; x < cell; x++) px.set(color, ((margin + r * cell + y) * size + margin + c * cell + x) * 4);
		}),
	);
	return sharp(px, { raw: { width: size, height: size, channels: 4 } })
		.png({ compressionLevel: 9, adaptiveFiltering: false })
		.toBuffer();
}

// The rects of the mark, one for each run of one color in a row.
function markRects(grid, fillOf, cell, x0, y0) {
	const out = [];
	grid.forEach((row, r) => {
		let c = 0;
		while (c < 16) {
			const ch = row[c];
			let end = c;
			while (end < 16 && fillOf(row[end]) === fillOf(ch)) end++;
			if (ch !== '.') out.push(`<rect x="${x0 + c * cell}" y="${y0 + r * cell}" width="${(end - c) * cell}" height="${cell}" fill="${fillOf(ch)}"/>`);
			c = end;
		}
	});
	return out.join('');
}

const fixed = (n) => Number(n.toFixed(2));

// SVG path data from the commands of an opentype.js path. Path.toPathData of opentype.js 2.0.0
// writes NaN for some coordinates, so the script formats the numbers itself.
function pathData(p) {
	const n = (v) => fixed(v).toString();
	return p.commands
		.map((c) => {
			switch (c.type) {
				case 'M':
				case 'L':
					return `${c.type}${n(c.x)} ${n(c.y)}`;
				case 'Q':
					return `Q${n(c.x1)} ${n(c.y1)} ${n(c.x)} ${n(c.y)}`;
				case 'C':
					return `C${n(c.x1)} ${n(c.y1)} ${n(c.x2)} ${n(c.y2)} ${n(c.x)} ${n(c.y)}`;
				case 'Z':
					return 'Z';
				default:
					throw new Error(`unknown path command ${c.type}`);
			}
		})
		.join('');
}

// The path of a line of text. The font is monospace, so each glyph goes at the advance of the one
// before, with no shaping: opentype.js cannot apply every substitution table of JetBrains Mono.
function textPath(font, text, x, baseline, size) {
	const scale = size / font.unitsPerEm;
	let at = x;
	return [...text]
		.map((ch) => {
			const glyph = font.charToGlyph(ch);
			const d = pathData(glyph.getPath(at, baseline, size));
			at += glyph.advanceWidth * scale;
			return d;
		})
		.join('');
}

// The wordmark as paths: `mu` in the accent, a block in the second color, then `portal`.
function wordmark(font, colors, size, x, baseline) {
	const adv = (font.charToGlyph('m').advanceWidth * size) / font.unitsPerEm;
	const pathOf = (text, at) => textPath(font, text, at, baseline, size);
	const xh = (font.tables.os2.sxHeight / font.unitsPerEm) * size;
	const blockH = fixed(xh * 0.5);
	const block = `<rect x="${fixed(x + 2 * adv + adv * 0.08)}" y="${fixed(baseline - blockH)}" width="${fixed(adv * 0.84)}" height="${blockH}" fill="${colors.block}"/>`;
	return {
		svg: `<path fill="${colors.mu}" d="${pathOf('mu', x)}"/>${block}<path fill="${colors.word}" d="${pathOf('portal', x + 3 * adv)}"/>`,
		width: fixed(9 * adv),
	};
}

const svgDoc = (w, h, body, extra = '') =>
	`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}"${extra}>${body}</svg>\n`;

function css(palette) {
	const block = (sel, tokens) =>
		`${sel} {\n${Object.entries(tokens)
			.map(([k, v]) => `\t--sl-color-${k}: ${v};`)
			.join('\n')}\n}\n`;
	return `/* Written by docs/brand/build.mjs from docs/brand/src/palette.json. Do not edit. */\n${block(':root', palette.dark.tokens)}\n${block(":root[data-theme='light']", palette.light.tokens)}`;
}

// Builds every export in memory, as a map from its path to its bytes.
export async function buildAll(src = DEFAULT_SRC) {
	const { door, mu, palette } = await readSources(src);
	const [bold, regular] = await Promise.all(
		['JetBrainsMono-ExtraBold.ttf', 'JetBrainsMono-Regular.ttf'].map(async (f) => {
			const b = await readFile(path.join(src, 'fonts', f));
			return opentype.parse(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));
		}),
	);
	const { dark, light } = palette;
	const withMu = markGrid(door, mu, true);
	const noMu = markGrid(door, mu, false);
	const fillFrom = (mark) => (ch) => (ch === '.' ? 'none' : cellColor(mark, ch));
	const out = new Map();

	out.set('brand/masters/mark.svg', svgDoc(16, 16, markRects(withMu, fillFrom(dark.mark), 1, 0, 0), ' shape-rendering="crispEdges"'));

	const varFill = (ch) => ({ o: 'var(--frame)', m: 'var(--frame)', l: 'var(--light)', s: 'var(--step)', '.': 'none' })[ch];
	const vars = (m) => `--frame:${m.frame};--light:${m.light};--step:${m.step}`;
	out.set(
		'public/favicon.svg',
		svgDoc(
			16,
			16,
			`<style>:root{${vars(light.mark)}}@media (prefers-color-scheme: dark){:root{${vars(dark.mark)}}}</style>${markRects(noMu, varFill, 1, 0, 0)}`,
			' shape-rendering="crispEdges"',
		),
	);

	const [ico16, ico32] = await Promise.all([drawMark(noMu, light.mark, 1, 0, null), drawMark(withMu, light.mark, 2, 0, null)]);
	out.set('public/favicon.ico', ico.encode([ico16, ico32]));

	const bg = dark.tokens.black;
	out.set('public/apple-touch-icon.png', await drawMark(withMu, dark.mark, 10, 10, bg));
	out.set('public/icon-192.png', await drawMark(withMu, dark.mark, 10, 16, bg));
	out.set('public/icon-512.png', await drawMark(withMu, dark.mark, 26, 48, bg));
	out.set('brand/masters/app-icon-1024.png', await drawMark(withMu, dark.mark, 48, 128, bg));

	const darkWord = { mu: dark.tokens.accent, block: dark.second, word: dark.tokens['gray-1'] };
	const lightWord = { mu: light.tokens.accent, block: light.second, word: light.tokens['gray-1'] };

	const wm = wordmark(bold, darkWord, 48, 0, 40);
	out.set('brand/masters/wordmark.svg', svgDoc(wm.width, 52, wm.svg));

	for (const [mode, p, words] of [['light', light, lightWord], ['dark', dark, darkWord]]) {
		const w = wordmark(bold, words, 26, 42, 24);
		out.set(`src/assets/brand/logo-${mode}.svg`, svgDoc(fixed(42 + w.width), 32, markRects(withMu, fillFrom(p.mark), 2, 0, 0) + w.svg, ' shape-rendering="crispEdges"'));
		out.set(`src/assets/brand/mark-${mode}.svg`, svgDoc(320, 320, markRects(withMu, fillFrom(p.mark), 20, 0, 0), ' shape-rendering="crispEdges"'));
	}

	const sw = wordmark(bold, darkWord, 96, 448, 330);
	const tagline = textPath(regular, 'A client and server for MU* text games', 452, 400, 30);
	const social = svgDoc(
		1280,
		640,
		`<rect width="1280" height="640" fill="${bg}"/>${markRects(withMu, fillFrom(dark.mark), 16, 128, 192)}${sw.svg}<path fill="${dark.tokens['gray-3']}" d="${tagline}"/>`,
	);
	out.set('brand/masters/social.svg', social);
	const socialPng = await sharp(Buffer.from(social)).png({ compressionLevel: 9, adaptiveFiltering: false }).toBuffer();
	out.set('brand/masters/social.png', socialPng);
	out.set('public/social.png', socialPng);

	out.set(
		'public/site.webmanifest',
		`${JSON.stringify(
			{
				name: 'mu-portal',
				short_name: 'mu-portal',
				icons: [
					{ src: '/icon-192.png', sizes: '192x192', type: 'image/png' },
					{ src: '/icon-512.png', sizes: '512x512', type: 'image/png' },
				],
				theme_color: bg,
				background_color: bg,
				display: 'browser',
			},
			null,
			2,
		)}\n`,
	);
	out.set('src/styles/brand.css', css(palette));

	for (const rel of EXPORTS) if (!out.has(rel)) throw new Error(`build: no output for ${rel}`);
	return new Map([...out].map(([k, v]) => [k, Buffer.isBuffer(v) ? v : Buffer.from(v)]));
}

export async function writeAll(files, outDir) {
	for (const [rel, bytes] of files) {
		const file = path.join(outDir, rel);
		await mkdir(path.dirname(file), { recursive: true });
		await writeFile(file, bytes);
	}
}

export function parseArgs(argv, names) {
	const opts = {};
	for (let i = 0; i < argv.length; i++) {
		const name = argv[i].replace(/^--/, '');
		if (!names.includes(name) || i + 1 >= argv.length) throw new BrandError(`unknown or incomplete option: ${argv[i]}`);
		opts[name] = path.resolve(argv[++i]);
	}
	return opts;
}

async function main() {
	const opts = parseArgs(process.argv.slice(2), ['src', 'out']);
	const files = await buildAll(opts.src ?? DEFAULT_SRC);
	await writeAll(files, opts.out ?? DEFAULT_OUT);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	main().catch((err) => {
		console.error(err instanceof BrandError ? `brand: ${err.message}` : err);
		process.exit(1);
	});
}
