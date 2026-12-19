// Checks that the two task declarations use the same private agent scratch root for the inspect tasks.
// What: both task files place the listview, layout, search-accessibility, and native scratch directories and the
//       IDE_NATIVE_PROJECT boundary below homedir/temp/agent, and neither names tmpdir().
// Why: mise.toml and task.data.ts are two declarations of one task list; a check accepted under one and refused under
//      the other makes IDE_NATIVE_PROJECT behave differently for the same caller.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

// The two task files of the package, beside this test at ../.
const taskFiles = ['mise.toml', 'task.data.ts'];
// The scratch folder names the four inspect tasks create below homedir/temp/agent.
const scratchNames = ['ide-listview-algorithm-', 'ide-layout-constraints-', 'ide-search-accessibility-', 'monochromatic-ide-native-'];

void test('both task declarations place closure inspection scratch below homedir/temp/agent', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    assert.ok(!text.includes('tmpdir()'), `${file} still names tmpdir()`);
    for (const name of scratchNames) {
      assert.ok(text.includes(`mkdtempSync(join(homedir(), 'temp', 'agent', '${name}'))`), `${file} does not create ${name} below homedir/temp/agent`);
    }
  }
});

void test('both task declarations accept IDE_NATIVE_PROJECT below homedir/temp/agent', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    assert.ok(text.includes("realpathSync(join(homedir(), 'temp', 'agent')) + sep"), `${file} bounds IDE_NATIVE_PROJECT by another root`);
  }
  const readme = readFileSync(join(import.meta.dirname, '..', 'README.md'), 'utf8');
  assert.ok(readme.includes('`inspect:native` takes `IDE_NATIVE_PROJECT` and `IDE_NATIVE_FILE`\nto open a disposable project below the private agent scratch root'));
});
