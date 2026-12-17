import {
  existsSync,
  readdirSync,
  readFileSync,
} from 'node:fs';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureConfigPath,
  fixturePackageRoot,
  type OxlintRuleDiagnostic,
  runOxlintFixture,
} from '@monochromatic-dev/oxlint-plugin-test-support/ts';
import { resolve, } from 'node:path';

/** Fixture package name under `package/test-fixture`. */
const FIXTURE_PACKAGE_NAME = 'oxlint-test-import';

/** Diagnostic code prefix identifying this plugin's findings. */
const CODE_PREFIX = 'test-import(';

/** Absolute path to the fixture oxlint config. */
const FIXTURE_CONFIG = fixtureConfigPath({
  fixturePackageName: FIXTURE_PACKAGE_NAME,
  fileName: '.oxlintrc.fixture.json',
},);

/** Absolute root of the nested pseudo-packages. */
const CASE_ROOT = resolve(
  fixturePackageRoot({ fixturePackageName: FIXTURE_PACKAGE_NAME, },),
  'case',
);

/**
 Absolute path to fixture config emptying `fixturePatterns`.
 
 Serves as positive control that rule options are read at all: with no globs
 exempting anything, an import the default list allows must become a finding.
 */
const NO_FIXTURES_CONFIG = fixtureConfigPath({
  fixturePackageName: FIXTURE_PACKAGE_NAME,
  fileName: '.oxlintrc.no-fixtures.fixture.json',
},);

/**
 Runs the rule over one fixture file through a real oxlint process.
 
 @param caseName - nested pseudo-package directory name
 
 @param fileName - file inside that case's `src`
 
 @param fixtureConfig - oxlint config driving this run; defaults to unconfigured rule
 
 @returns diagnostics this plugin emitted for that file
 
 @example
 ```ts
 await lintCase({ caseName: 'standard', fileName: 'rejected.test.ts' });
 ```
 */
async function lintCase({
  caseName,
  fileName,
  fixtureConfig = FIXTURE_CONFIG,
}: {
  /**
   Nested pseudo-package directory name.
   */
  readonly caseName: string;
  /**
   File inside that case's `src`.
   */
  readonly fileName: string;
  /**
   Oxlint config driving this run.
   */
  readonly fixtureConfig?: string;
},): Promise<readonly OxlintRuleDiagnostic[]> {
  return await runOxlintFixture({
    codePrefix: CODE_PREFIX,
    configFlag: '--config',
    fixtureConfig,
    target: resolve(
      CASE_ROOT,
      caseName,
      'src',
      fileName,
    ),
  },);
}

await describe({
  name: 'require-eventual-artifact end to end',
  children: [
    it({
      name: 'every case manifest ./ts export points at an existing file',
      fn: async () => {
        const failing: {
          readonly caseName: string;
          readonly target: string;
        }[] = [];
        for (const entry of readdirSync(CASE_ROOT, { withFileTypes: true, },)) {
          if (!entry.isDirectory())
            continue;
          const manifestPath = resolve(CASE_ROOT, entry.name, 'package.json',);
          if (!existsSync(manifestPath,))
            continue;
          const manifest: unknown = JSON.parse(
            readFileSync(manifestPath, 'utf8',),
          );
          if (((typeof manifest) !== 'object') || (manifest === null))
            continue;
          if (!('exports' in manifest))
            continue;
          const exportsValue: unknown = manifest.exports;
          if (((typeof exportsValue) !== 'object') || (exportsValue === null))
            continue;
          if (!('./ts' in exportsValue))
            continue;
          const target: unknown = exportsValue['./ts'];
          if ((typeof target) !== 'string')
            continue;
          if (!existsSync(resolve(CASE_ROOT, entry.name, target,),))
            failing.push({
              caseName: entry.name,
              target,
            },);
        }
        expect(failing,).toEqual([],);
      },
    },),
    it({
      name: 'the standard parse module declares the Parsed type its fixtures import',
      fn: async () => {
        const parseSource = readFileSync(
          resolve(CASE_ROOT, 'standard', 'src', 'parse.ts',),
          'utf8',
        );
        expect(parseSource,).toContain('export type Parsed',);
      },
    },),
    it({
      name: 'reports nothing for every allowed import form',
      fn: async () => {
        expect(await lintCase({
          caseName: 'standard',
          fileName: 'allowed.test.ts',
        },),).toEqual([],);
      },
    },),
    it({
      name: 'honors a configured fixturePatterns list rather than always using defaults',
      fn: async () => {
        /**
         Diagnostic messages for one standard-case file under a chosen config.
         */
        async function messagesFor({
          fileName,
          fixtureConfig,
        }: {
          readonly fileName: string;
          readonly fixtureConfig?: string;
        },): Promise<readonly string[]> {
          return (await lintCase({
            caseName: 'standard',
            fileName,
            ...fixtureConfig === undefined ? {} : { fixtureConfig, },
          },)).map(function messageOf(diagnostic,): string {
            return diagnostic.message;
          },).toSorted();
        }

        // Positive control. `allowed.test.ts` imports `./fixture.data.ts`, exempt only
        // because `**/fixture.*` sits in the default glob list. The control config removes
        // that one exemption while keeping `**/test-support.ts`, because fixturePatterns
        // also selects which helper files the rule inspects. A rule that reads
        // `context.options` inside `createOnce`, where oxlint leaves it null, silently
        // keeps the defaults and reports nothing here, which is the failure this case
        // exists to catch.
        expect(await messagesFor({ fileName: 'allowed.test.ts', },),).toEqual([],);
        const allowedWithControl = await messagesFor({
          fileName: 'allowed.test.ts',
          fixtureConfig: NO_FIXTURES_CONFIG,
        },);
        expect(allowedWithControl,).toHaveLength(1,);
        expect(allowedWithControl[0],).toContain('`./fixture.data.ts`',);
        // Losing the support module's own diagnostic would show only as a count that
        // stayed the same while one exemption gained a finding and another disappeared.
        expect(await messagesFor({
          fileName: 'test-support.ts',
          fixtureConfig: NO_FIXTURES_CONFIG,
        },),).toEqual(await messagesFor({ fileName: 'test-support.ts', },),);
        expect(await messagesFor({ fileName: 'test-support.ts', },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'reports every rejected import form, including type-only imports',
      fn: async () => {
        /** Diagnostics for the file exercising all four rejected forms. */
        const diagnostics = await lintCase({
          caseName: 'standard',
          fileName: 'rejected.test.ts',
        },);
        expect(diagnostics.length,).toBe(4,);
      },
    },),
    it({
      name: 'names the offending specifier in the message',
      fn: async () => {
        /** Diagnostics for the file exercising all four rejected forms. */
        const diagnostics = await lintCase({
          caseName: 'standard',
          fileName: 'rejected.test.ts',
        },);
        expect(diagnostics.some(function mentionsSpecifier(diagnostic,): boolean {
          return diagnostic.message
            .includes('`./parse.ts`',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'checks allowlisted modules themselves, closing the re-export laundering path',
      fn: async () => {
        expect((await lintCase({
          caseName: 'standard',
          fileName: 'test-support.ts',
        },)).length,).toBe(1,);
      },
    },),
    it({
      name: 'allows siblings of a main entry outside dist/final',
      fn: async () => {
        /** Diagnostics for the Electron-shaped case. */
        const diagnostics = await lintCase({
          caseName: 'electron',
          fileName: 'entry-directory.test.ts',
        },);
        expect(diagnostics.length,).toBe(1,);
      },
    },),
    it({
      name: 'never blesses the bare dist root from a single asset entry',
      fn: async () => {
        /** Diagnostics for the asset-entry case. */
        const diagnostics = await lintCase({
          caseName: 'asset-dist',
          fileName: 'bare-dist-root.test.ts',
        },);
        expect(diagnostics.length,).toBe(2,);
      },
    },),
    it({
      name: 'discards manifest entries pointing into source',
      fn: async () => {
        /** Diagnostics for the source-entry case. */
        const diagnostics = await lintCase({
          caseName: 'src-entry',
          fileName: 'discarded-src-entry.test.ts',
        },);
        expect(diagnostics.length,).toBe(2,);
      },
    },),
    it({
      name: 'exempts a package declaring no build task',
      fn: async () => {
        expect(await lintCase({
          caseName: 'buildless',
          fileName: 'exempt.test.ts',
        },),).toEqual([],);
      },
    },),
  ],
},);
