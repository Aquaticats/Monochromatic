/**
 Host adaptations end here. The shared handler consumes facts about the current turn.
 Only the Claude reader retains the bounded session tail for its separate task queue.

 @module
 */

import type { ReadonlyDeep, } from 'type-fest';
import { readCodexTurn, } from './codex-turn.ts';
import {
  continuationDepth,
  readTranscriptTail,
  type TranscriptTail,
} from './continuation-depth.ts';
import { workedSinceLastForcedContinuation, } from './continuation-progress.ts';
import { taskListState, } from './continuation-tasks.ts';
import {
  type LivePeers,
  readLivePeers,
} from './live-peer-session-evidence.ts';
import { hasOpenQuestionTool, } from './open-question.ts';
import { hasQueuedTaskNotification, } from './queued-notification.ts';
import { hasQuestionClosedUnanswered, } from './question-closed-unanswered.ts';
import type {
  StopEvent,
  StopHost,
  TurnFacts,
} from './stop-host.ts';

/**
 A host, its current turn, and the additional queue evidence available on Claude Code.
 */
type StopEvidence = TurnFacts & {
  readonly host: StopHost;
  readonly notificationQueued: boolean;
  readonly livePeers: LivePeers;
  readonly transcriptLines: readonly string[];
  readonly truncated: boolean;
};

/**
 Read only when the policy needs evidence, including a retry with automatic continuation off.

 @param event - Stop event from either host

 @param needsHistory - whether the decision needs more than the current reply

 @returns state for the same decision on both hosts

 @example
 ```ts
 const facts = await readStopEvidence({ event, needsHistory: true });
 ```
 */
export async function readStopEvidence({
  event,
  needsHistory,
}: {
  readonly event: ReadonlyDeep<StopEvent>;
  readonly needsHistory: boolean;
},): Promise<StopEvidence> {
  if (event.turn_id !== undefined) {
    /**
     Codex does not have a Claude queue, cron list or background-task registry.
     */
    const facts = await readCodexTurn({
      path: needsHistory ? event.transcript_path : '',
      turnId: event.turn_id,
    },);
    return {
      ...facts,
      host: 'Codex',
      notificationQueued: false,
      livePeers: {
        live: false,
        names: [],
      },
      transcriptLines: [],
      truncated: false,
    };
  }
  /**
   Preserve the ordinary session tail for Claude's task management and queue readers.
   */
  const transcript: TranscriptTail = needsHistory
    ? await readTranscriptTail(event.transcript_path,)
    : {
      lines: [],
      truncated: false,
    };
  /**
   Empty or missing retry history cannot establish that another pass stays within the limit.
   */
  const retryEvidence = transcript.retryEvidence === true;
  return {
    host: 'Claude Code',
    transcriptLines: transcript.lines,
    previousReminders: [],
    depth: continuationDepth(transcript.lines,),
    worked: workedSinceLastForcedContinuation(transcript.lines,),
    tasks: taskListState(transcript.lines,),
    plan: event.permission_mode === 'plan',
    unavailable: transcript.unavailable === true,
    retryEvidence,
    truncated: transcript.truncated,
    notificationQueued: hasQueuedTaskNotification(transcript.lines,),
    livePeers: readLivePeers(transcript.lines,),
    questionOpen: hasOpenQuestionTool({
      transcriptLines: transcript.lines,
      backgroundTasks: event.background_tasks ?? [],
    },),
    questionClosedUnanswered: hasQuestionClosedUnanswered({ transcriptLines: transcript.lines, },),
  };
}
