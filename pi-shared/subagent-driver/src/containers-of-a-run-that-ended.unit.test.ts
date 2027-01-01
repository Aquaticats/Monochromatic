/**
 What the launcher removes when a run's unit has ended: the container list it asks podman for by the run's own label, the removal it
 asks for, and the lines it prints when podman lists none, lists some and removes them, or does not answer.

 The run command is the seam: this test hands it answers of its own and asserts the words it was asked, so no podman on this machine
 and no container is touched.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type CommandOutput,
  CONTAINER_CLEANUP_SECONDS,
  removeTheContainersOfARun,
  type RunCommand,
  sayWhatTheEndLeavesAfterTheWait,
  unitNameOfGiven,
} from '../dist/final/node/index.mjs';

/**
 The run name one cleanup test names.
 */
const RUN_NAME = 'copy-route';

/**
 The unit of that run, which its containers are labelled with and the launcher's cleanup queries.
 */
const RUN_UNIT = unitNameOfGiven({ name: RUN_NAME, },);

/**
 The bound every podman question of a cleanup is given, in milliseconds.
 */
const CLEANUP_MILLISECONDS = CONTAINER_CLEANUP_SECONDS * 1_000;

/**
 One podman question a test recorded.
 */
type AskedQuestion = {
  readonly command: string;
  readonly words: readonly string[];
  readonly timeoutMilliseconds?: number;
};

/**
 Records every question a run command is given and answers with what the test decides.

 @param answer - what the run command answers for a question

 @returns the run command and the questions it was asked

 @example
 ```ts
 const recorded = recordingRunCommand({ answer: () => ({ status: 0, stdout: '', stderr: '' }) });
 ```
 */
function recordingRunCommand({
  answer,
}: {
  readonly answer: (question: AskedQuestion) => { readonly status: number; readonly stdout: string; readonly stderr: string };
},): { readonly run: RunCommand; readonly asked: readonly AskedQuestion[] } {
  /**
   Every question the run command was asked.
   */
  const asked: AskedQuestion[] = [];
  /**
   The run command this test hands the cleanup.
   */
  async function run(question: Parameters<RunCommand>[0],): Promise<CommandOutput> {
    asked.push({
      command: question.command,
      words: [...question.words,],
      ...((question.timeoutMilliseconds === undefined) ? {} : { timeoutMilliseconds: question.timeoutMilliseconds }),
    },);
    return answer(question);
  }
  return { run, asked, };
}

await describe({
  name: '',
  children: [
    describe({
      name: removeTheContainersOfARun.name,
      children: [
        it({
          name: 'asks podman for the containers labelled with the run\'s own unit and removes every id it lists',
          fn: async () => {
            /**
             The questions and answers of this cleanup.
             */
            const recorded = recordingRunCommand({
              answer: function answer(question,) {
                return (question.words[0] === 'ps')
                  ? {
                    status: 0,
                    stdout: '\n id-one \n\nid-two\n',
                    stderr: '',
                  }
                  : {
                    status: 0,
                    stdout: '',
                    stderr: '',
                  };
              },
            },);
            /**
             Every line the cleanup reported.
             */
            const reported: string[] = [];
            /**
             How many containers the cleanup says it removed.
             */
            const removed = await removeTheContainersOfARun({
              unitName: RUN_UNIT,
              run: recorded.run,
              report: function report(line,) {
                reported.push(line,);
              },
            },);
            expect(recorded.asked,).toStrictEqual([
              {
                command: 'podman',
                words: [
                  'ps',
                  '--all',
                  '--quiet',
                  '--filter',
                  `label=pi-container-of=${RUN_UNIT}`,
                ],
                timeoutMilliseconds: CLEANUP_MILLISECONDS,
              },
              {
                command: 'podman',
                words: [
                  'rm',
                  '--force',
                  'id-one',
                  'id-two',
                ],
                timeoutMilliseconds: CLEANUP_MILLISECONDS,
              },
            ],);
            expect(removed,).toBe(2,);
            expect(reported,).toStrictEqual([
              'containers: removed 2 a run this left, named by the label pi-container-of',
            ],);
          },
        },),
        it({
          name: 'asks for no removal when podman lists no container of the run',
          fn: async () => {
            /**
             The questions and answers of this cleanup.
             */
            const recorded = recordingRunCommand({
              answer: function answer() {
                return {
                  status: 0,
                  stdout: '\n\n',
                  stderr: '',
                };
              },
            },);
            /**
             Every line the cleanup reported.
             */
            const reported: string[] = [];
            /**
             How many containers the cleanup says it removed.
             */
            const removed = await removeTheContainersOfARun({
              unitName: RUN_UNIT,
              run: recorded.run,
              report: function report(line,) {
                reported.push(line,);
              },
            },);
            expect(recorded.asked,).toHaveLength(1,);
            expect(removed,).toBe(0,);
            expect(reported,).toStrictEqual([],);
          },
        },),
        it({
          name: 'says nothing and removes nothing when podman does not answer the listing',
          fn: async () => {
            /**
             The questions and answers of this cleanup.
             */
            const recorded = recordingRunCommand({
              answer: function answer() {
                return {
                  status: 127,
                  stdout: '',
                  stderr: 'podman: command not found\n',
                };
              },
            },);
            /**
             Every line the cleanup reported.
             */
            const reported: string[] = [];
            /**
             How many containers the cleanup says it removed.
             */
            const removed = await removeTheContainersOfARun({
              unitName: RUN_UNIT,
              run: recorded.run,
              report: function report(line,) {
                reported.push(line,);
              },
            },);
            expect(recorded.asked,).toHaveLength(1,);
            expect(removed,).toBe(0,);
            expect(reported,).toStrictEqual([],);
          },
        },),
        it({
          name: 'reports podman\'s own answer when removing the containers fails',
          fn: async () => {
            /**
             The questions and answers of this cleanup.
             */
            const recorded = recordingRunCommand({
              answer: function answer(question,) {
                return (question.words[0] === 'ps')
                  ? {
                    status: 0,
                    stdout: 'id-one\n',
                    stderr: '',
                  }
                  : {
                    status: 125,
                    stdout: 'cannot remove id-one',
                    stderr: ': container is in use\n',
                  };
              },
            },);
            /**
             Every line the cleanup reported.
             */
            const reported: string[] = [];
            /**
             How many containers the cleanup says it removed.
             */
            const removed = await removeTheContainersOfARun({
              unitName: RUN_UNIT,
              run: recorded.run,
              report: function report(line,) {
                reported.push(line,);
              },
            },);
            expect(removed,).toBe(0,);
            expect(reported,).toStrictEqual([
              'containers: 1 of this run\'s are still there, and podman answered 125: cannot remove id-one: container is in use',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: sayWhatTheEndLeavesAfterTheWait.name,
      children: [
        it({
          name: 'queries the run\'s unit name built from the run\'s name when it removes what the run left',
          fn: async () => {
            /**
             The questions and answers of this cleanup.
             */
            const recorded = recordingRunCommand({
              answer: function answer() {
                return {
                  status: 0,
                  stdout: '',
                  stderr: '',
                };
              },
            },);
            /**
             Every line the cleanup reported as a problem.
             */
            const problems: string[] = [];
            await sayWhatTheEndLeavesAfterTheWait({
              runName: RUN_NAME,
              runFolder: '/runs/copy-route-1',
              worktree: '/repo/.claude/worktrees/pi-copy-route',
              branch: 'feat/copy-route',
              readOnlyInMain: true,
              unitStatus: 0,
              run: recorded.run,
              report: function ignore() {},
              reportProblem: function reportProblem(line,) {
                problems.push(line,);
              },
            },);
            expect(recorded.asked,).toHaveLength(1,);
            expect(recorded.asked[0]?.words,).toStrictEqual([
              'ps',
              '--all',
              '--quiet',
              '--filter',
              `label=pi-container-of=${RUN_UNIT}`,
            ],);
            expect(problems,).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
