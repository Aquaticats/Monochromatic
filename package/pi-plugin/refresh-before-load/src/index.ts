/**
 The Pi extension that rebuilds this repository's changed plugin built files inside its factory, before Pi imports the plugins that
 follow it, and never reloads Pi.

 Pi loads every extension of this repository from a built file in the main checkout, and nothing rebuilds it at a hand-started Pi's
 start. Pi imports extension modules one at a time in settings order and awaits each factory before it moves on to the next module
 (`dist/core/extensions/loader.js:597-610` and `:551-565` of the installed `@earendil-works/pi-coding-agent` 1.10.0), and the
 settings entry of this plugin ranks ahead of a package entry (`dist/core/package-manager.js:66-85`). So a refresh awaited here finishes
 before the later plugins' modules are imported, and those imports read the rebuilt files.

 What the factory does, in the three states the refresh has:

 - Nothing was rebuilt: it says nothing and returns at once.
 - A built file changed: the refresh's own line is kept, and the session's `session_start` shows it once as information.
 - The refresh refused or could not run: the line is logged to standard error, and Pi goes on with the builds that exist.

 The refresh always runs in the checkout this plugin was loaded from, never in the folder Pi was started in, so a session started in
 another repository, or in a folder with no repository above it, refreshes this checkout just the same.

 The local generated files of the checkout the session opened in are still refreshed from `session_start` in the background, with the
 stale-context guards that drop a late warning after Pi tore the session down or show it on the fresh context Pi hands over.

 `README.md` says where this plugin must sit in the settings, what that rests on, and how it was measured.

 @module
 */

import {
  stderr,
} from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  refreshThePiPluginsBeforePiLoadsThem,
  type RefreshBeforeLoad,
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
  whatTheSessionGets,
} from './what-a-session-is-told-about-a-refresh.ts';

//region Constants

/**
 The reason Pi gives `session_start` when it reloaded the session's extensions, which starts no local generated files write.
 */
const REASON_OF_A_RELOAD = 'reload';

//endregion Constants

//region Types

/**
 The events this plugin registers on, written here so this module imports nothing Pi types.

 `session_start` carries the fresh context a line is shown through and starts the background refresh of local generated files, and
 `session_shutdown` fires before Pi invalidates the session's contexts (`docs/extensions.md`, "session_start" and "session_shutdown").
 */
export type PiEventName = 'session_start' | 'session_shutdown';

/**
 A handler Pi calls for an event, with the context of the session it belongs to.
 */
export type PiEventHandler = (
  event: unknown,
  context: PiExtensionContext,
) => void;

/**
 The part of Pi's extension API this plugin uses, written here so this module imports nothing Pi types.

 Pi hands the factory its API; a factory has no UI, which is why a rebuilt line is kept until `session_start` hands a context through
 which it is shown.
 */
export type PiExtensionApi = {
  /**
   Registers a handler for an event, which Pi keeps until the session ends.
   */
  readonly on: (
    event: PiEventName,
    handler: PiEventHandler,
  ) => void;
};

/**
 The part of a session context a line is shown through and the folder a session opened in names.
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
};

/**
 The session target Pi last handed this extension, together with a rebuilt line that session still has to be shown.

 Pi invalidates a captured context after a reload, a session replacement or a disposal, so an answer that arrives later must use the
 fresh context the next event carries, and must do nothing once `session_shutdown` has ended the session (`docs/extensions.md`,
 "Session replacement lifecycle and footguns").
 */
type StateOfTheSession = {
  /**
   The refresh's line about what it rebuilt, held from the factory until `session_start` shows it once.
   */
  rebuiltMessage?: string;

  /**
   The fresh context Pi handed the most recent session event, absent before a session starts and cleared when Pi tears the session
   down.
   */
  live?: {
    readonly context: PiExtensionContext;
  };
};

/**
 Writes one diagnostic line, which a test replaces so no case writes to the real standard error stream.
 */
export type LogALine = (line: string) => void;

//endregion Types

//region Saying what happened

/**
 Writes one line to standard error, where Pi's own diagnostics and the refresh command's lines go.

 @param line - the diagnostic line without its newline

 @example
 ```ts
 writeToStandardError('pi plugins: the refresh stopped');
 ```
 */
function writeToStandardError(line: string,): void {
  stderr.write(`${line}\n`,);
}

/**
 Turns one refresh answer into what the session is shown and what is logged.

 A rebuilt file gives the session the refresh's own line, kept until `session_start`. A refusal or a failure gives the log the line
 naming it, and nothing is shown in the session: Pi goes on with the builds that exist.

 @param session - what this Pi has told its session and the line it still has to show

 @param outcome - what the refresh answered

 @param log - where a refusal or failure line goes

 @example
 ```ts
 tellAboutTheRefresh({ session, outcome, log: writeToStandardError },);
 ```
 */
function tellAboutTheRefresh({
  session,
  outcome,
  log,
}: {
  readonly session: StateOfTheSession;
  readonly outcome: RefreshBeforeLoad;
  readonly log: LogALine;
},): void {
  /**
   The line the session is owed, or that it is owed nothing.
   */
  const told = whatTheSessionGets({ outcome, },);
  if (told.kind === 'rebuilt') {
    session.rebuiltMessage = told.message;
    return;
  }
  /**
   What the log should hear about a refusal or a failure, which is empty when the refresh had nothing to report.
   */
  const failure = outcome.problem !== '' ? outcome.problem : outcome.lines
    .join('\n',);
  if (failure !== '') {
    log(failure,);
  }
}

/**
 Shows one line through the session's live context, dropping it when Pi already tore the session down.

 @param session - what this Pi has told its session and the context it last handed over

 @param line - the one line to show

 @param kind - how the UI draws the line

 @example
 ```ts
 showToTheSession({ session, line: 'pi plugins: …', kind: 'info' },);
 ```
 */
function showToTheSession({
  session,
  line,
  kind,
}: {
  readonly session: StateOfTheSession;
  readonly line: string;
  readonly kind: 'info' | 'warning';
},): void {
  /**
   The session Pi last handed over, which is absent when the session was torn down already.
   */
  const { live } = session;
  if (live === undefined) {
    return;
  }
  try {
    /**
     The session's own way of showing a line, which a session with no UI does not have.
     */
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
      line,
      kind,
    );
  }
  catch (error) {
    // Pi invalidated this runtime before its shutdown reached the line; no session is left to show it to.
    if (!isTheErrorPiThrowsForAStaleContext({ error, },)) {
      throw error;
    }
    delete session.live;
  }
}

//endregion Saying what happened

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
 Builds the extension factory, with the refresh and the log a test replaces.

 The factory registers the session handlers, awaits the refresh, and returns. Pi awaits what a factory returns before it imports the
 next extension module, so a changed plugin is already rebuilt when the next one is imported.

 @param entryUrl - the URL of the module that holds this plugin, which names the checkout whose built files are refreshed

 @param runRefresh - how the refresh is started, which a test replaces with an answer of its own

 @param runFileEnforcer - how the background local generated files write is started, which a test replaces

 @param log - where a refusal or failure line goes, which a test replaces so no case writes to standard error

 @returns Pi's extension factory, which resolves once this start's refresh has answered

 @example
 ```ts
 const factory = factoryOf({ entryUrl: import.meta.url, },);
 await factory(pi);
 ```
 */
export function factoryOf({
  entryUrl,
  runRefresh,
  runFileEnforcer,
  log = writeToStandardError,
}: {
  readonly entryUrl: string;
  readonly runRefresh?: RunARefresh;
  readonly runFileEnforcer?: RunFileEnforcer;
  readonly log?: LogALine;
},): (pi: PiExtensionApi,) => Promise<void> {
  return async function refreshBeforeLoad(pi: PiExtensionApi,): Promise<void> {
    /**
     What this Pi has told its session, and the rebuilt line it still has to show.
     */
    const session: StateOfTheSession = {};
    pi.on(
      'session_start',
      function startTheSessionForThisSession(
        event,
        context,
      ) {
        // Pi hands a fresh context on every session start. Keep it so a late local-file warning is shown to the session that is live
        // now.
        session.live = { context, };
        /**
         The rebuilt line kept from the factory, which the first session start shows once.
         */
        const { rebuiltMessage, } = session;
        delete session.rebuiltMessage;
        if (rebuiltMessage !== undefined) {
          showToTheSession({
            session,
            line: rebuiltMessage,
            kind: 'info',
          },);
        }
        // A reload starts every plugin again; skipping the local-output write on it keeps a manual reload from paying for the walk
        // and write that a fresh session already did.
        if (reasonOf({ event, },) === REASON_OF_A_RELOAD) {
          return;
        }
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
      'session_shutdown',
      function forgetTheSession() {
        // Pi invalidates the session's contexts after this event, so a late answer has no context to use and a session that ended
        // before its start shows nothing.
        delete session.rebuiltMessage;
        delete session.live;
      },
    );

    try {
      /**
       What this start's refresh answered.
       */
      const outcome = await refreshThePiPluginsBeforePiLoadsThem({
        entryUrl,
        ...(runRefresh === undefined ? {} : { runRefresh, }),
      },);
      tellAboutTheRefresh({
        session,
        outcome,
        log,
      },);
    }
    catch (error) {
      // A refresh that ended unexpectedly must not stop Pi from starting: log it and go on with the builds that exist.
      log(`the refresh of the Pi plugins could not be run before load: ${caughtValueText(error,)}`,);
    }
  };
}

/**
 This plugin's factory, built from the entry of the module it sits in: the checkout this plugin was loaded from is the checkout whose
 built files it refreshes.
 */
const refreshBeforeLoad: (pi: PiExtensionApi,) => Promise<void> = factoryOf({ entryUrl: import.meta.url, },);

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
