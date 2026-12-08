import type {
  ExtensionAPI,
  ExtensionContext,
  MessageEndEvent,
  ToolCallEvent,
  ToolResultEvent,
  TurnEndEvent,
} from '@earendil-works/pi-coding-agent';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  findSizeDismissal,
  type DismissalHit,
} from './detect.ts';
import { unitsOfMessage, } from './message-units.ts';
import {
  createShadowWriter,
  shadowLogPath,
} from './shadow-writer.ts';

/**
 Module logger for the pi cost-dismissal shadow.
 */
const logger = tagged({ tag: 'pi-cost-dismissal', },);

//region Extension

/**
 What the cost-dismissal extension registered while it was on:
 folds assistant prose for size dismissals
 and shadow-records them at the tool and turn boundaries.

 Nothing calls this while the extension is off; it stays for the fix, and so that turning the
 extension on again is one call from the default export.

 Everything runs on this machine and the record carries hashes and indexes
 only, so no reasoning text reaches the log or any provider.
 The extension records and never blocks.

 @param pi - pi extension API

 @example
 ```json
 { "packages": ["/var/home/user/Monochromatic/package/pi-plugin/cost-dismissal"] }
 ```
 */
export function recordCostDismissals(pi: ExtensionAPI,): void {
  /**
   Hits folded per session id.
   */
  const hitsBySession = new Map<string, DismissalHit[]>();
  /**
   Text units folded per session id.
   */
  const unitsBySession = new Map<string, number>();
  /**
   Writer for the shared shadow log.
   */
  const writer = createShadowWriter(shadowLogPath(process.env,),);

  /**
   Records one event's view of the session's hits.

   @param hookEvent - pi event name that produced the observation

   @param ctx - Extension context carrying the session

   @param toolName - Tool the dismissal preceded

   @param toolUseId - Identifier of the tool call
   */
  async function record(
    {
      hookEvent,
      ctx,
      toolName,
      toolUseId,
    }: {
      readonly hookEvent: string;
      readonly ctx: ExtensionContext;
      readonly toolName?: string;
      readonly toolUseId?: string;
    },
  ): Promise<void> {
    try {
      /**
       Session manager of the owning context.
       */
      const { sessionManager, } = ctx;
      /**
       Session the event belongs to.
       */
      const sessionId = sessionManager.getSessionId();
      await writer.append({
        sessionId,
        time: new Date().toISOString(),
        hookEvent,
        ...(toolName === undefined ? {} : { toolName, }),
        ...(toolUseId === undefined ? {} : { toolUseId, }),
        textBlocks: unitsBySession.get(sessionId,) ?? 0,
        hits: hitsBySession.get(sessionId,) ?? [],
      },);
    } catch (error) {
      logger.warn(`cost-dismissal shadow skipped: ${String(error,)}`,);
    }
  }

  pi.on(
    'message_end',
    function foldMessage(
      event: ForeignBorrowed<MessageEndEvent>,
      ctx: ExtensionContext,
    ) {
    /**
     Session the message belongs to.
     */
      const { sessionManager, } = ctx;
      /**
       Session the turn belongs to.
       */
      const sessionId = sessionManager.getSessionId();
    /**
     Assistant prose of the finished message.
     */
      const units = unitsOfMessage(event.message,);
      if (units.length > 0) {
        unitsBySession.set(
          sessionId,
          (unitsBySession.get(sessionId,) ?? 0) + units.length,
        );
      /**
       Hits of this message, appended to the session's.
       */
        const found: DismissalHit[] = [];
        for (const unit of units) found.push(...findSizeDismissal(unit,),);
        if (found.length > 0) {
          hitsBySession.set(
            sessionId,
            [
              ...(hitsBySession.get(sessionId,) ?? []),
              ...found
            ],
          );
        }
      }
      return undefined;
    },
  );
  pi.on(
    'tool_call',
    function recordIntent(
      event: ForeignBorrowed<ToolCallEvent>,
      ctx: ExtensionContext,
    ) {
      void record({
        hookEvent: 'tool_call',
        ctx,
        toolName: event.toolName,
        toolUseId: event.toolCallId,
      },);
      return undefined;
    },
  );
  pi.on(
    'tool_result',
    function recordCompletion(
      event: ForeignBorrowed<ToolResultEvent>,
      ctx: ExtensionContext,
    ) {
      void record({
        hookEvent: 'tool_result',
        ctx,
        toolUseId: event.toolCallId,
      },);
      return undefined;
    },
  );
  pi.on(
    'turn_end',
    function recordTurnEnd(
      _event: ForeignBorrowed<TurnEndEvent>,
      ctx: ExtensionContext,
    ) {
      void record({
        hookEvent: 'turn_end',
        ctx,
      },);
      return undefined;
    },
  );
}

/**
 Pi cost-dismissal extension, turned off on 2026-12-02: it registers no handler.

 The owner's word of that day covers it: "For now turn off cost-dismissal entirely.
 In the long term we'll fix it." At every recorded event the extension read the whole shadow
 log it shares with the Claude Code hook of the same name, which had grown to 318 MB, inside
 every Pi run that loaded it
 (`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`).

 A Pi run that loaded the extension before the change keeps the handlers it registered until
 it ends. To turn the extension on again, call {@link recordCostDismissals} here.

 @param _pi - pi extension API, which this function leaves untouched while the extension is off

 @example
 ```json
 { "packages": ["/var/home/user/Monochromatic/package/pi-plugin/cost-dismissal"] }
 ```
 */
export default function piCostDismissal(_pi: ExtensionAPI,): void {
  // Registers nothing: see this function's doc for why and for how to turn it on again.
}

//endregion

export type { ShadowLogTail, } from './shadow-log-tail.ts';

export type {
  ShadowLogIdentity,
  ShadowLogIdentityReader,
  ShadowLogTrim,
} from './shadow-log-trim.ts';

export type {
  ShadowRecord,
  ShadowWriter,
} from './shadow-writer.ts';

export {
  readShadowLogTail,
  SEEN_LOG_BYTES,
} from './shadow-log-tail.ts';

export {
  MEASURED_HITS_ONLY_BYTES_PER_DAY,
  SHADOW_LOG_KEPT_BYTES,
  SHADOW_LOG_KEPT_DAYS,
  SHADOW_LOG_MAX_BYTES,
  trimShadowLog,
} from './shadow-log-trim.ts';

export type { DismissalHit, } from './detect.ts';

export { findSizeDismissal, } from './detect.ts';

// The writer and the log path are exported for this package's own suite, which
// appends through the writer directly to hold the log's rule to both halves
// without waiting on a host's event timing (XPT).
export {
  createShadowWriter,
  shadowLogPath,
} from './shadow-writer.ts';
