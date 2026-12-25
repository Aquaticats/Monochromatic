/**
 The commit a run compares against when its range starts at no record: the daily run for its macOS and Windows checks,
 and a pull request or a merge group for every check.

 @module
 */

import { previousDailyRunOf, } from './ci-push-checks-previous-daily-run.ts';
import { requestBaseOf, } from './ci-push-checks-request-base.ts';
import type { RunKind, } from './ci-push-checks-decision.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 The commit one run compares against, and the line its log carries for it.

 @param runner - the program every read goes through

 @param kind - the kind of run

 @param head - the commit this run validates

 @param repository - the repository the API reads are addressed to

 @param workflowFile - reads the name of the workflow file whose daily runs are listed

 @param ownRunId - this run's own identifier

 @param namedBase - a request's base named for a replay or a test, or an empty string

 @param eventPath - the file the runner wrote the event payload to

 @returns the commit and the line, both empty for a run that compares with a record or reads everything

 @example
 ```ts
 await comparisonOf({ runner, kind: 'request', head, repository, workflowFile, ownRunId, namedBase: '', eventPath });
 ```
 */
export async function comparisonOf({
  runner,
  kind,
  head,
  repository,
  workflowFile,
  ownRunId,
  namedBase,
  eventPath,
}: {
  readonly runner: ProgramRunner;
  readonly kind: RunKind;
  readonly head: string;
  readonly repository: string;
  readonly workflowFile: () => string;
  readonly ownRunId: number;
  readonly namedBase: string;
  readonly eventPath: string;
},): Promise<{
  readonly commit: string;
  readonly detail: string;
}> {
  if (kind === 'schedule') {
    return await previousDailyRunOf({
      runner,
      repository,
      workflowFile: workflowFile(),
      headCommit: head,
      ownRunId,
    },);
  }
  if (kind === 'request') {
    return await requestBaseOf({
      runner,
      head,
      named: namedBase,
      eventPath,
    },);
  }
  return {
    commit: '',
    detail: '',
  };
}
