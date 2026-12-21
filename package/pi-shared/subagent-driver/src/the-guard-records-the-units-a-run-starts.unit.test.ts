/**
 The names a run's guard gives the units its agent starts and the manifest it writes for the driver: a call with no unit gains one
 carrying the run's prefix, a call with a unit keeps its own name untouched, both are recorded with the suffix of the unit type the
 call starts, and a manifest that cannot be written refuses the call rather than letting a unit outlive the run.

 Every tool is a fixture this test writes under the harness's scratch root, so no test asks any service manager for anything.

 @module
 */

import {
  chmod,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { startArguments, } from '@monochromatic-dev/mvm-cli/ts/session-daemon-command.ts';
import { sessionDaemonMemoryMax, } from '@monochromatic-dev/mvm-cli/ts/session-daemon-memory.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  REAL_SYSTEMD_RUN_VARIABLE,
  UNITS_STARTED_VARIABLE,
  UNIT_PREFIX_VARIABLE,
  outcomeOfACallToTheSystemManager,
} from '../dist/final/node/index.mjs';

/**
 The properties every `systemd-run --user` call in this test carries, so it reaches the unit-naming question.
 */
const REQUIRED_WORDS: readonly string[] = [
  '--property=RuntimeMaxSec=60',
  '--property=MemoryMax=64M',
  '--property=CPUQuota=10%',
  '--property=TasksMax=16',
];

/**
 A folder a test writes in, with a fake real tool and a manifest path, removed when the test ends.
 */
type Arms = {
  readonly manifest: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes one test's folders and fake real tool.

 @param name - what the folder holds

 @returns the arms

 @example
 ```ts
 await using arms = await makeArms('names-a-unit');
 ```
 */
async function makeArms(name: string,): Promise<Arms> {
  /**
   The folder this test owns.
   */
  const folder = await mkdtemp(join(scratchRoot(), `guard-units-${name}-`,),);
  /**
   The fake real tool, which this test never runs because the guard's becoming step is taken over.
   */
  const realTool = join(folder, 'systemd-run',);
  await writeFile(realTool, '#!/bin/sh\nexit 0\n',);
  await chmod(realTool, 0o700,);
  /**
   The manifest path inside the folder.
   */
  const manifest = join(folder, 'system-manager-units.jsonl',);
  return {
    manifest,
    environment: {
      PATH: '/usr/bin:/bin',
      [REAL_SYSTEMD_RUN_VARIABLE]: realTool,
      [UNITS_STARTED_VARIABLE]: manifest,
      [UNIT_PREFIX_VARIABLE]: 'pi-demo-1',
    },
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: outcomeOfACallToTheSystemManager.name,
      children: [
        it({
          name: 'names a unit whose caller named none with the run prefix, puts the word before the call, and records it as a scope',
          fn: async () => {
            await using arms = await makeArms('names-a-unit',);
            /**
             What the guard asked to become, as the process that replaces the guard would be given it.
             */
            let handed: readonly string[] = [];
            const outcome = await outcomeOfACallToTheSystemManager({
              program: 'systemd-run',
              words: ['--user', '--scope', '--slice=agent-work.slice', ...REQUIRED_WORDS, '--', 'true',],
              environment: arms.environment,
              invokedAs: '/run/systemd-run',
              becomes: function note({ words, }) {
                handed = words;
              },
            },);
            expect(outcome,).toStrictEqual({ ran: join(arms.environment[REAL_SYSTEMD_RUN_VARIABLE] ?? '',), },);
            /**
             The unit word the guard put in front of the call's own words.
             */
            const unitWord = handed.find(function namesTheUnit(word,) {
              return word.startsWith('--unit=pi-demo-1-',);
            },);
            expect(unitWord,).toBeDefined();
            expect(handed.at(-1,),).toBe('true',);
            /**
             The name the word carried, without `--unit=`.
             */
            const unit = unitWord?.slice('--unit='.length,) ?? '';
            expect(unit.endsWith('.scope',)).toBe(false,);
            const manifest = await readFile(arms.manifest, 'utf8',);
            const lines = manifest.trim().split('\n',);
            expect(lines,).toHaveLength(1,);
            expect(JSON.parse(lines[0] ?? '',),).toStrictEqual({ unit: `${unit}.scope`, },);
          },
        },),
        it({
          name: 'keeps a unit the caller named untouched and records it with its type suffix, for a service too',
          fn: async () => {
            await using arms = await makeArms('keeps-a-named-unit',);
            /**
             What the guard asked to become.
             */
            let handed: readonly string[] = [];
            const words = ['--user', '--slice=agent-work.slice', '--unit=my-build', ...REQUIRED_WORDS, 'true',];
            const outcome = await outcomeOfACallToTheSystemManager({
              program: 'systemd-run',
              words,
              environment: arms.environment,
              invokedAs: '/run/systemd-run',
              becomes: function note({ words: given, }) {
                handed = given;
              },
            },);
            expect(outcome,).toStrictEqual({ ran: join(arms.environment[REAL_SYSTEMD_RUN_VARIABLE] ?? '',), },);
            expect(handed,).toStrictEqual(['systemd-run', ...words,],);
            const manifest = await readFile(arms.manifest, 'utf8',);
            const recorded = JSON.parse(manifest.trim(),) as { readonly unit: string };
            expect(recorded,).toStrictEqual({ unit: 'my-build.service', },);
          },
        },),
        it({
          name: 'accepts the exact mvm daemon start and checks the host memory cap and every other argument',
          fn: async () => {
            await using arms = await makeArms('cold-start',);
            await writeFile(arms.manifest, '',);
            const memoryMax = await sessionDaemonMemoryMax();
            const daemon = ['virtqemud',] as const;
            const words = startArguments({ daemon, memoryMax, },);
            const input = {
              program: 'systemd-run',
              environment: arms.environment,
              invokedAs: '/run/systemd-run',
            } as const;
            let handed: readonly string[] = [];
            const outcome = await outcomeOfACallToTheSystemManager({
              ...input,
              words,
              becomes: function note({ words: given, }) {
                handed = given;
              },
            },);
            expect(outcome,).toStrictEqual({ ran: join(arms.environment[REAL_SYSTEMD_RUN_VARIABLE] ?? '',), },);
            expect(handed,).toEqual(['systemd-run', '--slice=agent.slice', ...words,],);
            const others = [
              startArguments({ daemon: ['true',], memoryMax, },),
              startArguments({ daemon, memoryMax: 'infinity', },),
              [...words, '--version',],
              words.map(function renameUnit(word,) {
                return word.startsWith('--unit=',) ? '--unit=some-other-service' : word;
              },),
              words.filter(function withoutMode(word,) {
                return word !== '--property=ExitType=cgroup';
              },),
            ];
            await Promise.all(others.map(async function refuse(changed,) {
              const rejected = await outcomeOfACallToTheSystemManager({
                ...input,
                words: changed,
                becomes: function unexpectedStart() {
                  throw new Error('a modified request was treated as the shared daemon',);
                },
              },);
              expect('refused' in rejected,).toBe(true,);
            },),);
            expect(await readFile(arms.manifest, 'utf8',),).toBe('',);
          },
        },),
        it({
          name: 'leaves the shared libvirt daemon out of the list of units to end',
          fn: async () => {
            await using arms = await makeArms('shared-daemon',);
            await writeFile(arms.manifest, '',);
            const words = ['--user', '--unit=mvm-libvirt-session', ...REQUIRED_WORDS, 'virtqemud',];
            let handed: readonly string[] = [];
            const outcome = await outcomeOfACallToTheSystemManager({
              program: 'systemd-run',
              words,
              environment: arms.environment,
              invokedAs: '/run/systemd-run',
              becomes: function note({ words: given, }) {
                handed = given;
              },
            },);
            expect(outcome,).toStrictEqual({ ran: join(arms.environment[REAL_SYSTEMD_RUN_VARIABLE] ?? '',), },);
            expect(handed,).toContain('--unit=mvm-libvirt-session',);
            expect(await readFile(arms.manifest, 'utf8',),).toBe('',);
          },
        },),
        it({
          name: 'refuses the call rather than starting a unit it could not record',
          fn: async () => {
            await using arms = await makeArms('cannot-record',);
            const outcome = await outcomeOfACallToTheSystemManager({
              program: 'systemd-run',
              words: ['--user', '--scope', ...REQUIRED_WORDS, '--', 'true',],
              environment: {
                ...arms.environment,
                [UNITS_STARTED_VARIABLE]: join(arms.manifest, 'not-a-folder', 'units.jsonl',),
              },
              invokedAs: '/run/systemd-run',
              becomes: function shouldNotBeCalled() {
                throw new Error('a call whose unit could not be recorded was run',);
              },
            },);
            expect('refused' in outcome,).toBe(true,);
            if ('refused' in outcome) {
              expect(outcome.refused,).toContain('could not be recorded',);
            }
          },
        },),
      ],
    },),
  ],
},);
