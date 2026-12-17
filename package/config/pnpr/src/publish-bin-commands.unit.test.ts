/**
 Unit tests for the publisher's guard over commands whose `bin` entries name TypeScript source.

 Issue 4793: a package whose commands all pointed at TypeScript source published a tarball with no
 `bin` field and no word about losing its command.
 */

import { settleWithin, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PnprTypeScriptBinError,
  prepareManifestForPnpr,
} from '../dist/final/node/index.mjs';

/**
 Bound for the logger's asynchronous console write after a warning is emitted.

 Measured on this workstation in package/dependency-catalog/core-pnpm/src/log-tags.unit.test.ts:
 a record reaches `console.warn` about 10 ms after the call that emits it. This keeps two
 orders of magnitude of headroom for a slow log scratch directory.
 */
const CONSOLE_WRITE_TIMEOUT_MS = 3_000;

/**
 Runs a manifest rewrite and returns the error it threw, if any.

 @param manifest - Packed manifest passed to the publisher's rewrite.

 @returns The thrown value, or undefined when the rewrite returned.

 @example
 ```ts
 const caught = caughtFromRewrite({ name: '@scope/cli', bin: { cli: 'src/cli.ts' } });
 ```
 */
function caughtFromRewrite(manifest: Readonly<Record<string, unknown>>,): unknown {
  try {
    prepareManifestForPnpr(manifest,);
    return undefined;
  }
  catch (error) {
    return error;
  }
}

await describe({
  name: PnprTypeScriptBinError.name,
  // One test stubs the shared console.warn while the logger drains asynchronously.
  concurrency: 1,
  children: [
    //region All commands dropped

    it({
      name: 'refuses a manifest whose every command names TypeScript source, naming package, commands, and the built-file fix',
      fn: async () => {
        const caught = caughtFromRewrite({
          name: '@scope/cli',
          bin: {
            cli: 'src/cli.ts',
            other: './src/other.mts',
          },
        },);
        expect(caught,).toBeInstanceOf(PnprTypeScriptBinError,);
        const error = caught as PnprTypeScriptBinError;
        expect(error.packageName,).toBe('@scope/cli',);
        expect(error.droppedCommands,).toEqual([
          {
            command: 'cli',
            target: 'src/cli.ts',
          },
          {
            command: 'other',
            target: './src/other.mts',
          },
        ],);
        expect(error.message,).toContain('@scope/cli',);
        expect(error.message,).toContain('cli (src/cli.ts)',);
        expect(error.message,).toContain('other (./src/other.mts)',);
        expect(error.message,).toContain('built file',);
        expect(error.message,).toContain('package.json',);
      },
    },),
    it({
      name: 'refuses a string bin naming TypeScript source and names the unscoped command',
      fn: async () => {
        const scoped = caughtFromRewrite({
          name: '@scope/cli',
          bin: 'src/cli.ts',
        },);
        expect(scoped,).toBeInstanceOf(PnprTypeScriptBinError,);
        expect((scoped as PnprTypeScriptBinError).message,).toContain('cli (src/cli.ts)',);
        const unscoped = caughtFromRewrite({
          name: 'plain-tool',
          bin: 'src/tool.ts',
        },);
        expect(unscoped,).toBeInstanceOf(PnprTypeScriptBinError,);
        expect((unscoped as PnprTypeScriptBinError).message,).toContain('plain-tool (src/tool.ts)',);
      },
    },),
    it({
      name: 'refuses TypeScript-source commands inside a manifest without a package name',
      fn: async () => {
        const caught = caughtFromRewrite({ bin: { cli: 'src/cli.ts', }, },);
        expect(caught,).toBeInstanceOf(PnprTypeScriptBinError,);
        expect((caught as PnprTypeScriptBinError).message,).toContain('<unnamed package>',);
      },
    },),

    //endregion All commands dropped

    //region Some commands kept

    it({
      name: 'keeps loadable commands and prints every dropped command and target',
      timeout: CONSOLE_WRITE_TIMEOUT_MS,
      fn: async ({ sinon, }: TestContext,) => {
        const written = Promise.withResolvers<void>();
        const lines: string[] = [];
        sinon.stub(console, 'warn',)
          .callsFake(function captureWarning(text: unknown,): void {
            const line = String(text,);
            lines.push(line,);
            if (line.includes('source (./src/cli.ts)',))
              written.resolve();
          },);
        const prepared = prepareManifestForPnpr({
          name: '@scope/cli',
          bin: {
            built: 'dist/final/node/cli.mjs',
            source: './src/cli.ts',
          },
        },);
        expect(prepared,).toEqual({
          name: '@scope/cli',
          bin: { built: 'dist/final/node/cli.mjs', },
        },);
        expect(
          await settleWithin({
            promise: written.promise,
            ms: CONSOLE_WRITE_TIMEOUT_MS,
          },),
        ).toBe('settled',);
        const captured = lines.join('\n',);
        expect(captured,).toContain('@scope/cli',);
        expect(captured,).toContain('source (./src/cli.ts)',);
        expect(captured,).toContain('built',);
      },
    },),
    it({
      name: 'keeps non-string bin targets when a TypeScript-source command is dropped',
      timeout: CONSOLE_WRITE_TIMEOUT_MS,
      fn: async ({ sinon, }: TestContext,) => {
        const written = Promise.withResolvers<void>();
        sinon.stub(console, 'warn',)
          .callsFake(function captureWarning(text: unknown,): void {
            if (String(text,).includes('source (src/cli.ts)',))
              written.resolve();
          },);
        const prepared = prepareManifestForPnpr({
          name: '@scope/cli',
          bin: {
            source: 'src/cli.ts',
            other: 7,
          },
        },);
        expect(prepared,).toEqual({
          name: '@scope/cli',
          bin: { other: 7, },
        },);
        expect(
          await settleWithin({
            promise: written.promise,
            ms: CONSOLE_WRITE_TIMEOUT_MS,
          },),
        ).toBe('settled',);
      },
    },),
    it({
      name: 'prints nothing when no command names TypeScript source',
      fn: async ({ sinon, }: TestContext,) => {
        const warning = sinon.stub(console, 'warn',);
        expect(prepareManifestForPnpr({
          name: '@scope/cli',
          bin: { built: 'dist/final/node/cli.mjs', },
        },),).toEqual({
          name: '@scope/cli',
          bin: { built: 'dist/final/node/cli.mjs', },
        },);
        expect(warning.called,).toBe(false,);
      },
    },),

    //endregion Some commands kept
  ],
},);
