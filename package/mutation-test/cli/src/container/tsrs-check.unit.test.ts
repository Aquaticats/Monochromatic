import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  TSRS_TYPE_ERROR_EXIT_CODE,
  tsrsCheck,
} from '../../dist/final/node/index.mjs';

//region Fixture

/**
 tsrs binary installed in the repository's root node_modules, invoked in
 place of the baked image path this package uses inside the container.
 */
const TSRS_BINARY = fileURLToPath(new URL('../../../../../node_modules/.bin/tsrs', import.meta.url,),);

/**
 Throwaway TypeScript project for one check.
 */
type CheckFixture = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a throwaway package with one source file and a strict tsconfig.
 
 @param source - Contents written to `a.ts`.
 
 @returns Fixture directory path and disposer.
 
 @example
 ```ts
 await using fixture = await projectFixture('export const a: number = 1;');
 ```
 */
async function projectFixture(source: string,): Promise<CheckFixture> {
  const path = await mkdtemp(join(
    scratchRoot(),
    'mutation-test-tsrs-check-',
  ),);
  await writeFile(
    join(
      path,
      'tsconfig.json',
    ),
    JSON.stringify({
      compilerOptions: {
        strict: true,
        noEmit: true,
      },
      include: ['*.ts',],
    },),
  );
  await writeFile(
    join(
      path,
      'a.ts',
    ),
    source,
    'utf8',
  );
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

//endregion Fixture

await describe({
  name: '',
  children: [
    describe({
      name: tsrsCheck.name,
      children: [
        it({
          name: 'reports a compile-clean project as clean',
          fn: async () => {
            await using fixture = await projectFixture('export const value: number = 1;\n',);
            /**
             Outcome of checking the clean fixture.
             */
            const outcome = await tsrsCheck({
              cwd: fixture.path,
              binaryPath: TSRS_BINARY,
            },);
            expect(outcome.kind,).toBe('clean',);
            expect(outcome.detail,).toBe('',);
          },
        },),
        it({
          name: 'reports TypeScript diagnostics as a typeError',
          fn: async () => {
            await using fixture = await projectFixture('export const value: number = "text";\n',);
            /**
             Outcome of checking the type-breaking fixture.
             */
            const outcome = await tsrsCheck({
              cwd: fixture.path,
              binaryPath: TSRS_BINARY,
            },);
            expect(outcome.kind,).toBe('typeError',);
            expect(outcome.detail,).toContain('TS2322',);
            expect(TSRS_TYPE_ERROR_EXIT_CODE,).toBe(2,);
          },
        },),
        it({
          name: 'reports a Rust panic as a toolError, not a typeError',
          fn: async () => {
            await using fixture = await projectFixture('export const value: number = 1;\n',);
            /**
             Outcome when tsrs panics on the invalid internal checker
             assignment documented in the panic troubleshooting page.
             */
            const outcome = await tsrsCheck({
              cwd: fixture.path,
              binaryPath: TSRS_BINARY,
              // Real tsrs 7.1.0 panics on this unknown assignment, stderr
              // shape captured in doc/troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md.
              env: { TSRS_CHECKER_ASSIGNMENT: 'bogus', },
            },);
            expect(outcome.kind,).toBe('toolError',);
            expect(outcome.detail,).toContain('panicked at',);
            expect(outcome.detail,).toContain('unknown checker assignment',);
          },
        },),
        it({
          name: 'reports a binary that cannot start as a toolError',
          fn: async () => {
            await using fixture = await projectFixture('export const value: number = 1;\n',);
            /**
             Outcome when the configured tsrs path does not exist.
             */
            const outcome = await tsrsCheck({
              cwd: fixture.path,
              binaryPath: join(
                fixture.path,
                'missing-tsrs',
              ),
            },);
            expect(outcome.kind,).toBe('toolError',);
            expect(outcome.detail,).not.toBe('',);
          },
        },),
      ],
    },),
  ],
},);
