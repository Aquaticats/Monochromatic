/**
 Which unit of a run owns a `podman` hand-over: the run's own `pi-*.service` unit when the command's cgroup names a scope the run
 started, an ancestor's run unit when the scope was started from one, and the command's own unit when no ancestor is in a run unit.

 The process folder reads are this test's own table, so no process of this machine is read and no process has to exist for the walk.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type ReadsOfAProcessFolder,
  runUnitOfAHandOver,
} from '../dist/final/node/index.mjs';

/**
 The run unit one test looks for.
 */
const RUN_UNIT = 'pi-copy-route.service';

/**
 The scope a command of that run runs in.
 */
const SCOPE_UNIT = 'pi-copy-route-77-abcdef01.scope';

/**
 The control group text a process in the run's unit has.
 */
const RUN_CGROUP = `0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/${RUN_UNIT}\n`;

/**
 The control group text a process in the scope has.
 */
const SCOPE_CGROUP = `0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/${SCOPE_UNIT}\n`;

/**
 The process number of a command in a scope.
 */
const SCOPE_PROCESS = 4_102;

/**
 The process number of the shell that started one scope.
 */
const RUN_SHELL_PROCESS = 4_100;

/**
 A process number and its control group text, of the fixture process table.
 */
type ProcessCgroup = {
  readonly pid: number;
  readonly cgroup: string;
};

/**
 A process number and the number of its parent, of the fixture process table.
 */
type ProcessParent = {
  readonly pid: number;
  readonly parent: number;
};

/**
 Builds reads of a fixture process table: a `cgroup` record for each named process, a `stat` record for each named parent, and no
 record for anything else.

 @param cgroups - the cgroup records of the fixture

 @param parents - the parent records of the fixture

 @returns reads a hand-over walk uses

 @example
 ```ts
 const reads = readsOfProcessTable({ cgroups: [{ pid: 1, cgroup: RUN_CGROUP }], parents: [] });
 ```
 */
function readsOfProcessTable({
  cgroups,
  parents,
}: {
  readonly cgroups: readonly ProcessCgroup[];
  readonly parents: readonly ProcessParent[];
}): ReadsOfAProcessFolder {
  /**
   The cgroup text of each named process, by process number.
   */
  const cgroupByPid = new Map(cgroups.map(function byPid(process,) {
    return [process.pid, process.cgroup,] as const;
  },),);
  /**
   The parent number of each named process, by process number.
   */
  const parentByPid = new Map(parents.map(function byPid(process,) {
    return [process.pid, process.parent,] as const;
  },),);
  return {
    text: async function readText(path,) {
      /**
       The record name, such as `cgroup` or `stat`.
       */
      const name = path.split('/',)
        .at(-1,);
      /**
       The process number the path names.
       */
      const pid = Number(path.split('/',)
        .at(-2,),);
      if (name === 'cgroup') {
        /**
         The cgroup text this fixture names for that process.
         */
        const cgroup = cgroupByPid.get(pid,);
        if (cgroup !== undefined) {
          return cgroup;
        }
      }
      if (name === 'stat') {
        /**
         The parent number this fixture names for that process.
         */
        const parent = parentByPid.get(pid,);
        if (parent !== undefined) {
          return `${String(pid,)} (node) S ${String(parent,)} 1 1 0 -1 4194560\n`;
        }
      }
      throw Object.assign(new Error(`no record ${path}`), { code: 'ENOENT', },);
    },
    link: async function readLink(path,) {
      throw Object.assign(new Error(`no link ${path}`), { code: 'ENOENT', },);
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: runUnitOfAHandOver.name,
      children: [
        it({
          name: 'keeps a run unit its own cgroup names, without reading any ancestor record',
          fn: async () => {
            /**
             Reads that would fail if the walk asked for any process.
             */
            const reads = readsOfProcessTable({ cgroups: [], parents: [], },);
            /**
             What the hand-over's own unit comes to.
             */
            const unit = await runUnitOfAHandOver({
              cgroup: RUN_CGROUP,
              processFolder: '/fixture/proc',
              processNumber: SCOPE_PROCESS,
              reads,
            },);
            expect(unit,).toBe(RUN_UNIT,);
          },
        },),
        it({
          name: 'finds the run unit above the scope a command runs in',
          fn: async () => {
            /**
             The fixture process table: a scope whose parent shell is in the run's unit.
             */
            const reads = readsOfProcessTable({
              cgroups: [
                { pid: SCOPE_PROCESS, cgroup: SCOPE_CGROUP, },
                { pid: RUN_SHELL_PROCESS, cgroup: RUN_CGROUP, },
              ],
              parents: [
                { pid: SCOPE_PROCESS, parent: RUN_SHELL_PROCESS, },
                { pid: RUN_SHELL_PROCESS, parent: 1, },
              ],
            },);
            /**
             What the hand-over's owning unit comes to.
             */
            const unit = await runUnitOfAHandOver({
              cgroup: SCOPE_CGROUP,
              processFolder: '/fixture/proc',
              processNumber: SCOPE_PROCESS,
              reads,
            },);
            expect(unit,).toBe(RUN_UNIT,);
          },
        },),
        it({
          name: 'finds the run unit through more than one scope',
          fn: async () => {
            /**
             The middle scope's process number.
             */
            const middleProcess = 4_101;
            /**
             The fixture process table: a scope inside a scope whose parent shell is in the run's unit.
             */
            const reads = readsOfProcessTable({
              cgroups: [
                { pid: SCOPE_PROCESS, cgroup: SCOPE_CGROUP, },
                { pid: middleProcess, cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/inner.scope\n', },
                { pid: RUN_SHELL_PROCESS, cgroup: RUN_CGROUP, },
              ],
              parents: [
                { pid: SCOPE_PROCESS, parent: middleProcess, },
                { pid: middleProcess, parent: RUN_SHELL_PROCESS, },
                { pid: RUN_SHELL_PROCESS, parent: 1, },
              ],
            },);
            /**
             What the hand-over's owning unit comes to.
             */
            const unit = await runUnitOfAHandOver({
              cgroup: SCOPE_CGROUP,
              processFolder: '/fixture/proc',
              processNumber: SCOPE_PROCESS,
              reads,
            },);
            expect(unit,).toBe(RUN_UNIT,);
          },
        },),
        it({
          name: 'keeps its own scope unit when no ancestor runs in a run unit',
          fn: async () => {
            /**
             The fixture process table: a scope whose parent ran in a unit that is not a run unit.
             */
            const reads = readsOfProcessTable({
              cgroups: [
                { pid: SCOPE_PROCESS, cgroup: SCOPE_CGROUP, },
                { pid: RUN_SHELL_PROCESS, cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/session.service\n', },
              ],
              parents: [
                { pid: SCOPE_PROCESS, parent: RUN_SHELL_PROCESS, },
                { pid: RUN_SHELL_PROCESS, parent: 1, },
              ],
            },);
            /**
             What the hand-over's owning unit comes to.
             */
            const unit = await runUnitOfAHandOver({
              cgroup: SCOPE_CGROUP,
              processFolder: '/fixture/proc',
              processNumber: SCOPE_PROCESS,
              reads,
            },);
            expect(unit,).toBe(SCOPE_UNIT,);
          },
        },),
        it({
          name: 'keeps its own scope unit when a process record names a loop',
          fn: async () => {
            /**
             The other process of the loop.
             */
            const otherProcess = 4_103;
            /**
             The fixture process table: two processes that name each other as parent.
             */
            const reads = readsOfProcessTable({
              cgroups: [
                { pid: SCOPE_PROCESS, cgroup: SCOPE_CGROUP, },
                { pid: otherProcess, cgroup: '0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/other.scope\n', },
              ],
              parents: [
                { pid: SCOPE_PROCESS, parent: otherProcess, },
                { pid: otherProcess, parent: SCOPE_PROCESS, },
              ],
            },);
            /**
             What the hand-over's owning unit comes to.
             */
            const unit = await runUnitOfAHandOver({
              cgroup: SCOPE_CGROUP,
              processFolder: '/fixture/proc',
              processNumber: SCOPE_PROCESS,
              reads,
            },);
            expect(unit,).toBe(SCOPE_UNIT,);
          },
        },),
        it({
          name: 'keeps its own scope unit after the bound of ancestors it may read',
          fn: async () => {
            /**
             The process number the chain begins at.
             */
            const firstProcess = 20_000;
            /**
             How many processes the chain holds, more than the walk may read.
             */
            const chainLength = 300;
            /**
             The fixture process table: a long chain of scopes ending in no run unit.
             */
            const reads = readsOfProcessTable({
              cgroups: Array.from(
                { length: chainLength, },
                function processOf(_, index,) {
                  return {
                    pid: firstProcess + index,
                    cgroup: `0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/scope-${String(index,)}.scope\n`,
                  };
                },
              ),
              parents: Array.from(
                { length: chainLength, },
                function parentOf(_, index,) {
                  return {
                    pid: firstProcess + index,
                    parent: firstProcess + index + 1,
                  };
                },
              ),
            },);
            /**
             What the hand-over's owning unit comes to.
             */
            const unit = await runUnitOfAHandOver({
              cgroup: `0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/scope-0.scope\n`,
              processFolder: '/fixture/proc',
              processNumber: firstProcess,
              reads,
            },);
            expect(unit,).toBe('scope-0.scope',);
          },
        },),
      ],
    },),
  ],
},);
