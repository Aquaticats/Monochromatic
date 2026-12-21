/**
 Observe Pi's actual tool sources and the resolved process extension settings.
 Local overrides can change while a session runs, so a warning is attached
 to the particular launch that saw the override.
 */

import type {
  ExtensionAPI,
  ExtensionContext,
  SessionStartEvent,
  ToolCallEvent,
  ToolResultEvent,
} from '@earendil-works/pi-coding-agent';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  EXTENSION,
  PROCESS_SHELL,
} from './artifacts.ts';
import { ResourceSetupError, } from './cgroup.ts';
import {
  fallbackNotice,
  terminalWarning,
} from './diagnostic.ts';
import { inheritedSession, } from './session-owner.ts';

//region What the host actually registered

/**
 The installed `@aliou/pi-processes` 0.14.0 answers this request synchronously.
 */
const CONFIG_REQUEST = 'processes:request:config';

/**
 Ask for the merged effective setting so project and in-memory choices both
 take precedence over the value originally written to the user's file.

 @param events - public bus of the current extension runtime

 @returns whether this launch will run through the installed process adapter

 @example
 ```ts
 activeProcessAdapter(pi.events);
 ```
 */
export function activeProcessAdapter(events: Pick<ExtensionAPI['events'], 'emit'>,): boolean {
  /**
   Absence of a handler is not evidence that the adapter is configured.
   */
  const response = { matches: false, };
  events.emit(
    CONFIG_REQUEST,
    {
      reply(config: unknown,): void {
        if (((typeof config) !== 'object') || (config === null)
          || (!('execution' in config))) return;
      /**
       Only the shell path matters to the launcher.
       */
        const { execution, } = config;
        response.matches = ((typeof execution) === 'object') && (execution !== null)
          && ('shellPath' in execution)
          && (execution.shellPath === PROCESS_SHELL);
      },
    },
  );
  return response.matches;
}

/**
 Keep diagnostics visible without corrupting CLI or RPC output.

 @param ctx - active terminal or headless context

 @param message - observed loss of a particular control
 */
function notify({
  ctx,
  message,
}: {
  readonly ctx: ExtensionContext;
  readonly message: string
},): void {
  if (ctx.hasUI) ctx.ui
    .notify(
    message,
    'warning',
    );
  else terminalWarning(message,);
}

/**
 Produce a warning only after checking live session evidence.

 @param surface - affected tool

 @param reason - unexpected tool source or effective shell override

 @returns message identifying what remains controlled
 */
async function warning({
  surface,
  reason,
}: {
  readonly surface: 'Bash' | 'managed process';
  readonly reason: string;
},): Promise<string> {
  try {
    await inheritedSession();
    return fallbackNotice({
      surface,
      error: new ResourceSetupError(reason,),
      parent: true,
    },);
  } catch (error) {
    tagged({ tag: warning.name, },)
      .debug(String(error,),);
    return fallbackNotice({
      surface,
      error: new ResourceSetupError(reason,),
      parent: false,
    },);
  }
}

/**
 Tell the user which setting to inspect without printing unrelated configuration.

 @returns message naming the adapter and all settings layers
 */
async function processWarning(): Promise<string> {
  return await warning({
    surface: 'managed process',
    reason: `pi-processes did not confirm execution.shellPath=${PROCESS_SHELL}. Check the user and project extensions/processes.json files and any in-memory override.`,
  },);
}

//endregion What the host actually registered

//region Session and call reporting

/**
 Inspect the active Bash tool at session startup and each process start at
 call time. A result is matched by its call id, including concurrent requests.

 @param pi - API that finished loading the extensions

 @example
 ```ts
 registerDiagnostics(pi);
 ```
 */
export function registerDiagnostics(pi: ExtensionAPI,): void {
  /**
   A changed setting must not affect an earlier invocation's result.
   */
  const warnings = new Map<string, string>();
  pi.on(
    'session_start',
    async function checkTools(
      _event: ForeignBorrowed<SessionStartEvent>,
      ctx,
    ) {
      warnings.clear();
    /**
     Only a competing source can replace the active Bash implementation.
     */
      const tools = pi.getAllTools();
    /**
     Pi reports the entry's file path in sourceInfo.
     */
      const bash = tools.find(function isBash(tool,) {
        return tool.name === 'bash';
      },);
      if ((bash !== undefined) && (bash.sourceInfo
        .path
        !== EXTENSION)) {
        notify({
          ctx,
          message: await warning({
            surface: 'Bash',
            reason: `The active bash tool comes from ${bash.sourceInfo
              .path}. Load ${EXTENSION} after other Bash overrides.`,
          },),
        },);
      }
      if (tools.some(function hasProcess(tool,) {
        return tool.name === 'process';
      },) && (!activeProcessAdapter(pi.events,)))
        notify({
          ctx,
          message: await processWarning(),
        },);
    },
  );
  pi.on(
    'tool_call',
    async function checkProcess(
      event: ForeignBorrowed<ToolCallEvent>,
      ctx,
    ) {
      if ((event.toolName !== 'process') || (event.input
        .action
        !== 'start')) return;
      if (activeProcessAdapter(pi.events,)) return;
    /**
     Save the same diagnostic for the operator and the model.
     */
      const message = await processWarning();
      warnings.set(
        event.toolCallId,
        message,
      );
      notify({
        ctx,
        message,
      },);
    },
  );
  pi.on(
    'tool_result',
    function reportOverride(event: ForeignBorrowed<ToolResultEvent>,) {
      if (event.toolName !== 'process') return {};
    /**
     The warning belongs to this call, even if settings have since changed.
     */
      const text = warnings.get(event.toolCallId,);
      if (text === undefined) return {};
      warnings.delete(event.toolCallId,);
      return { content: [
        {
          type: 'text' as const,
          text,
        },
        ...event.content,
      ], };
    },
  );
  pi.on(
    'session_shutdown',
    function forgetReports() {
      warnings.clear();
    },
  );
}

//endregion Session and call reporting
