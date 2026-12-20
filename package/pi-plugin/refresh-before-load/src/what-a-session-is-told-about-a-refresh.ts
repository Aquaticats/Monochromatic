/**
 Turns the refresh's answer into the one line a session is shown, or silence when nothing was rebuilt.

 @module
 */

import type {
  RefreshBeforeLoad,
} from './refreshing-the-pi-plugins-before-pi-loads-them.ts';

//region Types

/**
 What a session is shown, or that it is shown nothing, which is the usual case: a session whose built files were current has nothing
 to hear about.

 A refusal or a failed refresh is logged before Pi continues loading plugins, not shown in the session, because Pi has no session
 context yet when its factory runs and the start goes on with the builds that are there.
 */
export type WhatASessionIsTold =
  | {
    /**
     Nothing was rebuilt, so there is no line to show.
     */
    readonly kind: 'nothing';
  }
    | {
    /**
     The refresh's own line naming what it rebuilt, which says this start loads the rebuilt files.
     */
      readonly message: string;

    /**
     A built file changed, so the line is shown to the session.
     */
      readonly kind: 'rebuilt';
    };

//endregion Types

//region The line a session is shown

/**
 Says whether the refresh rebuilt a built file and which line the session is shown for it.

 A session whose built files were already current is silent: the refresh prints nothing when it is asked to be quiet and has nothing to
 do, so an empty answer is the usual case and must not make a session noisy. A refusal is logged by the caller and is not shown here.

 @param outcome - what the refresh answered

 @returns the message and its kind, or that there is nothing to show

 @example
 ```ts
 const told = whatTheSessionGets({ outcome: { lines: ['pi plugins: 1 of 18 …'], problem: '', rebuilt: true }, },);
 ```
 */
export function whatTheSessionGets({ outcome, }: { readonly outcome: RefreshBeforeLoad; },): WhatASessionIsTold {
  if (!outcome.rebuilt) {
    return { kind: 'nothing', };
  }
  if (outcome.problem
    .length
    > 0) {
    return { kind: 'nothing', };
  }
  if (outcome.lines
    .length
    === 0) {
    return { kind: 'nothing', };
  }
  return {
    message: outcome.lines
      .join('\n',),
    kind: 'rebuilt',
  };
}

//endregion The line a session is shown
