/**
 Unit tests for pi settings scope loading.
 
 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { withEnvironmentVariable, } from '@monochromatic-dev/test-harness-core/ts/process-state.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { homedir, } from 'node:os';
import {
  isAbsolute,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  getSettingsPaths,
  loadSettingsScopePatterns,
} from '../dist/final/node/index.mjs';
import { captureAsyncError, } from './test-fixtures.ts';

//region Fixtures

/** Global enabled model pattern fixture. */
const GLOBAL_PATTERN = 'cheap/*';

/** Project enabled model pattern fixture. */
const PROJECT_PATTERN = 'expensive/reviewer';

//endregion Fixtures

await describe({
  name: loadSettingsScopePatterns.name,
  // The profile and home controls change the same process environment.
  concurrency: 1,
  children: [
    it({
      name: 'uses a profile set after import and preserves an explicit home and project scope',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'pi-settings-profile-',),);
        const cwd = join(root.path, 'project',);
        const home = join(root.path, 'home',);
        const profile = join(root.path, 'active',);
        using _agent = withEnvironmentVariable({ name: 'PI_CODING_AGENT_DIR', value: profile, },);
        const paths = getSettingsPaths({ cwd, },);
        expect(paths.globalPath,).toBe(join(profile, 'settings.json',),);
        expect(getSettingsPaths({ cwd, home, },).globalPath,).toBe(join(home, '.pi', 'agent', 'settings.json',),);
        await mkdir(profile,);
        await writeFile(paths.globalPath, JSON.stringify({ enabledModels: [GLOBAL_PATTERN,], },),);
        expect((await loadSettingsScopePatterns({ cwd, },)).patterns,).toEqual([GLOBAL_PATTERN,],);
        await mkdir(join(cwd, '.pi',), { recursive: true, },);
        await writeFile(paths.projectPath, JSON.stringify({ enabledModels: [PROJECT_PATTERN,], },),);
        expect((await loadSettingsScopePatterns({ cwd, },)).patterns,).toEqual([PROJECT_PATTERN,],);
      },
    },),
    it({
      name: 'returns unrestricted scope when settings are absent',
      fn: async function testAbsentSettings(): Promise<void> {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-shared-settings-test-',
        ),);
        const root = directory.path;
        expect(await loadSettingsScopePatterns({
          cwd: join(
            root,
            'repo',
          ),
          home: join(
            root,
            'home',
          ),
        },),)
          .toEqual({},);
      },
    },),
    it({
      name: 'reads global settings from the HOME environment when no home option is given',
      fn: async function testHomeEnvironmentFallback(): Promise<void> {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-shared-settings-test-',
        ),);
        const root = directory.path;
        const home = join(
          root,
          'home',
        );
        using _profile = withEnvironmentVariable({ name: 'PI_CODING_AGENT_DIR', },);
        using homeVariable = withEnvironmentVariable({
          name: 'HOME',
          value: home,
        },);
        await mkdir(
          join(
            home,
            '.pi',
            'agent',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            home,
            '.pi',
            'agent',
            'settings.json',
          ),
          JSON.stringify({ enabledModels: [GLOBAL_PATTERN,], },),
        );
        expect((await loadSettingsScopePatterns({
          cwd: join(
            root,
            'repo',
          ),
        },)).patterns,).toEqual([GLOBAL_PATTERN,],);
      },
    },),
    it({
      name: 'resolves the global settings path from the runtime home when HOME is unset',
      fn: async function testRuntimeHomeFallback(): Promise<void> {
        using _profile = withEnvironmentVariable({ name: 'PI_CODING_AGENT_DIR', },);
        using homeVariable = withEnvironmentVariable({ name: 'HOME', },);
        const { globalPath, } = getSettingsPaths({ cwd: process.cwd(), },);
        expect(globalPath,).toBe(join(
          homedir(),
          '.pi',
          'agent',
          'settings.json',
        ),);
        expect(isAbsolute(globalPath,),).toBe(true,);
      },
    },),
    it({
      name: 'prefers project enabledModels over global enabledModels',
      fn: async function testProjectSettingsPrecedence(): Promise<void> {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-shared-settings-test-',
        ),);
        const root = directory.path;
        const home = join(
          root,
          'home',
        );
        const cwd = join(
          root,
          'repo',
        );
        await Promise.all([
          mkdir(
            join(
              home,
              '.pi',
              'agent',
            ),
            { recursive: true, },
          ),
          mkdir(
            join(
              cwd,
              '.pi',
            ),
            { recursive: true, },
          ),
        ],);
        await writeFile(
          join(
            home,
            '.pi',
            'agent',
            'settings.json',
          ),
          JSON.stringify({ enabledModels: [GLOBAL_PATTERN,], },),
        );
        await writeFile(
          join(
            cwd,
            '.pi',
            'settings.json',
          ),
          JSON.stringify({ enabledModels: [
            '',
            PROJECT_PATTERN,
          ], },),
        );
        expect((await loadSettingsScopePatterns({ cwd, home, },)).patterns,).toEqual([
          PROJECT_PATTERN,
        ],);
      },
    },),
    it({
      name: 'throws for invalid enabledModels',
      fn: async function testInvalidSettings(): Promise<void> {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-shared-settings-test-',
        ),);
        const root = directory.path;
        const cwd = join(
          root,
          'repo',
        );
        await mkdir(
          join(
            cwd,
            '.pi',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            cwd,
            '.pi',
            'settings.json',
          ),
          JSON.stringify({ enabledModels: [1,], },),
        );
        const error = await captureAsyncError(function loadInvalidSettings() {
          return loadSettingsScopePatterns({
            cwd,
            home: join(
              root,
              'home',
            ),
          },);
        },);
        expect(error,).toBeInstanceOf(Error,);
        expect((error as Error).message,).toContain('invalid project settings',);
      },
    },),
  ],
},);
