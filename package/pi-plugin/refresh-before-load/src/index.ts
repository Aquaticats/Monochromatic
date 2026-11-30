/**
 The Pi extension that brings this repository's plugin built files up to date before Pi imports the next plugin.

 Pi loads every extension of this repository from a built file in the main checkout, and only a run's start rebuilds it. A session a
 person starts by typing `pi` loads whatever the last run's start left: merge a fix, type `pi` half a minute later, and the session
 runs the code from before the merge and prints nothing about it.

 This plugin is loaded from TypeScript source, so it has no built file and cannot itself be stale, and it runs the same refresh a
 start runs. What it rebuilt is shown in the session once the session exists: Pi gives an extension no UI while its factory runs
 (`pi.ui` was `undefined` there, measured 2026-11-30), so the line is sent from the `session_start` handler instead.

 `README.md` says where it must sit in the settings to be imported before the plugins it rebuilds, and what that rests on.

 @module
 */

import {
  refreshThePiPluginsBeforePiLoadsThem,
  type RefreshBeforeLoad,
  type RunARefresh,
} from './refreshing-the-pi-plugins-before-pi-loads-them.ts';

//region Types

/**
 The part of Pi's extension API this plugin uses, written here so this module imports nothing but Node.

 Pi hands the factory its API and gives a handler the context; a session with no UI, such as `pi --help`, gets a notification call that
 does nothing, which is why a UI is asked for rather than assumed.
 */
export type PiExtensionApi = {
  /**
   Registers a handler for a session event, which Pi keeps until the session ends.
   */
  readonly on: (
    event: 'session_start',
    handler: (
      event: unknown,
      context: PiExtensionContext,
    ) => void,
  ) => void;
};

/**
 The part of a session context a line is shown through.
 */
export type PiExtensionContext = {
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
 What a session is told, or that it is told nothing, which is the usual case: a start whose built files were current has nothing to say.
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
     Which kind of line it is, which a UI shows differently.
     */
      readonly kind: 'info' | 'warning';
    };

/**
 What one Pi start has already told its session, so a second session of the same Pi is not told the same line twice.
 */
export type WhatWasTold = {
  /**
   Whether the line was shown.
   */
  told: boolean;
};

//endregion Types

//region The line a session is told

/**
 Says whether the refresh did anything, and what to tell the session about it.

 A start that found every built file already current is silent: the refresh prints nothing when it is asked to be quiet and has
 nothing to do, so an empty answer is the usual case and must not make a start noisy.

 @param outcome - what the refresh answered

 @returns the message and its kind, or that there is nothing to show

 @example
 ```ts
 const told = showableOf({ outcome: { lines: ['pi plugins: rebuilt: rate-limit-fallback'], problem: '' }, },);
 ```
 */
export function showableOf({ outcome, }: { readonly outcome: RefreshBeforeLoad; },): WhatASessionIsTold {
  if (outcome.problem
    .length
    > 0) {
    return {
      message: outcome.problem,
      kind: 'warning',
    };
  }
  if (outcome.lines
    .length
    === 0) {
    return { kind: 'nothing', };
  }
  return {
    message: outcome.lines
      .join('\n',),
    kind: 'info',
  };
}

/**
 The message a session still owes, which is none once this Pi has shown it.

 @param showable - the message to show, and its kind

 @param told - whether this Pi has already told its session

 @returns the message to show, and which kind of line it is, or nothing when the line was shown already

 @example
 ```ts
 const owed = onceForTheSession({ showable, told: false },);
 ```
 */
function onceForTheSession({
  showable,
  told,
}: {
  readonly showable: WhatASessionIsTold;
  readonly told: boolean;
},): WhatASessionIsTold {
  if ((showable.kind === 'nothing') || told) {
    return { kind: 'nothing', };
  }
  return showable;
}

//endregion The line a session is told

//region Extension entry point

/**
 Builds the extension factory, with the refresh a test replaces.

 @param entryUrl - the URL of the module that holds this plugin, which names the checkout whose refresh runs

 @param runRefresh - how the refresh is started, which a test replaces with an answer of its own

 @returns Pi's extension factory

 @example
 ```ts
 const factory = factoryOf({ entryUrl: import.meta.url, },);
 ```
 */
export function factoryOf({
  entryUrl,
  runRefresh,
}: {
  readonly entryUrl: string;
  readonly runRefresh?: RunARefresh;
},): (pi: PiExtensionApi,) => Promise<void> {
  return async function refreshBeforeLoad(pi,): Promise<void> {
    /**
     What the refresh answered.
     */
    const outcome = await refreshThePiPluginsBeforePiLoadsThem({
      entryUrl,
      cwd: process.cwd(),
      ...(runRefresh === undefined ? {} : { runRefresh, }),
    },);
    /**
     The line a session is told, or that there is none.
     */
    const showable = showableOf({ outcome, },);
    if (showable.kind === 'nothing') {
      return;
    }
    /**
     What this Pi has already told its session, which one Pi start may only do once.
     */
    const told: WhatWasTold = { told: false, };
    /**
     Shows the line this Pi owes its session, once.
     */
    function showWhatWasRebuilt(
      { context, }: { readonly context: PiExtensionContext },
    ): void {
      /**
       The message this session still owes.
       */
      const owed = onceForTheSession({
        showable,
        told: told.told,
      },);
      /**
       The session's own way of showing a line, which a session with no UI does not have.
       */
      const notify = context.ui
        ?.notify;
      if ((owed.kind === 'nothing') || (notify === undefined)) {
        return;
      }
      told.told = true;
      notify(
        owed.message,
        owed.kind,
      );
    }
    pi.on(
      'session_start',
      function onSessionStart(
        _event: unknown,
        context: PiExtensionContext,
      ): void {
        showWhatWasRebuilt({ context, },);
      },
    );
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
