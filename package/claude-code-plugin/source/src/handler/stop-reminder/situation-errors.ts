/**
 Failure shapes for the Jev judgment sender.

 @module
 */

//region Errors

/**
 Jev could not produce a usable verdict.

 All failures fall back to evidence about pending tasks. Missing keys are reported to the
 desktop once per session. A failed request keeps the normal inline warning.
 */
export class JudgeUnavailableError extends Error {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'JudgeUnavailableError';
}

/**
 No credential was available to send.
 */
export class GatewayKeyMissingError extends JudgeUnavailableError {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'GatewayKeyMissingError';
}

/**
 The request failed in transit, timed out, or returned a non-success status.
 */
export class JudgeRequestError extends JudgeUnavailableError {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'JudgeRequestError';
}

/**
 The response did not match the contract.
 */
export class JudgeResponseError extends JudgeUnavailableError {
  /**
   Class name, kept readable after bundling.
   */
  public override readonly name: string = 'JudgeResponseError';
}

//endregion Errors
