#!/usr/bin/env node
// Compares the committed brand exports with a fresh build, and checks that they use only palette colors.
// Usage: node check.mjs [--src <folder>] [--exports <folder>] [--only drift|colors]
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import colorNames from 'color-name';
import sharp from 'sharp';
import ico from 'sharp-ico';
import { BrandError, DEFAULT_OUT, DEFAULT_SRC, EXPORTS, buildAll } from './build.mjs';

// social.png holds outlined letters that the rasterizer smooths, and the smoothing can differ
// between machines. Every other image is drawn from the grid and must match exactly.
export const TOLERANT = new Set(['brand/masters/social.png', 'public/social.png']);
export const MAX_SHARE = 0.01;
export const MAX_STEP = 8;

async function pixels(png) {
	const { data, info } = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
	return { data, width: info.width, height: info.height };
}

// Returns null when the images are equal within the limits, or the reason they are not.
export function comparePixels(a, b, { share = 0, step = 0 } = {}) {
	if (a.width !== b.width || a.height !== b.height) return `size ${b.width}x${b.height}, want ${a.width}x${a.height}`;
	const total = a.width * a.height;
	let differ = 0;
	let worst = 0;
	for (let i = 0; i < total; i++) {
		let max = 0;
		for (let k = 0; k < 4; k++) max = Math.max(max, Math.abs(a.data[i * 4 + k] - b.data[i * 4 + k]));
		if (max > 0) differ++;
		worst = Math.max(worst, max);
	}
	if (worst > step) return `a channel differs by ${worst} of 255, more than ${step}`;
	if (differ > Math.floor(total * share)) return `${differ} of ${total} pixels differ, more than ${share * 100}%`;
	return null;
}

async function compareFile(rel, fresh, committed) {
	const ext = path.extname(rel);
	if (ext === '.png') {
		const limits = TOLERANT.has(rel) ? { share: MAX_SHARE, step: MAX_STEP } : {};
		return comparePixels(await pixels(fresh), await pixels(committed), limits);
	}
	if (ext === '.ico') {
		const [a, b] = [ico.decode(fresh), ico.decode(committed)];
		if (a.length !== b.length) return `${b.length} images, want ${a.length}`;
		for (let i = 0; i < a.length; i++) {
			const why = comparePixels(await pixels(Buffer.from(a[i].data)), await pixels(Buffer.from(b[i].data)));
			if (why) return `image ${i + 1}: ${why}`;
		}
		return null;
	}
	return fresh.equals(committed) ? null : 'bytes differ';
}

export async function checkDrift(files, exportsDir) {
	const problems = [];
	for (const rel of EXPORTS) {
		const committed = await readFile(path.join(exportsDir, rel)).catch(() => null);
		if (!committed) {
			problems.push(`${rel}: missing`);
			continue;
		}
		const why = await compareFile(rel, files.get(rel), committed);
		if (why) problems.push(`${rel}: ${why}, run pnpm brand:build`);
	}
	return problems;
}

const NAMES = new Set([...Object.keys(colorNames), 'transparent', 'currentcolor']);
const COLOR_FN = /\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\([^)]*\)/gi;
const HEX = /#[0-9a-f]+\b/gi;
const SHAPES = new Set(['rect', 'path', 'circle', 'ellipse', 'polygon', 'polyline', 'line']);

// The color values of a file: SVG paint attributes and CSS declarations.
function colorValues(text) {
	const values = [];
	for (const m of text.matchAll(/\b(?:fill|stroke|stop-color|flood-color|lighting-color|color)="([^"]*)"/g)) values.push(m[1]);
	for (const m of text.matchAll(/\bstyle="([^"]*)"/g)) values.push(m[1]);
	const css = [...text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join('\n');
	const sheet = text.includes('<svg') ? css : text;
	for (const m of sheet.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/[a-z-]+\s*:\s*([^;{}]+)/gi)) values.push(m[1]);
	return values;
}

export function strayColors(text, palette) {
	const stray = new Set();
	for (const raw of colorValues(text)) {
		// Only the name of a custom property goes away, so its fallback value is still read.
		const value = raw.replace(/var\(\s*--[\w-]+\s*,?/g, ' ');
		for (const m of value.matchAll(HEX)) {
			const hex = m[0].toLowerCase();
			if (hex.length !== 7 || !palette.has(hex)) stray.add(m[0]);
		}
		for (const m of value.matchAll(COLOR_FN)) stray.add(m[0]);
		for (const word of value.replace(COLOR_FN, ' ').replace(/#[0-9a-f]+/gi, ' ').match(/[a-z]+/gi) ?? []) if (NAMES.has(word.toLowerCase())) stray.add(word);
	}
	return [...stray];
}

// The shapes of an SVG that name no fill, on themselves or on a parent group.
export function unfilledShapes(svg) {
	const out = [];
	const stack = [];
	for (const m of svg.matchAll(/<(\/?)([a-z]+)([^>]*?)(\/?)>/gi)) {
		const [, close, tag, attrs, self] = m;
		if (close) {
			stack.pop();
			continue;
		}
		const filled = /\bfill="/.test(attrs) || /\bfill\s*:/.test(attrs);
		if (SHAPES.has(tag) && !filled && !stack.some(Boolean)) out.push(`<${tag}${attrs.slice(0, 40)}`);
		if (!self) stack.push(filled);
	}
	return out;
}

export async function checkColors(exportsDir, src) {
	const palette = JSON.parse(await readFile(path.join(src, 'palette.json'), 'utf8'));
	const allowed = new Set(
		Object.values(palette).flatMap((m) => [...Object.values(m.tokens), ...Object.values(m.mark), m.second].map((v) => v.toLowerCase())),
	);
	const problems = [];
	for (const rel of EXPORTS.filter((r) => /\.(svg|css)$/.test(r))) {
		const text = await readFile(path.join(exportsDir, rel), 'utf8').catch(() => null);
		if (text === null) continue;
		for (const c of strayColors(text, allowed)) problems.push(`${rel}: ${c} is not a palette color`);
		if (rel.endsWith('.svg')) for (const s of unfilledShapes(text)) problems.push(`${rel}: a shape has no fill: ${s}`);
	}
	return problems;
}

function parseArgs(argv) {
	const opts = { only: null };
	for (let i = 0; i < argv.length; i += 2) {
		const [name, value] = [argv[i].replace(/^--/, ''), argv[i + 1]];
		if (value === undefined || !['src', 'exports', 'only'].includes(name)) throw new BrandError(`unknown or incomplete option: ${argv[i]}`);
		if (name === 'only' && !['drift', 'colors'].includes(value)) throw new BrandError(`--only takes drift or colors, not ${value}`);
		opts[name] = name === 'only' ? value : path.resolve(value);
	}
	return opts;
}

async function main() {
	const opts = parseArgs(process.argv.slice(2));
	const src = opts.src ?? DEFAULT_SRC;
	const exportsDir = opts.exports ?? DEFAULT_OUT;
	const problems = [];
	if (opts.only !== 'colors') problems.push(...(await checkDrift(await buildAll(src), exportsDir)));
	if (opts.only !== 'drift') problems.push(...(await checkColors(exportsDir, src)));
	if (problems.length) {
		console.error(`brand check failed:\n  ${problems.join('\n  ')}`);
		process.exit(1);
	}
	console.log(`brand check passed: ${opts.only ?? 'drift and colors'}`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	main().catch((err) => {
		console.error(err instanceof BrandError ? `brand: ${err.message}` : err);
		process.exit(err instanceof BrandError ? 1 : 2);
	});
}
