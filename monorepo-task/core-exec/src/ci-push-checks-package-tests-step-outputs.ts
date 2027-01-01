/**
 What the package tests step appends to its outputs: the state token its record step carries, and the commands that run
 again what failed, which the job's last step prints beside the check's name.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { PackageTestOutcome, } from './ci-push-checks-package-tests-one-package.ts';
import { encodePackageRecordState, } from './ci-push-checks-per-package-record-state.ts';
import { commandLineOfTask, } from './ci-push-checks-task-list-logic.ts';

/**
 The output lines of one leg's run. Each name is written once, because a second line of a name replaces the first.

 @param outcomes - what became of each package of the leg

 @param shardToken - the token naming this leg's part of the matrix, or an empty string when the matrix has one leg

 @returns the `record-state` line, and the `repeat` line when some task failed

 @example
 ```ts
 packageTestsOutputLinesOf({ outcomes: [], shardToken: '' }); // ['record-state=state=0']
 ```
 */
export function packageTestsOutputLinesOf({
  outcomes,
  shardToken,
}: {
  readonly outcomes: readonly PackageTestOutcome[];
  readonly shardToken: string;
},): readonly string[] {
  /**
   The packages the next push must look at again.
   */
  const red = outcomes.filter(function isRed(outcome: PackageTestOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },)
    .map(function folderOfOutcome(outcome: PackageTestOutcome,): string {
      return outcome.folder;
    },);
  /**
   The commands that run again each task that failed, each once.
   */
  const again = [
    ...new Set(outcomes.flatMap(function commandsOfOutcome(outcome: PackageTestOutcome,): readonly string[] {
      return [
        ...outcome.redTasks
          .map(function commandOfTask(task: string,): string {
            // A task with forwarded words, such as the browser tests' files, is written with them after a space.
            return commandLineOfTask({ words: task.split(' ',), },);
          },),
        ...(outcome.redCommands ?? []),
      ];
    },),),
  ];
  return [
    `record-state=${encodePackageRecordState(red,)}${shardToken === '' ? '' : ` ${shardToken}`}`,
    ...(again.length > 0 ? [`repeat=${JSON.stringify(again,)}`,] : []),
  ];
}
