/**
 Controls for holding a package at the exact version a `patchedDependencies` entry names before `pnpm update` runs, so
 the rest of the dependency group still lands and the hold is reported through the update's existing hold record.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  dailyUpdateGroups,
  type DailyUpdateEffects,
  FILE_NOT_THERE,
  type FileText,
  type GroupReport,
  patchEntriesOf,
  patchHoldSentence,
  pinPatchOverrides,
  runGroup,
  type UpdateCommand,
  unpinPatchOverrides,
} from '../dist/final/node/testing.mjs';

//region Pure workspace controls

/**
 The workspace fragment with one exact-version patch, one range patch and an existing override.
 */
const WORKSPACE: string = `catalog:
  '@deck.gl/core': '>=9.4.2'
overrides:
  '@bytecodealliance/weval>tar': '8.0.5'
  '@luma.gl/engine': '>=9.4.2'
patchedDependencies:
  '@bytecodealliance/weval@0.5.1': patches/@bytecodealliance__weval@0.5.1.patch
  'something@^1.0.0': patches/something.patch
`;

/**
 The exact-version patch entry the workspace names.
 */
const PATCH_KEY = '@bytecodealliance/weval@0.5.1';

//endregion Pure workspace controls

//region A scripted dependency group

/**
 The repository path of the fake world.
 */
const REPOSITORY = '/repo';

/**
 The fake machine-global lock path the dependency group does not use.
 */
const GLOBAL_LOCK = '/config/chromapm.lock.json';

/**
 What one scripted night recorded.
 */
type World = {
  readonly files: Map<string, string>;
  readonly ran: string[];
  readonly commits: { readonly message: string; readonly paths: readonly string[]; }[];
  readonly logLines: string[];
  workspaceDuringUpdate: string;
};

/**
 Builds the effects and world of one dependency group run.

 @param options - workspace and lock the night starts with, and whether an earlier hold record stands

 @returns the effects and world
 */
function scriptedNight({
  workspace = WORKSPACE,
  lock = "lockfileVersion: '9.0'\n",
  record,
}: {
  readonly workspace?: string;
  readonly lock?: string;
  readonly record?: string;
},): { readonly effects: DailyUpdateEffects; readonly world: World; } {
  const world: World = {
    files: new Map([
      [`${REPOSITORY}/pnpm-workspace.yaml`, workspace,],
      [`${REPOSITORY}/pnpm-lock.yaml`, lock,],
      [`${REPOSITORY}/.cache/chromapm-daily-update-holds.json`, record ?? '',],
    ],),
    ran: [],
    commits: [],
    logLines: [],
    workspaceDuringUpdate: '',
  };
  if (record === undefined)
    world.files.delete(`${REPOSITORY}/.cache/chromapm-daily-update-holds.json`,);
  /**
   Reads a repository file from the world.
   */
  const textOf = (path: string,): string => world.files.get(`${REPOSITORY}/${path}`,) ?? '';
  const effects: DailyUpdateEffects = {
    repository: REPOSITORY,
    runCommand: (command: UpdateCommand,) => {
      world.ran.push(command.label,);
      if (command.label === 'pants --no-pantsd export-codegen //:deps.update') {
        world.workspaceDuringUpdate = textOf('pnpm-workspace.yaml',);
        if (!world.workspaceDuringUpdate.includes('\'@bytecodealliance/weval\': \'0.5.1\'',)) {
          return Promise.resolve({
            exitCode: 1,
            timedOut: false,
            outputTail: 'ERR_PNPM_UNUSED_PATCH',
            outputScan: 'ERR_PNPM_UNUSED_PATCH',
            outputScanStandardOutput: '',
          },);
        }
        world.files.set(
          `${REPOSITORY}/pnpm-lock.yaml`,
          `${textOf('pnpm-lock.yaml',)}# weval 0.5.1 held while tsrs moved\n`,
        );
      }
      return Promise.resolve({
        exitCode: 0,
        timedOut: false,
        outputTail: '',
        outputScan: '',
        outputScanStandardOutput: '',
      },);
    },
    dirtyPaths: () => Promise.resolve([],),
    trackedPaths: () => Promise.resolve([
      'pnpm-workspace.yaml',
      'pnpm-lock.yaml',
    ],),
    readText: (absolutePath,) => Promise.resolve(
      world.files.get(absolutePath,) ?? FILE_NOT_THERE as FileText,
    ),
    writeText: ({ absolutePath, text, },) => {
      world.files.set(absolutePath, text,);
      return Promise.resolve();
    },
    removeFile: (absolutePath,) => {
      world.files.delete(absolutePath,);
      return Promise.resolve();
    },
    commit: ({ message, paths, },) => {
      world.commits.push({
        message,
        paths,
      },);
      return Promise.resolve();
    },
    headCommit: () => Promise.resolve('c1',),
    notify: () => Promise.resolve(),
    log: function keep(line,) {
      world.logLines.push(line,);
    },
  };
  return {
    effects,
    world,
  };
}

/**
 The dependency group of the plan.

 @returns the group
 */
function dependencyGroup() {
  const group = dailyUpdateGroups({ globalLockPath: GLOBAL_LOCK, },).at(-1,);
  if (group === undefined)
    throw new Error('the plan has no dependency group',);
  return group;
}

//endregion A scripted dependency group

await describe({
  name: '',
  children: [
    describe({
      name: patchEntriesOf.name,
      children: [
        it({
          name: 'reads only exact-version patch entries from the workspace',
          fn: async () => {
            const entries = patchEntriesOf({ workspaceText: WORKSPACE, },);
            expect(entries,).toEqual([{
              name: '@bytecodealliance/weval',
              version: '0.5.1',
              patchKey: PATCH_KEY,
              patchPath: 'patches/@bytecodealliance__weval@0.5.1.patch',
            },],);
            expect(patchEntriesOf({ workspaceText: 'patchedDependencies:\n  \'a@1.2.3\': p\n  \'b@^2.0.0\': q\n', },).map(function nameOf(entry,) {
              return entry.name;
            },),).toEqual(['a',],);
          },
        },),
      ],
    },),
    describe({
      name: pinPatchOverrides.name,
      children: [
        it({
          name: 'inserts an override for the patched package and lifts it back to the same bytes',
          fn: async () => {
            const patches = patchEntriesOf({ workspaceText: WORKSPACE, },);
            const plan = pinPatchOverrides({
              workspaceText: WORKSPACE,
              patches,
            },);
            expect(plan.pinnedText,).toContain('\'@bytecodealliance/weval\': \'0.5.1\'',);
            expect(plan.pinnedText,).toContain('\'@bytecodealliance/weval>tar\': \'8.0.5\'',);
            expect(unpinPatchOverrides({
              workspaceText: plan.pinnedText,
              pins: plan.pins,
              createdOverridesBlock: plan.createdOverridesBlock,
            },),).toBe(WORKSPACE,);
          },
        },),
        it({
          name: 'rewrites an existing direct override for the package and restores its original line',
          fn: async () => {
            const workspace = WORKSPACE.replace(
              "  '@luma.gl/engine': '>=9.4.2'",
              "  '@bytecodealliance/weval': '>=0.5.1'",
            );
            const plan = pinPatchOverrides({
              workspaceText: workspace,
              patches: patchEntriesOf({ workspaceText: workspace, },),
            },);
            expect(plan.pinnedText,).toContain('\'@bytecodealliance/weval\': \'0.5.1\'',);
            expect(unpinPatchOverrides({
              workspaceText: plan.pinnedText,
              pins: plan.pins,
              createdOverridesBlock: plan.createdOverridesBlock,
            },),).toBe(workspace,);
          },
        },),
        it({
          name: 'adds and removes an overrides block for a workspace that had none',
          fn: async () => {
            const workspace = `patchedDependencies:
  'a@1.2.3': patches/a.patch
`;
            const plan = pinPatchOverrides({
              workspaceText: workspace,
              patches: patchEntriesOf({ workspaceText: workspace, },),
            },);
            expect(plan.createdOverridesBlock,).toBe(true,);
            expect(plan.pinnedText,).toContain('overrides:',);
            expect(plan.pinnedText,).toContain('\'a\': \'1.2.3\'',);
            expect(unpinPatchOverrides({
              workspaceText: plan.pinnedText,
              pins: plan.pins,
              createdOverridesBlock: plan.createdOverridesBlock,
            },),).toBe(workspace,);
          },
        },),
      ],
    },),
    describe({
      name: 'the dependency group with a patched package',
      children: [
        it({
          name: 'pins the patched package before pnpm runs, lands the rest of the lock, reports the hold and leaves no override',
          fn: async () => {
            const { effects, world, } = scriptedNight({},);
            const report: GroupReport = await runGroup({
              effects,
              group: dependencyGroup(),
            },);
            expect(report.outcome,).toBe('landed',);
            expect(world.workspaceDuringUpdate,).toContain('\'@bytecodealliance/weval\': \'0.5.1\'',);
            expect(world.files.get(`${REPOSITORY}/pnpm-workspace.yaml`,),).toBe(WORKSPACE,);
            expect(world.files.get(`${REPOSITORY}/pnpm-lock.yaml`,),).toContain('tsrs moved',);
            expect(report.problems.join('\n',),).toContain('@bytecodealliance/weval');
            expect(report.problems.join('\n',),).toContain(PATCH_KEY);
            expect(report.problems.join('\n',),).toContain('leave its patch unused');
            expect(world.commits.at(-1,)?.message,).toContain('patch unused');
            expect(world.files.get(`${REPOSITORY}/.cache/chromapm-daily-update-holds.json`,),).toContain('@bytecodealliance/weval');
            expect(world.files.get(`${REPOSITORY}/.cache/chromapm-daily-update-holds.json`,),).toContain('0.5.1');
          },
        },),
        it({
          name: 'keeps the first night a patch hold started from the earlier record',
          fn: async () => {
            const record = `${JSON.stringify({
              holds: [{
                packages: ['@bytecodealliance/weval',],
                kept: { '@bytecodealliance/weval': '0.5.1', },
                firstHeldAt: '2026-12-18T03:00:00-05:00',
              },],
            },)}\n`;
            const { effects, world, } = scriptedNight({ record, },);
            await runGroup({
              effects,
              group: dependencyGroup(),
            },);
            expect(world.files.get(`${REPOSITORY}/.cache/chromapm-daily-update-holds.json`,),)
              .toContain('2026-12-18T03:00:00-05:00',);
            expect(world.logLines.join('\n',),).toContain('Held since 2026-12-18T03:00:00-05:00',);
          },
        },),
      ],
    },),
    describe({
      name: patchHoldSentence.name,
      children: [
        it({
          name: 'names the package, its patched version and the patch entry that holds it',
          fn: async () => {
            const sentence = patchHoldSentence({
              groupName: 'dependency locks',
              commandLabel: 'pants --no-pantsd export-codegen //:deps.update',
              held: patchEntriesOf({ workspaceText: WORKSPACE, },),
            },);
            expect(sentence,).toContain('`@bytecodealliance/weval` at 0.5.1',);
            expect(sentence,).toContain(PATCH_KEY);
            expect(sentence,).toContain('leave its patch unused');
          },
        },),
      ],
    },),
  ],
},);
