/**
 The Pi extension that refreshes this repository's plugin built files from the session it belongs to, and reloads Pi's extensions when
 that refresh changed a file.

 Pi loads every extension of this repository from a built file in the main checkout, and only a run's start rebuilds it. A session a
 person starts by typing `pi` loads whatever the last run's start left: merge a fix, type `pi` half a minute later, and the session
 runs the code from before the merge and prints nothing about it.

 Pi awaits an extension's factory before it continues starting (`docs/extensions.md` of the installed
 `@earendil-works/pi-coding-agent` 1.7.0), so a rebuild done inside the factory would hold the person's start. This plugin therefore
 returns from its factory at once and starts the refresh from the session's `session_start` handler, in a child process. Pi also
 awaits every handler's returned promise (`dist/core/extensions/runner.js`, the `await handler(event, ctx)` of `emit`), so the handler
 starts the work and returns without waiting for it.

 What the session then does, in the three states the refresh has:

 - Nothing was rebuilt: nothing is shown and nothing reloads.
 - A built file changed: the refresh's own line is shown, and Pi's extensions are reloaded through a command of this plugin that calls
   `ctx.reload()`, sent once the agent is idle, because Pi cannot reload while the agent is running.
 - The refresh refused: its line is shown once in the session as a warning, and nothing reloads, because reloading would re-import the
   same older file and say nothing new.

 The refresh always runs in the checkout this plugin was loaded from, never in the folder Pi was started in, so a session started in
 another repository, or in a folder with no repository above it, refreshes this checkout just the same.

 A reload starts every plugin of the session again and fires `session_start` with reason `reload`, so this plugin's own handler would
 start another rebuild on its own reload. The handler checks that reason first and does nothing on it, which is what keeps a reload
 from ever starting another reload; the test that fail without that check is in `index.unit.test.ts`.

 `README.md` says where this plugin must sit in the settings to see the plugins it rebuilds, and what that rests on.

 @module
 */

import {
  refreshThePiPluginsBeforePiLoadsThem,
  type RunARefresh,
} from './refreshing-the-pi-plugins-before-pi-loads-them.ts';
import {
  NO_LIVE_SESSION_CONTEXT,
  refreshLocalGeneratedFilesAndTell,
  type LocalGeneratedFilesSessionContext,
  type RunFileEnforcer,
} from './refreshing-the-local-generated-files-of-a-checkout.ts';
import {
  isTheErrorPiThrowsForAStaleContext,
} from './the-error-pi-throws-for-a-stale-context.ts';
import {
  notificationKindOf,
  whatTheSessionGets,
} from './what-a-session-is-told-about-a-refresh.ts';

//region Constants

/**
 The command that reloads Pi's extensions, which this plugin registers and then sends to itself once the agent is idle.

 Pi hands a tool a context that cannot reload, and a `session_start` or `agent_settled` handler a context that cannot reload either:
 `ctx.reload()` is on the command context (`docs/extensions.md`, "ctx.reload()"). So the reload is a command of this plugin's own, sent
 as `/<name>` with `expandPromptTemplates`, which is how Pi dispatches an extension command from `pi.sendUserMessage`.
 */
export const RELOAD_COMMAND = 'refresh-before-load-reload';

/**
 The reason Pi gives `session_start` when it reloaded the session's extensions, which is the one reason that must not start a rebuild.
 */
const REASON_OF_A_RELOAD = 'reload';

//endregion Constants

//region Types

/**
 The events this plugin registers on, written here so this module imports nothing but Node.

 `session_start` carries the reason the session began, `agent_settled` is Pi's final idle signal (`agent_end` is not one, because Pi
 may still retry, compact and retry, or continue with queued messages), and `session_shutdown` fires before Pi invalidates the session's
 contexts (`docs/extensions.md`, "agent_start / agent_end / agent_before_settle / agent_settled" and "session_shutdown").
 */
export type PiEventName = 'session_start' | 'agent_settled' | 'session_shutdown';

/**
 A handler Pi calls for an event, with the context of the session it belongs to.

 A handler that starts work and returns is what this plugin needs: Pi awaits what a handler returns, so awaiting the refresh here would
 hold the session's start for the length of a build.
 */
export type PiEventHandler = (
  event: unknown,
  context: PiExtensionContext,
) => void;

/**
 A command handler, which Pi hands the context that can reload the session's extensions.
 */
export type PiCommandHandler = (
  args: string,
  context: PiCommandContext,
) => Promise<void>;

/**
 The part of Pi's extension API this plugin uses, written here so this module imports nothing but Node.

 Pi hands the factory its API; the UI belongs to the session, not the factory, which is why a line is shown from a handler.
 */
export type PiExtensionApi = {
  /**
   Registers a handler for an event, which Pi keeps until the session ends.
   */
  readonly on: (
    event: PiEventName,
    handler: PiEventHandler,
  ) => void;

  /**
   Registers a command, which a person types as `/<name>` and which `pi.sendUserMessage` can dispatch for this plugin.
   */
  readonly registerCommand: (
    name: string,
    options: {
      /**
       The one line Pi lists beside the command.
       */
      readonly description: string;

      /**
       What the command does when it runs.
       */
      readonly handler: PiCommandHandler;
    },
  ) => void;

  /**
   Sends a message to the session, which with `expandPromptTemplates` dispatches a command instead of asking the model anything.
   */
  readonly sendUserMessage: (
    content: string,
    options?: {
      /**
       Whether `/<name>` is dispatched as an extension command, which is the only way a handler can reach `ctx.reload()`.
       */
      readonly expandPromptTemplates?: boolean;
    },
  ) => void;
};

/**
 The part of a session context a line is shown through, and the idle question that decides when the reload may be sent.
 */
export type PiExtensionContext = {
  /**
   The Pi mode the session runs in, which decides what Pi keeps open while a background answer arrives.
   */
  readonly mode?: 'tui' | 'rpc' | 'json' | 'print';

  /**
   The folder the session opened in, which is the checkout whose local generated files this session refreshes.
   */
  readonly cwd?: string;

  /**
   The session's UI, which a session that was asked for no UI does not have.
   */
  readonly ui?: {
    /**
     Shows one line to the person, which the UI draws in the place it draws a notification.
     */
    readonly notify?: (
      message: string,
      kind: 'info' | 'warning',
    ) => void;
  };

  /**
   Whether the agent is idle, which Pi answers for every context and which is why the reload waits for it.
   */
  readonly isIdle?: () => boolean;
};

/**
 The context Pi hands a command handler, which is the one that can reload the session's extensions.

 `reload()` runs the same flow as `/reload`: it emits `session_shutdown` for this runtime, reloads the resources, and emits
 `session_start` with reason `reload` (`docs/extensions.md`, "ctx.reload()").
 */
export type PiCommandContext = PiExtensionContext & {
  /**
   Reloads extensions, skills, prompts, themes and context files.
   */
  readonly reload: () => Promise<void>;
};

/**
 The Pi API and session context Pi last handed this extension, together.

 Pi invalidates a captured context after a reload, a session replacement or a disposal, so an answer that arrives later must use the
 fresh context the next event carries, and must do nothing once `session_shutdown` has ended the session (`docs/extensions.md`,
 "Session replacement lifecycle and footguns").
 */
type LiveSession = {
  /**
   The extension API bound to the session the context belongs to.
   */
  readonly pi: PiExtensionApi;

  /**
   The fresh context Pi handed the most recent event.
   */
  readonly context: PiExtensionContext;
};

/**
 Whether this Pi still owes the session it is in a reload, and which session is live now.

 One answer to one `session_start` is one line at most: Pi fires that event once for a session that begins, and the one other reason it
 fires it, `reload`, starts no refresh at all. So this state holds the reload debt and the fresh session target every pending answer uses.
 */
type StateOfTheSession = {
  /**
   Whether a reload is owed, which happens when the refresh changed a file while the agent was running.
   */
  reloadOwed: boolean;

  /**
   The current session target, absent before a session starts and cleared when Pi tears the session down.
   */
  live?: LiveSession;
};

//endregion Types

//region The reason a session began

/**
 The reason Pi gives the `session_start` this handler was called with.

 @param event - the event Pi handed the handler, whose shape this module reads rather than assumes

 @returns the reason, or an empty string when the event carries none

 @example
 ```ts
 const reason = reasonOf({ event: { type: 'session_start', reason: 'reload' }, },);
 ```
 */
function reasonOf({ event, }: { readonly event: unknown; },): string {
  if ((typeof event) !== 'object') {
    return '';
  }
  if ((event === null) || (!('reason' in event))) {
    return '';
  }
  return (typeof event.reason) === 'string' ? event.reason : '';
}

//endregion The reason a session began

//region Extension entry point

/**
 Builds the extension factory, with the refresh a test replaces.

 The factory starts nothing: it registers the command that reloads the session and the two handlers, and returns. Pi awaits what a
 factory returns before it continues starting, so a refresh begun here would be a wait in front of every Pi start.

 @param entryUrl - the URL of the module that holds this plugin, which names the checkout whose built files are refreshed

 @param runRefresh - how the refresh is started, which a test replaces with an answer of its own

 @returns Pi's extension factory, which returns at once

 @example
 ```ts
 const factory = factoryOf({ entryUrl: import.meta.url, },);
 ```
 */
export function factoryOf({
  entryUrl,
  runRefresh,
  runFileEnforcer,
}: {
  readonly entryUrl: string;
  readonly runRefresh?: RunARefresh;
  readonly runFileEnforcer?: RunFileEnforcer;
},): (pi: PiExtensionApi,) => void {
  return function refreshBeforeLoad(pi: PiExtensionApi,): void {
    /**
     What this Pi has told its session, whether that session still owes a reload, and the fresh target Pi last handed over.
     */
    const session: StateOfTheSession = { reloadOwed: false, };
    pi.registerCommand(
      RELOAD_COMMAND,
      {
        description: 'Reload Pi\'s extensions after this session\'s start rebuilt the plugin files',
        /**
         Reloads Pi's extensions, which is the one thing a handler cannot do for itself.
         */
        async handler(
          _commandArguments,
          commandContext: PiCommandContext,
        ) {
          session.reloadOwed = false;
          await commandContext.reload();
        },
      },
    );

    pi.on(
      'session_start',
      function startTheRefreshForThisSession(
        event,
        context,
      ) {
        // Pi hands a fresh context on every session start, including the reload that starts a new extension instance. Keep it so an
        // answer that outlives a session replacement is shown to the session that is live now.
        session.live = {
          pi,
          context,
        };
        // A reload starts every plugin again and fires this event with reason `reload`. Starting a rebuild here would rebuild what the
        // reload just loaded, and an answer naming a changed file would ask for another reload, so this reason is the one that must do
        // nothing else at all.
        if (reasonOf({ event, },) === REASON_OF_A_RELOAD) {
          session.reloadOwed = false;
          return;
        }
        session.reloadOwed = false;
        void refreshAndTell({
          session,
          entryUrl,
          ...(runRefresh === undefined ? {} : { runRefresh, }),
        },);
        void refreshLocalGeneratedFilesAndTell({
          context,
          currentContext: function theLiveSessionContext(): LocalGeneratedFilesSessionContext | typeof NO_LIVE_SESSION_CONTEXT {
            /**
             The session target, absent after Pi tore the session down.
             */
            const { live } = session;
            if (live === undefined)
              return NO_LIVE_SESSION_CONTEXT;
            return live.context;
          },
          ...(runFileEnforcer === undefined ? {} : { run: runFileEnforcer, }),
        },);
      },
    );
    pi.on(
      'agent_settled',
      function sendTheReloadOwed(
        _event,
        context,
      ) {
        session.live = {
          pi,
          context,
        };
        if (!session.reloadOwed) {
          return;
        }
        askForAReload({ session, },);
      },
    );
    pi.on(
      'session_shutdown',
      function forgetTheSession() {
        // Pi invalidates the session's contexts after this event, so a background answer that arrives later has no context to use.
        session.reloadOwed = false;
        delete session.live;
      },
    );
  };
}

/**
 Runs the refresh for one session, shows what it answered, and asks for the reload a rebuilt file owes.

 Never thrown: a refusal is an answer like any other, and a session goes on with the plugins it loaded. An answer that arrives after
 Pi tore the session down is dropped, and one that arrives after a session replacement uses the fresh target Pi handed over.

 @param session - what this Pi has told its session, its reload debt, and the live session target

 @param entryUrl - the URL of the module holding this plugin, which names the checkout whose built files are refreshed

 @param runRefresh - how the refresh is started, which a test replaces

 @example
 ```ts
 await refreshAndTell({ session, entryUrl: import.meta.url, runRefresh, },);
 ```
 */
async function refreshAndTell({
  session,
  entryUrl,
  runRefresh,
}: {
  readonly session: StateOfTheSession;
  readonly entryUrl: string;
  readonly runRefresh?: RunARefresh;
},): Promise<void> {
  /**
   What the refresh answered.
   */
  const outcome = await refreshThePiPluginsBeforePiLoadsThem({
    entryUrl,
    ...(runRefresh === undefined ? {} : { runRefresh, }),
  },);
  /**
   The session Pi last handed over, which is absent when the session was torn down while the refresh ran.
   */
  const { live } = session;
  if (live === undefined) {
    return;
  }
  try {
    /**
     The line this session is owed.
     */
    const told = whatTheSessionGets({ outcome, },);
    if (told.kind === 'nothing') {
      return;
    }
    /**
     The session's own context, whose UI shows a line.
     */
    const { context } = live;
    /**
     The session's own way of showing a line, which a session with no UI does not have.
     */
    const notify = context.ui
      ?.notify;
    notify?.(
      told.message,
      notificationKindOf({ told, },),
    );
    if (told.kind !== 'rebuilt') {
      return;
    }
    askForAReload({ session, },);
  }
  catch (error) {
    // Pi invalidated this runtime before its shutdown reached the pending answer; no session is left to show it to.
    if (!isTheErrorPiThrowsForAStaleContext({ error, },)) {
      throw error;
    }
    delete session.live;
  }
}

/**
 Asks for the reload a rebuilt file owes, at once when the agent is idle and after the next settle when it is not.

 Pi cannot reload while the agent is running (`docs/extensions.md`, "ctx.reload()"), so a reload that arrives during a run is kept
 until `agent_settled`, which is Pi's final idle signal.

 @param session - what this Pi has told its session, its reload debt, and the live session target

 @example
 ```ts
 askForAReload({ session, },);
 ```
 */
function askForAReload({ session, }: { readonly session: StateOfTheSession; },): void {
  /**
   The session Pi last handed over, which is absent when the session was torn down before the question.
   */
  const { live } = session;
  if (live === undefined) {
    return;
  }
  /**
   The session's own context, which answers whether the agent is idle.
   */
  const { context } = live;
  if (context.isIdle?.() !== true) {
    session.reloadOwed = true;
    return;
  }
  sendTheReload({
    pi: live.pi,
    session,
  },);
}

/**
 Sends the reload command to the session, which Pi dispatches as this plugin's command and which calls `ctx.reload()` there.

 @param pi - the extension API, used to send the command

 @param session - what this Pi has told its session, whose debt this pays

 @example
 ```ts
 sendTheReload({ pi, session, },);
 ```
 */
function sendTheReload({
  pi,
  session,
}: {
  readonly pi: PiExtensionApi;
  readonly session: StateOfTheSession;
},): void {
  session.reloadOwed = false;
  pi.sendUserMessage(
    `/${RELOAD_COMMAND}`,
    { expandPromptTemplates: true, },
  );
}

/**
 This plugin's factory, built from the entry of the module it sits in: the checkout this plugin was loaded from is the checkout whose
 built files it refreshes.
 */
const refreshBeforeLoad: (pi: PiExtensionApi,) => void = factoryOf({ entryUrl: import.meta.url, },);

export default refreshBeforeLoad;

//endregion Extension entry point

export {
  checkoutOf,
  linesOfTheAnswer,
  refreshEntryOf,
  refreshThePiPluginsBeforePiLoadsThem,
} from './refreshing-the-pi-plugins-before-pi-loads-them.ts';
export {
  whatTheSessionGets,
} from './what-a-session-is-told-about-a-refresh.ts';
export type {
  WhatASessionIsTold,
} from './what-a-session-is-told-about-a-refresh.ts';
export type {
  AnswerOfARefresh,
  RefreshBeforeLoad,
  RunARefresh,
} from './refreshing-the-pi-plugins-before-pi-loads-them.ts';
export {
  comparablePathOf,
  extensionsIn,
  isTheFirstExtension,
  positionOf,
  readSettingsOf,
  settingsFolderOf,
  settingsPathIn,
  SettingsFileUnreadableError,
  withTheExtensionFirst,
  withoutTheExtension,
  writeSettingsOf,
} from './the-first-extension-of-the-pi-settings.ts';
export {
  errorEventIn,
  FILE_ENFORCER_CONFIG_FILE_NAME,
  LOCAL_GENERATED_FILES_TIMEOUT_MS,
  refreshLocalGeneratedFilesAndTell,
  refreshTheLocalGeneratedFiles,
  runFileEnforcer,
  warningLineOf,
} from './refreshing-the-local-generated-files-of-a-checkout.ts';
export type {
  LocalGeneratedFilesRun,
  RunFileEnforcer,
} from './refreshing-the-local-generated-files-of-a-checkout.ts';
