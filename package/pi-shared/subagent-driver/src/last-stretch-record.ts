/**
 What a run's record keeps of its last stretch: when the stretch began, the calls the report reserve cut, and whether a report
 that said words came after the cut.

 @module
 */

import type {
  CutCall,
  LastStretch,
  PiRecord,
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
  readonly noteCallsCut: (calls: readonly CutCall[],) => void;
  readonly observeMessageEnd: (event: PiRecord,) => void;
  readonly reportAfterCallCut: () => boolean;
  readonly summaryFields: () => {
    readonly lastStretch?: LastStretch;
    readonly reportAfterCallCut?: boolean;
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
    cutCalls?: readonly CutCall[];
    awaitingReportAfterCut: boolean;
    reportedAfterCut: boolean;
  } = {
    awaitingReportAfterCut: false,
    reportedAfterCut: false,
  };
  return {
    noteLastStretchBegan: function noteLastStretchBegan(millisecondsSoFar,): void {
      state.lastStretchBeganMilliseconds = millisecondsSoFar;
    },
    noteCallsCut: function noteCallsCut(calls,): void {
      state.cutCalls = calls;
      state.awaitingReportAfterCut = true;
      state.reportedAfterCut = false;
    },
    observeMessageEnd: function observeMessageEnd(event,): void {
      if ((!state.awaitingReportAfterCut) || (!isAssistantMessageEnd(event,))) {
        return;
      }
      /**
       What the assistant message said.
       */
      const { text, } = assistantMessageOf(event,);
      if (text !== '') {
        state.reportedAfterCut = true;
        state.awaitingReportAfterCut = false;
      }
    },
    reportAfterCallCut: function reportAfterCallCut(): boolean {
      return state.reportedAfterCut;
    },
    summaryFields: function summaryFields(): {
      readonly lastStretch?: LastStretch;
      readonly reportAfterCallCut?: boolean;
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
      };
    },
  };
}
