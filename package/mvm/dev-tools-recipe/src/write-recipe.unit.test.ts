/**
 Unit tests for the recipe folder writer: its Linux and PowerShell scripts are
 the ones mvm builds today for the same lock, the folder carries the lock's
 releases and checksums, and two runs write the same bytes.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  mkdtemp,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  devToolsRecipeOf,
  recipeFilesOf,
  windowsDevToolsRecipeFor,
  writeRecipe,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 One shape entry the folder writer's manifest must hold.
 */
const EXPECTED_RECIPE_JSON = {
  cachyos: {
    base: 'cachyos',
    script: 'linux.sh',
  },
  ubuntu: {
    base: 'ubuntu',
    script: 'linux.sh',
  },
  windows: {
    base: 'windows',
    script: 'windows.ps1',
  },
};

/**
 Writes one plain Windows template stand-in and answers its metadata.

 @returns path and metadata of the stand-in template
 */
async function windowsTemplateOf(): Promise<{
  readonly base: { readonly name: string; readonly size: number };
  readonly path: string;
}> {
  const folder = await mkdtemp(join(
    scratchRoot(),
    'mvm-recipe-windows-template-',
  ),);
  const name = 'template-windows.qcow2';
  const path = join(
    folder,
    name,
  );
  await writeFile(
    path,
    'plain template\n',
    'utf8',
  );
  return {
    base: {
      name,
      size: (await stat(path,)).size,
    },
    path,
  };
}

await describe({
  name: 'the dev-tools recipe folder writer',
  children: [
    it({
      name: 'writes the Linux script mvm builds for each system and architecture and the Windows script',
      fn: async () => {
        const { base, path: windowsPath, } = await windowsTemplateOf();
        const windowsExpected = await windowsDevToolsRecipeFor({
          base,
          root: REPO_ROOT,
        },);
        const targets = (['ubuntu', 'cachyos',] as const).flatMap(function systemsOf(system,) {
          return (['x64', 'arm64',] as const).map(function architecturesOf(architecture,) {
            return {
              architecture,
              system,
            };
          },);
        },);
        await Promise.all(targets.map(async function checkTarget(target,) {
          const files = await recipeFilesOf({
            ...target,
            root: REPO_ROOT,
            windowsBase: base,
          },);
          const mvm = await devToolsRecipeOf({
            ...target,
            root: REPO_ROOT,
          },);
          expect(files.linuxScript,).toBe(mvm.script,);
          expect(files.windowsScript,).toBe(windowsExpected.script,);
          expect(JSON.parse(files.recipeJson,),).toEqual(EXPECTED_RECIPE_JSON,);
        },),);
        expect(windowsPath.endsWith('template-windows.qcow2',),).toBe(true,);
      },
    },),
    it({
      name: 'writes the same bytes on two runs and carries the lock releases and checksums',
      fn: async () => {
        const { base, } = await windowsTemplateOf();
        const first = await mkdtemp(join(scratchRoot(), 'mvm-recipe-first-',),);
        const second = await mkdtemp(join(scratchRoot(), 'mvm-recipe-second-',),);
        const args = {
          outDir: '',
          root: REPO_ROOT,
          windowsBase: base,
        };
        await writeRecipe({ ...args, outDir: first, },);
        await writeRecipe({ ...args, outDir: second, },);
        const lock = JSON.parse(await readFile(
          join(
            REPO_ROOT,
            'chromapm.lock.json',
          ),
          'utf8',
        ),) as {
          tools: {
            node: { version: string; artifacts: { 'linux-x64': { sha256: string; url: string } } };
            pnpm: { version: string };
          };
        };
        await Promise.all(['recipe.json', 'linux.sh', 'windows.ps1',].map(async function sameBytes(name,) {
          const firstBytes = await readFile(join(first, name),);
          const secondBytes = await readFile(join(second, name),);
          expect(secondBytes.equals(firstBytes,),).toBe(true,);
        },),);
        const linux = await readFile(
          join(first, 'linux.sh',),
          'utf8',
        );
        expect(linux,).toContain(lock.tools.node.version,);
        expect(linux,).toContain(lock.tools.node.artifacts['linux-x64'].url,);
        expect(linux,).toContain(lock.tools.node.artifacts['linux-x64'].sha256,);
        const windows = await readFile(
          join(first, 'windows.ps1',),
          'utf8',
        );
        expect(windows,).toContain(lock.tools.node.version,);
        expect(windows,).toContain(lock.tools.pnpm.version,);
      },
    },),
    it({
      name: 'runs from the command line and writes the same three files',
      fn: async () => {
        const { base, path: windowsPath, } = await windowsTemplateOf();
        const outDir = await mkdtemp(join(scratchRoot(), 'mvm-recipe-cli-',),);
        const result = spawnSync(
          process.execPath,
          [
            'package/mvm/dev-tools-recipe/src/write-recipe.ts',
            '--root',
            REPO_ROOT,
            '--out',
            outDir,
            '--system',
            'cachyos',
            '--architecture',
            'arm64',
            '--windows-base',
            windowsPath,
          ],
          {
            cwd: REPO_ROOT,
            encoding: 'utf8',
          },
        );
        expect(result.stderr,).toBe('',);
        expect(result.status,).toBe(0,);
        const files = await recipeFilesOf({
          architecture: 'arm64',
          root: REPO_ROOT,
          system: 'cachyos',
          windowsBase: base,
        },);
        expect(await readFile(join(outDir, 'recipe.json',), 'utf8',),).toBe(files.recipeJson,);
        expect(await readFile(join(outDir, 'linux.sh',), 'utf8',),).toBe(files.linuxScript,);
        expect(await readFile(join(outDir, 'windows.ps1',), 'utf8',),).toBe(files.windowsScript,);
      },
    },),
  ],
},);
