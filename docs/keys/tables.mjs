#!/usr/bin/env node
// Writes the tables of the default keys into the client guide, or compares them with the file of the default keys.
// Usage: node tables.mjs build|check [<guide> <file of default keys>]
import { readFile, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { parse } from 'smol-toml';

const here = path.dirname(fileURLToPath(import.meta.url));
const KEYS = path.resolve(here, '../../crates/mu-config/src/default-keys.toml');
const GUIDE = path.resolve(here, '../src/content/docs/guides/client.md');

// The table of each key context in the file of the default keys, by its path.
const PANES = 'keys';
const CONTEXTS = [PANES, 'keys.modal', 'keys.completion', 'keys.arrange', 'keys.confirm'];

const END = '<!-- end of default keys -->';
const MARK = /^<!-- (?:default keys: (.+)|end of default keys) -->$/gm;

export class KeysError extends Error {}

// The Markdown table of each key context, by its path.
function markdownTables(toml) {
	const { keys, ...others } = parse(toml);
	const [other] = Object.keys(others);
	if (other !== undefined) throw new KeysError(`default-keys.toml: ${other}: the only table is [${PANES}]`);
	const rows = new Map(CONTEXTS.map((context) => [context, []]));
	const read = (context, table) => {
		for (const [key, value] of Object.entries(table ?? {})) {
			const at = `${context}.${key}`;
			if (typeof value === 'string') rows.get(context).push([key, value]);
			else if (context === PANES && rows.has(at)) read(at, value);
			else throw new KeysError(`default-keys.toml: ${at} is no key context and no binding`);
		}
	};
	read(PANES, keys);
	return new Map([...rows].map(([context, bindings]) => [context, markdownTable(context, bindings)]));
}

function markdownTable(context, bindings) {
	if (bindings.length === 0) throw new KeysError(`default-keys.toml: the table [${context}] has no binding`);
	return ['| Key | Entry |', '|---|---|', ...bindings.map((row) => `| ${row.map(cell).join(' | ')} |`)].join('\n');
}

// A code span in a cell of a table. The backslash keeps a `|` in its cell, and the page does not show it.
function cell(text) {
	if (text.includes('`')) throw new KeysError(`default-keys.toml: ${text}: the guide cannot show a backtick`);
	return `\`${text.replaceAll('|', '\\|')}\``;
}

// The place of each key context in the guide: the start and the end of the text between its two comments.
function placesOf(guide) {
	const places = new Map();
	let open = null;
	for (const mark of guide.matchAll(MARK)) {
		const context = mark[1];
		if (context === undefined) {
			if (open === null) throw new KeysError(`guides/client.md: "${END}" ends no place`);
			places.set(open.context, { start: open.start, end: mark.index });
			open = null;
			continue;
		}
		if (open !== null) throw new KeysError(`guides/client.md: the place of ${open.context} has no end`);
		if (!CONTEXTS.includes(context)) throw new KeysError(`guides/client.md: ${context} is no key context`);
		if (places.has(context)) throw new KeysError(`guides/client.md: ${context} has two places`);
		open = { context, start: mark.index + mark[0].length };
	}
	if (open !== null) throw new KeysError(`guides/client.md: the place of ${open.context} has no end`);
	for (const context of CONTEXTS) {
		if (!places.has(context)) throw new KeysError(`guides/client.md: ${context} has no place`);
	}
	return places;
}

async function load(guideFile, keysFile) {
	const [guide, toml] = await Promise.all([guideFile, keysFile].map((file) => readFile(file, 'utf8')));
	const tables = markdownTables(toml);
	return { guide, places: [...placesOf(guide)].map(([context, place]) => ({ context, ...place, fresh: `\n\n${tables.get(context)}\n\n` })) };
}

export async function build(guideFile = GUIDE, keysFile = KEYS) {
	const { guide, places } = await load(guideFile, keysFile);
	let out = '';
	let from = 0;
	for (const { start, end, fresh } of places) {
		out += guide.slice(from, start) + fresh;
		from = end;
	}
	await writeFile(guideFile, out + guide.slice(from));
}

// One problem for each table of the guide that differs from the file of the default keys.
export async function check(guideFile = GUIDE, keysFile = KEYS) {
	const { guide, places } = await load(guideFile, keysFile);
	return places
		.filter(({ start, end, fresh }) => guide.slice(start, end) !== fresh)
		.map(({ context }) => `guides/client.md: the table of ${context} is not current, run pnpm keys:build`);
}

async function main() {
	const [command, ...files] = process.argv.slice(2);
	if (![0, 2].includes(files.length) || !['build', 'check'].includes(command)) {
		throw new KeysError('the usage is: node tables.mjs build|check [<guide> <file of default keys>]');
	}
	if (command === 'build') {
		await build(...files);
		return;
	}
	const problems = await check(...files);
	if (problems.length > 0) throw new KeysError(problems.join('\n'));
	console.log('keys check passed');
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
	main().catch((err) => {
		console.error(err instanceof KeysError ? err.message : err);
		process.exit(err instanceof KeysError ? 1 : 2);
	});
}
