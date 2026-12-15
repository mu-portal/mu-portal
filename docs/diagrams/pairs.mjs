// The pairing rule of the Archify diagrams in the documentation. The Contributing page for the
// diagram policy states the rule.
import { readdir, readFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const DIAGRAMS = path.resolve(
	path.dirname(fileURLToPath(import.meta.url)),
	'../src/assets/diagrams',
);

const PICTURE = /(\.light|\.dark)?\.svg$/;

// The name of the diagram that `file` belongs to.
export const diagramOf = (file) => file.replace(/\.json$/, '').replace(PICTURE, '');

// Each gap in `files`, the file names of one directory. A diagram is one candidate JSON with one
// SVG, or with one light SVG and one dark SVG.
export function gaps(files) {
	const found = [];
	const has = (name) => files.includes(name);
	for (const file of files) {
		const name = diagramOf(file);
		if (file.endsWith('.json')) {
			const plain = has(`${name}.svg`);
			const themed = has(`${name}.light.svg`) || has(`${name}.dark.svg`);
			if (!plain && !themed) found.push(`${file} has no exported SVG`);
			if (plain && themed) found.push(`${name} has a plain SVG and a themed SVG`);
		} else if (file.endsWith('.svg')) {
			if (!has(`${name}.json`)) found.push(`${file} has no candidate JSON`);
			const other = file.endsWith('.light.svg')
				? `${name}.dark.svg`
				: file.endsWith('.dark.svg')
					? `${name}.light.svg`
					: null;
			if (other && !has(other)) found.push(`${file} has no ${other}`);
		} else {
			found.push(`${file} is not a candidate JSON and not an exported SVG`);
		}
	}
	return found;
}

// The file names of the committed diagrams, or none if the directory does not exist.
export async function committed(dir = DIAGRAMS) {
	try {
		return (await readdir(dir)).sort();
	} catch (error) {
		if (error.code === 'ENOENT') return [];
		throw error;
	}
}

// The diagram type of the candidate `file` in `dir`, or undefined if the file names none.
export async function typeOf(file, dir = DIAGRAMS) {
	return JSON.parse(await readFile(path.join(dir, file), 'utf8')).diagram_type;
}
