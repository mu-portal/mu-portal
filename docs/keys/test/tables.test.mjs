import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { KeysError, build, check } from '../tables.mjs';

const KEYS = `[keys]
esc = "alert-dismiss"
"ctrl+c" = "client-quit"
[keys.modal]
esc = "modal-close"
[keys.completion]
tab = "modal-down"
[keys.arrange]
"ctrl+s" = "arrange-save"
[keys.confirm]
enter = "modal-run"
`;

const place = (context) => `Text before ${context}.\n\n<!-- default keys: ${context} -->\n<!-- end of default keys -->\n\nText after ${context}.\n`;
const GUIDE = ['keys', 'keys.modal', 'keys.completion', 'keys.arrange', 'keys.confirm'].map(place).join('\n');

// A guide and a file of default keys in a folder of their own.
async function files(t, { guide = GUIDE, keys = KEYS } = {}) {
	const dir = await mkdtemp(path.join(os.tmpdir(), 'mu-keys-'));
	t.after(() => rm(dir, { recursive: true, force: true }));
	const [guideFile, keysFile] = [path.join(dir, 'client.md'), path.join(dir, 'default-keys.toml')];
	await writeFile(guideFile, guide);
	await writeFile(keysFile, keys);
	return { guideFile, keysFile, read: () => readFile(guideFile, 'utf8') };
}

// A current guide, and then another file of default keys beside it.
async function currentGuide(t, keys = KEYS) {
	const both = await files(t);
	await build(both.guideFile, both.keysFile);
	await writeFile(both.keysFile, keys);
	return both;
}

const failsWith = (message) => (err) => err instanceof KeysError && err.message.includes(message);

test('a current guide passes, and a second build changes nothing', async (t) => {
	const { guideFile, keysFile, read } = await currentGuide(t);
	const first = await read();
	assert.ok(first.includes('| `esc` | `alert-dismiss` |\n| `ctrl+c` | `client-quit` |'), first);
	assert.deepEqual(await check(guideFile, keysFile), []);
	await build(guideFile, keysFile);
	assert.equal(await read(), first);
});

test('a key that the guide does not have names the table and the command', async (t) => {
	const { guideFile, keysFile } = await currentGuide(t, KEYS.replace('[keys.completion]', 'f1 = "help-toggle"\n[keys.completion]'));
	assert.deepEqual(await check(guideFile, keysFile), ['guides/client.md: the table of keys.modal is not current, run pnpm keys:build']);
});

test('a row that somebody wrote by hand names the table', async (t) => {
	const { guideFile, keysFile, read } = await currentGuide(t);
	await writeFile(guideFile, (await read()).replace('| `ctrl+s` | `arrange-save` |', '$&\n| `q` | `arrange-cancel` |'));
	const problems = await check(guideFile, keysFile);
	assert.equal(problems.length, 1);
	assert.match(problems[0], /the table of keys\.arrange is not current/);
});

test('the command fails for a table that is not current', async (t) => {
	const { guideFile, keysFile } = await files(t);
	const script = fileURLToPath(new URL('../tables.mjs', import.meta.url));
	const run = (command) => spawnSync(process.execPath, [script, command, guideFile, keysFile], { encoding: 'utf8' });
	const stale = run('check');
	assert.equal(stale.status, 1);
	assert.match(stale.stderr, /the table of keys\.arrange is not current, run pnpm keys:build/);
	assert.equal(run('build').status, 0);
	assert.equal(run('check').status, 0);
});

test('the text around a table stays', async (t) => {
	const { read } = await currentGuide(t);
	const around = (await read()).replaceAll(/(<!-- default keys: .+ -->)[^]*?(<!-- end)/g, '$1\n$2');
	assert.equal(around, GUIDE);
});

test('a guide with no place for a table fails and stays as it is', async (t) => {
	const cases = [
		[GUIDE.replace(place('keys.modal'), ''), 'keys.modal has no place'],
		[GUIDE + place('keys.modal'), 'keys.modal has two places'],
		[GUIDE.replace('<!-- default keys: keys.modal -->\n<!-- end of default keys -->', '<!-- default keys: keys.modal -->'), 'the place of keys.modal has no end'],
	];
	for (const [guide, message] of cases) {
		const { guideFile, keysFile, read } = await files(t, { guide });
		await assert.rejects(build(guideFile, keysFile), failsWith(message));
		await assert.rejects(check(guideFile, keysFile), failsWith(message));
		assert.equal(await read(), guide);
	}
});

test('a table that is no key context fails', async (t) => {
	const { guideFile, keysFile, read } = await files(t, { keys: `${KEYS}[keys.other]\nq = "client-quit"\n` });
	await assert.rejects(build(guideFile, keysFile), failsWith('keys.other is no key context'));
	await assert.rejects(check(guideFile, keysFile), failsWith('keys.other is no key context'));
	assert.equal(await read(), GUIDE);
});

test('a key with a vertical bar stays in its cell', async (t) => {
	const { guideFile, keysFile, read } = await files(t, { keys: KEYS.replace('esc = "alert', '"|" = "alert') });
	await build(guideFile, keysFile);
	assert.ok((await read()).includes('\n| `\\|` | `alert-dismiss` |\n'));
});

test('a key with a backtick fails', async (t) => {
	const { guideFile, keysFile } = await files(t, { keys: KEYS.replace('esc = "alert', '"`" = "alert') });
	await assert.rejects(build(guideFile, keysFile), failsWith('cannot show a backtick'));
});
