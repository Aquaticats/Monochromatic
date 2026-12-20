/**
 Turns the refresh's answer into the line a session is told, or silence when every built file was current.

 @module
 */

import type {
  RefreshBeforeLoad,
} from './refreshing-the-pi-plugins-before-pi-loads-them.ts';

//region Constants

/**
 What a session is told about the code it keeps, after a line naming the files a rebuild changed.

 The refresh says of the files it rebuilt that "this start loads them", which is true of a start and not of the session that asked for
 the rebuild: every plugin of a session is imported before `session_start` fires, and Pi 1.7.0 does not import an extension module
 again on a reload, so this session keeps the code it loaded. That was measured on 2026-11-30 with a stand-in plugin whose built file
 was rewritten behind a running session: the probe extension under `extensions`, written in TypeScript, was evaluated again on a reload,
 and the built `.mjs` under `packages` was not, and its factory ran again from the module it had already imported. `README.md` says how
 that was measured and what replaces this sentence when a Pi release changes it.
 */
const WHAT_THIS_SESSION_KEEPS = 'pi plugins: this session imported its plugins before that rebuild,'
  + ' and Pi 1.7.0 keeps the plugin code it already imported across a reload,'
  + ' so this session runs the older files; a Pi started now runs the rebuilt ones';

//endregion Constants

//region Types

/**
 What a session is told, or that it is told nothing, which is the usual case: a session whose built files were current has nothing to
 hear about.
 */
export type WhatASessionIsTold =
  | {
    /**
     Nothing was rebuilt and nothing failed, so there is no line.
     */
    readonly kind: 'nothing';
  }
    | {
    /**
     The one message to show.
     */
      readonly message: string;

    /**
     A built file changed, so the line is information and the session owes a reload.
     */
      readonly kind: 'rebuilt';
    }
    | {
    /**
     The one message to show.
     */
      readonly message: string;

    /**
     The refresh refused or could not run, so the line is a warning and the session owes no reload.
     */
      readonly kind: 'refused';
    };

//endregion Types

//region The line a session is told

/**
 Says whether the refresh did anything a session should hear about, and which kind of line it is.

 A session whose built files were already current is silent: the refresh prints nothing when it is asked to be quiet and has nothing to
 do, so an empty answer is the usual case and must not make a session noisy.

 @param outcome - what the refresh answered

 @returns the message and its kind, or that there is nothing to show

 @example
 ```ts
 const told = whatTheSessionGets({ outcome: { lines: ['pi plugins: 1 of 18 …'], problem: '', rebuilt: true }, },);
 ```
 */
export function whatTheSessionGets({ outcome, }: { readonly outcome: RefreshBeforeLoad; },): WhatASessionIsTold {
  if (outcome.problem
    .length
    > 0) {
    return {
      message: outcome.problem,
      kind: 'refused',
    };
  }
  if (outcome.lines
    .length
    === 0) {
    return { kind: 'nothing', };
  }
  if (outcome.rebuilt) {
    // A rebuild is the one state worth a second line: the refresh's own sentence is about a start, and this session is not one.
    return {
      message: [
        ...outcome.lines,
        WHAT_THIS_SESSION_KEEPS,
      ].join('\n',),
      kind: 'rebuilt',
    };
  }
  return {
    message: outcome.lines
      .join('\n',),
    kind: 'refused',
  };
}

/**
 The kind of notification a line is shown as, which a UI draws differently.

 @param told - the line a session is told

 @returns `info` for a rebuild and `warning` for a refusal, which is what Pi's notification call takes

 @example
 ```ts
 const kind = notificationKindOf({ told: { kind: 'rebuilt', message: '…' }, },);
 ```
 */
export function notificationKindOf({ told, }: { readonly told: WhatASessionIsTold; },): 'info' | 'warning' {
  return (told.kind === 'rebuilt') ? 'info' : 'warning';
}

//endregion The line a session is told
