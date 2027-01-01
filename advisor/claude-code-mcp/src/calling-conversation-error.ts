/**
 Error raised when the calling conversation cannot be traced to a session file
 and an end record.

 @module
 */

import type { CallingConversationFinderErrorKind, } from './calling-conversation-types.ts';

//region Error

/**
 Failure of the calling-conversation finder, carrying the kind of failure and
 the inputs that were looked for.

 The message is plain prose naming what was looked for and where, so a caller
 can report it without knowing the finder's internals.
 */
class CallingConversationFinderError extends Error {
  /**
   Name that survives bundling for diagnostics.
   */
  override readonly name = 'CallingConversationFinderError';

  /**
   Which refusal this is.
   */
  readonly kind: CallingConversationFinderErrorKind;

  /**
   Session id the finder was given from the environment.
   */
  readonly sessionId: string;

  /**
   Project folder the finder searched.
   */
  readonly projectFolder: string;

  /**
   Tool call id the finder was given from the request metadata.
   */
  readonly toolUseId: string;

  /**
   Builds the error with its kind, plain message and the inputs searched for.

   @param kind - which refusal this is

   @param message - plain prose naming what was looked for and where

   @param sessionId - session id from the environment

   @param projectFolder - project folder searched

   @param toolUseId - tool call id from the request metadata

   @example
   ```ts
   throw new CallingConversationFinderError({
     kind: 'session-folder-not-found',
     message: 'No Claude Code session folder...',
     sessionId: 'session-fixture',
     projectFolder: '/project',
     toolUseId: 'toolu_fixture',
   });
   ```
   */
  constructor({
    kind,
    message,
    sessionId,
    projectFolder,
    toolUseId,
  }: {
    readonly kind: CallingConversationFinderErrorKind;
    readonly message: string;
    readonly sessionId: string;
    readonly projectFolder: string;
    readonly toolUseId: string;
  },) {
    super(message,);
    this.kind = kind;
    this.sessionId = sessionId;
    this.projectFolder = projectFolder;
    this.toolUseId = toolUseId;
  }
}

//endregion Error

export { CallingConversationFinderError, };
