/**
 The two datasets a reading is taken on: the folders the probe is given, and what `findmnt` answers for each one at run time.

 Every answer here is the test's own, so nothing reads this machine's mount table: the stand-in is handed over as the command runner
 and answers with a capture of the shape `findmnt --json` prints.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type CommandOutput,
  type DatasetAsFound,
  DatasetUnreadableError,
  HOME_DATASET_NAME,
  PROBE_FILE_STEM,
  SNAPSHOT_FREE_DATASET_NAME,
  datasetsAsFoundAtRunTime,
  datasetsLineOf,
  datasetsOfTheReading,
} from '../dist/final/node/index.mjs';

/**
 What `findmnt --json` printed for the snapshot-free dataset on this machine, captured on 2026-12-07
 (`keep/findmnt-of-the-snapshot-free-dataset-2026-12-07.json` of the round that wrote this test): the shape every answer here
 stands for. The captured mount point is written as `~`, so no committed line holds a path under this account's home folder.
 */
const REAL_FINDMNT_ANSWER: string = '{\n   "filesystems": [\n      {\n'
  + '         "target": "~/.cargo/build",\n'
  + '         "source": "zpcachyos/nosnap/cargo-build",\n'
  + '         "fstype": "zfs"\n'
  + '      }\n   ]\n}';

/**
 One answer the stand-in gives, and the words it was asked with.
 */
type Asked = {
  readonly command: string;
  readonly words: readonly string[];
};

/**
 Builds a command runner that answers every question with one answer, and records what it was asked.

 @param answer - what every question is answered with

 @returns the runner, and the questions it was asked

 @example
 ```ts
 const [run, asked] = recordingRunner({ status: 0, stdout: REAL_FINDMNT_ANSWER, stderr: '' });
 ```
 */
function recordingRunner(answer: CommandOutput,): readonly [
  (request: { readonly command: string; readonly words: readonly string[] }) => Promise<CommandOutput>,
  Asked[],
] {
  /**
   The questions asked so far.
   */
  const asked: Asked[] = [];
  return [
    async function answerEveryQuestion(request,) {
      asked.push({
        command: request.command,
        words: request.words,
      },);
      return await Promise.resolve(answer,);
    },
    asked,
  ];
}

//region The folders

await describe({
  name: '',
  children: [
    describe({
      name: datasetsOfTheReading.name,
      children: [
        it({
          name: `names the home dataset ${HOME_DATASET_NAME} on the folder the caller gave`,
          fn: async () => {
            /**
             The two datasets a hold named that folder for.
             */
            const datasets = datasetsOfTheReading({
              homeFolder: '/fixture/homedir/temp/agent/a-probe',
              homeDirectory: '/fixture/homedir',
            },);
            expect(datasets[0],).toStrictEqual({
              name: HOME_DATASET_NAME,
              folder: '/fixture/homedir/temp/agent/a-probe',
            },);
          },
        },),
        it({
          name: `names the snapshot-free dataset ${SNAPSHOT_FREE_DATASET_NAME} under the home folder's cargo build folder`,
          fn: async () => {
            /**
             The two datasets a hold named that folder for.
             */
            const datasets = datasetsOfTheReading({
              homeFolder: '/fixture/homedir/temp/agent/a-probe',
              homeDirectory: '/fixture/homedir',
            },);
            expect(datasets[1],).toStrictEqual({
              name: SNAPSHOT_FREE_DATASET_NAME,
              folder: '/fixture/homedir/.cargo/build',
            },);
          },
        },),
        it({
          name: 'names the file stem the page records for the snapshot-free dataset',
          fn: async () => {
            expect(PROBE_FILE_STEM,).toBe('disk-ceiling-probe-file',);
          },
        },),
        it({
          name: `hangs the snapshot-free dataset under this account's home when no home is given`,
          fn: async () => {
            /**
             The two datasets, with the home folder the command runs under.
             */
            const datasets = datasetsOfTheReading({ homeFolder: '/a/probe', },);
            // oxlint-disable-next-line no-restricted-syntax/no-regex -- the folder's tail is a fixed two-segment path, and the input is one path this module built
            expect(datasets[1]?.folder,).toMatch(/\/\.cargo\/build$/u,);
          },
        },),
      ],
    },),
    describe({
      name: datasetsAsFoundAtRunTime.name,
      children: [
        it({
          name: 'reads the dataset and the filesystem type out of what findmnt printed',
          fn: async () => {
            /**
             The runner, and the questions it was asked.
             */
            const [run, asked,] = recordingRunner({
              status: 0,
              stdout: REAL_FINDMNT_ANSWER,
              stderr: '',
            },);
            /**
             The datasets as the machine answered them.
             */
            const found = await datasetsAsFoundAtRunTime({
              datasets: [{ name: SNAPSHOT_FREE_DATASET_NAME, folder: '/fixture/homedir/.cargo/build', },],
              run,
            },);
            expect(found,).toStrictEqual([
              {
                name: SNAPSHOT_FREE_DATASET_NAME,
                folder: '/fixture/homedir/.cargo/build',
                source: 'zpcachyos/nosnap/cargo-build',
                fileSystemType: 'zfs',
              },
            ],);
            expect(asked,).toStrictEqual([
              {
                command: 'findmnt',
                words: [
                  '--target',
                  '/fixture/homedir/.cargo/build',
                  '--output',
                  'TARGET,SOURCE,FSTYPE',
                  '--json',
                ],
              },
            ],);
          },
        },),
        it({
          name: 'asks about every dataset it is given, in the order it was given them',
          fn: async () => {
            /**
             The runner, and the questions it was asked.
             */
            const [run, asked,] = recordingRunner({
              status: 0,
              stdout: REAL_FINDMNT_ANSWER,
              stderr: '',
            },);
            await datasetsAsFoundAtRunTime({
              datasets: [
                { name: HOME_DATASET_NAME, folder: '/a/probe', },
                { name: SNAPSHOT_FREE_DATASET_NAME, folder: '/b/probe', },
              ],
              run,
            },);
            expect(asked.map(function folderOf(question,) {
              return question.words[1];
            },),).toStrictEqual(['/a/probe', '/b/probe',],);
          },
        },),
        it({
          name: 'refuses a folder findmnt fails to answer for',
          fn: async () => {
            /**
             The runner that fails every question.
             */
            const [run,] = recordingRunner({
              status: 1,
              stdout: '',
              stderr: 'findmnt: permission denied\n',
            },);
            /**
             What was caught, which must be the refusal.
             */
            let caught: unknown;
            try {
              await datasetsAsFoundAtRunTime({
                datasets: [{ name: HOME_DATASET_NAME, folder: '/a/probe', },],
                run,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(DatasetUnreadableError,);
            expect((caught as Error).message,).toContain('findmnt: permission denied',);
          },
        },),
        it({
          name: 'refuses an answer that is no JSON',
          fn: async () => {
            /**
             The runner whose answer is no JSON.
             */
            const [run,] = recordingRunner({
              status: 0,
              stdout: 'not json',
              stderr: '',
            },);
            /**
             What was caught, which must name the folder.
             */
            let caught: unknown;
            try {
              await datasetsAsFoundAtRunTime({
                datasets: [{ name: HOME_DATASET_NAME, folder: '/a/probe', },],
                run,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(DatasetUnreadableError,);
            expect((caught as Error).message,).toContain('/a/probe',);
          },
        },),
        it({
          name: 'refuses an answer that names no filesystem',
          fn: async () => {
            /**
             The runner whose answer names an empty list.
             */
            const [run,] = recordingRunner({
              status: 0,
              stdout: '{"filesystems":[]}',
              stderr: '',
            },);
            /**
             What was caught, which must name the folder.
             */
            let caught: unknown;
            try {
              await datasetsAsFoundAtRunTime({
                datasets: [{ name: HOME_DATASET_NAME, folder: '/a/probe', },],
                run,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(DatasetUnreadableError,);
            expect((caught as Error).message,).toContain('named no filesystem behind /a/probe',);
          },
        },),
        it({
          name: 'refuses an answer whose filesystem holds no source and no type',
          fn: async () => {
            /**
             The runner whose answer holds a target alone.
             */
            const [run,] = recordingRunner({
              status: 0,
              stdout: '{"filesystems":[{"target":"/a"}]}',
              stderr: '',
            },);
            /**
             What was caught, which must say no dataset was named.
             */
            let caught: unknown;
            try {
              await datasetsAsFoundAtRunTime({
                datasets: [{ name: HOME_DATASET_NAME, folder: '/a/probe', },],
                run,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(DatasetUnreadableError,);
            expect((caught as Error).message,).toContain('no dataset and no filesystem type',);
          },
        },),
      ],
    },),
    describe({
      name: datasetsLineOf.name,
      children: [
        it({
          name: 'names each dataset, its folder and the dataset findmnt named behind it',
          fn: async () => {
            /**
             The two datasets as a hold found them.
             */
            const found: readonly DatasetAsFound[] = [
              {
                name: HOME_DATASET_NAME,
                folder: '/a/probe',
                source: 'zpcachyos/ROOT/cos/home',
                fileSystemType: 'zfs',
              },
              {
                name: SNAPSHOT_FREE_DATASET_NAME,
                folder: '/fixture/homedir/.cargo/build',
                source: 'zpcachyos/nosnap/cargo-build',
                fileSystemType: 'zfs',
              },
            ];
            expect(datasetsLineOf(found,),).toBe(
              'the reading is taken on home (/a/probe, zpcachyos/ROOT/cos/home, zfs) '
                + 'and cargo-build (/fixture/homedir/.cargo/build, zpcachyos/nosnap/cargo-build, zfs)',
            );
          },
        },),
      ],
    },),
  ],
},);
