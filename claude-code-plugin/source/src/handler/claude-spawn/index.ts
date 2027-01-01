/**
 Claude Code multi-event hook for the claude-spawn plugin.
 
 Dispatches across SessionStart, Stop, SessionEnd, PreToolUse, PostToolUse,
 and PostToolUseFailure. SessionStart writes PID-to-session mapping, claims
 spawn ownership, and warns when the spawn-claude CLI is absent from PATH.
 Stop updates child
 `lastMessage` (child sessions) or consumes completed children by blocking
 with reason text (parent sessions). All other consuming events deliver
 completed-child results via `additionalContext`.
 
 @module
 */

import type {
  HookInput,
  HookOutputBase,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import type { ReadonlyDeep, } from 'type-fest';

import {
  completeChild,
  completedChildren,
  NOTHING_TO_REPORT,
} from '@monochromatic-dev/agent-harness-shared-agent-spawn/ts';

import { handleSessionStart, } from './hook-session-start.ts';
import {
  type Environment,
  spawnsDir,
} from './paths.ts';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  makeHookInputParser,
  makeJsonWriter,
  type JsonWriter,
  type Parser,
} from '../../runtime/handler-runtime.ts';

/**
 Module logger for the claude-spawn hook.
 */
const loggerForSpawn = tagged({ tag: 'claude-spawn', },);

/**
 Captured at module load. After rolldown bundles the source package into the
 per-plugin entry, this resolves to `${pluginRoot}/bundle/node/`, which
 {@link handleSessionStart} walks up two levels to recover the plugin root.
 */
const HOOK_DIR = import.meta.dirname;

/**
 Discriminated output union preserving the legacy wire convention:
 SessionStart can emit a non-JSON warning string while every other branch
 emits a JSON payload. The writer renders each variant verbatim.
 */
type ClaudeSpawnOutput = {
  kind: 'json';
  payload: unknown;
};

/**
 Updates a child's spawn state file when the Stop event reports a final
 assistant message. No-op if `CLAUDE_SPAWN_ID` is unset, the file is missing,
 or this session does not own the spawn record. The caller skips this when
 the Stop event carries no final message.
 
 @param sessionId - Claude Code session identifier of the child session
 
 @param lastMessage - text of the child's last assistant message
 
 @param env - environment values selecting the spawns directory and spawn ID
 */
async function updateChildOnStop(
  {
    sessionId,
    lastMessage,
    env = process.env,
  }: {
    readonly sessionId: string;
    readonly lastMessage: string;
    readonly env?: Environment;
  },
): Promise<void> {
  /**
   Spawn correlation id injected by the CLI when this Claude was a child; absent in normal runs.
   */
  const spawnId = env
    .CLAUDE_SPAWN_ID;
  if (spawnId === undefined)
    return;

  try {
    await completeChild({
      directory: spawnsDir(env,),
      spawnId,
      sessionId,
      lastMessage,
    },);
  }
  catch (error: unknown) {
    // A missing file is ordinary here: another hook already consumed this child,
    // or the spawn never had one. A parse or write failure is not, and it means
    // the child's final message is lost, so both are reported and only the
    // ordinary path stays quiet at the default log level.
    tagged({
      tag: updateChildOnStop.name,
      l: loggerForSpawn,
    },)
      .debug(`spawn state not updated for ${spawnId}: ${String(error,)}`,);
  }
}

/**
 Builds the appropriate hook response for a Stop event after any child-side
 file update has been performed.
 
 - On parent sessions with completed children and no in-flight stop hook,
   consumes completed children and returns a `block` decision carrying the
   formatted child-result text.
 - Otherwise returns an empty pass-through.
 
 @param event - parsed Stop {@link HookInput} event payload
 
 @param env - environment values selecting the spawns directory
 
 @returns block decision with child results, or empty pass-through
 */
async function stopResponse({
  event,
  env = process.env,
}: {
  readonly event: ReadonlyDeep<Extract<HookInput, { hook_event_name: 'Stop'; }>>;
  readonly env?: Environment;
},): Promise<ClaudeSpawnOutput> {
  if (!event.stop_hook_active) {
    /**
     Formatted child-result text consumed atomically; {@link NOTHING_TO_REPORT} when nothing pending.
     */
    const context = await completedChildren({
      directory: spawnsDir(env,),
      parentSessionId: event.session_id,
      consume: true,
    },);
    if (context !== NOTHING_TO_REPORT) {
      return {
        kind: 'json',
        payload: {
          decision: 'block',
          reason: context,
        },
      };
    }
  }
  /**
   Pass-through payload returned when no children have completed yet.
   */
  const empty: HookOutputBase = {};
  return {
    kind: 'json',
    payload: empty,
  };
}

/**
 Builds the additionalContext-bearing response for non-Stop, non-Session*
 delivery hooks (PreToolUse, PostToolUse, PostToolUseFailure, etc.), using
 the shared completed-child scan to look up pending results.
 
 @param event - any {@link HookInput} event other than SessionStart, Stop, SessionEnd
 
 @param env - environment values selecting the spawns directory
 
 @returns hook response carrying child-result text, or empty pass-through
 */
async function additionalContextResponse({
  event,
  env = process.env,
}: {
  readonly event: ReadonlyDeep<HookInput>;
  readonly env?: Environment;
},): Promise<ClaudeSpawnOutput> {
  /**
   Formatted child-result text consumed atomically; {@link NOTHING_TO_REPORT} when no completion is pending.
   */
  const context = await completedChildren({
    directory: spawnsDir(env,),
    parentSessionId: event.session_id,
    consume: true,
  },);
  if (context === NOTHING_TO_REPORT) {
    /**
     Pass-through payload returned when there is nothing to inject.
     */
    const empty: HookOutputBase = {};
    return {
      kind: 'json',
      payload: empty,
    };
  }
  return {
    kind: 'json',
    payload: {
      hookSpecificOutput: {
        hookEventName: event.hook_event_name,
        additionalContext: context,
      },
    },
  };
}

/**
 Dispatches on `hook_event_name` to one of four behaviors:
 SessionStart (raw text response), Stop (child update plus parent
 consume), SessionEnd (no-op), or a default consuming additionalContext
 delivery.
 
 @param event - parsed {@link HookInput} event from Claude Code
 
 @returns {@link ClaudeSpawnOutput} hook response for stdout
 
 @example
 ```ts
 claudeSpawnHandler({ hook_event_name: 'SessionEnd', session_id: 'abc', ... });
 ```
 */
async function claudeSpawnHandler(
  event: ReadonlyDeep<HookInput>,
): Promise<ClaudeSpawnOutput> {
  if (event.hook_event_name
    === 'SessionStart') {
    /**
     SessionStart output object, carrying a setup warning in `systemMessage`.
     */
    const payload = await handleSessionStart({
      sessionId: event.session_id,
      transcriptPath: event.transcript_path,
      hookDir: HOOK_DIR,
      env: process.env,
    },);
    return {
      kind: 'json',
      payload,
    };
  }
  if (event.hook_event_name
    === 'Stop') {
    if (event.last_assistant_message !== undefined) {
      await updateChildOnStop({
        sessionId: event.session_id,
        lastMessage: event.last_assistant_message,
        env: process.env,
      },);
    }
    return stopResponse({
      event,
      env: process.env,
    },);
  }
  if (event.hook_event_name
    === 'SessionEnd') {
    /**
     SessionEnd is a no-op for this plugin; return the empty pass-through.
     */
    const empty: HookOutputBase = {};
    return {
      kind: 'json',
      payload: empty,
    };
  }
  return additionalContextResponse({
    event,
    env: process.env,
  },);
}

/**
 Parses raw stdin as a {@link HookInput} (any union member; narrowed at dispatch).
 
 @example
 ```ts
 const event = claudeSpawnParser(await text(process.stdin));
 ```
 */
const claudeSpawnParser: Parser<HookInput> = makeHookInputParser<HookInput>();

/**
 Serializes the payload of {@link ClaudeSpawnOutput}, whose shape is the
 event's own, through the runtime's one JSON writer.
 */
const writeJsonPayload: JsonWriter<unknown> = makeJsonWriter<unknown>();

/**
 Renders the output to stdout as JSON without a trailing newline.
 
 @param output - {@link ClaudeSpawnOutput} handler result
 
 @returns text payload to write to stdout
 
 @mutates output - `JSON.stringify` may invoke hooks on JSON payload values.
 
 @example
 ```ts
 process.stdout.write(claudeSpawnWriter({ kind: 'json', payload: {} }));
 ```
 */
function claudeSpawnWriter(output: ClaudeSpawnOutput,): string {
  return writeJsonPayload(output.payload,);
}

export type { ClaudeSpawnOutput, };

export {
  claudeSpawnHandler,
  claudeSpawnParser,
  claudeSpawnWriter,
};
