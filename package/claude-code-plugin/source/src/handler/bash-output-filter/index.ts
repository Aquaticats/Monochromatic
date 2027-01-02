import type {
  SessionStartInput,
  SessionStartOutput,
  PostToolUseInput,
  PostToolUseOutput,
  PreToolUseInput,
  PreToolUseOutput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import type { ReadonlyDeep, } from 'type-fest';

import {
  canMoveToBackground,
  clampedTimeout,
  DISABLE_BACKGROUND_TASKS_ENV,
  disabledBackgroundTasksWarning,
  isBlockingTimeoutEnabled,
  isTimeoutPolicyCall,
  withSleepPrefix,
} from './blocking-timeout.ts';
import {
  answerToAFinishedCommand,
  isBashToolInput,
} from './filtering-a-finished-command.ts';

import {
  makeHookInputParser,
  makeJsonWriter,
  type Parser,
  type JsonWriter,
} from '../../runtime/handler-runtime.ts';

/**
 Output returned for a supported hook event.
 */
type BashOutputFilterOutput = PostToolUseOutput | PreToolUseOutput | SessionStartOutput;

/**
 Input accepted from the plugin's PreToolUse, PostToolUse and SessionStart registrations.
 */
type BashOutputFilterInput = PostToolUseInput | PreToolUseInput | SessionStartInput;

/**
 Handles one startup event with its warning or nothing.
 @param event - parsed startup event
 @returns warning or empty answer
 @example
 ```ts
 bashOutputFilterHandler({ hook_event_name: 'SessionStart', source: 'startup', ... });
 ```
 */
function bashOutputFilterHandler(
  event: ReadonlyDeep<SessionStartInput>,
): SessionStartOutput;
/**
 Handles one tool call before it runs with a clamped timeout or nothing.
 @param event - parsed PreToolUse event
 @returns changed input or empty answer
 @example
 ```ts
 bashOutputFilterHandler({ hook_event_name: 'PreToolUse', tool_name: 'Bash', ... });
 ```
 */
function bashOutputFilterHandler(
  event: ReadonlyDeep<PreToolUseInput>,
): PreToolUseOutput;
/**
 Handles one finished command with its filtered output or nothing.
 @param event - parsed PostToolUse event
 @returns filtered output or empty answer
 @example
 ```ts
 await bashOutputFilterHandler({ hook_event_name: 'PostToolUse', tool_name: 'Bash', ... });
 ```
 */
function bashOutputFilterHandler(
  event: ReadonlyDeep<PostToolUseInput>,
): Promise<PostToolUseOutput>;
/**
 Handles any event this entry registers, returning its answer or a promise of it.
 @param event - parsed hook event
 @returns answer or a promise of it
 @example
 ```ts
 await bashOutputFilterHandler(event);
 ```
 */
function bashOutputFilterHandler(
  event: ReadonlyDeep<BashOutputFilterInput>,
): BashOutputFilterOutput | Promise<BashOutputFilterOutput>;
/**
 Handles the startup warning, the foreground timeout of Bash calls and the filtering of their output.

 SessionStart returns one warning when native background tasks are disabled while the timeout policy is enabled.
 PreToolUse applies the timeout policy:
 for a main-agent foreground call it clamps the timeout to at most one second
 and adds a no-op prefix to a leading `sleep` so a timeout moves it instead of stopping it.
 PostToolUse filters the output of a command that ended,
 also for native subagents and explicit background calls,
 and no command is changed for that.

 @param event - parsed {@link BashOutputFilterInput} event from Claude Code

 @returns startup warning, changed Bash input, filtered output, or nothing

 @example
 ```ts
 bashOutputFilterHandler({ hook_event_name: 'SessionStart', source: 'startup', ... });
 ```
 */
/**
 Handles the startup warning, the foreground timeout of Bash calls and the filtering of their output.

 SessionStart returns one warning when native background tasks are disabled while the timeout policy is enabled.
 PreToolUse applies the timeout policy:
 for a main-agent foreground call it clamps the timeout to at most one second
 and adds a no-op prefix to a leading `sleep` so a timeout moves it instead of stopping it.
 PostToolUse filters the output of a command that ended,
 also for native subagents and explicit background calls,
 and no command is changed for that.

 @param event - parsed {@link BashOutputFilterInput} event from Claude Code

 @returns startup warning, changed Bash input, filtered output, or nothing

 @example
 ```ts
 bashOutputFilterHandler({ hook_event_name: 'SessionStart', source: 'startup', ... });
 ```
 */
function bashOutputFilterHandler(
  event: ReadonlyDeep<BashOutputFilterInput>,
): BashOutputFilterOutput | Promise<BashOutputFilterOutput> {
  return bashOutputFilterHandlerWithSettings({
    event,
    env: process.env,
  },);
}

/**
 Handles one event with settings handed in by the caller.
 
 @param event - parsed {@link BashOutputFilterInput} event from Claude Code
 
 @param env - settings the filter reads instead of process environment
 
 @returns startup warning, changed Bash input, filtered output, or nothing
 
 @example
 ```ts
 bashOutputFilterHandlerWithSettings({ event, env: {} });
 ```
 */
function bashOutputFilterHandlerWithSettings({
  event,
  env,
}: {
  readonly event: ReadonlyDeep<BashOutputFilterInput>;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): BashOutputFilterOutput | Promise<BashOutputFilterOutput> {
  if (event.hook_event_name === 'SessionStart') {
    if ((event.source === 'startup')
      && isBlockingTimeoutEnabled(env,)
      && (env[DISABLE_BACKGROUND_TASKS_ENV] === '1')) {
      return { systemMessage: disabledBackgroundTasksWarning, };
    }
    return {};
  }

  if (event.hook_event_name === 'PostToolUse')
    return answerToAFinishedCommand(event,);

  if ((event.tool_name
    !== 'Bash') || (!isBashToolInput(event.tool_input,)))
    return {};

  /**
   Narrowed Bash input refined from the event by {@link isBashToolInput}.
   */
  const bashInput = event.tool_input;

  /**
   Whether the timeout policy changes this call: a main-agent foreground call with the policy enabled.
   */
  const policyCall = isTimeoutPolicyCall({
    ...(event.agent_id === undefined ? {} : { agentId: event.agent_id, }),
    ...(bashInput.run_in_background === undefined
      ? {}
      : { runInBackground: bashInput.run_in_background, }),
    env,
  },);

  if (!policyCall)
    return {};

  /**
   Command text, prefixed when Claude Code would see a leading `sleep`.
   */
  const command = canMoveToBackground(env,)
    ? withSleepPrefix(bashInput.command,)
    : bashInput.command;
  /**
   Timeout after the clamp.
   */
  const timeout = clampedTimeout({
    ...(bashInput.timeout === undefined ? {} : { timeout: bashInput.timeout, }),
    env,
  },);
  if ((command === bashInput.command) && (timeout === bashInput.timeout))
    return {};

  return {
    hookSpecificOutput: {
      hookEventName: 'PreToolUse',
      updatedInput: {
        ...bashInput,
        command,
        timeout,
      },
    },
  };
}

/**
 Parses raw stdin as a supported hook event.
 */
const bashOutputFilterParser: Parser<BashOutputFilterInput> = makeHookInputParser<BashOutputFilterInput>();

/**
 Serializes the handler output for stdout without a trailing newline.
 */
const bashOutputFilterWriter: JsonWriter<BashOutputFilterOutput> = makeJsonWriter<BashOutputFilterOutput>();

export type { BashOutputFilterOutput, };

export {
  bashOutputFilterHandler,
  bashOutputFilterHandlerWithSettings,
  bashOutputFilterParser,
  bashOutputFilterWriter,
};
