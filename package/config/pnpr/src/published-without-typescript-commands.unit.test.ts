/**
 Unit tests for the reviewed record of packages published without their TypeScript-source commands.

 Covers the record entry, the publisher accepting and printing its recorded drops, refusal of an
 unrecorded command, the refusal diagnostic's record remedy, and the stale-entry and real-workspace scans.
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { settleWithin, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
  type TestContext,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isJsonRecord,
  isTypeScriptSourcePath,
  PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS,
  PnprTypeScriptBinError,
  prepareManifestForPnpr,
  readWorkspaceEntries,
  renderPnprConfigForWorkspace,
} from '../dist/final/node/index.mjs';

/**
 Repository root, four levels above this source file.
 */
const REPOSITORY_ROOT = resolve(import.meta.dirname, '../../../..',);

/** Package that needs a source command in the checkout and a built one in the registry. */
const MVM_PACKAGE_NAME = '@monochromatic-dev/mvm-cli';

/** Disposable exception scoped to the test's sandbox. */
const FIXTURE_NAME = '@scope/source-only';

/** Both commands must be named by the record and the publisher's warning. */
const FIXTURE_COMMANDS = [
  'fixture',
  'fixture-report',
] as const;

/** Install a reviewed exception for one test without exempting a real package. */
function recordFixture({ sinon, }: TestContext,): void {
  sinon.define(PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS, FIXTURE_NAME, {
    commands: FIXTURE_COMMANDS,
    reason: 'Exercise publication with commands available only in a checkout.',
  },);
}

/**
 Name of the reviewed record in generated-config-settings.ts.
 */
const RECORD_NAME = 'PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS';

/**
 Settings file the refusal diagnostic names as the record's home.
 */
const SETTINGS_PATH = 'package/config/pnpr/src/generated-config-settings.ts';

/**
 Bound for the logger's asynchronous console write after a warning is emitted.

 Measured on this workstation in package/dependency-catalog/core-pnpm/src/log-tags.unit.test.ts:
 a record reaches `console.warn` about 10 ms after the call that emits it.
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

/**
 Command word npm links for a string `bin` field, the package name without its scope.

 @param packageName - Package name from the workspace manifest.

 @returns Unscoped command word.

 @example
 ```ts
 unscopedCommandName('@scope/cli');
 // => 'cli'
 ```
 */
function unscopedCommandName(packageName: string,): string {
  if (!packageName.startsWith('@',))
    return packageName;
  if (!packageName.includes('/',))
    return packageName;
  return packageName.slice(packageName.indexOf('/') + 1,);
}

/**
 Applies the `publishConfig` field overrides pnpm hoists into a packed manifest.

 @param manifest - Workspace package manifest.

 @returns Manifest shaped as pnpm packs it for the entry-point fields this scan checks.

 @example
 ```ts
 packedManifestOf({ bin: { cli: 'src/cli.ts' }, publishConfig: { bin: { cli: 'dist/cli.mjs' } } });
 ```
 */
function packedManifestOf(manifest: Readonly<Record<string, unknown>>,): Readonly<Record<string, unknown>> {
  const { publishConfig, } = manifest;
  if (!isJsonRecord(publishConfig,))
    return manifest;
  /**
   Entry-point fields pnpm hoists from `publishConfig` onto the packed manifest root.
   */
  const hoistedFields = [
    'bin',
    'main',
    'module',
    'exports',
  ] as const;
  /**
   Manifest fields after hoisting.
   */
  const packed: Record<string, unknown> = { ...manifest, };
  for (const field of hoistedFields) {
    if (Object.hasOwn(publishConfig, field,))
      packed[field] = publishConfig[field];
  }
  /**
   Publish settings pnpm leaves in `publishConfig`.
   */
  const remainingPublishConfig = Object.fromEntries(Object.entries(publishConfig,)
    .filter(function isNotHoisted([key,],) {
      return !(hoistedFields as readonly string[]).includes(key,);
    },),);
  if (Object.keys(remainingPublishConfig,).length > 0)
    packed.publishConfig = remainingPublishConfig;
  else
    delete packed.publishConfig;
  return packed;
}

/**
 Lists the TypeScript-source commands a manifest declares, keyed by command word.

 @param manifest - Workspace package manifest.

 @returns Command-to-target map of TypeScript-source bin entries.

 @example
 ```ts
 typescriptCommandsOfManifest({ bin: { cli: 'src/cli.ts' } });
 ```
 */
function typescriptCommandsOfManifest(manifest: Readonly<Record<string, unknown>>,): ReadonlyMap<string, string> {
  const { bin, } = manifest;
  const commands = new Map<string, string>();
  if ((typeof bin) === 'string') {
    if (isTypeScriptSourcePath(bin,))
      commands.set(unscopedCommandName(String(manifest.name,),), bin,);
    return commands;
  }
  if (!isJsonRecord(bin,))
    return commands;
  for (const [command, target,] of Object.entries(bin,)) {
    if (((typeof target) === 'string') && isTypeScriptSourcePath(target,))
      commands.set(command, target,);
  }
  return commands;
}

await describe({
  name: 'published without TypeScript commands record',
  // Tests stub the shared console.warn while the logger drains asynchronously.
  concurrency: 1,
  children: [
    //region Record entry

    it({
      name: 'ships mvm as a single built command and refuses to strip its checkout command',
      fn: async () => {
        const manifest: unknown = JSON.parse(
          await readFile(join(REPOSITORY_ROOT, 'package/mvm/cli/package.json',), 'utf8',),
        );
        if (!isJsonRecord(manifest,))
          throw new Error('Expected the mvm package manifest to be an object',);
        expect(manifest.name,).toBe(MVM_PACKAGE_NAME,);
        expect(manifest.bin,).toEqual({ mvm: 'src/cli.ts', },);
        expect(caughtFromRewrite(manifest,),).toBeInstanceOf(PnprTypeScriptBinError,);
        const prepared = prepareManifestForPnpr(packedManifestOf(manifest,),);
        expect(prepared.bin,).toEqual({ mvm: 'dist/final/node/cli.published.mjs', },);
      },
    },),

    //endregion Record entry

    //region Publisher acceptance and refusal

    it({
      name: 'publishes a recorded package without bin and prints every command it goes without',
      timeout: CONSOLE_WRITE_TIMEOUT_MS,
      fn: async (context: TestContext,) => {
        recordFixture(context,);
        const { sinon, } = context;
        const written = Promise.withResolvers<void>();
        const lines: string[] = [];
        sinon.stub(console, 'warn',)
          .callsFake(function captureWarning(text: unknown,): void {
            const line = String(text,);
            lines.push(line,);
            if (line.includes(`${FIXTURE_COMMANDS[1]} (src/report.ts)`,))
              written.resolve();
          },);
        const prepared = prepareManifestForPnpr({
          name: FIXTURE_NAME,
          bin: {
            [FIXTURE_COMMANDS[0]]: 'src/cli.ts',
            [FIXTURE_COMMANDS[1]]: 'src/report.ts',
          },
        },);
        expect(Object.hasOwn(prepared, 'bin',),).toBe(false,);
        expect(
          await settleWithin({
            promise: written.promise,
            ms: CONSOLE_WRITE_TIMEOUT_MS,
          },),
        ).toBe('settled',);
        const captured = lines.join('\n',);
        expect(captured,).toContain(`${FIXTURE_COMMANDS[0]} (src/cli.ts)`,);
        expect(captured,).toContain(`${FIXTURE_COMMANDS[1]} (src/report.ts)`,);
        expect(captured,).toContain(RECORD_NAME,);
      },
    },),
    it({
      name: 'refuses a recorded package that drops a command the record does not name',
      fn: async (context: TestContext,) => {
        recordFixture(context,);
        const caught = caughtFromRewrite({
          name: FIXTURE_NAME,
          bin: {
            [FIXTURE_COMMANDS[0]]: 'src/cli.ts',
            [FIXTURE_COMMANDS[1]]: 'src/report.ts',
            'fixture-extra': 'src/extra.ts',
          },
        },);
        expect(caught,).toBeInstanceOf(PnprTypeScriptBinError,);
        const { message, } = caught as PnprTypeScriptBinError;
        expect(message,).toContain(FIXTURE_NAME,);
        expect(message,).toContain('fixture-extra (src/extra.ts)',);
      },
    },),
    it({
      name: 'names the built file first and the reviewed record second in the refusal',
      fn: async () => {
        const caught = caughtFromRewrite({
          name: '@scope/cli',
          bin: { cli: 'src/cli.ts', },
        },);
        expect(caught,).toBeInstanceOf(PnprTypeScriptBinError,);
        const { message, } = caught as PnprTypeScriptBinError;
        const builtFileIndex = message.indexOf('built file',);
        const recordIndex = message.indexOf(RECORD_NAME,);
        expect(builtFileIndex,).toBeGreaterThanOrEqual(0,);
        expect(recordIndex,).toBeGreaterThan(builtFileIndex,);
        expect(message,).toContain(SETTINGS_PATH,);
      },
    },),

    //endregion Publisher acceptance and refusal

    //region Record and published workspace freshness

    it({
      name: 'every record entry names a workspace package and exactly its TypeScript-source bin commands',
      fn: async () => {
        const workspaceEntries = await readWorkspaceEntries({ rootDir: REPOSITORY_ROOT, },);
        const entriesByName = new Map(workspaceEntries.map(function toPair(entry,) {
          return [
            entry.name,
            entry,
          ] as const;
        },),);
        const stale: string[] = [];
        for (const [packageName, acceptance,] of Object.entries(PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS,)) {
          const entry = entriesByName.get(packageName,);
          if (entry === undefined) {
            stale.push(`${packageName}: recorded package is gone from the workspace`,);
            continue;
          }
          const commands = typescriptCommandsOfManifest(entry.manifest,);
          for (const command of acceptance.commands) {
            if (!commands.has(command,))
              stale.push(`${packageName}: recorded command ${command} is no longer a TypeScript-source bin command`,);
          }
          for (const command of commands.keys()) {
            if (!acceptance.commands.includes(command,))
              stale.push(`${packageName}: TypeScript-source command ${command} is missing from the record`,);
          }
        }
        expect(stale,).toEqual([],);
      },
    },),
    it({
      name: 'publishes every configured package with no refusal, dropping only recorded commands',
      fn: async () => {
        const { publishedNames, } = await renderPnprConfigForWorkspace({ rootDir: REPOSITORY_ROOT, },);
        const workspaceEntries = await readWorkspaceEntries({ rootDir: REPOSITORY_ROOT, },);
        const entriesByName = new Map(workspaceEntries.map(function toPair(entry,) {
          return [
            entry.name,
            entry,
          ] as const;
        },),);
        expect([...publishedNames,],).toContain(MVM_PACKAGE_NAME,);
        const refused: string[] = [];
        for (const name of publishedNames) {
          const entry = entriesByName.get(name,);
          if (entry === undefined) {
            refused.push(`${name}: configured package is absent from the workspace`,);
            continue;
          }
          try {
            prepareManifestForPnpr(packedManifestOf(entry.manifest,),);
          }
          catch (error) {
            refused.push(`${name}: ${caughtValueText(error,)}`,);
          }
        }
        expect(refused,).toEqual([],);
      },
    },),

    //endregion Record and published workspace freshness
  ],
},);
