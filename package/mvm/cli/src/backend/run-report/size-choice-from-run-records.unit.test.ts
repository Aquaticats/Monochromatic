/**
 Unit tests for the pure size choice read from a job's run records: which size
 it takes when there is no history, one size, several sizes, a failed run, a
 neighbour already tried at no better cost, nearly equal costs, a memory kill,
 another currency and a broken or foreign record file.

 The records here are made up boundary inputs, not captures of any real run: each
 holds only the fields the choice reads.

 @module
 */

import {
  mkdir,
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
  MEMORY_AFTER_KILL_FACTOR,
  MINIMUM_CHOSEN_VCPUS,
  NEARLY_EQUAL_COST_SHARE,
  RUN_RECORD_VERSION,
  chooseSizeFromRunRecords,
  chooseSizeForJobFromRunRecords,
  jobKeyOf,
  readRunRecordsForJob,
  type ProviderSize,
  type RunRecord,
} from '../../../dist/final/node/index.mjs';

//region Fixtures

/**
 One job identity every made-up record in this file carries.
 */
const JOB = {
  command: 'true',
  packageFolder: '.',
  repository: 'https://example.invalid/owner/repo.git',
} as const;

/**
 Bytes in one gibibyte for the made-up memory peaks.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

/**
 A size a made-up provider offers, used where no catalogue matters.
 */
const OFFERED_TWO_SIZES: readonly ProviderSize[] = [
  { memoryGiB: 4, vcpus: 2, },
  { memoryGiB: 8, vcpus: 4, },
  { memoryGiB: 16, vcpus: 8, },
];

/**
 Builds one made-up record of this job at one size with the given facts.

 @param fields - numbers this boundary input states

 @returns a record shaped as the store writes it
 */
function madeUpRecord(fields: {
  readonly averageProcessors?: number;
  readonly commandSeconds?: number;
  readonly costAmount?: number;
  readonly costCurrency?: string;
  readonly highestProcessors?: number;
  readonly memoryGiB?: number;
  readonly memoryKills?: number;
  readonly peakMemoryBytes?: number;
  readonly setupSeconds?: number;
  readonly status?: number;
  readonly vcpus?: number;
} = {},): RunRecord {
  /**
   Memory the made-up machine has, in gibibytes.
   */
  const memoryGiB = fields.memoryGiB ?? ((fields.vcpus ?? 4) * 2);
  return {
    commandSeconds: fields.commandSeconds ?? 10,
    cost: {
      amount: fields.costAmount ?? 0.01,
      currency: fields.costCurrency ?? 'USD',
    },
    date: '2026-12-25T10:00:00.000Z',
    job: JOB,
    kind: 'virtual-machine',
    provider: 'beam',
    size: {
      memoryGiB,
      vcpus: fields.vcpus ?? 4,
    },
    setupSeconds: fields.setupSeconds ?? 20,
    status: fields.status ?? 0,
    usage: {
      averageProcessors: fields.averageProcessors ?? 1,
      commandSeconds: fields.commandSeconds ?? 10,
      cpuSeconds: 10,
      highestProcessors: fields.highestProcessors ?? 1,
      machineCreateSeconds: 5,
      memoryKills: fields.memoryKills ?? 0,
      peakMemoryBytes: fields.peakMemoryBytes ?? (BYTES_PER_GIBIBYTE / 2),
      setupSeconds: fields.setupSeconds ?? 20,
    },
    version: RUN_RECORD_VERSION,
  };
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: chooseSizeFromRunRecords.name,
      children: [
        it({
          name: 'returns the default floors and says there is no history when no record is usable',
          fn: async () => {
            /**
             Choice with no records.
             */
            const choice = chooseSizeFromRunRecords({ records: [], providerSizes: OFFERED_TWO_SIZES, },);
            expect(choice.vcpus,).toBe(4,);
            expect(choice.memoryGiB,).toBe(8,);
            expect(choice.reason,).toBe('no-history',);
            expect(choice.line,).toContain('no successful measured run',);
            expect(choice.line,).toContain('--vcpus and --memory',);
          },
        },),
        it({
          name: 'repeats the one size a job has run at when its processors were neither idle nor saturated',
          fn: async () => {
            /**
             Choice from one made-up record of four processors at half use.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({ averageProcessors: 2, highestProcessors: 3, vcpus: 4, },),],
            },);
            expect(choice.vcpus,).toBe(4,);
            expect(choice.reason,).toBe('cheapest-record',);
            expect(choice.line,).toContain('median cost 0.0100 USD over 1 run',);
            expect(choice.line,).toContain('pass --vcpus and --memory',);
          },
        },),
        it({
          name: 'takes the cheaper of two recorded sizes and its memory floor',
          fn: async () => {
            /**
             Choice where four processors cost more than two.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [
                madeUpRecord({ averageProcessors: 1.5, costAmount: 0.02, highestProcessors: 1.8, vcpus: 4, },),
                madeUpRecord({ averageProcessors: 1.2, costAmount: 0.01, highestProcessors: 1.8, vcpus: 2, },),
              ],
            },);
            expect(choice.vcpus,).toBe(2,);
            expect(choice.memoryGiB,).toBe(4,);
            expect(choice.reason,).toBe('cheapest-record',);
          },
        },),
        it({
          name: 'ignores a failed run when it picks the cheapest size',
          fn: async () => {
            /**
             Choice where the cheaper record failed and must not count.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [
                madeUpRecord({ averageProcessors: 1.5, costAmount: 0.001, highestProcessors: 1.8, status: 1, vcpus: 8, },),
                madeUpRecord({ averageProcessors: 2, costAmount: 0.02, highestProcessors: 3, vcpus: 4, },),
              ],
            },);
            expect(choice.vcpus,).toBe(4,);
            expect(choice.line,).toContain('over 1 run',);
          },
        },),
        it({
          name: 'tries half when the cheapest size was at most half busy at the highest',
          fn: async () => {
            /**
             Choice where four processors never passed half use.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({ averageProcessors: 0.4, highestProcessors: 2, vcpus: 4, },),],
            },);
            expect(choice.vcpus,).toBe(2,);
            expect(choice.reason,).toBe('smaller-neighbour',);
            expect(choice.line,).toContain('trying half',);
          },
        },),
        it({
          name: 'never goes below the chosen minimum when the cheapest size was two processors',
          fn: async () => {
            /**
             Choice where two idle processors cannot halve further.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({ averageProcessors: 0.2, highestProcessors: 0.5, vcpus: MINIMUM_CHOSEN_VCPUS, },),],
            },);
            expect(choice.vcpus,).toBe(MINIMUM_CHOSEN_VCPUS,);
            expect(choice.reason,).toBe('cheapest-record',);
          },
        },),
        it({
          name: 'does not try half again when the smaller neighbour was tried and cost more',
          fn: async () => {
            /**
             Choice where two processors cost more than an idle four.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [
                madeUpRecord({ averageProcessors: 0.3, costAmount: 0.01, highestProcessors: 1, vcpus: 4, },),
                madeUpRecord({ averageProcessors: 0.3, costAmount: 0.05, highestProcessors: 1, vcpus: 2, },),
              ],
            },);
            expect(choice.vcpus,).toBe(4,);
            expect(choice.reason,).toBe('cheapest-record',);
          },
        },),
        it({
          name: 'tries double when the cheapest size kept nearly all its processors busy on average, never above the provider maximum',
          fn: async () => {
            /**
             Choice where four saturated processors double to eight.
             */
            const doubled = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({ averageProcessors: 3.9, highestProcessors: 4, vcpus: 4, },),],
            },);
            expect(doubled.vcpus,).toBe(8,);
            expect(doubled.reason,).toBe('larger-neighbour',);
            expect(doubled.line,).toContain('trying double',);
            /**
             Choice where eight is already the largest the provider lists.
             */
            const capped = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({ averageProcessors: 7.9, highestProcessors: 8, vcpus: 8, },),],
            },);
            expect(capped.vcpus,).toBe(8,);
            expect(capped.reason,).toBe('cheapest-record',);
          },
        },),
        it({
          name: 'does not try double again when the larger neighbour was tried and cost more',
          fn: async () => {
            /**
             Choice where eight processors cost more than a saturated four.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [
                madeUpRecord({ averageProcessors: 3.9, costAmount: 0.01, highestProcessors: 4, vcpus: 4, },),
                madeUpRecord({ averageProcessors: 3.9, costAmount: 0.04, highestProcessors: 4, vcpus: 8, },),
              ],
            },);
            expect(choice.vcpus,).toBe(4,);
            expect(choice.reason,).toBe('cheapest-record',);
          },
        },),
        it({
          name: 'takes the faster of two sizes whose costs are nearly equal',
          fn: async () => {
            /**
             Choice where the dearer size saved time within the near-cost share.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [
                madeUpRecord({ averageProcessors: 2, commandSeconds: 60, costAmount: 0.01, highestProcessors: 2.5, setupSeconds: 20, vcpus: 4, },),
                madeUpRecord({
                  averageProcessors: 1,
                  commandSeconds: 10,
                  costAmount: 0.01 * (1 + (NEARLY_EQUAL_COST_SHARE / 2)),
                  highestProcessors: 1.5,
                  setupSeconds: 20,
                  vcpus: 2,
                },),
              ],
            },);
            expect(choice.vcpus,).toBe(2,);
            expect(choice.reason,).toBe('cheapest-record',);
          },
        },),
        it({
          name: 'raises memory above the highest measured peak with headroom',
          fn: async () => {
            /**
             Peak seven gibibytes on an eight-gibibyte machine, so headroom asks for nine.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({
                memoryGiB: 8,
                peakMemoryBytes: 7 * BYTES_PER_GIBIBYTE,
                vcpus: 4,
              },),],
            },);
            expect(choice.memoryGiB,).toBe(9,);
            expect(choice.line,).toContain('memory raised',);
            expect(choice.line,).toContain('highest measured peak',);
          },
        },),
        it({
          name: 'raises memory above the machine that lost a process to the memory killer',
          fn: async () => {
            /**
             A run that lost a process at eight gibibytes, and still ended well.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({
                memoryGiB: 8,
                memoryKills: 1,
                peakMemoryBytes: 6 * BYTES_PER_GIBIBYTE,
                vcpus: 4,
              },),],
            },);
            expect(choice.memoryGiB,).toBe(8 * MEMORY_AFTER_KILL_FACTOR,);
            expect(choice.line,).toContain('memory killer',);
          },
        },),
        it({
          name: 'asks for more memory after a run that failed for want of it',
          fn: async () => {
            /**
             The run that ran out of memory, which ends as a failure.
             */
            const failed = madeUpRecord({
              memoryGiB: 8,
              memoryKills: 1,
              peakMemoryBytes: 8 * BYTES_PER_GIBIBYTE,
              status: 137,
              vcpus: 4,
            },);
            /**
             Choice when no run of the job ever went well.
             */
            const alone = chooseSizeFromRunRecords({ records: [failed,], },);
            expect(alone.reason,).toBe('no-history',);
            expect(alone.memoryGiB,).toBe(8 * MEMORY_AFTER_KILL_FACTOR,);
            expect(alone.line,).toContain('memory killer',);
            /**
             Choice when an earlier run went well on the same size.
             */
            const besideASuccess = chooseSizeFromRunRecords({
              records: [
                failed,
                madeUpRecord({
                  averageProcessors: 2,
                  highestProcessors: 3,
                  memoryGiB: 8,
                  vcpus: 4,
                },),
              ],
            },);
            expect(besideASuccess.vcpus,).toBe(4,);
            expect(besideASuccess.memoryGiB,).toBe(8 * MEMORY_AFTER_KILL_FACTOR,);
          },
        },),
        it({
          name: 'ignores records priced in another currency',
          fn: async () => {
            /**
             Choice where the only cheaper record is in CAD.
             */
            const choice = chooseSizeFromRunRecords({
              currency: 'USD',
              providerSizes: OFFERED_TWO_SIZES,
              records: [
                madeUpRecord({ averageProcessors: 1.5, costAmount: 0.001, costCurrency: 'CAD', highestProcessors: 1.5, vcpus: 8, },),
                madeUpRecord({ averageProcessors: 2, costAmount: 0.02, costCurrency: 'USD', highestProcessors: 3, vcpus: 4, },),
              ],
            },);
            expect(choice.vcpus,).toBe(4,);
            expect(choice.line,).toContain('USD',);
            /**
             Choice where no record is in the asked currency at all.
             */
            const none = chooseSizeFromRunRecords({
              currency: 'EUR',
              providerSizes: OFFERED_TWO_SIZES,
              records: [madeUpRecord({ costCurrency: 'USD', vcpus: 4, },),],
            },);
            expect(none.reason,).toBe('no-history',);
            expect(none.vcpus,).toBe(4,);
          },
        },),
        it({
          name: 'maps a wanted count onto the provider list when the list has no exact match',
          fn: async () => {
            /**
             Choice where the provider offers only six and twelve processors.
             */
            const choice = chooseSizeFromRunRecords({
              providerSizes: [
                { memoryGiB: 12, vcpus: 6, },
                { memoryGiB: 24, vcpus: 12, },
              ],
              records: [madeUpRecord({ averageProcessors: 5.5, highestProcessors: 6, vcpus: 6, },),],
            },);
            expect(choice.vcpus,).toBe(12,);
            expect(choice.reason,).toBe('larger-neighbour',);
          },
        },),
      ],
    },),
    describe({
      name: readRunRecordsForJob.name,
      children: [
        it({
          name: 'treats a missing file, a broken file and a foreign record as no history',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-size-choice-records-',),);
            /**
             Folder the record file would stand in.
             */
            const dir = join(folder.path, 'run-records',);
            await mkdir(dir, { recursive: true, },);
            /**
             Key this job's file is named by.
             */
            const key = jobKeyOf(JOB,);
            expect(await readRunRecordsForJob({ dir, job: JOB, },),).toEqual([],);
            await writeFile(join(dir, `${key}.json`,), '{not json',);
            expect(await readRunRecordsForJob({ dir, job: JOB, },),).toEqual([],);
            await writeFile(
              join(dir, `${key}.json`,),
              JSON.stringify({
                job: { command: 'other', packageFolder: '.', repository: 'other', },
                records: [madeUpRecord({ vcpus: 8, },),],
                version: RUN_RECORD_VERSION,
              },),
            );
            expect(await readRunRecordsForJob({ dir, job: JOB, },),).toEqual([],);
            /**
             Choice from the broken and foreign history the folder holds.
             */
            const choice = await chooseSizeForJobFromRunRecords({
              job: JOB,
              providerSizesOf: async () => OFFERED_TWO_SIZES,
            },);
            expect(choice.reason,).toBe('no-history',);
            expect(choice.vcpus,).toBe(4,);
          },
        },),
        it({
          name: 'reads the job\'s own records and asks the provider sizes only when a usable record exists',
          fn: async () => {
            await using folder = await mkdtempDisposable(join(scratchRoot(), 'mvm-size-choice-records-own-',),);
            /**
             Folder the record file stands in.
             */
            const dir = join(folder.path, 'run-records',);
            await mkdir(dir, { recursive: true, },);
            await writeFile(
              join(dir, `${jobKeyOf(JOB,)}.json`,),
              JSON.stringify({
                job: JOB,
                records: [madeUpRecord({ averageProcessors: 0.3, highestProcessors: 1, vcpus: 4, },),],
                version: RUN_RECORD_VERSION,
              },),
            );
            /**
             Count of provider-size reads this case asked for.
             */
            let asked = 0;
            /**
             Environment before the case moved the records folder.
             */
            const previous = process.env.MVM_RUN_RECORDS_DIR;
            process.env.MVM_RUN_RECORDS_DIR = dir;
            /**
             Restores the records folder environment when the case ends.
             */
            await using _restore = {
              [Symbol.dispose](): void {
                if (previous === undefined)
                  delete process.env.MVM_RUN_RECORDS_DIR;
                else
                  process.env.MVM_RUN_RECORDS_DIR = previous;
              },
            };
            /**
             Choice with no job named, which must ask nothing.
             */
            const noJob = await chooseSizeForJobFromRunRecords({
              providerSizesOf: async function sizes() {
                asked += 1;
                return OFFERED_TWO_SIZES;
              },
            },);
            expect(noJob.reason,).toBe('no-history',);
            expect(asked,).toBe(0,);
            /**
             Choice of this job from its own record.
             */
            const choice = await chooseSizeForJobFromRunRecords({
              providerSizesOf: async function sizes() {
                asked += 1;
                return OFFERED_TWO_SIZES;
              },
              job: JOB,
            },);
            expect(choice.vcpus,).toBe(2,);
            expect(choice.reason,).toBe('smaller-neighbour',);
            expect(asked,).toBe(1,);
          },
        },),
      ],
    },),
  ],
},);
