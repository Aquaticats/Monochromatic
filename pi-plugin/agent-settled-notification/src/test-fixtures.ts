/**
 Pi lifecycle fixtures shared by the settled-notification unit tests and verifiers.

 The fake Pi host is the shared one,
 `createFakeExtensionHost()` from
 `@monochromatic-dev/pi-shared-extension-verification`, which the extension's
 verification calls too. This package used to carry a member-by-member copy of
 its own, and the two copies drifted from every other plugin's.

 Every event here carries the fields Pi's own `AgentSettledEvent` requires, and
 every handler invocation receives a handler context, so no suite can pass
 against an event shape Pi never delivers.

 @module
 */

import type {
  AgentSettledEvent,
  ExtensionContext,
  ExtensionHandler,
  SessionShutdownEvent,
} from '@earendil-works/pi-coding-agent';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';

//region Types

/**
 Lifecycle callback Pi registers for final agent settlement.
 */
export type AgentSettledHandler = ExtensionHandler<AgentSettledEvent>;

/**
 Lifecycle callback Pi registers for the end of a session, which it awaits before it quits.
 */
export type SessionShutdownHandler = ExtensionHandler<SessionShutdownEvent>;

/**
 Messages a recording logger captured, in call order.
 */
type RecordedLogCalls = {
  /**
   Messages logged at debug level.
   */
  readonly debug: readonly string[];

  /**
   Messages logged at warn level.
   */
  readonly warn: readonly string[];

  /**
   Messages logged at error level.
   */
  readonly error: readonly string[];
};

/**
 Logger that records its messages and the record it keeps appending to.
 */
type RecordingLoggerHarness = {
  /**
   Logger handed to the code under test.
   */
  readonly logger: Logger;

  /**
   Live view of the messages recorded so far.
   */
  readonly calls: RecordedLogCalls;
};

//endregion Types

//region Fixtures

/**
 Creates the settled-event value Pi delivers after a run finishes.

 @param aborted - whether a user abort ended the run instead of completion

 @returns settled event carrying every field Pi's contract requires

 @example
 ```ts
 createAgentSettledEvent({ aborted: false });
 ```
 */
function createAgentSettledEvent(
  {
    aborted,
  }: {
    readonly aborted: boolean;
  },
): AgentSettledEvent {
  return {
    type: 'agent_settled',
    aborted,
  };
}

/**
 Creates the event Pi delivers when a session ends.

 @param reason - why the session ends; only `quit` ends the process

 @returns shutdown event carrying every field Pi's contract requires

 @example
 ```ts
 createSessionShutdownEvent({ reason: 'quit' });
 ```
 */
function createSessionShutdownEvent(
  {
    reason,
  }: {
    readonly reason: SessionShutdownEvent['reason'];
  },
): SessionShutdownEvent {
  return {
    type: 'session_shutdown',
    reason,
  };
}

/**
 Creates the handler context Pi passes alongside every lifecycle event.

 Pi's `ExtensionContext` has no complete stand-in short of a live Pi runtime, so
 this returns an object carrying only the fields the extension's handlers read,
 asserted to the contract. That stays safe only while the handler reads nothing
 else from the context, which the extension does not.

 @param cwd - working folder Pi reports for the settled agent

 @returns extension context stub carrying the agent's working folder

 @example
 ```ts
 createExtensionContext({ cwd: '/work/agent-7', });
 ```
 */
function createExtensionContext(
  {
    cwd = '/work/agent-7',
  }: {
    readonly cwd?: string;
  } = {},
): ExtensionContext {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- Mirrors Pi's ExtensionContext at the fixture boundary; the settled handler reads only the working folder, so a stand-in carrying it keeps the handler's real call shape.
  return { cwd, } as unknown as ExtensionContext;
}

/**
 Discards a level this package's delivery decision never branches on.

 @param _message - message the recording logger deliberately leaves unobserved

 @example
 ```ts
 discardMessage('ignored');
 ```
 */
function discardMessage(_message: string,): void {
  // The recording logger observes nothing, so the message a caller hands it is left unread.
}

/**
 Reports an immediately completed flush, because a recording logger buffers nothing.

 @example
 ```ts
 await flushNothing();
 ```
 */
function flushNothing(): Promise<void> {
  return Promise.resolve();
}

/**
 Creates a logger that records debug, warn and error messages instead of writing them.

 Delivery outcomes and defects are the only levels this package decides on, so the
 fixture keeps them and discards the rest, which keeps a suite off the desktop sinks.

 @returns logger handed to the code under test plus the record it appends to

 @example
 ```ts
 const { logger, calls } = createRecordingLogger();
 ```
 */
function createRecordingLogger(): RecordingLoggerHarness {
  /**
   Messages logged at debug level, appended in call order.
   */
  const debug: string[] = [];

  /**
   Messages logged at warn level, appended in call order.
   */
  const warn: string[] = [];

  /**
   Messages logged at error level, appended in call order.
   */
  const error: string[] = [];

  /**
   Logger whose recorded levels stay inspectable after the call returns.
   */
  const logger: Logger = {
    debug: function recordDebug(message: string,): void {
      debug.push(message,);
    },
    error: function recordError(message: string,): void {
      error.push(message,);
    },
    fatal: discardMessage,
    flush: flushNothing,
    info: discardMessage,
    trace: discardMessage,
    warn: function recordWarn(message: string,): void {
      warn.push(message,);
    },
  };

  return {
    logger,
    calls: {
      debug,
      warn,
      error,
    },
  };
}

//endregion Fixtures

export {
  createAgentSettledEvent,
  createExtensionContext,
  createRecordingLogger,
  createSessionShutdownEvent,
};

export type {
  RecordedLogCalls,
  RecordingLoggerHarness,
};
