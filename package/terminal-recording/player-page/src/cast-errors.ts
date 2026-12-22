/**
 Errors raised while checking a cast's format and bounds.
 
 @module
 */

/**
 Error raised when cast text is not valid asciicast JSONL.
 */
export class MalformedCastError extends Error {
  /**
   What part of the cast is malformed, without the file path.
   */
  readonly detail: string;

  /**
   Builds a malformed-cast error.
   
   @param detail - what part of the cast is malformed
   
   @param cause - underlying parser error, when there is one
   */
  constructor({
    detail,
    cause,
  }: {
    readonly detail: string;
    readonly cause?: unknown;
  },) {
    super(
      detail,
      { cause, },
    );
    this.name = 'MalformedCastError';
    this.detail = detail;
  }
}

/**
 Error raised when a cast exceeds one of the page's measured limits.
 */
export class CastTooLargeError extends Error {
  /**
   Which limit the cast exceeds, without the file path.
   */
  readonly detail: string;

  /**
   Builds a too-large-cast error.
   
   @param detail - which limit the cast exceeds
   */
  constructor({ detail, }: {
    readonly detail: string;
  },) {
    super(detail,);
    this.name = 'CastTooLargeError';
    this.detail = detail;
  }
}
