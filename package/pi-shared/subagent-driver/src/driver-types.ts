/**
 Shared shapes of the driver: one record of Pi's RPC protocol, how Pi exited, and what a finished run reports.

 @module
 */

import type {
  CompactionAfterARefusal,
} from './asking-a-session-to-go-on-after-a-refusal.ts';
import type { StartThatEndedWithoutARun, } from './a-start-that-ended-without-a-run.ts';
import type { ModelErrorKind, } from './retries-of-a-model-error.ts';
import type { OpenToolCall, } from './tool-call-times-of-a-feed.ts';

/**
 One JSON object of Pi's RPC protocol, in either direction.
 */
export type PiRecord = Readonly<Record<string, unknown>>;

/**
 How the Pi process ended. A field is absent when it does not apply: a signalled process has no code, and a process that could
 not be started has neither.
 */
export type PiExit = {
  readonly code?: number;
  readonly signal?: string;

  /**
   Why the operating system refused to start or signal Pi.
   */
  readonly processError?: string;
};

/**
 Why a run ended. `idle` and `stop-file` are the ends a run chooses; the others fail the driver.

 `idle` means the agent ended its turn with nothing of its own still running: a run whose work is still going when the agent
 settles is kept, and ends on its wall clock instead if the work outlasts it. `empty-answer` is the same turn with a last assistant
 message that held no words, or that ends in a tool call written out as text, which is a call that was not made: the agent said
 nothing about its task, or said something and then wrote its call as characters, so nothing in the run says its task was done, and it
 is no run that came back. A last message that ends in such a call is first answered by one line that asks for the call again as a
 call, and the run ends `empty-answer` when it answers that line the same way again. `model-error` means Pi settled on a last assistant message that ended in an error nothing recovered
 from, `pi-not-stopped` means Pi was still alive when every bound on ending it ran out, `compaction-failed` means a compaction Pi
 reported failing left it silent instead of taking the prompt, and `driver-failed` covers the driver's own failures.

 `pi-exited` is Pi leaving a run that had taken its prompt, so work may have been done. `pi-exited-before-prompt` is Pi leaving
 every start the driver made before any of them took the prompt: nothing of the run's work happened, and the summary names what Pi
 printed instead.
 */
export type EndReason =
  | 'idle'
    | 'empty-answer'
    | 'stop-file'
    | 'prompt-rejected'
    | 'compaction-failed'
    | 'pi-exited'
    | 'pi-exited-before-prompt'
    | 'turn-cap'
    | 'wall-clock'
    | 'driver-failed'
    | 'model-error'
    | 'pi-not-stopped'
    | 'masking-not-armed'
    | 'session-unmasked';

/**
 Every reason a run can end with, so a reader of summaries can ask about all of them without naming any twice.
 */
export const END_REASONS: readonly EndReason[] = [
  'idle',
  'empty-answer',
  'stop-file',
  'prompt-rejected',
  'compaction-failed',
  'pi-exited',
  'pi-exited-before-prompt',
  'turn-cap',
  'wall-clock',
  'driver-failed',
  'model-error',
  'pi-not-stopped',
  'masking-not-armed',
  'session-unmasked',
];

/**
 Where a run stands: over for a reason, or still going.
 */
export type RunProgress = EndReason | 'still-running';

/**
 How a command's wait ended.

 `answered` means Pi wrote a response, which may itself report a refusal: what Pi made of the command is in that record.
 `silence` and `deadline` are the driver's own bounds running out, and `pi-exited` is Pi going before it answered.
 */
export type CommandEnding =
  | 'answered'
    | 'silence'
    | 'deadline'
    | 'pi-exited';

/**
 Pi's answer to a command, or the driver's own reason for waiting no longer. Which one it is says where the fields are: an
 answer carries Pi's own record, and every other ending carries the driver's words for it.
 */
export type CommandAnswer =
  | {
    readonly ending: 'answered';

    /**
     Pi's own response record, whose `success` and `error` say what Pi made of the command.
     */
    readonly record: PiRecord;
  }
    | {
      readonly ending: 'silence' | 'deadline' | 'pi-exited';

    /**
     What the driver names for stopping: the bound Pi stayed silent for, or the deadline the run reached.
     */
      readonly problem: string;

    /**
     What Pi reported of a compaction this wait saw: one that failed, or one still under way when the wait ended. A run that
     ends on it did not end because Pi refused anything.
     */
      readonly compactionProblem?: string;
    };

/**
 What Pi reports of its own session: a compaction under way, or nothing.
 */
export type CompactionOfPi =
  | { readonly compacting: false }
    | {
      readonly compacting: true;

    /**
     Why Pi began the compaction, as `compaction_start` reports it: `manual`, `threshold` or `overflow`.
     */
      readonly reason: string;

    /**
     When the driver saw the compaction begin, as milliseconds since the epoch.
     */
      readonly since: number;
    };

/**
 A failure a run can end with, or the reason there is none. Absence travels as a value rather than as a nullish member, so every
 place that reads one has to say what it does when nothing failed.
 */
export type RunFailure =
  | { readonly failed: false }
    | {
      readonly failed: true;

    /**
     What failed, in words the summary and the exit status carry.
     */
      readonly problem: string;
    };

/**
 What Pi's own automatic retry reported when it stopped retrying the model error the run stands on, or that it reported nothing
 of one. A retry that is turned off in Pi's settings, and an error Pi does not retry, both report nothing.
 */
export type PiRetryGaveUp =
  | { readonly gaveUp: false }
    | {
      readonly gaveUp: true;

    /**
     How many attempts Pi's retry made at the error, as its `auto_retry_end` reported them.
     */
      readonly attempts: number;

    /**
     What Pi said when it stopped, which is that event's `finalError`: the error's own text, or Pi's word for a retry it
     cancelled.
     */
      readonly problem: string;
    };

/**
 Why a run started Pi no more times: the starts it allows were spent, the sequence of them reached the time one start-up may take,
 or the run's own wall clock was too near to start another Pi inside it.
 */
export type NoFurtherStart =
  | 'tries-spent'
    | 'start-sequence-spent'
    | 'wall-clock-too-near';

/**
 One start that ended before its Pi took the prompt, as the summary carries it, so a reader counts the starts a run needed and
 reads what Pi printed on the one that ran out.
 */
export type PiStartFailure = {
  /**
   Which start this was, counting from one.
   */
  readonly attempt: number;

  /**
   How Pi ended, which is an exit rather than a refusal to start: a Pi the operating system would not start is never started
   again, because nothing about the machine changes between two such tries.
   */
  readonly exit: PiExit;

  /**
   Milliseconds the driver waited after this start before it started Pi again, and zero when this start was the run's last.
   */
  readonly pauseMilliseconds: number;

  /**
   The last lines Pi wrote to its standard error on this start, so the cause is in the summary and no reader needs the log.
   */
  readonly standardErrorLines: readonly string[];

  /**
   Why Pi would not go on, in its own words, taken from those lines; absent when they name no reason.
   */
  readonly reason?: string;
};

/**
 One ask to go on after a refusal for size, as the summary carries it: what the member refused, and what Pi made of the transcript
 after that.
 */
export type AskToGoOn = {
  /**
   What the model said when its message ended in the refusal this ask answers.
   */
  readonly problem: string;

  /**
   Why Pi began the compaction that finished after that refusal, as `compaction_start` reported it.
   */
  readonly compactionReason: string;
};

/**
 A command the driver ended because no process it or anything it started wrote a single byte for the idle limit, as the summary and
 the notice Pi's extension hands the agent both carry it.
 */
export type EndedCommand = {
  /**
   The tool the call ran, which is the shell command tool Pi's own tools name.
   */
  readonly tool: string;

  /**
   The call's identifier in Pi, which is how the extension finds the call whose result it rewrites.
   */
  readonly toolCallId: string;

  /**
   The command as the agent wrote it, whole, so a reader of the summary knows what was ended.
   */
  readonly command: string;

  /**
   The process number of the command's shell, or of the program it became when the shell replaced itself with it.
   */
  readonly rootPid: number;

  /**
   How long the call had been open when the driver ended it, in milliseconds.
   */
  readonly openMilliseconds: number;

  /**
   How long nothing it or anything it started wrote a byte, in milliseconds.
   */
  readonly idleMilliseconds: number;

  /**
   The idle limit the driver ended it on, in milliseconds.
   */
  readonly limitMilliseconds: number;
};

/**
 One tool call the driver's report reserve cut, as the summary carries it: what the call was and how long it had been open.
 */
export type CutCall = {
  readonly tool: string;
  readonly toolCallId?: string;
  readonly command?: string;
  readonly argumentsPreview: string;
  readonly openMilliseconds: number;
};

/**
 What the summary records of a run's last stretch: when its steering message went, and the calls the report reserve cut when any
 stood open.
 */
export type LastStretch = {
  /**
   How long the run had lasted when the steering message went, in milliseconds.
   */
  readonly beganMilliseconds: number;

  /**
   The calls that were open when the report reserve was reached and were cut for a report, oldest first. Absent when no call
   was cut.
   */
  readonly cutCalls?: readonly CutCall[];
};

/**
 What the summary records of a run's turn last stretch: when its turn-cap steering message went, how many turns it named as
 left, and the calls the turn cap cut when it was reached.
 */
export type TurnStretch = {
  /**
   How long the run had lasted when the turn-cap steering message went, in milliseconds.
   */
  readonly beganMilliseconds: number;

  /**
   The turns the message named as left before the turn cap.
   */
  readonly turnsLeft: number;
};

/**
 What `summary.json` holds.
 */
export type RunSummary = {
  /**
   What a start that ended without a run has to say: the waits that ended it, the bound each is given, how long each had waited,
   and what to do next. It is here only for a run that never took a prompt, so a reader of a summary never has to infer from the
   end reason which ask or which exit ended the start.
   */
  readonly startThatEndedWithoutARun?: StartThatEndedWithoutARun;
  readonly endReason: EndReason;

  /**
   How Pi ended; absent only when Pi outlasted every signal.
   */
  readonly piExit?: PiExit;
  readonly totalMilliseconds: number;
  readonly turns: number;
  readonly settled: number;
  readonly toolHistogram: Readonly<Record<string, number>>;
  readonly toolErrors: readonly PiRecord[];
  readonly dialogs: readonly PiRecord[];

  /**
   Pi's own session statistics, which name the session file and hold the session's cost, or the error asking for them gave.
   */
  readonly sessionStats: unknown;
  readonly lastAssistantText: string;

  /**
   The longest assistant text the run said since the last prompt the driver delivered, present only when a later message replaced
   it as `lastAssistantText`: a run that answered a later notice with a short confirmation keeps its whole report here, so a reader
   of the summary finds the report a shorter last message would hide. It goes through the same masking as every string of the
   summary.
   */
  readonly longestAssistantText?: string;

  /**
   The error of the last assistant message, when Pi settled on it and nothing after it recovered, which is why the run ended as
   `model-error`.
   */
  readonly modelError?: string;

  /**
   How many attempts the run made at its last model error: one attempt and each retry after it. It is here only when the run ended
   on that error, and a run whose attempts ran out names them all here. A run that asked its session to go on after a refusal for
   size counts that going-on too, so a run that met the same refusal again reads as two.
   */
  readonly modelErrorAttempts?: number;

  /**
   The asks to go on after a refusal for size the driver made, one entry per ask, in the order they happened.

   It is here for a run that went on and finished as well as for one that ended after it: a run that came back after a refusal
   reads as `idle` with no `modelError`, so this is where a reader of a summary finds the refusal it met and the ask it took.
   */
  readonly asksToGoOn?: readonly AskToGoOn[];

  /**
   Why a run that asked its session to go on after a refusal for size ended anyway: the refusal, the compaction Pi finished after
   it, and the ask. It is here only when the refusal that ask answered is the one the run ended on.
   */
  readonly askToGoOnProblem?: string;

  /**
   How many attempts after a model error the run made, so a run that needed one reads apart from a run that did not. It is zero
   for every run that never answered a model error with another attempt.
   */
  readonly retries: number;

  /**
   How many model errors named a rate limit or a quota, whether or not another attempt could fix them, because the coordinator
   measures those apart from other failures.
   */
  readonly rateLimitErrors: number;

  /**
   What Pi reported of its own automatic retry when it gave up on the model error the run ended with, so a coordinator sees that
   the error was Pi's retry's to answer, that Pi answered it and stopped, and how many attempts it made. It is here only when a
   model error stands and Pi said it gave up on it; a 429 left to Pi is the case it was added for.
   */
  readonly piRetryGaveUp?: {
    readonly attempts: number;
    readonly problem: string;
  };

  /**
   Why the session the run leaves behind still holds a value, when it does: the run did not finish clean, and this says where the
   value is.
   */
  readonly sessionAtRest?: string;

  /**
   Why the feed is incomplete, when writing it failed.
   */
  readonly feedProblem?: string;

  /**
   What went wrong in the driver itself, when `endReason` is `driver-failed`.
   */
  readonly driverError?: string;

  /**
   What the driver failed to read when it asked what the run left running, which is why it cannot say whether anything of the
   run's still runs. A failure one look brings does not decide the end: the read is asked again on every look, and the run ends as
   the run it was once a read answers. It is this end that a failure lasting `UNREADABLE_WORK_MILLISECONDS` has instead, where the
   summary names the work the driver knew of in `driverError` and the run ends `driver-failed`.
   */
  readonly workProblem?: string;

  /**
   What Pi reported of the compaction it could not finish while the run waited for its prompt: the failure, or the compaction
   still running when the run's own bound ended it. Absent when the run never waited on a compaction.
   */
  readonly compactionProblem?: string;

  /**
   How many times the driver started Pi in this run: one for a run Pi went on with, and more when a start ended before the prompt
   was taken and the driver started Pi again. Every run says, so a reader counts over a runs folder how often this happens.
   */
  readonly piStartAttempts: number;

  /**
   Every start that ended before its Pi took the prompt, in the order they happened. A run that ended as
   `pi-exited-before-prompt` has one per start; a run that went on after a later start has the ones it rode out, and its own
   `endReason` is the one it earned.
   */
  readonly piStartFailures?: readonly PiStartFailure[];

  /**
   Why no further start followed the last of those, which is present only when the run ended as `pi-exited-before-prompt`. It
   tells a caller whether every start the driver allows failed or whether the time one start-up may take was already spent.
   */
  readonly piStartStoppedBy?: NoFurtherStart;

  /**
   Every command of this run the driver ended for writing no byte past the idle limit, in the order they were ended. A run that
   ended none has no field, so a reader counts over a runs folder the runs that needed one.
   */
  readonly endedCommands?: readonly EndedCommand[];

  /**
   Every scope and unit of this run the driver ended when the run ended, in the order the guard recorded them. A run that ended
   none has no field.
   */
  readonly endedUnits?: readonly string[];

  /**
   The run's last stretch, present only when its wall clock was long enough for one and the steering message went: when it went,
   and the calls that were still open when the report reserve was reached and were cut for a report. A run with no wall clock, or
   one that finished before the stretch, has no field.
   */
  readonly lastStretch?: LastStretch;

  /**
   Whether an assistant message that said words came after the report reserve cut the calls still open, so a reader tells a
   report the run wrote on its own from one rescued by that cut. Absent when no call was cut.
   */
  readonly reportAfterCallCut?: boolean;

  /**
   The run's turn last stretch, present only when its turn cap was long enough for one and the turn-cap steering message went:
   when it went and how many turns it named as left. A run that finished far below its cap has no field.
   */
  readonly turnStretch?: TurnStretch;

  /**
   The calls that were open when the turn cap was reached and were cut for a report, oldest first. Absent when the cap was never
   reached.
   */
  readonly turnCapCutCalls?: readonly CutCall[];

  /**
   Whether an assistant message that said words came after the turn cap cut the calls still open and asked for the report, so a
   reader tells a report rescued at the cap from a run that stayed silent. Absent when the cap was never reached.
   */
  readonly reportAfterTurnCap?: boolean;
};

/**
 Options of one run of the driver.
 */
export type DriverOptions = {
  readonly runFolder: string;
  readonly workingFolder: string;
  readonly promptFile: string;

  /**
   The scratch folder the launcher made for this run, whose path the driver says above the first prompt's own text.

   Absent for a driver started by hand, whose brief names the folder it writes in as every brief did before: the launcher that
   clears a folder is the process that can say which folder that is.
   */
  readonly scratchFolder?: string;
  readonly provider: string;
  readonly model: string;

  /**
   Session file to resume; absent for a new session.
   */
  readonly session?: string;

  /**
   The folder the resumed session worked in before this run, which the driver reads from that session and says above the first
   prompt's own text. No command line names it, and it is absent when the session worked in this run's folder already.
   */
  readonly sessionWorkedIn?: string;

  /**
   Further arguments for Pi, each kept whole.
   */
  readonly piArguments: readonly string[];
  readonly wallSeconds: number;
  readonly idleSeconds: number;
  readonly turnCap: number;

  /**
   Seconds before the wall clock ends that the last-stretch steering message goes; absent reads the shipped default.
   */
  readonly lastStretchSeconds?: number;

  /**
   Seconds before the wall clock ends that the driver keeps for the report and cuts a call still open; absent reads the shipped
   default.
   */
  readonly reportReserveSeconds?: number;

  /**
   How many attempts follow a model error another attempt may fix. Zero ends every such run as it ended before: on the first
   error.
   */
  readonly retryCap: number;

  /**
   Seconds before the first attempt after a model error, doubling with each attempt.
   */
  readonly retryBaseSeconds: number;

  /**
   Seconds the driver waits before it starts Pi again after a start ended before it took the prompt.
   */
  readonly startPauseSeconds: number;
};

/**
 One event and how to decline a dialog so it cannot stall the session.
 */
export type EventObservation = {
  readonly event: PiRecord;
  readonly declineDialog: (id: unknown,) => void;
};

/**
 What the summary needs from the end of the run.
 */
export type RunEnding = {
  readonly endReason: EndReason;
  readonly piExit: PiExit;
  readonly piHasExited: boolean;
  readonly sessionStats: unknown;

  /**
   How many times the driver started Pi, which is one unless a start ended before its Pi took the prompt.
   */
  readonly piStartAttempts?: number;

  /**
   The starts that ended before their Pi took the prompt.
   */
  readonly piStartFailures?: readonly PiStartFailure[];

  /**
   Why no further start followed the last of them, when that is why the run ended as it did.
   */
  readonly piStartStoppedBy?: NoFurtherStart;

  /**
   Why the session the run leaves behind still holds a value, when it does: the run did not finish clean, and this says where the
   value is.
   */
  readonly sessionAtRest?: string;

  /**
   What a start that ended without a run has to say, when this run's end is one: the waits, their bounds, how long they had waited,
   and what to do next.
   */
  readonly startThatEndedWithoutARun?: StartThatEndedWithoutARun;

  /**
   The scope and unit names the driver ended when the run ended, in the order the guard recorded them.
   */
  readonly endedUnits?: readonly string[];
};

/**
 One attempt after a model error, as the feed and the summary carry it.
 */
export type RetryTaken = {
  /**
   Which attempt this is, counting from one.
   */
  readonly attempt: number;

  /**
   How many attempts the run allows, so a reader sees the bound this one sits under.
   */
  readonly of: number;

  /**
   Milliseconds the driver waited before this attempt.
   */
  readonly delayMilliseconds: number;

  /**
   What kind of failure it answers.
   */
  readonly kind: ModelErrorKind;

  /**
   What the model said when its message ended in the error this attempt answers.
   */
  readonly problem: string;

  /**
   How many replies had succeeded when this attempt was sent, so an attempt is credited to the failures before the reply that
   arrived while its command was being answered rather than to the ones after it.
   */
  readonly answersBefore: number;

  /**
   What Pi reported of the compaction that finished after the refusal this attempt answers, when this attempt is the driver's ask
   to go on after a refusal for size. Absent for every other attempt, whose wait is the whole difference it makes.
   */
  readonly compactionAfterTheRefusal?: { readonly reason: string };
};

/**
 The feed and the counts of one run.
 */
export type RecordOfPiRun = {
  /**
   Whether Pi is at work. Only `agent_settled` clears this: `agent_end` ends one low-level run, and retries or follow-up work can
   still come.
   */
  readonly isRunning: () => boolean;
  readonly settledCount: () => number;
  readonly turnCount: () => number;

  /**
   Whether the run's last assistant message said nothing, which is what tells a run that answered with no words from one that came
   back: the text a summary keeps is the last message that held any, so an empty last message cannot be read from it.
   */
  readonly lastAnswerWasEmpty: () => boolean;

  /**
   Whether the run's last assistant message ended in a tool call written out as text: it held no call of its own, and its text ended
   in call markup, whatever words stood before it. A call that was not made, which no earlier message can answer and
   `lastAssistantText` cannot show, because it keeps the text of the last message that held any.
   */
  readonly lastAnswerEndedInACallWrittenAsText: () => boolean;

  /**
   How many times the run has been sent the line that asks for a call written as text to be made again as a call, which bounds how
   many such lines it may be sent.
   */
  readonly continuationsAfterACallWrittenAsText: () => number;

  /**
   Counts the line that asks for a call written as text to be made again as a call, once it has been sent and Pi was not already in
   a turn that took it.
   */
  readonly countContinuationAfterACallWrittenAsText: () => void;

  /**
   How long the run has lasted, on the clock the feed records each tool call's start with, which is what the age of an open call
   is read from.
   */
  readonly millisecondsSoFar: () => number;

  /**
   Counts that the last-stretch steering message went, recording the moment for the summary.
   */
  readonly noteLastStretchBegan: () => void;

  /**
   Counts that the turn-cap steering message went, recording the moment and the turns it named for the summary.
   */
  readonly noteTurnStretchBegan: (turnsLeft: number,) => void;

  /**
   Notes the calls the report reserve cut for a report, which the summary carries.
   */
  readonly noteCallsCut: (calls: readonly CutCall[]) => void;

  /**
   Notes the calls the turn cap cut for a report, which the summary carries.
   */
  readonly noteTurnCapCallsCut: (calls: readonly CutCall[]) => void;

  /**
   Whether an assistant message that said words came after the report reserve cut the calls still open.
   */
  readonly reportAfterCallCut: () => boolean;

  /**
   Whether the report reserve cut calls and no assistant message that said words has come after the cut, so the report the cut
   asked for is still owed and a settled run cannot end `idle` or `empty-answer` yet.
   */
  readonly reportAfterCallCutOwed: () => boolean;

  /**
   Whether an assistant message that said words came after the turn cap asked for the report.
   */
  readonly reportAfterTurnCap: () => boolean;

  /**
   How many turns Pi started other than its own automatic retry attempts after a rate limit.
   */
  readonly turnsWithoutPiRetries: () => number;

  /**
   The tool calls Pi started and has not ended, oldest first: the call a reader waits on, and the one a run names when it passes the
   limit the finished runs give.
   */
  readonly openCalls: () => readonly OpenToolCall[];

  /**
   How long nothing has been heard or noted.
   */
  readonly silentMilliseconds: () => number;

  /**
   Writes one feed line, which also counts as activity: a message just delivered must not look like a long silence.
   */
  readonly note: (entry: PiRecord,) => void;

  /**
   Counts a prompt Pi handled without starting a run, for which no `agent_settled` will come.
   */
  readonly countHandledPrompt: () => void;

  /**
   Counts that Pi took the run's first prompt, which is the point after which work may have begun: a Pi that leaves after it is
   never started again.
   */
  readonly countPromptTaken: () => void;

  /**
   Whether Pi took the run's first prompt.
   */
  readonly promptTaken: () => boolean;

  /**
   Keeps what went wrong in the driver itself, for the summary.
   */
  readonly noteDriverFailure: (failure: string,) => void;

  /**
   Notes a command the driver ended for silent idleness, which the summary carries and the feed records.
   */
  readonly noteEndedCommand: (ended: EndedCommand,) => void;

  /**
   Keeps what the driver failed to read when it asked what the run left running, which the feed notes under its own name and the
   summary carries beside the end reason, or in place of one once those reads have failed for the span the driver allows them.
   */
  readonly noteWorkProblem: (failure: string,) => void;

  /**
   Why the feed is incomplete, when writing it failed. A run whose feed failed did not end clean.
   */
  readonly feedProblem: () => RunFailure;

  /**
   The error Pi settled on, when the last assistant message ended in one and nothing after it recovered.
   */
  readonly unrecoveredModelError: () => RunFailure;

  /**
   How many attempts after a model error the run has made, which bounds the retries it may still take.
   */
  readonly retriesTaken: () => number;

  /**
   How many times the run has asked its session to go on after a refusal for size, which bounds how many such asks it may make.
   */
  readonly asksToGoOnTaken: () => number;

  /**
   What Pi reported of a compaction that finished after the refusal the run's standing model error names, or that none came.
   */
  readonly compactionAfterTheRefusal: () => CompactionAfterARefusal;

  /**
   How many assistant messages have replied without an error, which tells an attempt sent before a reply from one sent after it.
   */
  readonly answersTaken: () => number;

  /**
   Notes an attempt after a model error on the feed, counts it for the summary, and takes the error it answers as answered, so the
   same error is never counted twice.
   */
  readonly countRetry: (retry: RetryTaken,) => void;
  readonly observe: (observation: EventObservation,) => void;
  readonly summarize: (ending: RunEnding,) => RunSummary;

  /**
   Finishes writing the feed.
   */
  readonly close: () => Promise<void>;
};
