/**
 Unit tests for Advisor configuration loading.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import {
  getConfigPaths,
  loadMergedConfig,
} from '../dist/final/node/index.mjs';

//region Constants

/** User-selected default operation timeout. */
const EXPECTED_DEFAULT_TIMEOUT_MS = 600_000;

/** User-selected default Advisor output token budget. */
const EXPECTED_DEFAULT_OUTPUT_TOKENS = 32_000;

/** Global timeout fixture. */
const GLOBAL_TIMEOUT_MS = 10;

/** Project timeout fixture. */
const PROJECT_TIMEOUT_MS = 20;

//endregion Constants

await describe({
  name: loadMergedConfig.name,
  children: [
    it({
      name: 'uses defaults when config files are absent',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-advisor-test-',
        ),);
        const root = directory.path;
        const config = await loadMergedConfig({
          cwd: join(
            root,
            'repo',
          ),
          home: join(
            root,
            'home',
          ),
        },);
        expect(config.enabled,).toBe(true,);
        expect(config.timeoutMs,).toBe(EXPECTED_DEFAULT_TIMEOUT_MS,);
        expect(config.maxAdvisorOutputTokens,).toBe(EXPECTED_DEFAULT_OUTPUT_TOKENS,);
      },
    },),
    it({
      name: 'merges project config over global config',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-advisor-test-',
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
        const globalConfigDir = join(
          home,
          '.pi',
          'agent',
          'extensions',
        );
        const projectConfigDir = join(
          cwd,
          '.pi',
          'extensions',
        );
        await Promise.all([
          mkdir(
            globalConfigDir,
            { recursive: true, },
          ),
          mkdir(
            projectConfigDir,
            { recursive: true, },
          ),
        ],);
        await writeFile(
          join(
            globalConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ timeoutMs: GLOBAL_TIMEOUT_MS, },),
        );
        await writeFile(
          join(
            projectConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ timeoutMs: PROJECT_TIMEOUT_MS, },),
        );
        const config = await loadMergedConfig({ cwd, home, },);
        expect(config.timeoutMs,).toBe(PROJECT_TIMEOUT_MS,);
      },
    },),
    it({
      name: 'reports invalid config path',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-advisor-test-',
        ),);
        const root = directory.path;
        const home = join(
          root,
          'home',
        );
        const globalConfigDir = join(
          home,
          '.pi',
          'agent',
          'extensions',
        );
        await mkdir(
          globalConfigDir,
          { recursive: true, },
        );
        await writeFile(
          join(
            globalConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ timeoutMs: 0, },),
        );
        let caught: unknown;
        try {
          await loadMergedConfig({
            cwd: join(
              root,
              'repo',
            ),
            home,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('pi-advisor.json',);
      },
    },),
    it({
      name: 'merges the configured default reviewer with project override and explicit clear',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-advisor-test-',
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
        const globalConfigDir = join(
          home,
          '.pi',
          'agent',
          'extensions',
        );
        const projectConfigDir = join(
          cwd,
          '.pi',
          'extensions',
        );
        await Promise.all([
          mkdir(
            globalConfigDir,
            { recursive: true, },
          ),
          mkdir(
            projectConfigDir,
            { recursive: true, },
          ),
        ],);
        await writeFile(
          join(
            globalConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: 'global-provider/global-model', },),
        );
        const mergedGlobal = await loadMergedConfig({ cwd, home, },);
        expect(mergedGlobal.defaultReviewerModel,).toBe(
          'global-provider/global-model',
        );
        await writeFile(
          join(
            projectConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: 'project-provider/project-model', },),
        );
        const mergedProject = await loadMergedConfig({ cwd, home, },);
        expect(mergedProject.defaultReviewerModel,).toBe(
          'project-provider/project-model',
        );
        await writeFile(
          join(
            projectConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: '', },),
        );
        const mergedCleared = await loadMergedConfig({ cwd, home, },);
        expect(mergedCleared.defaultReviewerModel,).toBe('',);
      },
    },),
    it({
      name: 'accepts an ordered default reviewer array and lets project replace it whole',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-advisor-test-',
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
        const globalConfigDir = join(
          home,
          '.pi',
          'agent',
          'extensions',
        );
        const projectConfigDir = join(
          cwd,
          '.pi',
          'extensions',
        );
        await Promise.all([
          mkdir(
            globalConfigDir,
            { recursive: true, },
          ),
          mkdir(
            projectConfigDir,
            { recursive: true, },
          ),
        ],);
        await writeFile(
          join(
            globalConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: 'global-provider/global-model', },),
        );
        await writeFile(
          join(
            projectConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: [
            'first-provider/first-model',
            'second-provider/second-model',
          ], },),
        );
        const merged = await loadMergedConfig({ cwd, home, },);
        expect(merged.defaultReviewerModel,).toEqual([
          'first-provider/first-model',
          'second-provider/second-model',
        ],);
        await writeFile(
          join(
            projectConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: [], },),
        );
        const mergedEmpty = await loadMergedConfig({ cwd, home, },);
        expect(mergedEmpty.defaultReviewerModel,).toEqual([],);
      },
    },),
    it({
      name: 'rejects a default reviewer array holding a non-string entry',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-advisor-test-',
        ),);
        const root = directory.path;
        const home = join(
          root,
          'home',
        );
        const globalConfigDir = join(
          home,
          '.pi',
          'agent',
          'extensions',
        );
        await mkdir(
          globalConfigDir,
          { recursive: true, },
        );
        await writeFile(
          join(
            globalConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: [
            'provider/model',
            42,
          ], },),
        );
        let caught: unknown;
        try {
          await loadMergedConfig({
            cwd: join(
              root,
              'repo',
            ),
            home,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('pi-advisor.json',);
      },
    },),
    it({
      name: 'rejects a non-string default reviewer key',
      fn: async () => {
        await using directory = await mkdtempDisposable(join(
          scratchRoot(),
          'pi-advisor-test-',
        ),);
        const root = directory.path;
        const home = join(
          root,
          'home',
        );
        const globalConfigDir = join(
          home,
          '.pi',
          'agent',
          'extensions',
        );
        await mkdir(
          globalConfigDir,
          { recursive: true, },
        );
        await writeFile(
          join(
            globalConfigDir,
            'pi-advisor.json',
          ),
          JSON.stringify({ defaultReviewerModel: 42, },),
        );
        let caught: unknown;
        try {
          await loadMergedConfig({
            cwd: join(
              root,
              'repo',
            ),
            home,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('pi-advisor.json',);
      },
    },),
  ],
},);

await describe({
  name: getConfigPaths.name,
  concurrency: 1,
  children: [
    it({
      name: 'uses HOME when present and falls back to the runtime home when HOME is unset',
      fn: async () => {
        /** HOME value restored after the environment check. */
        const originalHome = process.env.HOME;
        /** Environment home used for the first lookup. */
        const environmentHome = '/fixture/from-environment';
        {
          using restoreHome = {
            [Symbol.dispose]() {
              if (originalHome === undefined)
                Reflect.deleteProperty(process.env, 'HOME',);
              else
                process.env.HOME = originalHome;
            },
          };
          process.env.HOME = environmentHome;
          expect(getConfigPaths({ cwd: '/repo', },).globalPath,)
            .toBe(`${environmentHome}/.pi/agent/extensions/pi-advisor.json`,);
          Reflect.deleteProperty(process.env, 'HOME',);
          expect(getConfigPaths({ cwd: '/repo', },).globalPath,)
            .toBe(join(homedir(), '.pi', 'agent', 'extensions', 'pi-advisor.json',),);
        }
      },
    },),
  ],
},);
