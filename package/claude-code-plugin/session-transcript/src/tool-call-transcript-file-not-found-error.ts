/**
 Error raised when no root or subagent transcript file of a session holds a
 named tool-call identifier.

 @module
 */

/**
 Failure of a transcript search whose tool-call identifier no file holds.
 */
class ToolCallTranscriptFileNotFoundError extends Error {
  /**
   Name that survives bundling for diagnostics.
   */
  override readonly name = 'ToolCallTranscriptFileNotFoundError';

  /**
   Tool call identifier that was searched for.
   */
  readonly toolUseId: string;

  /**
   Root session file whose session files were searched.
   */
  readonly sessionTranscriptPath: string;

  /**
   Builds the error naming the missing tool call and the searched session file.

   @param toolUseId - tool call identifier that was searched for

   @param sessionTranscriptPath - root session file whose files were searched

   @example
   ```ts
   throw new ToolCallTranscriptFileNotFoundError({ toolUseId: 'toolu_1', sessionTranscriptPath: '/session.jsonl' });
   ```
   */
  constructor({
    toolUseId,
    sessionTranscriptPath,
  }: {
    readonly toolUseId: string;
    readonly sessionTranscriptPath: string;
  },) {
    super(`No session or subagent file of ${sessionTranscriptPath} holds tool call ${toolUseId}`,);
    this.toolUseId = toolUseId;
    this.sessionTranscriptPath = sessionTranscriptPath;
  }
}

export { ToolCallTranscriptFileNotFoundError, };
