/**
 Guards that a module keeps the side effects its package declares, whatever loads it first.

 A plugin that reaches a module with `this.load` before the module's import is resolved makes Rolldown create it with no
 word of the package, so a module of a `"sideEffects": false` package counts as having side effects. The declaration
 plugin does that for the files declarations import, and which load comes first differs from build to build, so the same
 sources built other bytes and another chunk name
 (`doc/troubleshooting/rolldown-with-rolldown-plugin-dts-builds-different-javascript-from-the-same-sources.md`).
 The plugin added here loads the module first in every build, so no build needs to be lucky.

 @module
 */

import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type Plugin,
  rolldown,
} from 'rolldown';

import neutralConfig from '../dist/final/node/index.mjs';
import { nodeConfig, } from '../dist/final/node/index.node.mjs';

/**
 What one build of the fixture made of the module nothing uses.
 */
type Built = {
  /**
   Whether Rolldown counts it as having side effects.
   */
  readonly counted: unknown;
  /**
   The entry's code.
   */
  readonly code: string;
};

/**
 Text only the unused module's side effect holds.
 */
const SIDE_EFFECT = 'left by the unused module';

/**
 Build an entry that imports a module for nothing, with that module loaded before its import is seen.

 @param flavor - which shared configuration builds it

 @param asked - collects each question about a module's own file that the build puts to the resolver

 @returns what became of the module
 */
async function buildWithAnEarlyLoad(
  flavor: 'node' | 'neutral',
  asked: string[] = [],
): Promise<Built> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'side-effects-',),);
  /**
   Module the entry imports and uses nothing of.
   */
  const unused = join(directory.path, 'unused.ts',);
  await Promise.all([
    writeFile(join(directory.path, 'package.json',), '{ "name": "fixture", "sideEffects": false }\n',),
    writeFile(unused, `(globalThis as Record<string, unknown>)['note'] = '${SIDE_EFFECT}';\nexport const never: number = 1;\n`,),
    writeFile(join(directory.path, 'entry.ts',), "import './unused.ts';\nexport const used: number = 2;\n",),
  ],);
  /**
   What Rolldown says of the module when the bundle is made.
   */
  const counted: unknown[] = [];
  /**
   Loads the module before anything resolves it, as the declaration plugin does for some files of some builds.
   */
  const loadsFirst: Plugin = {
    name: 'fixture:loads-a-module-before-its-import-is-resolved',
    resolveId(
      source: string,
      importer?: string,
    ): null {
      // A module asked about names itself as its importer.
      if (source === importer) asked.push(source,);
      return null;
    },
    async load(id: string,): Promise<null> {
      // The entry is loaded before its imports are resolved, so this load comes first in every build.
      if (id.endsWith('entry.ts',)) await this.load({ id: unused, },);
      return null;
    },
    generateBundle(): void {
      counted.push(this.getModuleInfo(unused,)
        ?.moduleSideEffects,);
    },
  };
  /**
   The shared configuration of the flavor, pointed at the fixture.
   */
  const config = flavor === 'node'
    ? nodeConfig({
      input: [join(directory.path, 'entry.ts',),],
      outputDir: join(directory.path, 'out',),
    },)
    : {
      ...neutralConfig,
      input: [join(directory.path, 'entry.ts',),],
      external: [],
    };
  await using build = await rolldown({
    ...config,
    plugins: [
      loadsFirst,
      ...(config.plugins ?? []) as readonly Plugin[],
    ],
  },);
  /**
   What the build emits, without writing it.
   */
  const { output, } = await build.generate({ format: 'es', },);
  return {
    counted: counted.at(0,),
    code: output[0].code,
  };
}

await describe({
  name: 'a module of a package without side effects, loaded before its import is seen',
  // One build at a time: the shared configurations hold one declaration plugin instance per process.
  concurrency: 1,
  children: (['node', 'neutral',] as const).map(function caseOf(flavor,) {
    return it({
      name: `stays without side effects in a ${flavor} build, nothing of it is kept, and each module is asked about once`,
      fn: async function staysWithout(): Promise<void> {
        /**
         Questions the build put to the resolver about modules' own files.
         */
        const asked: string[] = [];
        /**
         What the build made of the unused module.
         */
        const built = await buildWithAnEarlyLoad(flavor, asked,);
        expect(built.counted,).toBe(false,);
        expect(built.code,).not.toContain(SIDE_EFFECT,);
        expect(built.code,).toContain('used',);
        // One question for each module is what keeps the cost in proportion to the build.
        expect(asked.length,).toBeGreaterThan(0,);
        expect(asked.length,).toBe(new Set(asked,).size,);
      },
    },);
  },),
},);
