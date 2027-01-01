import { readStopEvidence, } from './stop-evidence.ts';
import type { StopEvent, } from './stop-host.ts';
import { postNotification, } from '@monochromatic-dev/desktop-notification-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ReadonlyDeep, } from 'type-fest';

import {
  AUTO_CONTINUE_ENV,
  autoContinueEnabled,
  UNSET_SETTING,
} from './auto-continue.ts';
import {
  MAX_DEPTH_ENV,
  maxContinuationDepth,
} from './continuation-depth.ts';
import {
  hasRunningBackgroundTask,
  hasRunningCodeTask,
  hasRunningSubagent,
} from './continuation-progress.ts';
import {
  type StopRemindersOutput,
  stopRemindersDecision,
} from './decision.ts';
import { readGatewayKey, } from './gateway-key.ts';
import { speaksOfPeerSession, } from './live-peer-session-evidence.ts';
import {
  judgeSituation,
  JUDGE_SWITCH_ENV,
  SERVED_MODEL,
  GatewayKeyMissingError,
  judgeEnabled,
} from './situation-judge.ts';
import { notifyMissingKey, } from './missing-key-notice.ts';
import { findParkedDecision, } from './parked-decision.ts';
import { alreadyRaised, } from './reminder-history.ts';
import { questionLead, } from './reminder-lead.ts';
import { situationAction, } from './situation-action.ts';
import { earlierStopTexts, } from './turn-history.ts';
import {
  appendVerdict,
  verdictLogPath,
} from './verdict-log.ts';
import {
  findTrailingQuestion,
  NO_MATCH,
  stripNonProseRegions,
} from './uncertainty.ts';

import {
  makeJsonWriter,
  type JsonWriter,
} from '../../runtime/handler-runtime.ts';

/**
 Module logger for the stop-reminders handler.
 */
const logger = tagged({ tag: 'stop-reminders', },);

/**
 Ambient inputs of the handler, injectable so tests never reach the network or the real environment.
 */
type StopRemindersDependencies = {
  /**
   Process environment; carries the opt-in switches and the credential.
   */
  readonly env: NodeJS.ProcessEnv;

  /**
   `fetch` used for the Jev request.
   */
  readonly fetchImpl: typeof fetch;

  /**
   Credential reader; the default reads the environment, then the encrypted env store once.
   */
  readonly readKey: typeof readGatewayKey;

  /**
   Posts the desktop notice of a missing key.
   */
  readonly postNotification: typeof postNotification;

  /**
   File of the notification library. When left out, the notification package finds it by its own name, which works
   only for a caller that depends on that package. The committed bundle names it.
   */
  readonly notificationLibrary: string;
};

/**
 Builds the stop-reminders handler around its ambient inputs.
 
 The host reader supplies the task, question and retry evidence. The same policy and
 judgment call serve both hosts. Word checks also run inside a chain, even when
 automatic continuation is off. If history is unavailable, an active retry is released.

 A failed judgment requires evidence of pending work. A missing key gets a desktop
 notification once per session. Other failures produce an inline warning.

  @param dependencies - ambient inputs; each defaults to the real one
 
 @returns handler for the `Stop` event
 
 @example
 ```ts
 const handler = createStopRemindersHandler({ fetchImpl: fakeFetch });
 ```
 */
function createStopRemindersHandler(
  dependencies: {
    readonly env?: StopRemindersDependencies['env'];
    readonly fetchImpl?: StopRemindersDependencies['fetchImpl'];
    readonly readKey?: StopRemindersDependencies['readKey'];
    readonly postNotification?: StopRemindersDependencies['postNotification'];
    readonly notificationLibrary?: StopRemindersDependencies['notificationLibrary'];
  } = {},
): (event: ReadonlyDeep<StopEvent>,) => Promise<StopRemindersOutput> {
  /**
   Resolved ambient inputs.
   */
  const {
    env = process.env,
    fetchImpl = fetch,
    readKey = readGatewayKey,
    postNotification: post = postNotification,
    notificationLibrary,
  } = dependencies;
  /**
   Factory logger so every handler line names this hook.
   */
  const rl = tagged({
    tag: createStopRemindersHandler.name,
    l: logger,
  },);

  return async function stopRemindersHandler(event: ReadonlyDeep<StopEvent>,): Promise<StopRemindersOutput> {
    /**
     Handler-scoped logger.
     */
    const l = tagged({
      tag: stopRemindersHandler.name,
      l: rl,
    },);
    /**
     Whether the opt-in switch enables forced continuation.
     */
    const enabled = autoContinueEnabled(env[AUTO_CONTINUE_ENV] ?? UNSET_SETTING,);
    /**
     Prose of the final message, read before the transcript so a question asked in it can ask for the tail.
     */
    const finalProse = stripNonProseRegions(event.last_assistant_message ?? '',);
    /**
     Whether the final message asks the user in prose, which the reminders that say to ask would answer.
     */
    const asksInProse = (findTrailingQuestion(finalProse,) !== NO_MATCH)
      || (findParkedDecision(finalProse,) !== NO_MATCH);
    /**
     Evidence is collected once. A rejected stop cannot be counted from this host flag alone.
     */
    const evidence = await readStopEvidence({
      event,
      needsHistory: enabled || event.stop_hook_active
        || hasRunningCodeTask(event.background_tasks,)
        || asksInProse,
    },);
    /**
     Only the host adapter interprets transcript rows.
     */
    const {
      host,
      depth,
      worked,
      tasks,
      notificationQueued,
      livePeers,
      questionOpen,
      questionClosedUnanswered,
      previousReminders,
      transcriptLines,
    } = evidence;
    /**
     Log missing retry evidence too, so a release is distinguishable from an unexamined stop.
     */
    const path = verdictLogPath(env,);
    /**
     Prose sent by the host always wins over an asynchronously written transcript.
     */
    const message = event.last_assistant_message ?? '';
    /**
     A queued task can still wake the agent after leaving the host's list of running jobs.
     */
    const waiting = hasRunningBackgroundTask(event.background_tasks,) || notificationQueued;
    /**
     The question may still be on screen, or a prior call closed before the user answered.
     */
    const questionAlreadyAsked = questionOpen || questionClosedUnanswered;
    /**
     Inputs to the local reminders, including the evidence used to deduplicate them.
     */
    const wording = {
      event,
      transcriptLines,
      previousReminders,
      questionAlreadyAsked,
    };
    /**
     Do not infer completion from a partial session task list when deliberately using state alone.
     */
    const nothingTracked = (!evidence.truncated) && (tasks === 'all-finished');
    /**
     Only the intentional off switch requests the original state-only behavior.
     */
    const stateOnly = !judgeEnabled(env[JUDGE_SWITCH_ENV] ?? '',);
    /**
     The no-progress escape and the depth guard apply before any model request.
     */
    const continuationOpen = enabled && (depth < maxContinuationDepth(env[MAX_DEPTH_ENV] ?? '',))
      && worked;
    /**
     A missing key, outage or empty response needs affirmative work evidence.
     */
    const stateBased = continuationOpen && (!waiting)
      && (!evidence.plan)
      && (!questionAlreadyAsked)
      && (stateOnly ? !nothingTracked : tasks === 'work-remains');
    /**
     A trailing question already carries instructions, so skip the judge for a new trigger.
     */
    const asked = findTrailingQuestion(finalProse,);
    /**
     Once per turn, with the same question evidence used in the final decision.
     */
    const trailingQuestion = (asked !== NO_MATCH) && (!questionAlreadyAsked)
      && (!(event.stop_hook_active && alreadyRaised({
        lead: questionLead(asked.sentence,),
        transcriptLines,
        previousReminders,
      },)));

    /**
     Record skeleton shared by the verdict and fallback entries.
     */
    const base = {
      host,
      backgroundState: host === 'Codex'
        ? 'unknown' as const
        : (waiting ? 'running' as const : 'idle' as const),
      sessionId: event.session_id,
      backgroundTasks: (event.background_tasks ?? []).map(function summarize(task,) {
        return {
          type: task.type,
          status: task.status,
        };
      },),
      depth,
      message,
      permissionMode: evidence.plan ? 'plan' : event.permission_mode,
      sessionCrons: (event.session_crons ?? []).length,
      stopHookActive: event.stop_hook_active,
      questionToolOpen: questionOpen,
      questionClosedUnanswered,
    };
    /**
     Missing retries must end. A first Codex stop without a known mode can still receive a wording reminder.
     */
    const missingRetry = event.stop_hook_active && (evidence.unavailable || (!evidence.retryEvidence));
    if (missingRetry || ((host === 'Codex') && evidence.unavailable)) {
      l.debug('No reliable turn history for automatic continuation',);
      if (enabled) {
        await appendVerdict({
          path,
          record: {
            ...base,
            outcome: 'skipped',
            detail: 'turn history unavailable',
            action: 'release',
          },
        },);
      }
      return missingRetry ? {} : stopRemindersDecision({
        ...wording,
        forcedContinuationAllowed: false,
      },);
    }
    if ((!continuationOpen) || trailingQuestion
      || (message.trim() === '')
      || stateOnly) {
      l.debug('Jev not consulted for this stop',);
      return stopRemindersDecision({
        ...wording,
        forcedContinuationAllowed: stateBased,
      },);
    }

    /**
     Why this stop is released without a request: the situation cannot be a premature stop.
     
     A running subagent reports back on its own. In plan mode the agent cannot perform the
     work it announces, so announcing it and stopping is the mode working as designed.
     A queued task notification is delivered as a new turn right after the stop.
     The empty string means none applies.
     */
    const releaseWithoutAsking = evidence.plan
      ? 'plan mode: the agent cannot act yet'
      : (hasRunningSubagent(event.background_tasks,)
        ? 'a subagent is running'
        : (notificationQueued
          ? 'a task notification is queued'
          : ''));
    if (releaseWithoutAsking !== '') {
      // Recorded so the verdict log still shows what each skip covered.
      l.debug(`Jev skipped: ${releaseWithoutAsking}`,);
      await appendVerdict({
        path,
        record: {
          ...base,
          outcome: 'skipped',
          detail: releaseWithoutAsking,
          action: 'release',
        },
      },);
      return stopRemindersDecision({
        ...wording,
        forcedContinuationAllowed: false,
      },);
    }

    try {
      /**
       Credential for this request; never logged.
       */
      const key = await readKey({
        env,
        cwd: event.cwd,
      },);
      /**
       Whether the host reports a running background job that the reply's next step may wait on.
       */
      const runningJob = (host === 'Claude Code') && hasRunningBackgroundTask(event.background_tasks,);
      /**
       Jev's validated reading of the final message.
       */
      const verdict = await judgeSituation({
        message,
        key,
        fetchImpl,
        runningJob,
        // History removed three repeated false blocks, each with a background task running, and moved the 2026-10-29
        // miss, which had none, under the cutoff. It is sent only on a repeated stop with a task running.
        earlierStops: (event.stop_hook_active && hasRunningBackgroundTask(event.background_tasks,))
          ? earlierStopTexts({
            transcriptLines,
            finalMessage: message,
          },)
          : [],
      },);
      /**
       Action the table assigns this verdict given the hook state.
       */
      const action = situationAction({
        host,
        verdict,
        backgroundTasks: event.background_tasks ?? [],
        questionAlreadyAsked,
        livePeerEvidence: livePeers.live,
        replySpeaksOfPeer: speaksOfPeerSession({
          prose: finalProse,
          message,
          peerNames: livePeers.names,
        },),
      },);
      // Debug, not info: console.info writes to stdout, which a hook reserves for its JSON output.
      l.debug(`Jev verdict ${verdict.situation} at ${String(verdict.probability,)}: ${action.kind} (${action.why})`,);
      await appendVerdict({
        path,
        record: {
          ...base,
          outcome: 'jev',
          model: SERVED_MODEL,
          detail: action.why,
          action: action.kind,
          situation: verdict.situation,
          probabilities: verdict.probabilities,
          ownership: verdict.ownership,
          evidence: verdict.evidence,
          stepDependency: verdict.stepDependency,
        },
      },);
      return stopRemindersDecision({
        ...wording,
        forcedContinuationAllowed: false,
        situation: action,
      },);
    }
    catch (error) {
      l.warn(`Jev unavailable, using state-based continuation: ${String(error,)}`,);
      /**
       One desktop notification replaces an inline warning on every stop without a key.
       */
      const missingKey = error instanceof GatewayKeyMissingError;
      if (missingKey)
        await notifyMissingKey({
          host: base.host,
          sessionId: event.session_id,
          logPath: path,
          post,
          ...(notificationLibrary === undefined ? {} : { libraryFile: notificationLibrary, }),
        },);
      await appendVerdict({
        path,
        record: {
          ...base,
          outcome: 'fallback',
          detail: String(error,),
          action: stateBased ? 'block' : 'release',
        },
      },);
      return stopRemindersDecision({
        ...wording,
        forcedContinuationAllowed: stateBased,
        ...(missingKey ? {} : {
          notice: `The Jev stop check failed (${String(error,)}). Local checks and pending tasks determined this stop.`,
        }),
      },);
    }
  };
}

export { stopRemindersParser, } from './stop-host.ts';

/**
 Serializes the stop-reminders output for stdout.
 
 No trailing newline; matches Claude Code's wire convention.
 
 @example
 ```ts
 process.stdout.write(stopRemindersWriter({}));
 ```
 */
const stopRemindersWriter: JsonWriter<StopRemindersOutput> = makeJsonWriter<StopRemindersOutput>();

export type { StopRemindersOutput, } from './decision.ts';

export { stopRemindersDecision, } from './decision.ts';

export type { StopRemindersDependencies, };

export {
  createStopRemindersHandler,
  stopRemindersWriter,
};
