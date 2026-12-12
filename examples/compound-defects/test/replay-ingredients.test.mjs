import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { extname, join } from 'node:path';
import { runner } from './ingredient-harness.mjs';
import { fileURLToPath } from 'node:url';
import test from 'node:test';
import { WORK } from './ingredient-spec.mjs';

test('JavaScript replay ingredients, observed output and repair', () => {
  const recipe = 'retained-replay-position';
  const relative = `compound-defects/data-corruption/${recipe}/`;
  const root = new URL('../../../', import.meta.url);
  const directory = new URL(`examples/${relative}`, root);
  const manifest = JSON.parse(readFileSync(new URL('manifest.json', directory)));
  const entry = manifest.examples.find(example => example.language === 'javascript');
  const file = new URL(entry.file, directory);
  const source = readFileSync(file, 'utf8');
  assert.deepEqual(entry.ingredients.map(i => `${i.family}/${i.defect}`), WORK['data-corruption'][recipe]);
  for (const ingredient of entry.ingredients) {
    for (const span of ingredient.evidence) assert.ok(source.includes(span));
  }
  const fixed = new URL(`examples-fixed/${relative}${entry.file}`, root);
  for (const [program, expected] of [[file, entry.observed_output], [fixed, entry.expected_behavior]]) {
    assert.equal(execFileSync(process.execPath, [fileURLToPath(program)], { encoding: 'utf8' }).trimEnd(), expected);
  }
});

const relative = 'compound-defects/data-corruption/retained-replay-position/';
const root = new URL('../../../', import.meta.url);
const directory = new URL(`examples/${relative}`, root);
const manifest = JSON.parse(readFileSync(new URL('manifest.json', directory)));
const clearStatement = {
  go: 'clear(positions)', rust: 'positions.clear();', python: 'positions.clear()',
  javascript: 'positions.clear();', typescript: 'positions.clear();',
};

for (const entry of manifest.examples) {
  test(`${entry.language}: replay lifetime and per-key ordinal controls`, () => {
    const original = readFileSync(new URL(entry.file, directory), 'utf8');
    const fixed = readFileSync(new URL(`examples-fixed/${relative}${entry.file}`, root), 'utf8');
    const child = original.lastIndexOf('--tag=a');
    assert.ok(child > original.indexOf('--tag=a'));
    const reset = original.replace(/^([ \t]*)for /m, (_, indent) =>
      `${indent}${clearStatement[entry.language]}\n${indent}for `);
    assert.notEqual(original, reset);
    const cases = [
      [fixed, entry.expected_behavior],
      [reset, entry.expected_behavior],
      [original.slice(0, child) + original.slice(child).replaceAll('--tag=', '--kind='), 'a,b,a,b,c'],
    ];
    for (const [program, replayed] of [[original, true], [fixed, false]]) {
      cases.push([program.replaceAll('--tag=b', '--kind=x'), replayed ? 'a,x,a,x,c' : 'a,x,c']);
      cases.push([program.replaceAll('--tag=b', '--tag=a'), replayed ? 'a,a,a,a,c' : 'a,a,c']);
    }
    const temporary = mkdtempSync(join(tmpdir(), 'replay-controls-'));
    try {
      const path = join(temporary, 'main' + extname(entry.file));
      for (const [source, expected] of cases) {
        writeFileSync(path, source);
        const [command, args] = runner(entry.language, path, temporary);
        assert.equal(execFileSync(command, args, {encoding: 'utf8', timeout: 10_000}).trimEnd(), expected);
      }
    } finally {
      rmSync(temporary, {recursive: true, force: true});
    }
  });
}
