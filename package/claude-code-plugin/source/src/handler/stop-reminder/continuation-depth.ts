/**
 Depth guard for forced continuation.
 
 Claude Code has its own cap, `CLAUDE_CODE_STOP_HOOK_BLOCK_CAP`, present in
 the 2.1.224 binary. It does not make this guard redundant, because it does
 not bound the expensive case. Runs whose agent produced no tool calls were
 overridden after nine consecutive blocks, while a run whose agent ran one
 shell command per continuation reached thirty-one and was never overridden.
 The platform cap therefore catches an idle loop and not a busy one, which is
 the loop that costs real money.
 
 The guard counts how many forced continuations have already happened since
 the last human turn and allows the stop once that reaches the limit. Counting
 comes from the transcript rather than a sidecar so there is no state to
 corrupt, no cleanup to miss, and resuming a session cannot lose the count.
 
 @module
 */

import type { TranscriptRecord, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';

import { transcriptBatches, } from './transcript-batches.ts';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  makeOwnedFileParser,
  type OwnedFileParser,
} from '../../runtime/handler-runtime.ts';

/**
 Marker identifying this hook's own forced-continuation feedback in a transcript.
 
 Matches the opening clause of {@link autoContinueReason}. Sharing the literal
 would couple the reason's wording to transcript parsing, so the marker is
 deliberately short enough to survive edits to the rest of the reason.
 */
const CONTINUATION_MARKER = 'You are stopping while tracked work may remain' as const;

/**
 Prefix Claude Code puts on the transcript record it feeds back to the model.
 
 Required alongside {@link CONTINUATION_MARKER} because each block writes the
 reason twice: once as this feedback record and once inside a
 `hook_blocking_error` attachment. Counting both double-counts every block,
 which halves the effective limit.
 */
const FEEDBACK_PREFIX = 'Stop hook feedback' as const;

/**
 Environment variable overriding {@link DEFAULT_MAX_DEPTH}.
 */
const MAX_DEPTH_ENV = 'MONOCHROMATIC_STOP_AUTO_CONTINUE_MAX' as const;

/**
 Forced continuations allowed per human turn before a stop is permitted.
 
 Chosen well above the observed productive range so ordinary work is never
 cut short, while still bounding a runaway. The measured live session used 14
 across its whole run and the busiest probe reached 31 without self-limiting.
 */
const DEFAULT_MAX_DEPTH = 25;

/**
 Size of one read, originally measured against a 3.4 MB session transcript.
 The owner chose to keep reading across windows until the current turn starts.
 A hard cutoff lost a previous block behind a large tool result.
 */
const TAIL_BYTES = 4_000_000;

/**
 Resolves the configured depth limit.
 
 @param rawSetting - value read from {@link MAX_DEPTH_ENV}
 
 @returns configured limit, or {@link DEFAULT_MAX_DEPTH} when unset or unparsable
 
 @example
 ```ts
 maxContinuationDepth('40'); // 40
 maxContinuationDepth(''); // 25
 ```
 */
function maxContinuationDepth(rawSetting: string,): number {
  /**
   Parsed limit; `Number` rejects blanks and words as `NaN`.
   */
  const parsed = Number(rawSetting.trim(),);

  if ((!Number.isInteger(parsed,))
    || (parsed < 1)) {
    return DEFAULT_MAX_DEPTH;
  }
  return parsed;
}

/**
 A user-role transcript entry is feedback only if it is the host's feedback envelope.

 @param record - one decoded Claude Code row

 @returns whether the row can be used as retry evidence
 */
function isFeedback(record: TranscriptRecord,): boolean {
  /**
   Hook feedback is a string. A tool result may quote that string but has its own envelope.
   */
  const content = record.message
    ?.content;
  return (record.type === 'user') && (record.isSidechain !== true)
    && (record.toolUseResult === undefined)
    && ((typeof content) === 'string')
    && content.startsWith(FEEDBACK_PREFIX,);
}

/**
 Reports whether a record is one of this hook's own forced-continuation blocks.
 
 Claude Code delivers the block reason as a user record whose whole content is
 a string opening with {@link FEEDBACK_PREFIX}. Requiring that shape excludes
 the paired `hook_blocking_error` attachment, which carries the same reason and
 would otherwise double every count.
 
 @param record - parsed transcript record
 
 @returns whether this record is a forced-continuation block
 
 @example
 ```ts
 isForcedContinuationRecord({ type: 'user', message: { content: 'Stop hook feedback:\nYou are stopping...' } });
 ```
 */
function isForcedContinuationRecord(record: TranscriptRecord,): boolean {
  /**
   Record content, only a string for the feedback records this counts.
   */
  const content = record
    .message
    ?.content;

  return isFeedback(record,) && ((typeof content) === 'string')
    && content.includes(CONTINUATION_MARKER,);
}

/**
 Reports a prompt that starts a new turn or human input received while one runs.
 
 Tool results also carry `type: 'user'`, and subagent branches repeat the
 origin marker, so both are excluded explicitly.
 
 @param record - parsed transcript record
 
 @returns whether this record closes the counting window
 
 @example
 ```ts
 isHumanTurnRecord({ type: 'user', origin: { kind: 'human' } }); // true
 ```
 */
function isHumanTurnRecord(record: TranscriptRecord,): boolean {
  if ((record.isSidechain === true) || (record.toolUseResult !== undefined))
    return false;
  if (record.type === 'attachment') {
    return (record.attachment
      ?.type
      === 'queued_command')
      && (record.attachment
        .origin
        ?.kind
        === 'human');
  }
  if (record.type !== 'user')
    return false;
  // Claude Code 2.1.346 in print mode marks the local SDK prompt with both IDs.
  // Hook feedback shares the prompt ID but has no turnPromptId and its rowSource is hook.
  return (record.origin
    ?.kind
    === 'human')
    || (('rowSource' in record) && (record.rowSource === 'local')
      && ('turnPromptId' in record)
      && ((typeof record.turnPromptId) === 'string')
      && ('promptId' in record)
      && (record.turnPromptId === record.promptId));
}

/**
 Pre-filter for all turn scans, including human commands queued during an active turn.

 @param line - raw transcript row to check before parsing

 @returns whether the record needs a human-input check

 @example
 ```ts
 mentionsTurnBoundary('{"origin":{"kind":"human"}}');
 ```
 */
export function mentionsTurnBoundary(line: string,): boolean {
  return line.includes('"human"',) || line.includes('"turnPromptId"',);
}

/**
 Parses one transcript line, or reports it as unreadable.
 
 @param line - raw JSONL line
 
 @returns parsed record, or {@link UNPARSABLE} for a truncated or partial line
 
 @example
 ```ts
 parseRecord('{"type":"user"}');
 ```
 */
function parseRecord(line: string,): TranscriptRecord | typeof UNPARSABLE {
  try {
    /**
     Syntactically valid JSON may still be a scalar or null, which cannot be a transcript record.
     */
    const record = parseTranscriptRecord(line,);
    return ((typeof record) === 'object') && (record !== null)
      && (!Array.isArray(record,)) ? record : UNPARSABLE;
  }
  catch (error: unknown) {
    // A truncated final line is normal while a session is live, so this is not a
    // warning; the caught value still names why the line could not be parsed.
    loggerForTranscript.debug(`skipping a transcript line that is not JSON: ${String(error,)}`,);
    return UNPARSABLE;
  }
}

/**
 Parser for one transcript line, asserted once for every reader in this folder.
 */
const parseTranscriptRecord: OwnedFileParser<TranscriptRecord> = makeOwnedFileParser<TranscriptRecord>();

/**
 Sentinel for a transcript line that is not valid JSON.
 
 A truncated final line is normal while a session is live, so this is an
 expected value rather than an error condition.
 */
const UNPARSABLE: unique symbol = Symbol('claude-code-plugin/stop-reminder/unparsable-transcript-line',);

/**
 Module logger for transcript reads.
 */
const loggerForTranscript = tagged({ tag: 'stop-reminder-transcript', },);

/**
 Sentinel for a newest-first transcript scan that reached the start of its
 window without any record producing a verdict.
 
 A unique symbol rather than `undefined`: a verdict may itself be falsy (a
 `false` "no work happened" answer is a real outcome), so absence needs a value
 no classifier can return.
 */
const SCAN_FINISHED: unique symbol = Symbol('stop-reminder/transcript-scan-found-no-verdict',);

/**
 Walks transcript records newest first, skipping blanks and unreadable lines,
 and returns the first verdict a caller's classifier produces.
 
 One owner for the scan shape the transcript readers share: index down from the
 end, read `lines[index] ?? ''`, skip blanks, parse, skip {@link UNPARSABLE},
 then classify. It lives beside {@link parseRecord} because that function
 already owns transcript-line parsing for every reader in this folder, so a
 separate module would import back into this one and close a loop.
 
 @param lines - transcript JSONL lines, oldest first
 
 @param acceptLine - cheap pre-filter; a line it rejects is never parsed, which
   keeps the scan to the handful of records that can change a verdict
 
 @param classifyRecord - returns a verdict to end the scan, or
   {@link SCAN_FINISHED} to keep looking at older records
 
 @returns the first verdict produced, or {@link SCAN_FINISHED} when the window
   held no such record
 
 @example
 ```ts
 const firstRecording = scanTranscriptNewestFirst({
   lines,
   classifyRecord: function classify(record) {
     return record.type === 'user' ? record : SCAN_FINISHED;
   },
 });
 ```
 */
function scanTranscriptNewestFirst<TVerdict,>(
  {
    lines,
    acceptLine,
    classifyRecord,
  }: {
    readonly lines: readonly string[];
    readonly acceptLine?: (line: string,) => boolean;
    readonly classifyRecord: (record: TranscriptRecord,) => TVerdict | typeof SCAN_FINISHED;
  },
): TVerdict | typeof SCAN_FINISHED {
  for (let index = lines.length - 1; index >= 0; index--) {
    /**
     Raw transcript line under inspection.
     */
    const line = lines[index] ?? '';

    if (line === '')
      continue;
    if ((acceptLine !== undefined) && (!acceptLine(line,)))
      continue;

    /**
     Parsed record, or the sentinel for a truncated line.
     */
    const record = parseRecord(line,);

    if (record === UNPARSABLE)
      continue;

    /**
     Verdict this record produced, or {@link SCAN_FINISHED} to keep scanning.
     */
    const verdict = classifyRecord(record,);

    if (verdict !== SCAN_FINISHED)
      return verdict;
  }
  return SCAN_FINISHED;
}

/**
 Cheap pre-filter for the depth scan: only a line mentioning either marker can
 change the outcome, so the scan parses a handful of records rather than the
 whole tail.
 
 @param line - raw transcript line
 
 @returns whether the line could be a block or a human turn
 
 @example
 ```ts
 mentionsCountableMarker('{"type":"user","origin":{"kind":"human"}}'); // true
 ```
 */
function mentionsCountableMarker(line: string,): boolean {
  return line.includes(CONTINUATION_MARKER,)
    || mentionsTurnBoundary(line,);
}

/**
 Counts forced continuations already issued since the last human turn.
 
 Scans transcript records newest first and stops at the first genuine human
 turn, so the count describes the current turn only.
 
 Both classifications parse the record rather than matching substrings. A
 substring test is wrong in both directions here, and both directions were
 observed on a real transcript: a tool result that printed `"kind":"human"`
 while inspecting transcripts ended the scan early and undercounted depth by
 nearly half, which lets the chain run past its limit; and any record quoting
 the block reason, including this repository's own documentation being read
 back, would otherwise count as a block that never happened.
 
 @param transcriptLines - transcript JSONL lines, oldest first
 
 @returns forced continuations since the last human turn
 
 @example
 ```ts
 continuationDepth(['{"type":"user","origin":{"kind":"human"}}']); // 0
 ```
 */
function continuationDepth(transcriptLines: readonly string[],): number {
  return (function countForcedContinuations(): number {
    /**
     Running count of this hook's own feedback records seen so far.
     */
    let depth = 0;

    scanTranscriptNewestFirst<number>({
      lines: transcriptLines,
      acceptLine: mentionsCountableMarker,
      classifyRecord: function classifyDepthRecord(record,): number | typeof SCAN_FINISHED {
        if (isForcedContinuationRecord(record,)) {
          depth += 1;
          return SCAN_FINISHED;
        }
        // A human turn closes the window; anything before it belongs to an
        // earlier turn, so the count reached here is the answer.
        return isHumanTurnRecord(record,) ? depth : SCAN_FINISHED;
      },
    },);
    return depth;
  })();
}

/**
 Reads the tail of a transcript and reports the current continuation depth.
 
 Failure to read is treated as depth zero rather than propagated: a hook that
 throws produces no stdout, which Claude Code reads as permission to stop, and
 silently disabling the response-quality detectors would be worse than
 over-counting by one turn.
 
 @param transcriptPath - filesystem path from the `Stop` event
 
 @returns forced continuations since the last human turn, or `0` when unreadable
 
 @example
 ```ts
 await continuationDepthAt('/home/user/.claude/projects/x/y.jsonl');
 ```
 */
async function continuationDepthAt(transcriptPath: string,): Promise<number> {
  return continuationDepth((await readTranscriptTail(transcriptPath,)).lines,);
}

/**
 The session tail plus evidence for the entire active turn.
 */
type TranscriptTail = {
  /**
   Tail lines, oldest first.
   */
  readonly lines: readonly string[];

  /**
   `true` when earlier bytes were skipped or the file could not be read.
   */
  readonly truncated: boolean;
  /**
   A failed read cannot authorize another retry.
   */
  readonly unavailable?: boolean;
  /**
   Only a recognized user turn or a genuine feedback row anchors a retry.
   */
  readonly retryEvidence?: boolean;
};

/**
 A real tool result absorbs the pending queue. A quotation cannot reset it.

 @param record - parsed Claude Code transcript record

 @returns whether a tool result reached the agent

 @example
 ```ts
 isToolResultRecord({ type: 'user', message: { content: [{ type: 'tool_result' }] } });
 ```
 */
export function isToolResultRecord(record: TranscriptRecord,): boolean {
  /**
   The tool result is a block in a user-role message.
   */
  const content = record.message
    ?.content;
  if ((record.type !== 'user') || (content === undefined)
    || ((typeof content) === 'string'))
    return false;
  return content.some(function isToolResult(block,) {
    return block.type === 'tool_result';
  },);
}

/**
 Reads the tail of a transcript as lines.
 
 Separated from the counters so one stop reads the file once and answers both
 the depth question and the progress question from the same bytes.
 
 A failed read is distinct from an empty file. A retry with either kind of
 missing history cannot assume this is the first attempt.
 
 @param transcriptPath - filesystem path from the `Stop` event
 
 @returns tail lines oldest first plus whether earlier bytes were skipped
 
 @example
 ```ts
 const { lines, truncated } = await readTranscriptTail(event.transcript_path);
 ```
 */
async function readTranscriptTail(transcriptPath: string,): Promise<TranscriptTail> {
  try {
    /**
     Keep the ordinary session tail for task replay and any older evidence of this turn.
     */
    const newestFirst: string[] = [];
    /**
     Records outside the session tail need only supply current-turn evidence.
     */
    let truncated = false;
    /**
     Empty or unrelated rows give no evidence that the retry counter can be reconstructed.
     */
    let retryEvidence = false;
    /**
     Only the latest result can invalidate an older queued notification. Never retain every tool output.
     */
    let keptQueueReset = false;
    for await (const batch of transcriptBatches({
      path: transcriptPath,
      chunkBytes: TAIL_BYTES,
    },)) {
      /**
       Stop reading older batches as soon as this one contains the boundary.
       */
      let reachedStart = false;
      for (const line of batch.newestFirst) {
        if (mentionsTurnBoundary(line,) || line.includes(FEEDBACK_PREFIX,)) {
          /**
           A quoted marker inside tool output cannot identify a new user turn.
           */
          const record = parseRecord(line,);
          if (record !== UNPARSABLE) {
            reachedStart ||= isHumanTurnRecord(record,);
            retryEvidence ||= reachedStart || isFeedback(record,);
          }
        }
        if (truncated && (!keptQueueReset)
          && line.includes('"tool_result"',)) {
          /**
           Retain the first real result outside the session window, not a tool name quoted in prose.
           */
          const record = parseRecord(line,);
          if ((record !== UNPARSABLE) && isToolResultRecord(record,)) {
            keptQueueReset = true;
            newestFirst.push(line,);
            continue;
          }
        }
        if ((!truncated) || reachedStart
          || line.includes('"queue-operation"',)
          || line.includes('"task-notification"',)
          || line.includes(FEEDBACK_PREFIX,)
          || line.includes('"tool_use"',)
          || line.includes('"task"',)
          || line.includes('"AskUserQuestion"',)
          || line.includes('"sections"',)
          || line.includes('repl-eval',)
          || line.includes('(dispatched #',))
          newestFirst.push(line,);
        if (truncated && reachedStart)
          break;
      }
      truncated ||= batch.hasEarlierBytes;
      if (reachedStart)
        break;
    }
    return {
      lines: newestFirst.toReversed(),
      truncated,
      retryEvidence,
    };
  }
  catch (error) {
    // stderr is safe here: stdout carries the hook protocol and must stay clean.
    process.stderr
      .write(`stop-reminder: transcript unavailable for retry checks: ${String(error,)}\n`,);
    return {
      lines: [],
      truncated: true,
      unavailable: true,
    };
  }
}

export type { TranscriptTail, };

export {
  CONTINUATION_MARKER,
  continuationDepth,
  continuationDepthAt,
  DEFAULT_MAX_DEPTH,
  FEEDBACK_PREFIX,
  isForcedContinuationRecord,
  isHumanTurnRecord,
  MAX_DEPTH_ENV,
  maxContinuationDepth,
  parseRecord,
  readTranscriptTail,
  SCAN_FINISHED,
  scanTranscriptNewestFirst,
  TAIL_BYTES,
  UNPARSABLE,
};
