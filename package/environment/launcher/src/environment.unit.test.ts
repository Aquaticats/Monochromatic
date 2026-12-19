/**
 Tests computing the repository environment from its declarations.

 @module
 */

import {
  mkdtempDisposable,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  computeEnvironment,
  renderShellOutput,
} from '../dist/final/node/index.mjs';
import {
  writeGitMarker,
  writeJsonFile,
  writeRepositoryDeclaration,
} from './fixture.ts';

//region Helpers

/**
 Creates a disposable checkout fixture.

 @param prefix - scratch folder prefix

 @returns disposable directory holding a Git marker

 @example
 ```ts
 await using dir = await createCheckout('environment-');
 ```
 */
async function createCheckout(prefix: string,) {
  const dir = await mkdtempDisposable(join(scratchRoot(), prefix,),);
  await writeGitMarker({ dir: dir.path, },);
  return dir;
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: computeEnvironment.name,
      children: [
        it({
          name: 'builds PATH in fixed, package, inherited order and merges variables',
          fn: async () => {
            await using dir = await createCheckout('launcher-order-',);
            const home = join(dir.path, 'home',);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: ['.cache/search-bin', 'node_modules/.bin',],
              variables: {
                FORBIDDEN_STRINGS_RULES: '{{root}}/forbidden.txt',
                PNPM_CONFIG_STORE_DIR: '{{home}}/store',
                SHARED: 'from-repository',
              },
            },);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/package-bin-dirs.json',
              value: ['package/a/b/node_modules/.bin',],
            },);
            await writeJsonFile({
              root: dir.path,
              relativePath: '.cache/chromapm.env.json',
              value: { RUSTUP_TOOLCHAIN: 'nightly-2026-12-19', SHARED: 'from-tool', },
            },);
            const computed = await computeEnvironment({
              cwd: dir.path,
              env: {
                HOME: home,
                PATH: `/usr/bin:${join(dir.path, '.cache/search-bin',)}`,
                UNSET: undefined,
              },
            },);
            expect(computed.root,).toBe(dir.path,);
            expect(computed.pathEntries,).toEqual([
              join(dir.path, '.cache/search-bin',),
              join(dir.path, 'node_modules/.bin',),
              join(dir.path, 'package/a/b/node_modules/.bin',),
              '/usr/bin',
            ],);
            expect(computed.path,).toBe(computed.pathEntries.join(':',),);
            expect(computed.variables,).toEqual({
              FORBIDDEN_STRINGS_RULES: `${dir.path}/forbidden.txt`,
              PNPM_CONFIG_STORE_DIR: `${home}/store`,
              SHARED: 'from-tool',
              RUSTUP_TOOLCHAIN: 'nightly-2026-12-19',
            },);
            expect(computed.environment.PATH,).toBe(computed.path,);
            expect(computed.environment.SHARED,).toBe('from-tool',);
            expect(computed.environment.UNSET,).toBeUndefined();
          },
        },),
        it({
          name: 'works in a clean fixture with no optional declarations or inherited PATH',
          fn: async () => {
            await using dir = await createCheckout('launcher-clean-',);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: ['.cache/chromapm-bin',],
              variables: { SLINT_EMIT_DEBUG_INFO: '1', },
            },);
            const computed = await computeEnvironment({
              cwd: dir.path,
              env: {},
            },);
            expect(computed.path,).toBe(join(dir.path, '.cache/chromapm-bin',),);
            expect(computed.variables,).toEqual({ SLINT_EMIT_DEBUG_INFO: '1', },);
          },
        },),
        it({
          name: 'canonicalizes a symlinked HOME and falls back for a missing HOME path',
          fn: async () => {
            await using dir = await createCheckout('launcher-home-',);
            const realHome = join(dir.path, 'real-home',);
            const linkedHome = join(dir.path, 'linked-home',);
            const { mkdir } = await import('node:fs/promises',);
            await mkdir(realHome, { recursive: true, },);
            await symlink(realHome, linkedHome,);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: [],
              variables: { HOME_VALUE: '{{home}}/x', },
            },);
            const computed = await computeEnvironment({
              cwd: dir.path,
              env: { HOME: linkedHome, },
            },);
            expect(computed.variables.HOME_VALUE,).toBe(`${realHome}/x`,);
            const missingHome = join(dir.path, 'missing-home',);
            const fallback = await computeEnvironment({
              cwd: dir.path,
              env: { HOME: missingHome, },
            },);
            expect(fallback.variables.HOME_VALUE,).toBe(`${missingHome}/x`,);
          },
        },),
        it({
          name: 'uses an explicit root when the checkout has no Git marker',
          fn: async () => {
            await using dir = await mkdtempDisposable(join(scratchRoot(), 'launcher-explicit-root-',),);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: ['.cache/bin',],
              variables: {},
            },);
            const computed = await computeEnvironment({
              cwd: dir.path,
              env: {},
              root: dir.path,
            },);
            expect(computed.root,).toBe(dir.path,);
            expect(computed.path,).toBe(join(dir.path, '.cache/bin',),);
          },
        },),
        it({
          name: 'refuses a {{home}} value when HOME is unset',
          fn: async () => {
            await using dir = await createCheckout('launcher-no-home-',);
            await writeRepositoryDeclaration({
              root: dir.path,
              pathEntries: [],
              variables: { VALUE: '{{home}}/x', },
            },);
            let caught: unknown;
            try {
              await computeEnvironment({
                cwd: dir.path,
                env: {},
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).name,).toBe('EnvironmentDeclarationError',);
            expect((caught as Error).message,).toContain('HOME is not set',);
          },
        },),

      ],
    },),
    describe({
      name: renderShellOutput.name,
      children: [
        it({
          name: 'renders bash exports with single quotes escaped',
          fn: async () => {
            const script = renderShellOutput({
              shell: 'bash',
              path: "/repo/it's/bin:/usr/bin",
              variables: { B: 'two words', A: "a'b", },
            },);
            expect(script,).toBe(
              "export PATH='/repo/it'\\''s/bin:/usr/bin'\n"
                + "export A='a'\\''b'\n"
                + "export B='two words'\n",
            );
          },
        },),
        it({
          name: 'renders fish commands with backslashes and quotes escaped',
          fn: async () => {
            const script = renderShellOutput({
              shell: 'fish',
              path: '/repo/a b:/repo/c',
              variables: { B: 'two words', A: String.raw`a\b'c`, },
            },);
            expect(script,).toBe(
              "set -gx PATH '/repo/a b' '/repo/c'\n"
                + "set -gx A 'a\\\\b\\'c'\n"
                + "set -gx B 'two words'\n",
            );
          },
        },),
        it({
          name: 'renders an empty fish PATH as an empty list',
          fn: async () => {
            expect(
              renderShellOutput({ shell: 'fish', path: '', variables: {}, },),
            ).toBe('set -gx PATH\n',);
          },
        },),
      ],
    },),
  ],
},);
