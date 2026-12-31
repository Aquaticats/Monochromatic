/**
 Exercises `fail-while-a-codeql-finding-is-open.ts`, the last job of `.github/workflows/codeql.yml`, as the workflow runs
 it. `gh` is a stand-in that prints what `gh api --paginate --jq length` prints: one number for each page.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { createStepFixture, } from './github-actions-step-fixture.ts';
import type { StepRun, } from './github-actions-step-fixture-types.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 What a run of the step left, and every call of `gh`.
 */
type Counted = StepRun & { readonly calls: readonly (readonly string[])[]; };

/**
 Runs the step against a `gh` that prints one text and ends with one status.

 @param printed - what `gh` prints

 @param status - the status it ends with

 @returns what the step left and the calls of `gh`

 @example
 ```ts
 await countWith({ printed: '3\\n', });
 ```
 */
async function countWith({
  printed,
  status = 0,
}: {
  readonly printed: string;
  readonly status?: number;
},): Promise<Counted> {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'gh',
    body: `process.stdout.write(${JSON.stringify(printed,)}); process.exit(${String(status,)});`,
  },);
  const run = await runStepProgram({
    fixture,
    program: 'fail-while-a-codeql-finding-is-open.ts',
    env: {
      GH_TOKEN: 'made-up-token',
      GITHUB_REPOSITORY: 'owner/repository',
    },
  },);
  return {
    ...run,
    calls: (await callsOf({
      fixture,
      name: 'gh',
    },)) as readonly (readonly string[])[],
  };
}

await describe({
  name: 'the job that ends red while a CodeQL finding is open',
  children: [
    it({
      name: 'passes when none is open, and asks only for open findings of CodeQL on main',
      fn: async () => {
        const run = await countWith({ printed: '0\n', },);
        expect(run.status,).toBe(0,);
        expect(run.calls,).toHaveLength(1,);
        const asked = run.calls
          .flat()
          .join(' ',);
        expect(asked,).toContain('repos/owner/repository/code-scanning/alerts?',);
        expect(asked,).toContain('state=open',);
        expect(asked,).toContain('tool_name=CodeQL',);
        expect(asked,).toContain('ref=refs/heads/main',);
      },
    },),
    it({
      name: 'ends red with the number over all pages and the page that shows them',
      fn: async () => {
        const [first, second,] = [
          100,
          7,
        ];
        const run = await countWith({ printed: `${String(first,)}\n${String(second,)}\n`, },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain(`::error::${String(first + second,)} CodeQL finding(s) are open`,);
        expect(run.stdout,).toContain('https://github.com/owner/repository/security/code-scanning',);
      },
    },),
    it({
      name: 'ends red and names no number when GitHub gives no listing',
      fn: async () => {
        for (const answer of [
          { printed: '', status: 1, },
          { printed: '0\n', status: 1, },
          { printed: '', },
          { printed: '{"message":"no analysis found"}\n', },
        ]) {
          const run = await countWith(answer,);
          expect(run.status,).toBe(1,);
          expect(run.stdout,).not
            .toContain('Open CodeQL findings',);
        }
      },
    },),
  ],
},);
