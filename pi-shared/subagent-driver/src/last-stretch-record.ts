/**
 What a run's record keeps of its last stretch: when the wall-clock and turn stretches began, the calls the report reserve and
 the turn cap cut, and whether a report that said words came after either asked for one.

 @module
 */

import type {
  CutCall,
  LastStretch,
  PiRecord,
  TurnStretch,
} from './driver-types.ts';
import {
  assistantMessageOf,
  isAssistantMessageEnd,
} from './read-assistant-message.ts';

/**
 What the record keeps of one run's last stretch.
 */
export type LastStretchInARecord = {
  readonly noteLastStretchBegan: (millisecondsSoFar: number,) => void;
  /**
   Notes when the turn-cap steering message went and how many turns it named as left, which the summary carries.
   */
  readonly noteTurnStretchBegan: (
    millisecondsSoFar: number,
    turnsLeft: number,
  ) => void;
  readonly noteCallsCut: (calls: readonly CutCall[],) => void;
  readonly noteTurnCapCallsCut: (calls: readonly CutCall[],) => void;
  readonly observeMessageEnd: (event: PiRecord,) => void;
  readonly reportAfterCallCut: () => boolean;
  /**
   Whether the report reserve cut calls and no assistant message that said words has come after the cut, so the report the cut
   asked for is still owed.
   */
  readonly reportAfterCallCutOwed: () => boolean;
  readonly reportAfterTurnCap: () => boolean;
  readonly summaryFields: () => {
    readonly lastStretch?: LastStretch;
    readonly reportAfterCallCut?: boolean;
    readonly turnStretch?: TurnStretch;
    readonly turnCapCutCalls?: readonly CutCall[];
    readonly reportAfterTurnCap?: boolean;
  };
};

/**
 Starts the last-stretch fields of one run's record.

 @returns the last-stretch record, which the run's record asks for the summary fields at its end

 @example
 ```ts
 const stretch = startLastStretchInARecord();
 ```
 */
export function startLastStretchInARecord(): LastStretchInARecord {
  /**
   What the run has kept of its last stretch so far.
   */
  const state: {
    lastStretchBeganMilliseconds?: number;
    turnStretchBeganMilliseconds?: number;
    turnsLeft?: number;
    cutCalls?: readonly CutCall[];
    turnCapCutCalls?: readonly CutCall[];
    awaitingReportAfterCut: boolean;
    reportedAfterCut: boolean;
    awaitingReportAfterTurnCap: boolean;
    reportedAfterTurnCap: boolean;
  } = {
    awaitingReportAfterCut: false,
    reportedAfterCut: false,
    awaitingReportAfterTurnCap: false,
    reportedAfterTurnCap: false,
  };
  return {
    noteLastStretchBegan: function noteLastStretchBegan(millisecondsSoFar,): void {
      state.lastStretchBeganMilliseconds = millisecondsSoFar;
    },
    noteTurnStretchBegan: function noteTurnStretchBegan(
      millisecondsSoFar,
      turnsLeft,
    ): void {
      state.turnStretchBeganMilliseconds = millisecondsSoFar;
      state.turnsLeft = turnsLeft;
    },
    noteCallsCut: function noteCallsCut(calls,): void {
      // More than one round of the reserve may cut calls, so each round joins the calls already recorded.
      state.cutCalls = [
        ...(state.cutCalls ?? []),
        ...calls,
      ];
      state.awaitingReportAfterCut = true;
      state.reportedAfterCut = false;
    },
    noteTurnCapCallsCut: function noteTurnCapCallsCut(calls,): void {
      state.turnCapCutCalls = calls;
      state.awaitingReportAfterTurnCap = true;
      state.reportedAfterTurnCap = false;
    },
    observeMessageEnd: function observeMessageEnd(event,): void {
      if (!isAssistantMessageEnd(event,)) {
        return;
      }
      /**
       What the assistant message said.
       */
      const { text, } = assistantMessageOf(event,);
      if (text === '') {
        return;
      }
      if (state.awaitingReportAfterCut) {
        state.reportedAfterCut = true;
        state.awaitingReportAfterCut = false;
      }
      if (state.awaitingReportAfterTurnCap) {
        state.reportedAfterTurnCap = true;
        state.awaitingReportAfterTurnCap = false;
      }
    },
    reportAfterCallCut: function reportAfterCallCut(): boolean {
      return state.reportedAfterCut;
    },
    reportAfterCallCutOwed: function reportAfterCallCutOwed(): boolean {
      return state.awaitingReportAfterCut;
    },
    reportAfterTurnCap: function reportAfterTurnCap(): boolean {
      return state.reportedAfterTurnCap;
    },
    summaryFields: function summaryFields(): {
      readonly lastStretch?: LastStretch;
      readonly reportAfterCallCut?: boolean;
      readonly turnStretch?: TurnStretch;
      readonly turnCapCutCalls?: readonly CutCall[];
      readonly reportAfterTurnCap?: boolean;
    } {
      return {
        ...((state.lastStretchBeganMilliseconds === undefined)
          ? {}
          : {
            lastStretch: {
              beganMilliseconds: state.lastStretchBeganMilliseconds,
              ...((state.cutCalls === undefined) ? {} : { cutCalls: state.cutCalls, }),
            },
          }),
        ...((state.cutCalls === undefined) ? {} : { reportAfterCallCut: state.reportedAfterCut, }),
        ...((state.turnStretchBeganMilliseconds === undefined)
          ? {}
          : {
            turnStretch: {
              beganMilliseconds: state.turnStretchBeganMilliseconds,
              turnsLeft: state.turnsLeft ?? 0,
            },
          }),
        ...((state.turnCapCutCalls === undefined) ? {} : { turnCapCutCalls: state.turnCapCutCalls, }),
        ...((state.turnCapCutCalls === undefined) ? {} : { reportAfterTurnCap: state.reportedAfterTurnCap, }),
      };
    },
  };
}
