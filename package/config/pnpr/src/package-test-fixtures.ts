import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Fixtures the package-test suites share

// Every string here that stands for a program's output is copied from a real run of 2026-12-24 in this repository,
// with the checkout's path shortened to /repository.

/**
 Lines of `pants --no-pantsd export-codegen //package/const/core:test.unit` with one test made to fail.
 Pants prints a failed task's output twice, the first copy behind its own time and level.
 The fourth line is the source Node quotes above the thrown error, which names no file.
 */
export const FAILED_TEST_OUTPUT: readonly string[] = [
  '17:42:58.65 [INFO] [info] [2026-12-24T22:42:58.608Z] [fraction] [PASS] HALF, QUARTER, THREE_QUARTERS have exact values, THIRD and TWO_THIRDS approximate 1/3 and 2/3, composition relationships hold (4.2ms)',
  '17:42:58.65 [WARN] [error] [2026-12-24T22:42:58.622Z] [temporary probe] [fails on purpose] [FAIL] (4.8ms) AssertionError: expected 1 to equal 2  @zz-temporary-failing-probe.unit.test.ts:9 expect(1,).toBe(2,); at fn (file://package/const/core/src/zz-temporary-failing-probe.unit.test.ts:9:20) at AsyncLocalStorage.run (node:internal/async_local_storage/async_context_frame:66:14)',
  '[error] [2026-12-24T22:42:58.623Z] [temporary probe] [FAIL] (16ms) Error: fails on purpose',
  `    throw new Error(\`test files failed: \${failures.join(', ',)}\`,);`,
  'Error: test files failed: /repository/package/const/core/src/zz-temporary-failing-probe.unit.test.ts',
  '[error] [2026-12-24T22:42:58.622Z] [temporary probe] [fails on purpose] [FAIL] (4.8ms) AssertionError: expected 1 to equal 2  @zz-temporary-failing-probe.unit.test.ts:9 expect(1,).toBe(2,); at fn (file://package/const/core/src/zz-temporary-failing-probe.unit.test.ts:9:20) at AsyncLocalStorage.run (node:internal/async_local_storage/async_context_frame:66:14)',
  '[error] [2026-12-24T22:42:58.623Z] [temporary probe] [FAIL] (16ms) Error: fails on purpose',
  'Error: test files failed: /repository/package/const/core/src/zz-temporary-failing-probe.unit.test.ts',
];

/**
 The lines of {@link FAILED_TEST_OUTPUT} that name what failed, each once.
 */
export const FAILING_LINES: readonly string[] = [
  '[error] [2026-12-24T22:42:58.622Z] [temporary probe] [fails on purpose] [FAIL] (4.8ms) AssertionError: expected 1 to equal 2  @zz-temporary-failing-probe.unit.test.ts:9 expect(1,).toBe(2,); at fn (file://package/const/core/src/zz-temporary-failing-probe.unit.test.ts:9:20) at AsyncLocalStorage.run (node:internal/async_local_storage/async_context_frame:66:14)',
  '[error] [2026-12-24T22:42:58.623Z] [temporary probe] [FAIL] (16ms) Error: fails on purpose',
  'Error: test files failed: /repository/package/const/core/src/zz-temporary-failing-probe.unit.test.ts',
];

/**
 Warning of `export-codegen` on a `run_shell_command` target, after which Pants exited 0 having run nothing.
 */
export const NOTHING_RUN_LINE: string =
  '17:43:14.61 [WARN] No codegen files/targets matched. All codegen target types: adhoc_tool, experimental_wrap_as_resources, file, package_shell_command, resource, shell_command, test_shell_command';

/**
 Line of `//package/pi-plugin/auto-mode:test.unit`, which succeeds without running a test file.
 */
export const NO_TEST_FILE_LINE: string =
  '17:44:07.60 [WARN] //package/pi-plugin/auto-mode:test:unit runs no file: package/pi-plugin/auto-mode is exempt in unit_test_exempt_packages.json because the module is a placeholder that exports nothing until the ground-up rebuild lands';

/**
 `BUILD` declaring a `test.unit` task.
 */
export const BUILD_WITH_UNIT_TEST = 'adhoc_tool(\n    name="test.unit",\n    runnable="//:node",\n)\n';

/**
 `BUILD` declaring no test target.
 */
export const BUILD_WITHOUT_TEST = 'adhoc_tool(\n    name="lint",\n    runnable="//:node",\n)\n';

/**
 A disposable repository holding only package `BUILD` files.
 */
export type FixtureRepository = {
  /**
   Absolute repository root.
   */
  readonly root: string;
  /**
   Removes it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable repository holding one `BUILD` file for each package directory given.

 @param buildByDirectory - `BUILD` text by repository-relative package directory.

 @returns Handle to use with `await using`.

 @example
 ```ts
 await using repository = await fixtureRepository({ 'package/example/core': BUILD_WITH_UNIT_TEST });
 ```
 */
export async function fixtureRepository(
  buildByDirectory: Readonly<Record<string, string>>,
): Promise<FixtureRepository> {
  /**
   Disposable repository root.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'pnpr-package-test-',
  ),);
  await Promise.all(Object.entries(buildByDirectory,)
    .map(async function writeBuild([
      directory,
      text,
    ]: readonly [
      string,
      string
    ],) {
      await mkdir(
        join(
          root,
          directory,
        ),
        { recursive: true, },
      );
      await writeFile(
        join(
          root,
          directory,
          'BUILD',
        ),
        text,
        'utf8',
      );
    },),);
  return {
    root,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Captures the error an async call rejects with.

 @param call - Operation expected to reject.

 @returns The rejection value, or `undefined` when the call resolved.

 @example
 ```ts
 const caught = await caughtBy(async () => { throw new Error('x'); });
 ```
 */
export async function caughtBy(call: () => Promise<unknown>,): Promise<unknown> {
  try {
    await call();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures the package-test suites share
