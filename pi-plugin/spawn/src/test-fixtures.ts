/**
 Test harness helpers for spawn-pi extension tests.

 The fake Pi host is the shared one:
 `createFakeExtensionHost()` from
 `@monochromatic-dev/pi-shared-extension-verification`, which the extension's
 verification calls too. This package used to carry a member-by-member copy of
 its own, and the two copies drifted from every other plugin's; what stays here
 is what only spawn-pi's cases need, the lifecycle events and the extension
 context the handlers read.

 @module
 */

import type {
  AgentEndEvent,
  ExtensionContext,
  ExtensionHandler,
  SessionShutdownEvent,
  SessionStartEvent,
} from '@earendil-works/pi-coding-agent';

//region Handler types

/**
 Captured session-start handler type.
 */
export type SessionStartHandler = ExtensionHandler<SessionStartEvent>;

/**
 Captured session-shutdown handler type.
 */
export type SessionShutdownHandler = ExtensionHandler<SessionShutdownEvent>;

/**
 Captured agent-end handler type.
 */
export type AgentEndHandler = ExtensionHandler<AgentEndEvent>;

/**
 Notification sent through fake extension UI.
 */
type NotificationRecord = {
  /**
   Notification text.
   */
  readonly message: string;
  /**
   Notification severity.
   */
  readonly level: string;
};

/**
 Options for fake extension context creation.
 */
type ExtensionContextOptions = {
  /**
   Pi session id exposed by fake SessionManager.
   */
  readonly sessionId: string;
  /**
   Optional Pi session file exposed by fake SessionManager.
   */
  readonly sessionFile?: string;
  /**
   Working directory exposed through context.
   */
  readonly cwd?: string;
  /**
   Whether fake context should expose interactive UI.
   */
  readonly hasUI?: boolean;
  /**
   Notifications captured from fake UI, appended to the caller's array when given.
   */
  readonly notifications?: NotificationRecord[];
};

//endregion Handler types

//region Fake context and events

/**
 Creates minimal extension context for spawn-pi handler tests.
 
 @param options - fake {@link ExtensionContextOptions}.
 
 @returns fake extension context.
 
 @example
 ```typescript
 createExtensionContext({ sessionId: 'parent' });
 ```
 */
function createExtensionContext(options: Readonly<ExtensionContextOptions>,): ExtensionContext {
  /**
   Notification records shared with fake UI.
   */
  const notifications: NotificationRecord[] = options.notifications ?? [];

  /**
   Minimal context implementing members used by spawn-pi.
   */
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- fake context covers only members used by spawn-pi handlers.
  const ctx = {
    cwd: options.cwd
      ?? process.cwd(),
    hasUI: options.hasUI
      ?? false,
    sessionManager: {
      getSessionId() {
        return options.sessionId;
      },
      getSessionFile() {
        return options.sessionFile;
      },
    },
    ui: {
      notify(
        message: string,
        level: string,
      ) {
        notifications.push({
          message,
          level,
        },);
      },
    },
  } as unknown as ExtensionContext;

  return ctx;
}

/**
 Creates minimal session-start event.
 
 @returns fake session-start event.
 
 @example
 ```typescript
 createSessionStartEvent();
 ```
 */
function createSessionStartEvent(): SessionStartEvent {
  return {
    type: 'session_start',
    reason: 'startup',
  };
}

/**
 Creates minimal session-shutdown event.
 
 @returns fake session-shutdown event.
 
 @example
 ```typescript
 createSessionShutdownEvent();
 ```
 */
function createSessionShutdownEvent(): SessionShutdownEvent {
  return {
    type: 'session_shutdown',
    reason: 'quit',
  };
}

/**
 Creates minimal agent-end event.
 
 @param message - assistant text emitted by fake event.
 
 @returns fake agent-end event.
 
 @example
 ```typescript
 createAgentEndEvent('done');
 ```
 */
function createAgentEndEvent(message: string,): AgentEndEvent {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- test fixture matches AgentEndEvent fields consumed by spawn-pi.
  return {
    type: 'agent_end',
    messages: [
      {
        role: 'assistant',
        content: [
          {
            type: 'text',
            text: message,
          },
        ],
      },
    ],
  } as AgentEndEvent;
}

//endregion Fake context and events

export {
  createAgentEndEvent,
  createExtensionContext,
  createSessionStartEvent,
  createSessionShutdownEvent,
};

export type {
  NotificationRecord,
};
