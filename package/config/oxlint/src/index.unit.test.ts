/**
 Tests for the development oxlint config entry's plugin source paths.
 */

import {
  execFile,
} from 'node:child_process';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { pathToFileURL, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Package folder holding the development entry and its workspace dependencies.
 */
const PACKAGE_ROOT = join(import.meta.dirname, '..',);

/**
 Prefix of the disposable checkout folder whose path contains a space.
 */
const CHECKOUT_DIRECTORY_PREFIX = 'config-oxlint checkout ';

/**
 Repository root holding the installed `oxlint` package the copied entry imports.
 */
const OXLINT_PACKAGE = join(PACKAGE_ROOT, '..', '..', '..', 'node_modules', 'oxlint',);

/**
 Workspace package name prefix for the plugin packages the config resolves.
 */
const PLUGIN_PACKAGE_PREFIX = '@monochromatic-dev/oxlint-plugin-';

/* oxlint-disable typescript/strict-void-return -- node:util.promisify intentionally accepts execFile while promise result excludes ChildProcess handle. */
/**
 Promise adapter for the isolated config evaluation child process.
 */
const executeFile = promisify(execFile,);
/* oxlint-enable typescript/strict-void-return */

/**
 Narrows parsed JSON to a string array.
 
 @param value - parsed value expected to hold plugin path strings
 
 @returns the string array
 
 @throws When the value is not an array of strings
 */
function stringArray(value: unknown,): readonly string[] {
  if (!Array.isArray(value,))
    throw new Error('config jsPlugins must be an array',);
  const entries = value.filter(function isString(entry,): entry is string {
    return (typeof entry) === 'string';
  },);
  if (entries.length !== value.length)
    throw new Error('config jsPlugins must hold only strings',);
  return entries;
}

/**
 Reads the plugin package names declared by this package.
 
 @returns plugin package names in manifest order
 
 @throws When the manifest cannot name its dependencies
 */
async function declaredPluginNames(): Promise<readonly string[]> {
  const manifest: unknown = JSON.parse(
    await readFile(join(PACKAGE_ROOT, 'package.json',), 'utf8',),
  );
  if (((typeof manifest) !== 'object') || (manifest === null))
    throw new Error('config-oxlint package.json is not an object',);
  if (!('dependencies' in manifest))
    throw new Error('config-oxlint package.json has no dependencies object',);
  const {
    dependencies,
  } = manifest;
  if (((typeof dependencies) !== 'object') || (dependencies === null))
    throw new Error('config-oxlint package.json dependencies is not an object',);
  return Object.keys(dependencies,).filter(function isPluginPackage(name,) {
    return name.startsWith(PLUGIN_PACKAGE_PREFIX,);
  },);
}

/**
 Disposable checkout folder holding copies of the entry source and plugin packages.
 */
type SpacedCheckout = {
  /**
   Checkout folder whose path contains a space.
   */
  readonly checkout: string;
  /**
   Resolved plugin source paths under the checkout.
   */
  readonly pluginEntries: readonly string[];
  /**
   Removes the checkout folder when the test finishes.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Builds a disposable checkout path containing a space and its plugin packages.
 
 @param pluginNames - plugin package names the config must resolve
 
 @returns checkout folder and resolved plugin source paths
 */
async function buildSpacedCheckout(pluginNames: readonly string[],): Promise<SpacedCheckout> {
  const checkout = await mkdtemp(join(scratchRoot(), CHECKOUT_DIRECTORY_PREFIX,),);
  await cp(join(PACKAGE_ROOT, 'src',), join(checkout, 'src',), { recursive: true, },);
  await cp(join(PACKAGE_ROOT, 'package.json',), join(checkout, 'package.json',),);
  const nodeModules = join(checkout, 'node_modules',);
  await mkdir(nodeModules, { recursive: true, },);
  await symlink(
    OXLINT_PACKAGE,
    join(nodeModules, 'oxlint',),
    'dir',
  );
  const pluginEntries: string[] = [];
  for (const pluginName of pluginNames) {
    const pluginRoot = join(nodeModules, pluginName,);
    const pluginSource = join(pluginRoot, 'src', 'index.ts',);
    // oxlint-disable-next-line no-await-in-loop -- each plugin package occupies its own directory
    await mkdir(dirname(pluginSource,), { recursive: true, },);
    // oxlint-disable-next-line no-await-in-loop -- each plugin manifest names its own package
    await writeFile(
      join(pluginRoot, 'package.json',),
      JSON.stringify({
        name: pluginName,
        type: 'module',
        exports: {
          '.': './src/index.ts',
          './ts': './src/index.ts',
        },
      },),
    );
    // oxlint-disable-next-line no-await-in-loop -- each plugin source is a separate resolution target
    await writeFile(pluginSource, 'export {};\n',);
    pluginEntries.push(pluginSource,);
  }
  return {
    checkout,
    pluginEntries,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(checkout, {
        recursive: true,
        force: true,
      },);
    },
  };
}

await describe({
  name: 'config-oxlint development entry',
  children: [
    it({
      name: 'resolves every jsPlugin source path in a checkout folder whose path contains a space',
      fn: async () => {
        const pluginNames = await declaredPluginNames();
        await using spacedCheckout = await buildSpacedCheckout(pluginNames,);
        const {
          checkout,
          pluginEntries,
        } = spacedCheckout;
        const entryUrl = pathToFileURL(join(checkout, 'src', 'index.ts',),).href;
        const script = `const { default: config } = await import(${JSON.stringify(entryUrl,)});\nprocess.stdout.write(JSON.stringify(config.jsPlugins));\n`;
        const {
          stdout,
        } = await executeFile(
          process.execPath,
          [
            '--input-type=module',
            '--eval',
            script,
          ],
          {
            cwd: checkout,
            encoding: 'utf8',
          },
        );
        const entries = stringArray(JSON.parse(stdout,),);

        expect(entries.toSorted(),).toEqual([...pluginEntries,].toSorted(),);
      },
    },),
  ],
},);
