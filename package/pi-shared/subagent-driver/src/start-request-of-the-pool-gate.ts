/**
 The one start request a pool gate answer makes: the launcher's words it rewrote, the placement the gate chose and the session file
 it found.

 The gate's words are read by the launcher's own parser, so a value the launcher refuses is refused in the gate's own process with
 the same sentence and nothing of a run is made.

 @module
 */

import type { GateOutcome, } from './pool-gate.ts';
import { worktreeLauncherOptionsInTheCheckout, } from './reading-the-worktree-launchers-options.ts';
import type {
  WorktreeStartPlacement,
  WorktreeStartRequest,
} from './worktree-start-request.ts';

/**
 What building the start request from a gate answer came to: the request, or the sentence refusing the launcher's words.
 */
export type GateStartRequestRead =
  | {
    /**
     The request the launcher's start sequence is called with.
     */
    readonly request: WorktreeStartRequest;
  }
    | {
    /**
     The refusal sentence the command prints instead of starting.
     */
      readonly refusal: string;
    };

/**
 Builds the start request one pool gate answer makes.

 @param outcome - the gate's start answer, whose launcher words carry the pool the gate chose

 @returns the typed start request, or the refusal of the words

 @example
 ```ts
 const read = await startRequestOfThePoolGate({ outcome, },);
 ```
 */
export async function startRequestOfThePoolGate({
  outcome,
}: {
  readonly outcome: Extract<GateOutcome, { readonly action: 'start' }>;
},): Promise<GateStartRequestRead> {
  /**
   The launcher's own words, which the gate rewrote with the pool it chose.
   */
  const {
    arguments: { words, },
  } = outcome;
  /**
   What the launcher's own parser read from the gate's rewritten words.
   */
  const read = await worktreeLauncherOptionsInTheCheckout({ words, },);
  if ('refusal' in read) {
    return { refusal: read.refusal, };
  }
  /**
   The run's settings without the session and without what the gate's chosen placement decides.
   */
  const {
    session: _parsedSession,
    provider,
    model,
    wallSeconds,
    noEnforceTaskTimeLimit,
    namedByTheCommandLine: _namedByTheCommandLine,
    ...options
  } = read.options;
  /**
   The placement the gate chose, which the launcher's rewritten words carried into the options this reads.
   */
  const placement: WorktreeStartPlacement = {
    provider,
    model,
    wallSeconds,
    noEnforceTaskTimeLimit,
    lines: outcome.placementLines,
  };
  return {
    request: {
      options,
      ...(outcome.sessionFile === undefined ? {} : { session: outcome.sessionFile, }),
      placement,
    },
  };
}
