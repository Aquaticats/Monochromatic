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
  type RefreshBeforeLoad,
  type RunARefresh,
} from './refreshing-the-pi-plugins-before-pi-loads-them.ts';
import {
  refreshLocalGeneratedFilesAndTell,
  type RunFileEnforcer,
} from './refreshing-the-local-generated-files-of-a-checkout.ts';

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

/**
 What a session is told about the code it keeps, after a line naming the files a rebuild changed.

 The refresh says of the files it rebuilt that "this start loads them", which is true of a start and not of the session that asked for
 the rebuild: every plugin of a session is imported before `session_start` fires, and Pi 1.7.0 does not import an extension module
 again on a reload, so this session keeps the code it loaded. That was measured on 2026-11-30 with a stand-in plugin whose built file
 was rewritten behind a running session: the probe extension under `extensions`, written in TypeScript, was evaluated again on a reload,
 and the built `.mjs` under `packages` was not, and its factory ran again from the module it had already imported. `README.md` says how
 that was measured and what replaces this sentence when a Pi release changes it.
 */
const WHAT_THIS_SESSION_KEEPS = 'pi plugins: this session imported its plugins before that rebuild,'
  + ' and Pi 1.7.0 keeps the plugin code it already imported across a reload,'
  + ' so this session runs the older files; a Pi started now runs the rebuilt ones';

//endregion Constants

//region Types

/**
 The events this plugin registers on, written here so this module imports nothing but Node.

 `session_start` carries the reason the session began, and `agent_settled` is Pi's final idle signal: `agent_end` is not one, because
 Pi may still retry, compact and retry, or continue with queued messages (`docs/extensions.md`, "agent_start / agent_end /
 agent_before_settle / agent_settled").
 */
export type PiEventName = 'session_start' | 'agent_settled';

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
 What a session is told, or that it is told nothing, which is the usual case: a session whose built files were current has nothing to
 hear about.
 */
export type WhatASessionIsTold =
  | {
    /**
     Nothing was rebuilt and nothing failed, so there is no line.
     */
    readonly kind: 'nothing';
  }
    | {
    /**
     The one message to show.
     */
      readonly message: string;

    /**
     A built file changed, so the line is information and the session owes a reload.
     */
      readonly kind: 'rebuilt';
    }
    | {
    /**
     The one message to show.
     */
      readonly message: string;

    /**
     The refresh refused or could not run, so the line is a warning and the session owes no reload.
     */
      readonly kind: 'refused';
    };

/**
 Whether this Pi still owes the session it is in a reload.

 One answer to one `session_start` is one line at most: Pi fires that event once for a session that begins, and the one other reason it
 fires it, `reload`, starts no refresh at all. So this state holds the reload and nothing about what was said.
 */
type StateOfTheSession = {
  /**
   Whether a reload is owed, which happens when the refresh changed a file while the agent was running.
   */
  reloadOwed: boolean;
};

//endregion Types

//region The line a session is told

/**
 Says whether the refresh did anything a session should hear about, and which kind of line it is.

 A session whose built files were already current is silent: the refresh prints nothing when it is asked to be quiet and has nothing to
 do, so an empty answer is the usual case and must not make a session noisy.

 @param outcome - what the refresh answered

 @returns the message and its kind, or that there is nothing to show

 @example
 ```ts
 const told = whatTheSessionGets({ outcome: { lines: ['pi plugins: 1 of 18 …'], problem: '', rebuilt: true }, },);
 ```
 */
export function whatTheSessionGets({ outcome, }: { readonly outcome: RefreshBeforeLoad; },): WhatASessionIsTold {
  if (outcome.problem
    .length
    > 0) {
    return {
      message: outcome.problem,
      kind: 'refused',
    };
  }
  if (outcome.lines
    .length
    === 0) {
    return { kind: 'nothing', };
  }
  if (outcome.rebuilt) {
    // A rebuild is the one state worth a second line: the refresh's own sentence is about a start, and this session is not one.
    return {
      message: [
        ...outcome.lines,
        WHAT_THIS_SESSION_KEEPS,
      ].join('\n',),
      kind: 'rebuilt',
    };
  }
  return {
    message: outcome.lines
      .join('\n',),
    kind: 'refused',
  };
}

/**
 The kind of notification a line is shown as, which a UI draws differently.

 @param told - the line a session is told

 @returns `info` for a rebuild and `warning` for a refusal, which is what Pi's notification call takes

 @example
 ```ts
 const kind = notificationKindOf({ told: { kind: 'rebuilt', message: '…' }, },);
 ```
 */
function notificationKindOf({ told, }: { readonly told: WhatASessionIsTold; },): 'info' | 'warning' {
  return (told.kind === 'rebuilt') ? 'info' : 'warning';
}

//endregion The line a session is told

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
     What this Pi has told its session, and whether that session still owes a reload.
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
        // A reload starts every plugin again and fires this event with reason `reload`. Starting a rebuild here would rebuild what the
        // reload just loaded, and an answer naming a changed file would ask for another reload, so this reason is the one that must do
        // nothing at all.
        if (reasonOf({ event, },) === REASON_OF_A_RELOAD) {
          return;
        }
        session.reloadOwed = false;
        void refreshAndTell({
          pi,
          context,
          session,
          entryUrl,
          ...(runRefresh === undefined ? {} : { runRefresh, }),
        },);
        void refreshLocalGeneratedFilesAndTell({
          context,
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
        if (!session.reloadOwed) {
          return;
        }
        askForAReload({
          pi,
          context,
          session,
        },);
      },
    );
  };
}

/**
 Runs the refresh for one session, shows what it answered, and asks for the reload a rebuilt file owes.

 Never thrown: a refusal is an answer like any other, and a session goes on with the plugins it loaded.

 @param pi - the extension API, used to send the reload

 @param context - the session's context, which shows the line and answers whether the agent is idle

 @param session - what this Pi has told its session, and whether it owes a reload

 @param entryUrl - the URL of the module holding this plugin, which names the checkout whose built files are refreshed

 @param runRefresh - how the refresh is started, which a test replaces

 @example
 ```ts
 await refreshAndTell({ pi, context, session, entryUrl: import.meta.url, runRefresh, },);
 ```
 */
async function refreshAndTell({
  pi,
  context,
  session,
  entryUrl,
  runRefresh,
}: {
  readonly pi: PiExtensionApi;
  readonly context: PiExtensionContext;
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
   The line this session is owed.
   */
  const told = whatTheSessionGets({ outcome, },);
  if (told.kind === 'nothing') {
    return;
  }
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
  askForAReload({
    pi,
    context,
    session,
  },);
}

/**
 Asks for the reload a rebuilt file owes, at once when the agent is idle and after the next settle when it is not.

 Pi cannot reload while the agent is running (`docs/extensions.md`, "ctx.reload()"), so a reload that arrives during a run is kept
 until `agent_settled`, which is Pi's final idle signal.

 @param pi - the extension API, used to send the reload

 @param context - the session's context, which answers whether the agent is idle

 @param session - what this Pi has told its session, and whether it owes a reload

 @example
 ```ts
 askForAReload({ pi, context, session, },);
 ```
 */
function askForAReload({
  pi,
  context,
  session,
}: {
  readonly pi: PiExtensionApi;
  readonly context: PiExtensionContext;
  readonly session: StateOfTheSession;
},): void {
  if (context.isIdle?.() !== true) {
    session.reloadOwed = true;
    return;
  }
  sendTheReload({
    pi,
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
