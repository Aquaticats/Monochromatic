import {
  chmodSync,
  writeFileSync,
} from 'node:fs';
import { join, resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectorySync, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureConfigPath,
  fixtureSourceRoot,
  OXLINT_PLUGIN_TEST_ROOT,
  resolveFixtureTarget,
  runOxlintFixture,
} from '@monochromatic-dev/oxlint-plugin-test-support/ts';

import {
  SemanticBridgeError,
  semanticEvidenceWarning,
} from '../dist/final/node/index.mjs';

/** Source outside every configured TypeScript project, like a standalone script excluded by its tsconfig. */
const FILE = '/repo/package/example/standalone.ts';

/** Fixture source root holding the readonly rule's configured project. */
const FIXTURES = fixtureSourceRoot({
  fixturePackageName: 'oxlint-no-restricted-syntax',
},);

/** Fixture config enabling all four semantic readonly-effect rules. */
const READONLY_FIXTURE_CONFIG = fixtureConfigPath({
  fixturePackageName: 'oxlint-no-restricted-syntax',
  fileName: '.oxlintrc.readonly.fixture.json',
},);

/**
 Writes an executable script into a disposable directory.

 @param directory - disposable directory holding the script

 @param name - script file name

 @param text - script text

 @returns absolute path of the executable
 */
function writeExecutable({
  directory,
  name,
  text,
}: {
  readonly directory: string;
  readonly name: string;
  readonly text: string;
},): string {
  /** Written executable path. */
  const path = join(directory, name,);
  writeFileSync(path, text,);
  chmodSync(path, 0o755,);
  return path;
}

/**
 Builds a type-aware linter wrapper that starts the real tsrs-lint without the plugin's
 `TSRS_BINARY` override, so only the plugin's own semantic bridge helper can fail.

 @param directory - disposable directory holding the wrapper

 @returns absolute path of the wrapper
 */
function healthyTsrsLintWrapper({ directory, }: { readonly directory: string; },): string {
  /** Real tsrs-lint executable the wrapper hands its arguments to. */
  const realTsrsLint = resolve(OXLINT_PLUGIN_TEST_ROOT, 'node_modules', '.bin', 'tsrs-lint',);
  return writeExecutable({
    directory,
    name: 'tsrs-lint-healthy',
    text: `#!/bin/sh\nunset TSRS_BINARY\nexec "${realTsrsLint}" "$@"\n`,
  },);
}

await describe({
  name: semanticEvidenceWarning.name,
  children: [
    it({
      name: 'reports project-not-found on one line without a stack trace',
      fn: async () => {
        const warning = semanticEvidenceWarning({
          fileName: FILE,
          error: new SemanticBridgeError({
            reason: 'project-not-found',
            message: `TypeScript found no configured project for ${FILE}.`,
          },),
        },);
        expect(warning,).toBe(
          `semantic evidence unavailable for ${FILE}: project-not-found: SemanticBridgeError: TypeScript found no configured project for ${FILE}.`,
        );
        expect(warning.split('\n',).length,).toBe(1,);
      },
    },),
    it({
      name: 'keeps the stack trace for another bridge failure',
      fn: async () => {
        const warning = semanticEvidenceWarning({
          fileName: FILE,
          error: new SemanticBridgeError({
            reason: 'api-unavailable',
            message: 'TypeScript API stopped.',
          },),
        },);
        expect(warning,).toContain('api-unavailable: SemanticBridgeError: TypeScript API stopped.');
        expect(warning,).toContain('\n    at ');
      },
    },),
  ],
},);

await describe({
  name: 'semantic evidence loss through oxlint fixtures',
  concurrency: 1,
  children: [
    it({
      name: 'reports lost evidence as an error diagnostic and turns the run red',
      fn: async () => {
        using directory = usingTempDirectorySync({ prefix: 'semantic-evidence-loss-', },);
        /** Plugin semantic bridge helper that ends at once with status 1. */
        const failingHelper = writeExecutable({
          directory: directory.path,
          name: 'tsrs-api-exit-1',
          text: '#!/bin/sh\nexit 1\n',
        },);
        /** Healthy type-aware linter wrapper so only the plugin helper fails. */
        const wrapper = healthyTsrsLintWrapper({ directory: directory.path, },);
        /** Diagnostics the readonly rules reported for the configured fixture file. */
        const diagnostics = await runOxlintFixture({
          codePrefix: 'prefer-readonly-parameter-type(',
          configFlag: '-c',
          fixtureConfig: READONLY_FIXTURE_CONFIG,
          target: resolveFixtureTarget({
            fixtureSourceRoot: FIXTURES,
            fixturePath: 'invalid/prefer-spread.ts',
          },),
          threads: 1,
          environment: {
            TSRS_BINARY: failingHelper,
            OXLINT_TSGOLINT_PATH: wrapper,
          },
        },);
        expect(diagnostics.length,).toBeGreaterThan(0,);
        expect(diagnostics.every(function isError(diagnostic,): boolean {
          return diagnostic.severity === 'error';
        },),).toBe(true,);
        expect(diagnostics.some(function namesLostEvidence(diagnostic,): boolean {
          return diagnostic.message.includes('semantic evidence unavailable for',)
            && diagnostic.message.includes('api-unavailable',);
        },),).toBe(true,);
      },
    },),
    it({
      name: 'reports no finding when a file outside every configured project has no evidence to lose',
      fn: async () => {
        using directory = usingTempDirectorySync({ prefix: 'semantic-evidence-gap-', },);
        /** Disposable standalone source outside every tsconfig project. */
        const standalone = join(directory.path, 'standalone.ts',);
        writeFileSync(standalone, 'export function standalone(value: string): string {\n  return value;\n}\n',);
        /** Diagnostics the readonly rules reported for the standalone source. */
        const diagnostics = await runOxlintFixture({
          codePrefix: 'prefer-readonly-parameter-type(',
          configFlag: '-c',
          fixtureConfig: READONLY_FIXTURE_CONFIG,
          target: standalone,
          threads: 1,
        },);
        expect(diagnostics,).toEqual([],);
      },
    },),
  ],
},);
