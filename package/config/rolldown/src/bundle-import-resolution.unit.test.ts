import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  build,
  type Plugin,
  type RolldownOptions,
} from 'rolldown';

import {
  anchoredExternal,
  ATOMIC_OUTPUT_DIRECTORY_PLUGIN_NAME,
  BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,
  bundleImportResolutionPlugin,
  familyLibraryNodeConfig,
  isDeclarationFile,
  nodeConfig,
  packageNameFromSpecifier,
  perEntryNodeConfig,
  RELINK_WORKSPACE_PACKAGES_COMMAND,
} from '../dist/final/node/index.node.mjs';
import neutralConfig, { NEUTRAL_ALWAYS_BUNDLE, } from '../dist/final/node/index.mjs';
import { clientConfig, } from '../dist/final/node/index.client.mjs';

//region Fixtures

/**
 Disposable source fixture directory.
 */
type SourceFixture = {
  readonly path: string;
  [Symbol.dispose]: () => void;
};

/**
 Creates a disposable directory holding the given source and support files.

 @param files - Map of fixture-relative paths to file contents.

 @returns Disposable fixture outside repository state.

 @example
 ```ts
 using fixture = createSourceFixture({ 'src/index.ts': 'export const value = 1;' });
 ```
 */
function createSourceFixture(files: Readonly<Record<string, string>>,): SourceFixture {
  /**
   Fresh fixture directory under the system temp root.
   */
  const path = mkdtempSync(join(scratchRoot(), 'bundle-import-resolution-',),);
  for (const [relativePath, contents,] of Object.entries(files,)) {
    /**
     Absolute path of one fixture file.
     */
    const fullPath = join(path, relativePath,);
    mkdirSync(dirname(fullPath,), { recursive: true, },);
    writeFileSync(fullPath, contents,);
  }
  return {
    path,
    [Symbol.dispose]: function removeFixture(): void {
      rmSync(path, {
        force: true,
        recursive: true,
      },);
    },
  };
}

/**
 Builds one fixture entry through the guard and returns the build rejection.

 @param fixture - Fixture directory holding `src/index.ts`.

 @param external - Matcher list passed to rolldown's external option.

 @returns The caught error, or undefined when the build resolved every import.

 @example
 ```ts
 const caught = await buildFixture({ fixture: sourceFixture });
 ```
 */
async function buildFixture({
  fixture,
  external = [],
}: {
  readonly fixture: SourceFixture;
  readonly external?: readonly RegExp[];
},): Promise<unknown> {
  try {
    await build({
      input: [join(fixture.path, 'src', 'index.ts',),],
      platform: 'node',
      external: [...external,],
      plugins: [bundleImportResolutionPlugin(),],
      output: {
        format: 'es',
        dir: join(fixture.path, 'out',),
      },
    },);
    return undefined;
  }
  catch (error) {
    return error;
  }
}

//endregion Fixtures

//region Bare package name extraction

await describe({
  name: packageNameFromSpecifier.name,
  children: ([
    ['@scope/package/ts', '@scope/package',],
    ['@scope/package', '@scope/package',],
    ['package/subpath', 'package',],
    ['package', 'package',],
    ['@scope', '@scope',],
  ] as const).map(function toCase([specifier, expected,],) {
    return it({
      name: `reduces ${specifier} to ${expected}`,
      fn: async function reduces(): Promise<void> {
        expect(packageNameFromSpecifier(specifier,),).toBe(expected,);
      },
    },);
  },),
},);

//endregion Bare package name extraction

//region Declaration path detection

await describe({
  name: isDeclarationFile.name,
  children: ([
    ['/pkg/src/index.d.ts', true,],
    ['/pkg/src/index.d.mts', true,],
    ['/pkg/src/index.d.cts', true,],
    ['/pkg/src/index.ts', false,],
    ['/pkg/src/index.d.tsx', false,],
  ] as const).map(function toCase([filePath, expected,],) {
    return it({
      name: `answers ${String(expected)} for ${filePath}`,
      fn: async function checksDeclarationPath(): Promise<void> {
        expect(isDeclarationFile(filePath,),).toBe(expected,);
      },
    },);
  },),
},);

//endregion Declaration path detection

//region Guard behavior

await describe({
  name: bundleImportResolutionPlugin.name,
  children: [
    it({
      name: 'fails before writing output, naming the importer, missing package and relink command',
      fn: async function refusesMissingPackage(): Promise<void> {
        using fixture = createSourceFixture({
          'src/index.ts': "export { value, } from '@monochromatic-dev/made-up-bundle-package/ts';\n",
        },);
        /**
         Error the build raised for the missing package link.
         */
        const caught = await buildFixture({ fixture, },);
        expect(caught,).toBeInstanceOf(Error,);
        /**
         Message of the raised build error.
         */
        const { message, } = caught as Error;
        expect(message,).toContain(join(fixture.path, 'src', 'index.ts',),);
        expect(message,).toContain('@monochromatic-dev/made-up-bundle-package',);
        expect(RELINK_WORKSPACE_PACKAGES_COMMAND,).toBe('pnpm install --offline --frozen-lockfile',);
        expect(message,).toContain(RELINK_WORKSPACE_PACKAGES_COMMAND,);
        expect(message,).toContain('pnpm install --offline --frozen-lockfile',);
        /**
         Whether the failed build left an output directory behind.
         */
        const outputExists = existsSync(join(fixture.path, 'out',),);
        expect(outputExists,).toBe(false,);
      },
    },),
    it({
      name: 'bundles a resolved workspace package inline',
      fn: async function bundlesResolvedPackage(): Promise<void> {
        using fixture = createSourceFixture({
          'node_modules/@monochromatic-dev/present-bundle-package/package.json': JSON.stringify({
            name: '@monochromatic-dev/present-bundle-package',
            type: 'module',
            exports: { './ts': './src/index.ts', },
          },),
          'node_modules/@monochromatic-dev/present-bundle-package/src/index.ts': "export const presentValue = 'present';\n",
          'src/index.ts': "export { presentValue, } from '@monochromatic-dev/present-bundle-package/ts';\n",
        },);
        /**
         Error the build raised, or undefined when it succeeded.
         */
        const caught = await buildFixture({ fixture, },);
        expect(caught,).toBeUndefined();
        /**
         Built entry text.
         */
        const output = readFileSync(join(fixture.path, 'out', 'index.js',), 'utf8',);
        expect(output,).toContain('present',);
        expect(output,).not.toContain('present-bundle-package/ts',);
      },
    },),
    it({
      name: 'leaves an optional import of an installed package as it was',
      fn: async function allowsOptionalImportOfInstalledPackage(): Promise<void> {
        using fixture = createSourceFixture({
          'node_modules/installed-package/package.json': JSON.stringify({
            name: 'installed-package',
            type: 'module',
            exports: './index.js',
          },),
          'node_modules/installed-package/index.js':
            "export const loadOptional = () => import('made-up-optional-package').catch(() => undefined);\n",
          'src/index.ts': "export { loadOptional, } from 'installed-package';\n",
        },);
        /**
         Error the build raised, or undefined when it succeeded.
         */
        const caught = await buildFixture({ fixture, },);
        expect(caught,).toBeUndefined();
      },
    },),
    it({
      name: 'keeps an intentionally external import external even when it is missing',
      fn: async function allowsExternalImport(): Promise<void> {
        using fixture = createSourceFixture({
          'src/index.ts': "export { value, } from '@monochromatic-dev/declared-external/ts';\n",
        },);
        /**
         Error the build raised, or undefined when it succeeded.
         */
        const caught = await buildFixture({
          fixture,
          external: [anchoredExternal('@monochromatic-dev/declared-external',),],
        },);
        expect(caught,).toBeUndefined();
        /**
         Built entry text.
         */
        const output = readFileSync(join(fixture.path, 'out', 'index.js',), 'utf8',);
        expect(output,).toContain('@monochromatic-dev/declared-external/ts',);
      },
    },),
  ],
},);

//endregion Guard behavior

//region Config wiring

/**
 Collects every plugin name from a rolldown plugin option, flattening nested arrays.

 @param option - Rolldown plugin option value.

 @returns Plugin names in declaration order.

 @example
 ```ts
 pluginNames([bundleImportResolutionPlugin()]);
 ```
 */
function pluginNames(option: RolldownOptions['plugins'],): string[] {
  if (Array.isArray(option,))
    return option.flatMap(pluginNames,);
  if (((typeof option) === 'object') && (option !== null) && ('name' in option))
    return [(option as Plugin).name,];
  return [];
}

await describe({
  name: 'config guard wiring',
  children: [
    it({
      name: 'nodeConfig carries the guard',
      fn: async function nodeConfigHasGuard(): Promise<void> {
        expect(pluginNames(nodeConfig().plugins,),).toContain(BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,);
      },
    },),
    it({
      name: 'perEntryNodeConfig carries the guard in every config',
      fn: async function perEntryConfigsHaveGuard(): Promise<void> {
        /**
         Configs emitted for one entry.
         */
        const configs = perEntryNodeConfig({ entries: ['./src/index.ts',], },);
        for (const config of configs)
          expect(pluginNames(config.plugins,),).toContain(BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,);
      },
    },),
    it({
      name: 'familyLibraryNodeConfig carries the guard',
      fn: async function familyConfigCarriesGuard(): Promise<void> {
        using fixture = createSourceFixture({
          'package.json': JSON.stringify({ name: '@x/family-member', },),
        },);
        /**
         Family library config for the fixture package.
         */
        const config = await familyLibraryNodeConfig({
          familyPrefix: '@x/family-',
          packageDir: fixture.path,
        },);
        expect(pluginNames(config.plugins,),).toContain(BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,);
      },
    },),
    it({
      name: 'neutral default config carries the guard and keeps its bundle list',
      fn: async function neutralConfigHasGuard(): Promise<void> {
        expect(pluginNames(neutralConfig.plugins,),).toContain(BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,);
        expect(NEUTRAL_ALWAYS_BUNDLE,).toContain('@monochromatic-dev/**',);
      },
    },),
    it({
      name: 'clientConfig carries the guard alongside consumer plugins',
      fn: async function clientConfigHasGuard(): Promise<void> {
        /**
         Consumer plugin that must remain beside the shared guard.
         */
        const extraPlugin: Plugin = {
          name: 'test:consumer-plugin',
          buildStart(): void {},
        };
        expect(pluginNames(clientConfig({ extraPlugins: [extraPlugin,], },).plugins,),)
          .toEqual([
            BUNDLE_IMPORT_RESOLUTION_PLUGIN_NAME,
            extraPlugin.name,
            ATOMIC_OUTPUT_DIRECTORY_PLUGIN_NAME,
          ],);
      },
    },),
  ],
},);

//endregion Config wiring
