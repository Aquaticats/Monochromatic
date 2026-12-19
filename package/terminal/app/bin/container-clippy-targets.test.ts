// Controls that every container clippy invocation checks the same targets as the host lint,
// run by `mise run //package/terminal/app:test:bin`.

import assert from 'node:assert/strict';
import { readFileSync, } from 'node:fs';
import { test, } from 'node:test';

const files = [
  [
    'mise.toml',
    readFileSync(new URL('../mise.toml', import.meta.url,), 'utf8',),
  ],
  [
    'tasks_for_the_container_images.ts',
    readFileSync(new URL('../tasks_for_the_container_images.ts', import.meta.url,), 'utf8',),
  ],
  [
    'tasks_for_compiling_the_app.ts',
    readFileSync(new URL('../tasks_for_compiling_the_app.ts', import.meta.url,), 'utf8',),
  ],
  [
    'tasks_for_linting_and_testing_the_app.ts',
    readFileSync(new URL('../tasks_for_linting_and_testing_the_app.ts', import.meta.url,), 'utf8',),
  ],
  [
    'tasks_for_running_in_the_container.ts',
    readFileSync(new URL('../tasks_for_running_in_the_container.ts', import.meta.url,), 'utf8',),
  ],
  [
    'tasks_for_running_the_terminal.ts',
    readFileSync(new URL('../tasks_for_running_the_terminal.ts', import.meta.url,), 'utf8',),
  ],
  [
    'tasks_for_linting_typescript.ts',
    readFileSync(new URL('../tasks_for_linting_typescript.ts', import.meta.url,), 'utf8',),
  ],
] as const;

// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed source-line pattern that recognizes container clippy invocations in mise.toml and the task scripts; one linear scan per line
const containerClippy = /containerCargo\(\[\s*'clippy'/u;

await test('every container clippy invocation includes --all-targets', function everyContainerClippyHasAllTargets(): void {
  const counts = { invocations: 0, };
  for (const [name, source,] of files) {
    for (const line of source.split('\n',)) {
      if (!containerClippy.test(line,)) {
        continue;
      }
      counts.invocations += 1;
      assert.ok(
        line.includes("'--all-targets'",),
        `${name}: container clippy invocation is missing --all-targets: ${line}`,
      );
    }
  }
  assert.ok(counts.invocations > 0, 'expected at least one container clippy invocation to check',);
},);
