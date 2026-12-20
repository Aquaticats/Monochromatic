/**
 Error raised when a caller names an end record identifier a session file does
 not hold.

 @module
 */

/**
 Failure of a conversation read whose named end record is absent from the file.
 */
class ConversationEndRecordNotFoundError extends Error {
  /**
   Name that survives bundling for diagnostics.
   */
  override readonly name = 'ConversationEndRecordNotFoundError';

  /**
   End record identifier the caller named.
   */
  readonly endRecordUuid: string;

  /**
   Session file that was searched for the end record.
   */
  readonly transcriptPath: string;

  /**
   Builds the error naming the missing end record and the file.

   @param endRecordUuid - end record identifier the caller named

   @param transcriptPath - session file that was read

   @example
   ```ts
   throw new ConversationEndRecordNotFoundError({ endRecordUuid: 'u9', transcriptPath: '/session.jsonl' });
   ```
   */
  constructor({
    endRecordUuid,
    transcriptPath,
  }: {
    readonly endRecordUuid: string;
    readonly transcriptPath: string;
  },) {
    super(`Session file ${transcriptPath} holds no record with uuid ${endRecordUuid}`,);
    this.endRecordUuid = endRecordUuid;
    this.transcriptPath = transcriptPath;
  }
}

export { ConversationEndRecordNotFoundError, };
