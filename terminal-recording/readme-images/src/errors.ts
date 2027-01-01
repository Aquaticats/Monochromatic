/**
 Error raised when a README picture request is invalid or asg fails.
 
 @module
 */

/**
 Error with a reader-facing explanation of what refused the request.
 */
export class ReadmeImagesError extends Error {
  /**
   What refused the request, without repeating the class name.
   */
  readonly detail: string;

  /**
   Builds a README picture error.
   
   @param detail - what refused the request
   
   @param cause - underlying error, when there is one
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
    this.name = 'ReadmeImagesError';
    this.detail = detail;
  }
}
