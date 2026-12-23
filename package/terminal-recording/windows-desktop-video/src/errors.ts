/**
 Errors raised by the Windows desktop video tool.
 */

/**
 Error with a reader-facing explanation of what refused the request.
 */
export class WindowsDesktopVideoError extends Error {
  /**
   What refused the request, without repeating the class name.
   */
  readonly detail: string;

  /**
   Builds a video error.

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
    this.name = 'WindowsDesktopVideoError';
    this.detail = detail;
  }
}

/**
 A scenario file is malformed or does not satisfy the scenario rules.
 */
export class ScenarioError extends WindowsDesktopVideoError {
  /**
   @param detail - what is wrong with the scenario
   */
  constructor(detail: string,) {
    super({ detail, },);
    this.name = 'ScenarioError';
  }
}
