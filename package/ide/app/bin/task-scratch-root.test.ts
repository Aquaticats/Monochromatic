// Checks that the task declaration uses one private agent scratch root for the inspect tasks.
// What: mise.toml places the listview, layout, search-accessibility, and native scratch directories and the
//       IDE_NATIVE_PROJECT boundary below homedir/temp/agent, and does not name tmpdir().
// Why: a scratch folder outside the private agent root or a check that behaves differently for the same caller
//      breaks the IDE_NATIVE_PROJECT boundary.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

// The task declaration of the package, beside this test at ../.
const taskFiles = ['mise.toml'];
// The scratch folder names the four inspect tasks create below homedir/temp/agent.
const scratchNames = ['ide-listview-algorithm-', 'ide-layout-constraints-', 'ide-search-accessibility-', 'monochromatic-ide-native-'];

void test('the task declaration places closure inspection scratch below homedir/temp/agent', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    assert.ok(!text.includes('tmpdir()'), `${file} still names tmpdir()`);
    for (const name of scratchNames) {
      assert.ok(text.includes(`mkdtempSync(join(homedir(), 'temp', 'agent', '${name}'))`), `${file} does not create ${name} below homedir/temp/agent`);
    }
  }
});

void test('the task declaration accepts IDE_NATIVE_PROJECT below homedir/temp/agent', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    assert.ok(text.includes("realpathSync(join(homedir(), 'temp', 'agent')) + sep"), `${file} bounds IDE_NATIVE_PROJECT by another root`);
  }
  const readme = readFileSync(join(import.meta.dirname, '..', 'README.md'), 'utf8');
  assert.ok(readme.includes('`inspect:native` takes `IDE_NATIVE_PROJECT` and `IDE_NATIVE_FILE`\nto open a disposable project below the private agent scratch root'));
});
