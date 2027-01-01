/**
 Raised errors of one command on a host computer: no answer within the call's
 bound, and a kept connection that broke after a command was sent.

 @module
 */

/**
 Raised when a host did not answer in time: asleep, off the network, or its lid
 closed.
 */
export class HostNoAnswerError extends Error {
  /**
   @param options - SSH alias of the host, how long the call was given, and the
   address of the host name that answered when one did
   */
  constructor(options: {
    readonly alias: string;
    readonly answeredAt?: string;
    readonly timeoutMs: number;
  },) {
    super((options.answeredAt === undefined)
      ? `host ${options.alias} did not answer within ${String(options.timeoutMs,)} ms; it may be asleep, off the network, or have its lid closed`
      : `host ${options.alias} answered at ${options.answeredAt} but did not answer the command within ${String(options.timeoutMs,)} ms`,);
    this.name = 'HostNoAnswerError';
  }
}

/**
 Raised when a kept connection broke after a command was sent: the command may
 still run on the host, and the client's silence is not its result.
 */
export class HostConnectionBrokeError extends Error {
  /**
   @param options - SSH alias of the host
   */
  constructor(options: { readonly alias: string; },) {
    super(`the kept SSH connection to host ${options.alias} broke before the command answered; the command may still be running there, and its result is unknown`,);
    this.name = 'HostConnectionBrokeError';
  }
}
