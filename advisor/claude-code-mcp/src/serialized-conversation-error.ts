/**
 Failure of serializing a conversation for the reviewer.

 @module
 */

//region Types

/**
 What kind of serialization input the writer could not handle.
 */
export type AdvisorSerializedConversationErrorKind =
  | 'empty-frame-nonce'
    | 'unknown-message-kind'
    | 'unknown-skip-reason'
    | 'unknown-tool-result-kind';

//endregion Types

//region Error

/**
 Failure of serializing a conversation into reviewer-readable text.

 @example
 ```ts
 throw new AdvisorSerializedConversationError({
   kind: 'unknown-message-kind',
   message: 'advisor conversation: unsupported message kind "audio"',
 });
 ```
 */
export class AdvisorSerializedConversationError extends Error {
  /**
   Which serialization input failed.
   */
  public readonly kind: AdvisorSerializedConversationErrorKind;

  /**
   Build a serialization failure.

   @param kind - which serialization input failed

   @param message - diagnostic failure message naming the offending value
   */
  public constructor(
    {
      kind,
      message,
    }: {
      readonly kind: AdvisorSerializedConversationErrorKind;
      readonly message: string;
    },
  ) {
    super(message,);
    this.name = 'AdvisorSerializedConversationError';
    this.kind = kind;
  }
}

//endregion Error
