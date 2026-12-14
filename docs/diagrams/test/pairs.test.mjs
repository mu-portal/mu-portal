import assert from 'node:assert/strict';
import { describe, test } from 'node:test';
import { committed, diagramOf, gaps, typeOf } from '../pairs.mjs';

describe('the pairing rule', () => {
	test('a candidate with one SVG is a pair', () => {
		assert.deepEqual(gaps(['a.json', 'a.svg']), []);
	});

	test('a candidate with a light SVG and a dark SVG is a pair', () => {
		assert.deepEqual(gaps(['a.dark.svg', 'a.json', 'a.light.svg']), []);
	});

	test('a candidate with no SVG is a gap', () => {
		assert.deepEqual(gaps(['a.json']), ['a.json has no exported SVG']);
	});

	test('an SVG with no candidate is a gap', () => {
		assert.deepEqual(gaps(['a.svg']), ['a.svg has no candidate JSON']);
	});

	test('a light SVG with no dark SVG is a gap', () => {
		assert.deepEqual(gaps(['a.json', 'a.light.svg']), ['a.light.svg has no a.dark.svg']);
	});

	test('a dark SVG with no light SVG is a gap', () => {
		assert.deepEqual(gaps(['a.dark.svg', 'a.json']), ['a.dark.svg has no a.light.svg']);
	});

	test('a plain SVG beside a themed SVG is a gap', () => {
		assert.deepEqual(gaps(['a.dark.svg', 'a.json', 'a.light.svg', 'a.svg']), [
			'a has a plain SVG and a themed SVG',
		]);
	});

	test('a file of another kind is a gap', () => {
		assert.deepEqual(gaps(['a.html']), ['a.html is not a candidate JSON and not an exported SVG']);
	});

	test('the SVG of one diagram does not pair with the candidate of another', () => {
		assert.deepEqual(gaps(['a.json', 'b.svg']), [
			'a.json has no exported SVG',
			'b.svg has no candidate JSON',
		]);
	});

	test('the name of a diagram has no theme and no extension', () => {
		assert.equal(diagramOf('target-state.light.svg'), 'target-state');
		assert.equal(diagramOf('target-state.json'), 'target-state');
	});
});

describe('the committed diagrams', () => {
	test('each one is a pair', async () => {
		assert.deepEqual(gaps(await committed()), []);
	});

	test('each candidate names its diagram type', async () => {
		for (const file of (await committed()).filter((name) => name.endsWith('.json'))) {
			assert.equal(typeof (await typeOf(file)), 'string', file);
		}
	});
});
