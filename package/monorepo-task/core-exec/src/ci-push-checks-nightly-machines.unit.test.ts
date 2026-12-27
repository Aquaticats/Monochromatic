/**
 The nightly machine bound: the unit test reads the workflow's job concurrency slots and the plan's matrix answers, counts
 the single-machine jobs too, and turns red for a job that would hold more than the named bound of GitHub's machines.

 @module
 */

import { readFileSync, } from 'node:fs';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { parse, } from 'yaml';

import {
  CHECK_CATALOGUE,
  NIGHTLY_GITHUB_MACHINES,
  NIGHTLY_MACHINES_OUTSIDE_SLOTS,
  NIGHTLY_SLOTS,
  nightlySlotCountOf,
  outputLinesOf,
  planOf,
  slottedMatrixOf,
  type ChangedPaths,
  type CheckDecision,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The workflow and the plan

/**
 The workflow whose jobs the bound holds.
 */
const WORKFLOW_PATH = fileURLToPath(new URL('../../../../.github/workflows/push-checks.yml', import.meta.url,),);

/**
 One workflow job as the YAML parser reads it.
 */
type WorkflowJob = {
  readonly concurrency?: {
    readonly group?: string;
    readonly 'cancel-in-progress'?: boolean;
    readonly queue?: string;
  };
  readonly if?: string;
  readonly uses?: string;
};

/**
 Every job of the workflow, by its id.
 */
const JOBS: Readonly<Record<string, WorkflowJob>> = (parse(readFileSync(WORKFLOW_PATH, 'utf8',),) as {
  readonly jobs: Readonly<Record<string, WorkflowJob>>;
}).jobs;

/**
 Whether a job runs in a whole nightly or manual run: not the push-only publish starters and not a called workflow that
 has no runner of its own.
 */
function isNightlyRunnerJob({ job, }: { readonly job: WorkflowJob; },): boolean {
  if (job.uses !== undefined) return false;
  return !(job.if ?? '').includes(`github.event_name == 'push'`,);
}

/**
 The number in one single-machine job's nightly concurrency group.

 @param job - the job to read

 @returns the slot number

 @throws {@link Error} When the group names no slot number
 */
function singleSlotOf({ job, }: { readonly job: WorkflowJob; },): number {
  /**
   The group text.
   */
  const group = job.concurrency?.group ?? '';
  /**
   Where the slot number starts after the run identifier argument.
   */
  const marker = 'github.run_id, ';
  const at = group.indexOf(marker,);
  if (at === (-1)) throw new Error(`job concurrency group names no single slot: ${group}`,);
  /**
   The text after the marker.
   */
  const rest = group.slice(at + marker.length,);
  /**
   Where the parentheses closing the format call starts.
   */
  const end = rest.indexOf('))',);
  if (end <= 0) throw new Error(`job concurrency group names no single slot: ${group}`,);
  return Number(rest.slice(0, end,),);
}

/**
 A whole-tree run's plan answers with every sharded matrix leg selected, so the bound is counted over every job a whole
 run can start, and with the desktop player's Windows tests running or not.

 @param desktopRuns - whether the desktop player's Windows tests run

 @returns the plan answers
 */
async function wholeTreeDecisions({ desktopRuns, }: { readonly desktopRuns: boolean; },): Promise<readonly CheckDecision[]> {
  /**
   What the plan answers for a whole manual run with empty selections.
   */
  const decisions = await planOf({
    kind: 'dispatch',
    headCommit: 'a'.repeat(40,),
    baseCommit: '',
    dayStart: '',
    checks: CHECK_CATALOGUE,
    graph: {
      folderOfName: new Map(),
      declares: new Map(),
    },
    cargoFolders: new Set<string>(),
    recordOf: function absent() {
      return { kind: 'absent', } as const;
    },
    changedPathsFrom: async function wholeTree(start: string,): Promise<ChangedPaths> {
      return {
        start,
        paths: new Set<string>(),
      };
    },
  },);
  return decisions.map(function selected(decision: CheckDecision,): CheckDecision {
    if (decision.id === 'music-player-desktop-tests') return { ...decision, run: desktopRuns, };
    return decision.matrix === undefined ? decision : { ...decision, run: true, };
  },);
}

//endregion The workflow and the plan

await describe({
  name: '',
  children: [
    describe({
      name: 'the nightly machine bound',
      children: [
        it({
          name: 'names the bound of twelve GitHub machines, leaving the eight others free, and gives the called Windows desktop job its own place outside the slots',
          fn: async () => {
            expect(NIGHTLY_GITHUB_MACHINES,).toBe(NIGHTLY_SLOTS + NIGHTLY_MACHINES_OUTSIDE_SLOTS,);
            expect(NIGHTLY_MACHINES_OUTSIDE_SLOTS,).toBe(1,);
          },
        },),
        it({
          name: 'puts every job that can run at night into a numbered slot below the shared slot count, with queue max, and counts the single-machine jobs as well as every matrix leg',
          fn: async () => {
            /**
             The slot numbers of every single-machine job that can run at night.
             */
            const singleSlots = new Set<number>();
            for (const [id, job,] of Object.entries(JOBS,)) {
              if (!isNightlyRunnerJob({ job, },)) continue;
              expect(job.concurrency, `${id} has no concurrency block`,).toBeDefined();
              expect(job.concurrency?.['cancel-in-progress'], `${id} cancels a running job`,).toBe(false,);
              expect(job.concurrency?.queue, `${id} does not queue all pending jobs`,).toBe('max',);
              /**
               The job's concurrency group.
               */
              const group = job.concurrency?.group ?? '';
              expect(group, `${id} carries no nightly slot group`,).toContain(`github.event_name == 'schedule' || github.event_name == 'workflow_dispatch'`,);
              if (group.includes('matrix.slot',)) continue;
              /**
               The literal slot this single-machine job holds.
               */
              const slot = singleSlotOf({ job, },);
              expect(slot, `${id} holds slot ${String(slot,)}`).toBeGreaterThanOrEqual(0,);
              expect(slot, `${id} holds slot ${String(slot,)}`).toBeLessThan(NIGHTLY_SLOTS,);
              singleSlots.add(slot,);
            }
            for (const desktopRuns of [true, false,]) {
              /**
               The run's plan answers.
               */
              const decisions = await wholeTreeDecisions({ desktopRuns, },);
              /**
               How many slots this run's jobs share.
               */
              const slotCount = nightlySlotCountOf({ decisions, },);
              expect(slotCount,).toBe(desktopRuns ? NIGHTLY_SLOTS : NIGHTLY_GITHUB_MACHINES,);
              /**
               The plan's output lines with each matrix leg's slot.
               */
              const lines = outputLinesOf({
                event: 'workflow_dispatch',
                headCommit: 'a'.repeat(40,),
                decisions,
                recordsDetail: 'none',
              },);
              /**
               Every slot a job of this whole run holds.
               */
              const busySlots = new Set<number>(singleSlots,);
              for (const decision of decisions) {
                if (!decision.run) continue;
                if (decision.matrix === undefined) continue;
                /**
                 The plan's matrix line for this check.
                 */
                const line = lines.find(function isMatrix(candidate: string,): boolean {
                  return candidate.startsWith(`check-${decision.id}-matrix=`,);
                },);
                expect(line, `${decision.id} has no matrix line`,).toBeDefined();
                /**
                 The legs the line holds.
                 */
                const legs: unknown = JSON.parse((line ?? '').slice(`check-${decision.id}-matrix=`.length,),);
                expect(Array.isArray(legs,), `${decision.id} matrix is not an array`,).toBe(true,);
                for (const leg of legs as readonly Record<string, unknown>[]) {
                  /**
                   The slot number of this leg.
                   */
                  const slot = leg.slot;
                  expect(typeof slot, `${decision.id} leg has no numeric slot`,).toBe('number',);
                  expect(slot as number, `${decision.id} leg slot is outside the slots`,).toBeGreaterThanOrEqual(0,);
                  expect(slot as number, `${decision.id} leg slot is outside the slots`,).toBeLessThan(slotCount,);
                  busySlots.add(slot as number,);
                }
              }
              /**
               The greatest number of GitHub machines this whole run can hold at once.
               */
              const greatest = busySlots.size + (desktopRuns ? NIGHTLY_MACHINES_OUTSIDE_SLOTS : 0);
              expect(greatest, `the whole run holds ${String(greatest,)} machines`).toBeLessThanOrEqual(NIGHTLY_GITHUB_MACHINES,);
              expect(greatest, `the whole run holds ${String(greatest,)} machines`).toBe(NIGHTLY_GITHUB_MACHINES,);
            }
          },
        },),
        it({
          name: 'gives each matrix leg the next slot modulo the run slot count and refuses a matrix that is not a JSON array of objects',
          fn: async () => {
            expect(slottedMatrixOf({
              matrix: '[{"shard":1,"shards":1}]',
              firstSlot: NIGHTLY_SLOTS - 1,
              slotCount: NIGHTLY_SLOTS,
            },),).toStrictEqual({
              matrix: `[{"shard":1,"shards":1,"slot":${String(NIGHTLY_SLOTS - 1,)}}]`,
              nextSlot: NIGHTLY_SLOTS,
            },);
            expect(slottedMatrixOf({
              matrix: '[{"shard":1,"shards":1},{"shard":2,"shards":2}]',
              firstSlot: NIGHTLY_SLOTS - 1,
              slotCount: NIGHTLY_SLOTS,
            },),).toStrictEqual({
              matrix: `[{"shard":1,"shards":1,"slot":${String(NIGHTLY_SLOTS - 1,)}},{"shard":2,"shards":2,"slot":0}]`,
              nextSlot: NIGHTLY_SLOTS + 1,
            },);
            expect(function notAnArray() {
              slottedMatrixOf({
                matrix: '{}',
                firstSlot: 0,
                slotCount: NIGHTLY_SLOTS,
              },);
            },).toThrow('a matrix must be a JSON array',);
            expect(function notAnObject() {
              slottedMatrixOf({
                matrix: '[1]',
                firstSlot: 0,
                slotCount: NIGHTLY_SLOTS,
              },);
            },).toThrow('a matrix leg must be a JSON object',);
          },
        },),
      ],
    },),
  ],
},);
