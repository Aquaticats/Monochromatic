// Controls that every container clippy invocation checks the same targets as the host lint,
// run by `mise run //package/terminal/app:test:bin`.

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const files = [
  ['mise.toml', readFileSync(new URL('../mise.toml', import.meta.url), 'utf8')],
  ['task.ts', readFileSync(new URL('../task.ts', import.meta.url), 'utf8')],
] as const;

const containerClippy = /containerCargo\(\[\s*'clippy'/;

test('every container clippy invocation includes --all-targets', () => {
  let invocations = 0;
  for (const [name, source] of files) {
    for (const line of source.split('\n')) {
      if (!containerClippy.test(line)) continue;
      invocations += 1;
      assert.ok(line.includes("'--all-targets'"), `${name}: container clippy invocation is missing --all-targets: ${line}`);
    }
  }
  assert.ok(invocations > 0, 'expected at least one container clippy invocation to check');
});
