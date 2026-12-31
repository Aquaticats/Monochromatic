/**
 The kind of run one event and one ref name.

 @module
 */

import type { RunKind, } from './ci-push-checks-decision.ts';
import type { WorkflowEventName, } from './ci-push-checks-types.ts';

/**
 The ref a push to `main` names.

 Only this ref writes a record: a pull-request head can sit in `main`'s ancestry after a merge while having been validated
 for its own diff alone (the watermark decision's own reading of the same hazard).
 */
export const MAIN_BRANCH_REF = 'refs/heads/main';

/**
 The kind of run one event and one ref name.

 @param event - the event that started the run

 @param ref - the ref the run was started for

 @returns the kind of run the check chooser decides in

 @example
 ```ts
 runKindOf({ event: 'push', ref: 'refs/heads/main' }); // 'push-main'
 ```
 */
export function runKindOf({
  event,
  ref,
}: {
  readonly event: WorkflowEventName;
  readonly ref: string;
},): RunKind {
  if (event === 'push') return ref === MAIN_BRANCH_REF ? 'push-main' : 'push-other';
  if ((event === 'pull_request') || (event === 'merge_group')) return 'request';
  if (event === 'schedule') return 'schedule';
  return 'dispatch';
}
