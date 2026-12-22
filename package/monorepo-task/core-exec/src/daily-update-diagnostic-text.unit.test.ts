/**
 Controls for the version 2 checks of issue 7119: a package declaration that does not parse names its file, and a failed
 check's own error text reaches the update's report and its issue, bounded.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  builtFileReadBy,
  errorOf,
  firstErrorOf,
  NO_BUILT_FILE,
  NO_ERROR_IN_OUTPUT,
  type CheckResult,
  type FirstError,
  type PackageCheck,
  renderIssue,
  runOneCheck,
  runOneCommandBounded,
} from '../dist/final/node/testing-build.mjs';
import {
  forkOriginalsOf,
  OUTPUT_TAIL_CHARACTERS,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
} from './daily-update-checks-fixture.ts';

/**
 The check whose failure the report and issue carry.
 */
const CHECK: PackageCheck = {
  package: 'package/logger/core.fuzz',
  kind: 'typescript',
  task: 'lint:types',
  timeoutMs: 1_000,
};

/**
 Text of the TypeScript failure from issue 7119's journal.
 */
const TS2307_OUTPUT = "error TS2307: Cannot find module '@monochromatic-dev/logger-core' or its corresponding type declarations.";

/**
 Runs one failed check over a scripted outcome and returns the journal lines and result.

 @param outcome - the scripted check outcome

 @returns the journal lines and result
 */
async function runFailedCheck(outcome: {
  readonly firstError?: FirstError;
  readonly outputTail?: string;
},): Promise<{
  readonly journal: readonly string[];
  readonly result: CheckResult;
}> {
  const { checkEffects, } = fixture({
    tracked: {},
    checks: {},
  },);
  const journal: string[] = [];
  const result = await runOneCheck({
    effects: {
      ...checkEffects,
      runCheck: () => Promise.resolve({
        exitCode: 1,
        timedOut: false,
        seconds: 1,
        ...outcome,
      },),
    },
    check: CHECK,
    deadlineAt: 1_000_000,
    log: function keep(line,) {
      journal.push(line,);
    },
  },);
  return {
    journal,
    result,
  };
}

await describe({
  name: 'diagnostics in the daily check log and issue',
  concurrency: 1,
  children: [
    it({
      name: 'a package without a declaration reports no parse error and still finds direct imports of built files',
      fn: async ctx => {
        const standardError = ctx.sinon.spy(process.stderr, 'write',);
        const declarationPath = 'package/without/manifest/package.json';
        const reason = builtFileReadBy({
          declaration: '',
          declarationPath,
          sources: [
            {
              path: 'src/use.ts',
              text: "import { run } from '../dist/run.mjs';",
            },
          ],
        },);
        expect(reason,).toContain('../dist/run.mjs',);
        expect(builtFileReadBy({
          declaration: '',
          declarationPath,
          sources: [],
        },),).toBe(NO_BUILT_FILE,);
        expect(forkOriginalsOf({
          declaration: '',
          declarationPath,
        },),).toEqual([],);
        const warnings = standardError.getCalls()
          .map(function textOf(call,) {
            return String(call.args[0],);
          },);
        expect(warnings.join('',),).not.toContain(declarationPath,);
      },
    },),
    it({
      name: 'names the package declaration file when its text does not parse',
      fn: async ctx => {
        const standardError = ctx.sinon.spy(process.stderr, 'write',);
        /**
         The file whose declaration the reader parses.
         */
        const declarationPath = 'package/a/b/package.json';
        builtFileReadBy({
          declaration: '{',
          declarationPath,
          sources: [],
        },);
        forkOriginalsOf({
          declaration: '{',
          declarationPath,
        },);
        const written = standardError.getCalls()
          .map(function textOf(call,) {
            return String(call.args[0],);
          },)
          .join('',);
        expect(written,).toContain(declarationPath,);
        // Both readers name the file rather than saying only that a declaration did not parse.
        expect(written.split(declarationPath,).length - 1,).toBe(2,);
      },
    },),
    it({
      name: 'keeps a failed check\'s own error text in the report, the journal and the issue',
      fn: async () => {
        const found = firstErrorOf(TS2307_OUTPUT,);
        if (found === NO_ERROR_IN_OUTPUT)
          throw new Error('the recorded TypeScript output has no error',);
        const { journal, result, } = await runFailedCheck({
          firstError: found,
        },);
        expect(result.status,).toBe('failed',);
        expect(result.firstError?.excerpt,).toContain('Cannot find module',);
        expect(journal.join('\n',),).toContain('TS2307',);
        expect(journal.join('\n',),).toContain("Cannot find module '@monochromatic-dev/logger-core'",);
        const issue = renderIssue({
          check: CHECK,
          firstError: errorOf(result,),
          updateCommits: [],
          baselineCommit: 'c0',
          moves: [],
        },);
        expect(issue.body,).toContain("Cannot find module '@monochromatic-dev/logger-core'",);
        expect(issue.comment,).toContain("Cannot find module '@monochromatic-dev/logger-core'",);
      },
    },),
    it({
      name: 'keeps the bounded output tail for a failure that printed no recognised error start',
      fn: async () => {
        const outputTail = 'the compiler stopped before printing an error line: module not found';
        const { journal, result, } = await runFailedCheck({
          outputTail,
        },);
        expect(result.outputTail,).toBe(outputTail,);
        expect(journal.join('\n',),).toContain(outputTail,);
        expect(errorOf(result,).excerpt,).toBe(outputTail,);
        const issue = renderIssue({
          check: CHECK,
          firstError: errorOf(result,),
          updateCommits: [],
          baselineCommit: 'c0',
          moves: [],
        },);
        expect(issue.body,).toContain(outputTail,);
        expect(issue.comment,).toContain(outputTail,);
      },
    },),
    it({
      name: 'keeps file dumps local when the failure tail contains no diagnostic',
      fn: async () => {
        const contents = 'private fixture contents';
        const size = contents.length;
        // The bounded tail can start in the digest of a Pants file listing.
        const headers = [
          'binary\0text',
          'invalid\uFFFDencoding',
          `2.) file digest=abcde size=${size}:`,
          `bcde size=${size}:`,
        ];
        await Promise.all(headers.map(async function checkLocalOutput(header,) {
          const outputTail = `${header}\n\n${contents}`;
          const { result, journal, } = await runFailedCheck({ outputTail, },);
          expect(result.outputTail,).toBe(outputTail,);
          expect(journal.join('\n',),).toContain(contents,);
          const issue = renderIssue({
            check: CHECK,
            firstError: errorOf(result,),
            updateCommits: [],
            baselineCommit: 'c0',
            moves: [],
          },);
          for (const text of [issue.body, issue.comment,]) {
            expect(text,).not.toContain(contents,);
            expect(text,).not.toContain(header,);
            expect(text,).toContain('local journal',);
          }
        },),);
      },
    },),
    it({
      name: 'retains a readable compiler diagnosis and marker when binary output follows it',
      fn: async () => {
        const found = firstErrorOf(TS2307_OUTPUT,);
        if (found === NO_ERROR_IN_OUTPUT)
          throw new Error('the recorded TypeScript output has no error',);
        const { result, } = await runFailedCheck({
          firstError: { ...found, excerpt: `${found.excerpt}\nprivate\0file`, },
        },);
        const details = { check: CHECK, updateCommits: [], baselineCommit: 'c0', moves: [], };
        const issue = renderIssue({ ...details, firstError: errorOf(result,), },);
        expect(issue.marker,).toBe(renderIssue({ ...details, firstError: found, },).marker,);
        for (const text of [issue.body, issue.comment,]) {
          expect(text,).toContain(TS2307_OUTPUT,);
          expect(text,).not.toContain('private',);
        }
      },
    },),
    it({
      name: 'omits a non-text error message from every published field',
      fn: async () => {
        const found = firstErrorOf('error: private\0bytes',);
        if (found === NO_ERROR_IN_OUTPUT)
          throw new Error('the recorded output has no error',);
        const { result, } = await runFailedCheck({ firstError: found, },);
        const issue = renderIssue({
          check: CHECK,
          firstError: errorOf(result,),
          updateCommits: [],
          baselineCommit: 'c0',
          moves: [],
        },);
        for (const text of [issue.title, issue.body, issue.comment,])
          expect(text,).not.toContain('private',);
      },
    },),
    it({
      name: 'keeps only the bounded tail of a command that prints more than its tail bound',
      fn: async () => {
        const outcome = await runOneCommandBounded({
          repository: process.cwd(),
          command: "node -e process.stdout.write('a'.repeat(5000));process.stderr.write('TAIL')",
          environment: {},
          timeoutMs: 10_000,
        },);
        expect(outcome.exitCode,).toBe(0,);
        expect(outcome.outputTail,).toBeDefined();
        expect((outcome.outputTail ?? '').length,).toBeLessThanOrEqual(OUTPUT_TAIL_CHARACTERS,);
        expect(outcome.outputTail,).toContain('TAIL',);
      },
    },),
  ],
},);
