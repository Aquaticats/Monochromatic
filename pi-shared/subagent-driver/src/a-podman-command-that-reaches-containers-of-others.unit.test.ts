/**
 The guard on the `podman` a run's unit reaches first on its `PATH`: what it refuses, what it lets through, the status a refusal
 ends with, and what it does when podman cannot say which containers a command would reach.

 Every test uses a stand-in for `podman`, never the account's own: the stand-in is a small program this test writes under the
 harness's scratch root, which writes down every call it was asked and prints a JSON list of containers as its `ps` answer. A
 second stand-in takes the place of `systemd-run`, so the manager the run hands commands to is never asked either.

 The container list's field names and shape are copied from a real capture, the `ps --all --filter label=... --format json` stdout
 in the removed file `depot-toml-reconciliation-2026-10-17.evidence.json` (`podmanOperations`: `Id`, `Names`, `Labels`, `State`). The ids and
 names in this file are made up for the test, so no claim about podman's id format rests on them.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  CONTAINER_LABEL_OF_A_RUN,
  CONTAINER_SERVICE_LABEL,
  CONTAINER_SERVICE_SECONDS,
  handTheCommandToTheManager,
  PODMAN_GUARD_REFUSAL_EXIT_STATUS,
  unitNameOfGiven,
} from '../dist/final/node/index.mjs';

/**
 This run's unit, whose value the containers of this run carry as their label.
 */
const OWN_UNIT = 'pi-copy-route.service';

/**
 The run name that unit gives.
 */
const OWN_RUN = 'copy-route';

/**
 The process number of a command running in a scope the run started.
 */
const A_SCOPE_COMMAND_PROCESS_NUMBER = 4_101;

/**
 The process number of the run's own shell, which started that scope.
 */
const THE_RUNS_SHELL_PROCESS_NUMBER = 4_100;

/**
 Another run's unit, whose value that run's containers carry as their label.
 */
const OTHER_UNIT = 'pi-other-run.service';

/**
 The other run's name that unit gives.
 */
const OTHER_RUN = 'other-run';

/**
 What the stand-in `podman` is: it logs each call's words as one JSON line, answers a `ps` call with a filtered list of the
 fixture's containers, and exits 0 for every other command without touching anything. It is a stand-in for the tests, not a claim
 about real podman's behaviour.

 The environment variables it reads are the test's fixture paths and two fault switches, all named beside the fixture that sets them.
 */
const PODMAN_STAND_IN = `#!/usr/bin/env node
import { appendFileSync, readFileSync } from 'node:fs';
const log = process.env.PODMAN_STAND_IN_LOG;
const args = process.argv.slice(2);
appendFileSync(log, JSON.stringify(args) + '\\n');
if (process.env.PODMAN_STAND_IN_UNREADABLE === '1') {
  process.stderr.write('Error: database is locked\\n');
  process.exit(125);
}
if (args[0] !== 'ps') process.exit(0);
if (process.env.PODMAN_STAND_IN_NOT_JSON === '1') {
  process.stdout.write('not json\\n');
  process.exit(0);
}
let listed = JSON.parse(readFileSync(process.env.PODMAN_STAND_IN_LIST, 'utf8'));
const filters = [];
for (let index = 0; index < args.length; index += 1) {
  if (args[index] === '--filter') {
    filters.push(args[index + 1] ?? '');
    index += 1;
  }
}
for (const filter of filters) {
  if (!filter.startsWith('label=')) continue;
  const wanted = filter.slice('label='.length);
  const split = wanted.indexOf('=');
  const key = (split === -1) ? wanted : wanted.slice(0, split);
  const value = (split === -1) ? undefined : wanted.slice(split + 1);
  listed = listed.filter((container) => {
    const labels = container.Labels ?? {};
    return Object.prototype.hasOwnProperty.call(labels, key)
      && ((value === undefined) || (labels[key] === value));
  });
}
if (args.includes('--latest')) listed = listed.slice(-1);
process.stdout.write(JSON.stringify(listed) + '\\n');
`;

/**
 What the stand-in `systemd-run` is: it logs its words as one line, removes its options up to the program they run, and runs that
 program with the words after it, so the stand-in `podman` is what a query or a handed command reaches. It is a stand-in for the
 tests and asks no manager.
 */
const SYSTEMD_RUN_STAND_IN = `#!/bin/sh
printf '%s\\n' "$*" >> "$SYSTEMD_RUN_LOG"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --user|--quiet|--collect|--wait|--pipe) shift ;;
    --setenv=*|--working-directory=*|--property=*|--unit=*|--slice=*) shift ;;
    *) break ;;
  esac
done
exec "$@"
`;

/**
 What one stand-in container list holds: the fields this guard reads, with their names copied from the capture.
 */
type StatedContainer = {
  readonly Id: string;
  readonly Names: readonly string[];
  readonly Labels: Readonly<Record<string, string>>;
  readonly State: string;
};

/**
 Builds one container entry of the stand-in's JSON list.

 @param request - its made-up id, name, label value and state

 @returns the entry

 @example
 ```ts
 const own = containerOf({ id: 'own-id', name: 'own-container', labelValue: OWN_UNIT, state: 'running' });
 ```
 */
function containerOf({
  id,
  name,
  labelValue,
  state = 'running',
}: {
  readonly id: string;
  readonly name: string;
  readonly labelValue?: string;
  readonly state?: string;
}): StatedContainer {
  return {
    Id: id,
    Names: [name,],
    Labels: (labelValue === undefined) ? {} : { [CONTAINER_LABEL_OF_A_RUN]: labelValue, },
    State: state,
  };
}

/**
 This run's container, by default running.
 */
const OWN_CONTAINER = containerOf({
  id: 'own-container-id',
  name: 'own-container',
  labelValue: OWN_UNIT,
},);

/**
 Another run's container, by default running.
 */
const OTHER_CONTAINER = containerOf({
  id: 'other-container-id',
  name: 'other-container',
  labelValue: OTHER_UNIT,
},);

/**
 What one guarded call came to, with both stand-ins' records.
 */
type GuardedCall = {
  readonly status: number;
  readonly containerName: string;
  readonly refusal?: string;
  readonly podmanCalls: readonly (readonly string[])[];
  readonly systemdRunCalls: readonly string[];
};

/**
 Runs one command through the guard with both stand-ins on the `PATH` of a fixture folder of its own.

 @param request - the command's words, the containers the stand-in lists, and any fault the stand-in takes

 @returns the guard's answer and what each stand-in recorded

 @example
 ```ts
 const called = await runGuarded({ words: ['stop', 'own-container'], containers: [OWN_CONTAINER] });
 ```
 */
async function runGuarded({
  words,
  containers,
  files,
  unreadable = false,
  notJson = false,
  scopeUnit,
}: {
  readonly words: readonly string[];
  readonly containers: readonly StatedContainer[];
  readonly files?: Readonly<Record<string, string>>;
  readonly unreadable?: boolean;
  readonly notJson?: boolean;
  readonly scopeUnit?: string;
}): Promise<GuardedCall> {
  /**
   The fixture folder this call owns, removed however the call ends.
   */
  await using made = await mkdtempDisposable(join(scratchRoot(), 'podman-guard-',),);
  const folder = made.path;
  /**
   The folders the fixture makes.
   */
  const [
    tools,
    home,
    worktree,
  ] = [
    join(folder, 'tools',),
    join(folder, 'home',),
    join(folder, 'worktree',),
  ];
  await Promise.all([tools, home, worktree,].map(async function makeFolder(directory,) {
    await mkdir(directory, { recursive: true, },);
  },),);
  await Promise.all(Object.entries(files ?? {},).map(async function writeOne([name, contents,],) {
    await writeFile(join(folder, name,), contents,);
  },),);
  /**
   The command's words, with `@file:<name>` standing for a path in this call's folder.
   */
  const wordsOfCall = words.map(function pathOfFile(word,) {
    return word.startsWith('@file:',) ? join(folder, word.slice('@file:'.length,),) : word;
  },);
    /**
     The file the stand-in `podman` reads its list from.
     */
  const list = join(folder, 'containers.json',);
  await writeFile(list, JSON.stringify(containers,),);
    /**
     The files the stand-ins write their records into.
     */
  const podmanLog = join(folder, 'podman-calls.jsonl',);
  const systemdRunLog = join(folder, 'systemd-run-calls.txt',);
  await Promise.all([
    writeFile(join(tools, 'podman',), PODMAN_STAND_IN,),
    writeFile(join(tools, 'systemd-run',), SYSTEMD_RUN_STAND_IN,),
    writeFile(podmanLog, '',),
    writeFile(systemdRunLog, '',),
  ],);
  await Promise.all([
    chmod(join(tools, 'podman',), 0o700,),
    chmod(join(tools, 'systemd-run',), 0o700,),
  ],);
  /**
   The folder a fixture process tree is written under, when this call runs in a scope.
   */
  const processFolder = (scopeUnit === undefined) ? undefined : join(folder, 'process-folder',);
  /**
   The control group text the hand-over reads as its own, which names the scope when a scope is given.
   */
  const ownCgroup = (scopeUnit === undefined)
    ? `0::/user.slice/user-1000.slice/user@1000.service/agent-work.slice/${OWN_UNIT}`
    : `0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/${scopeUnit}`;
  if (processFolder !== undefined) {
    /**
     One process record folder of the fixture tree.
     */
    const scopeProcessFolder = join(processFolder, String(A_SCOPE_COMMAND_PROCESS_NUMBER,),);
    /**
     The record folder of the run's shell, which started that scope.
     */
    const runShellFolder = join(processFolder, String(THE_RUNS_SHELL_PROCESS_NUMBER,),);
    await Promise.all([scopeProcessFolder, runShellFolder,].map(async function makeProcessFolder(directory,) {
      await mkdir(directory, { recursive: true, },);
    },),);
    await Promise.all([
      writeFile(join(scopeProcessFolder, 'stat',), `${String(A_SCOPE_COMMAND_PROCESS_NUMBER,)} (node) S ${String(THE_RUNS_SHELL_PROCESS_NUMBER,)} 1 1 0 -1 4194560\n`,),
      writeFile(join(scopeProcessFolder, 'cgroup',), `${ownCgroup}\n`,),
      writeFile(join(runShellFolder, 'stat',), `${String(THE_RUNS_SHELL_PROCESS_NUMBER,)} (bash) S 1 1 1 0 -1 4194560\n`,),
      writeFile(join(runShellFolder, 'cgroup',), `0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/${OWN_UNIT}\n`,),
    ],);
  }
    /**
     What the guard answered.
     */
  const answered = await handTheCommandToTheManager({
    words: wordsOfCall,
    environment: {
      HOME: home,
      PATH: [
        tools,
        dirname(process.execPath,),
        '/usr/bin',
        '/bin',
      ].join(':',),
      PODMAN_STAND_IN_LIST: list,
      PODMAN_STAND_IN_LOG: podmanLog,
      SYSTEMD_RUN_LOG: systemdRunLog,
      ...(unreadable ? { PODMAN_STAND_IN_UNREADABLE: '1', } : {}),
      ...(notJson ? { PODMAN_STAND_IN_NOT_JSON: '1', } : {}),
    },
    workingFolder: worktree,
    cgroup: ownCgroup,
    ...((processFolder === undefined) ? {} : {
      processFolder,
      processNumber: A_SCOPE_COMMAND_PROCESS_NUMBER,
    }),
  },);
    /**
     What the stand-in `podman` was asked.
     */
  const podmanText = await readFile(podmanLog, 'utf8',);
  return {
    status: answered.status,
    containerName: answered.containerName,
    ...((answered.refusal === undefined) ? {} : { refusal: answered.refusal, }),
    podmanCalls: podmanText.split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },)
      .map(function readCall(line,) {
        return JSON.parse(line,) as string[];
      },),
    systemdRunCalls: (await readFile(systemdRunLog, 'utf8',)).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },),
  };
}

/**
 Says whether the stand-in was asked this exact call.

 @param called - the guard's answer and both stand-ins' records

 @param words - the exact words after the program's name

 @returns whether one recorded podman call was those words

 @example
 ```ts
 const asked = asked(called, ['ps', '--all', '--format', 'json']);
 ```
 */
function asked(called: GuardedCall, words: readonly string[],): boolean {
  return called.podmanCalls.some(function sameWords(call,) {
    return (call.length === words.length) && call.every(function sameWord(word, index,) {
      return word === words[index];
    },);
  },);
}

/**
 Says whether every recorded podman call was a container listing, which is what a refusal leaves.

 @param called - the guard's answer and both stand-ins' records

 @returns whether no guarded command was handed to the stand-in
 */
function onlyListed(called: GuardedCall,): boolean {
  return called.podmanCalls.every(function isListing(call,) {
    return call[0] === 'ps';
  },);
}

/**
 The five commands that act on the account's containers as a whole.
 */
const EVERY_CONTAINER_COMMANDS: readonly (readonly string[])[] = [
  ['system', 'migrate',],
  ['system', 'reset',],
  ['system', 'prune',],
  ['container', 'prune',],
  ['pod', 'prune',],
];

/**
 The five lifecycle commands, each with and without its `container` word.
 */
const LIFECYCLE_COMMANDS: readonly (readonly string[])[] = [
  ['stop',],
  ['kill',],
  ['rm',],
  ['pause',],
  ['restart',],
  ['container', 'stop',],
  ['container', 'kill',],
  ['container', 'rm',],
  ['container', 'pause',],
  ['container', 'restart',],
];

await describe({
  name: '',
  children: [
    describe({
      name: 'the podman guard',
      children: [
        //region Every-container commands

        ...EVERY_CONTAINER_COMMANDS.flatMap(function casesForEveryCommand(command,) {
          /**
           The command as a reader writes it.
           */
          const written = `podman ${command.join(' ',)}`;
          return [
            it({
              name: `refuses \`${written}\` when another run's container is there`,
              fn: async () => {
                /**
                 What the guard answered with.
                 */
                const called = await runGuarded({
                  words: command,
                  containers: [OWN_CONTAINER, OTHER_CONTAINER,],
                },);
                expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
                expect(called.refusal,).toContain(written,);
                expect(called.refusal,).toContain('other-container',);
                expect(called.refusal,).toContain(OTHER_RUN,);
                expect(called.refusal,).toContain('machine at Beam',);
                expect(called.refusal,).toContain('main checkout',);
                expect(called.refusal,).toContain('check did not run',);
                expect(onlyListed(called,),).toBe(true,);
                expect(called.systemdRunCalls,).toHaveLength(1,);
              },
            },),
            it({
              name: `lets \`${written}\` through when only this run's container is there`,
              fn: async () => {
                /**
                 What the guard answered with.
                 */
                const called = await runGuarded({
                  words: command,
                  containers: [OWN_CONTAINER,],
                },);
                expect(called.status,).toBe(0,);
                expect(called.refusal,).toBeUndefined();
                expect(asked(called, command,),).toBe(true,);
              },
            },),
          ];
        },),

        //endregion Every-container commands

        //region Named lifecycle commands

        ...LIFECYCLE_COMMANDS.flatMap(function casesForLifecycleCommand(command,) {
          /**
           The command as a reader writes it.
           */
          const written = `podman ${command.join(' ',)}`;
          return [
            it({
              name: `refuses \`${written} other-container\` when that container carries another run's label`,
              fn: async () => {
                /**
                 What the guard answered with.
                 */
                const called = await runGuarded({
                  words: [...command, 'other-container',],
                  containers: [OWN_CONTAINER, OTHER_CONTAINER,],
                },);
                expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
                expect(called.refusal,).toContain(`${written} other-container`,);
                expect(called.refusal,).toContain('other-container',);
                expect(called.refusal,).toContain(OTHER_RUN,);
                expect(onlyListed(called,),).toBe(true,);
              },
            },),
            it({
              name: `lets \`${written} own-container\` through while another run's container is listed`,
              fn: async () => {
                /**
                 What the guard answered with.
                 */
                const called = await runGuarded({
                  words: [...command, 'own-container',],
                  containers: [OWN_CONTAINER, OTHER_CONTAINER,],
                },);
                expect(called.status,).toBe(0,);
                expect(called.refusal,).toBeUndefined();
                expect(asked(called, [...command, 'own-container',],),).toBe(true,);
              },
            },),
          ];
        },),

        //endregion Named lifecycle commands

        //region The selectors

        it({
          name: 'refuses `podman stop --all` when another run has a running container',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', '--all',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('other-container',);
            expect(onlyListed(called,),).toBe(true,);
          },
        },),
        it({
          name: 'lets `podman stop --all` through when the only other container is already stopped',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', '--all',],
              containers: [
                OWN_CONTAINER,
                containerOf({
                  id: 'other-stopped-id',
                  name: 'other-stopped',
                  labelValue: OTHER_UNIT,
                  state: 'exited',
                },),
              ],
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(asked(called, ['stop', '--all',],),).toBe(true,);
          },
        },),
        it({
          name: 'refuses `podman stop --latest` when the latest container belongs to another run',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', '--latest',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('other-container',);
            expect(onlyListed(called,),).toBe(true,);
          },
        },),
        it({
          name: 'lets `podman stop --latest` through when the latest container is this run\'s',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', '--latest',],
              containers: [OTHER_CONTAINER, OWN_CONTAINER,],
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(asked(called, ['stop', '--latest',],),).toBe(true,);
          },
        },),
        it({
          name: 'refuses `podman rm --filter` when the filter selects another run\'s container',
          fn: async () => {
            /**
             The filter that selects only the other run's container.
             */
            const filter = `label=${CONTAINER_LABEL_OF_A_RUN}=${OTHER_UNIT}`;
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['rm', '--filter', filter,],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('other-container',);
            expect(onlyListed(called,),).toBe(true,);
          },
        },),
        it({
          name: 'lets `podman rm --filter` through when the filter selects only this run\'s container',
          fn: async () => {
            /**
             The filter that selects only this run's container.
             */
            const filter = `label=${CONTAINER_LABEL_OF_A_RUN}=${OWN_UNIT}`;
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['rm', '--filter', filter,],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(asked(called, ['rm', '--filter', filter,],),).toBe(true,);
          },
        },),

        //endregion The selectors

        //region A command in a scope the run started

        it({
          name: 'lets `podman stop own-container` through when the command runs in a scope started under this run\'s unit',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', 'own-container',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
              scopeUnit: 'pi-copy-route-77-abcdef01.scope',
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(asked(called, ['stop', 'own-container',],),).toBe(true,);
          },
        },),
        it({
          name: 'refuses `podman stop other-container` when the command runs in a scope started under this run\'s unit',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', 'other-container',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
              scopeUnit: 'pi-copy-route-77-abcdef01.scope',
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('other-container',);
            expect(called.refusal,).toContain(OTHER_RUN,);
            expect(onlyListed(called,),).toBe(true,);
          },
        },),
        it({
          name: 'labels a create from a scope with the run\'s own unit, which the launcher\'s cleanup queries, and binds the service to it',
          fn: async () => {
            /**
             The unit name the launcher's cleanup reads from the run's name.
             */
            const cleanupUnit = unitNameOfGiven({ name: OWN_RUN, },);
            expect(cleanupUnit,).toBe(OWN_UNIT,);
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['create', '--name=own-created', 'alpine',],
              containers: [],
              scopeUnit: 'pi-copy-route-77-abcdef01.scope',
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(called.podmanCalls,).toHaveLength(1,);
            /**
             The one podman call's words, split into its leading options and the created image.
             */
            const [subcommand, runLabel, timeout, ...createWords] = called.podmanCalls[0] ?? [];
            expect(subcommand,).toBe('create',);
            expect(runLabel,).toBe(`--label=${CONTAINER_LABEL_OF_A_RUN}=${cleanupUnit}`,);
            expect(timeout,).toBe(`--timeout=${String(CONTAINER_SERVICE_SECONDS,)}`,);
            expect(createWords,).toEqual([
              '--name=own-created',
              'alpine',
            ],);
            expect(called.systemdRunCalls,).toHaveLength(1,);
            expect(called.systemdRunCalls[0],).toContain(`--property=BindsTo=${cleanupUnit}`,);
            expect(called.systemdRunCalls[0],).toContain(`--property=After=${cleanupUnit}`,);
            expect(called.systemdRunCalls[0],).toContain('--unit=container-of-copy-route-',);
            expect(called.systemdRunCalls[0],).not.toContain('--unit=container-of-pi-copy-route-77-abcdef01-',);
          },
        },),
        it({
          name: 'binds a start --attach from a scope to the run\'s own unit without removing the container when the attached start exits',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['start', '--attach', 'own-created',],
              containers: [OWN_CONTAINER,],
              scopeUnit: 'pi-copy-route-77-abcdef01.scope',
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(called.podmanCalls,).toEqual([
              ['start', '--attach', 'own-created',],
            ],);
            expect(called.systemdRunCalls,).toHaveLength(1,);
            expect(called.systemdRunCalls[0],).toContain(`--property=BindsTo=${OWN_UNIT}`,);
            expect(called.systemdRunCalls[0],).toContain(`--property=After=${OWN_UNIT}`,);
            expect(called.systemdRunCalls[0],).not.toContain('--property=ExecStop=',);
            expect(called.systemdRunCalls[0],).toContain('--unit=container-of-copy-route-',);
          },
        },),

        //endregion A command in a scope the run started

        //region Containers that are not named and cannot be listed

        it({
          name: 'names a container with no run label and says its run is unknown',
          fn: async () => {
            /**
             A container with no label at all.
             */
            const unlabeled = containerOf({
              id: 'unlabeled-id',
              name: 'unlabeled-container',
            },);
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', 'unlabeled-container',],
              containers: [OWN_CONTAINER, unlabeled,],
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('unlabeled-container',);
            expect(called.refusal,).toContain('unknown',);
          },
        },),
        it({
          name: 'lets a command through when the container it names is in no list',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', 'missing-container',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(asked(called, ['stop', 'missing-container',],),).toBe(true,);
          },
        },),
        it({
          name: 'refuses when podman cannot answer, and says that',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', 'own-container',],
              containers: [OWN_CONTAINER,],
              unreadable: true,
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('podman could not say which containers this command would reach',);
            expect(called.refusal,).toContain('database is locked',);
            expect(onlyListed(called,),).toBe(true,);
          },
        },),
        it({
          name: 'refuses when podman\'s list is not JSON, and says that',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', 'own-container',],
              containers: [OWN_CONTAINER,],
              notJson: true,
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('podman could not say which containers this command would reach',);
            expect(called.refusal,).toContain('not JSON',);
          },
        },),
        it({
          name: 'refuses an option this guard does not know, and says it cannot say what it would reach',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['stop', '--a-new-selector',],
              containers: [OWN_CONTAINER,],
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('--a-new-selector',);
            expect(called.refusal,).toContain('could not say which containers',);
            expect(called.podmanCalls,).toEqual([],);
          },
        },),
        it({
          name: 'refuses `podman rm --depend`, which may remove containers a listing does not name',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['rm', '--depend', 'own-container',],
              containers: [OWN_CONTAINER,],
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('--depend',);
            expect(called.refusal,).toContain('could not say which containers',);
            expect(called.podmanCalls,).toEqual([],);
          },
        },),
        it({
          name: 'refuses a container id from a --cidfile that carries another run\'s label',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['rm', '--cidfile', '@file:other.id',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
              files: { 'other.id': 'other-container-id\n', },
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('other-container',);
            expect(onlyListed(called,),).toBe(true,);
          },
        },),
        it({
          name: 'lets a --cidfile that names this run\'s container through',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['rm', '--cidfile', '@file:own.id',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
              files: { 'own.id': 'own-container-id\n', },
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(called.podmanCalls.some(function removedByCidfile(call,) {
              return (call[0] === 'rm') && (call[1] === '--cidfile') && (call[2]?.endsWith('/own.id',) === true);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a --cidfile that cannot be read, and says that',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['rm', '--cidfile', '@file:missing.id',],
              containers: [OWN_CONTAINER,],
            },);
            expect(called.status,).toBe(PODMAN_GUARD_REFUSAL_EXIT_STATUS,);
            expect(called.refusal,).toContain('could not read --cidfile',);
            expect(called.podmanCalls,).toEqual([],);
          },
        },),
        it({
          name: 'lets a command outside the guarded shapes through without asking podman which containers it would reach',
          fn: async () => {
            /**
             What the guard answered with.
             */
            const called = await runGuarded({
              words: ['run', '--rm', 'alpine', '/bin/true',],
              containers: [OWN_CONTAINER, OTHER_CONTAINER,],
            },);
            expect(called.status,).toBe(0,);
            expect(called.refusal,).toBeUndefined();
            expect(called.podmanCalls,).toHaveLength(1,);
            /**
             The one podman call's words, split into its leading options and the image's own words.
             */
            const [subcommand, runLabel, serviceLabel, timeout, ...containerWords] = called.podmanCalls[0] ?? [];
            expect(subcommand,).toBe('run',);
            expect(runLabel,).toBe(`--label=${CONTAINER_LABEL_OF_A_RUN}=${OWN_UNIT}`,);
            expect(serviceLabel?.startsWith(`--label=${CONTAINER_SERVICE_LABEL}=container-of-${OWN_RUN}-`,),).toBe(true,);
            expect(timeout,).toBe(`--timeout=${String(CONTAINER_SERVICE_SECONDS,)}`,);
            expect(containerWords,).toEqual([
              '--rm',
              'alpine',
              '/bin/true',
            ],);
            expect(called.systemdRunCalls,).toHaveLength(1,);
          },
        },),
        it({
          name: 'ends a refusal with a status of its own, not podman\'s and not the system-manager guard\'s',
          fn: async () => {
            expect(PODMAN_GUARD_REFUSAL_EXIT_STATUS,).toBe(78,);
            expect(PODMAN_GUARD_REFUSAL_EXIT_STATUS,).not.toBe(77,);
            expect(PODMAN_GUARD_REFUSAL_EXIT_STATUS,).not.toBe(125,);
          },
        },),

        //endregion Containers that are not named and cannot be listed
      ],
    },),
  ],
},);
