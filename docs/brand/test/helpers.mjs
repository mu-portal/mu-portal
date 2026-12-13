import { spawnSync } from 'node:child_process';
import { cp, mkdtemp, readdir, readFile, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const BRAND = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const DOCS = path.resolve(BRAND, '..');
export const SRC = path.join(BRAND, 'src');

export const tempDir = () => mkdtemp(path.join(tmpdir(), 'brand-test-'));

// A copy of the committed sources, which a test can change.
export async function srcCopy() {
	const dir = path.join(await tempDir(), 'src');
	await cp(SRC, dir, { recursive: true });
	return dir;
}

export async function editPalette(src, edit) {
	const file = path.join(src, 'palette.json');
	const palette = JSON.parse(await readFile(file, 'utf8'));
	edit(palette);
	await writeFile(file, `${JSON.stringify(palette, null, 2)}\n`);
}

export function run(script, args) {
	return spawnSync(process.execPath, [path.join(BRAND, script), ...args], { encoding: 'utf8' });
}

// Every file under a folder, by its path relative to the folder.
export async function listFiles(dir) {
	const entries = await readdir(dir, { recursive: true, withFileTypes: true }).catch(() => []);
	return entries
		.filter((e) => e.isFile())
		.map((e) => path.relative(dir, path.join(e.parentPath, e.name)))
		.sort();
}

export async function snapshot(dir) {
	const out = {};
	for (const rel of await listFiles(dir)) out[rel] = (await readFile(path.join(dir, rel))).toString('base64');
	return out;
}
