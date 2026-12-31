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
   Alias of the host that did not answer.
   */
  readonly alias: string;

  /**
   @param alias - SSH alias of the host

   @param timeoutMs - how long the call was given

   @param answeredAt - address of the host name that answered, when one did
   */
  constructor({
    alias,
    answeredAt,
    timeoutMs,
  }: {
    readonly alias: string;
    readonly answeredAt?: string;
    readonly timeoutMs: number;
  },) {
    super((answeredAt === undefined)
      ? `host ${alias} did not answer within ${String(timeoutMs,)} ms; it may be asleep, off the network, or have its lid closed`
      : `host ${alias} answered at ${answeredAt} but did not answer the command within ${String(timeoutMs,)} ms`,);
    this.name = 'HostNoAnswerError';
    this.alias = alias;
  }
}

/**
 Raised when a kept connection broke after a command was sent: the command may
 still run on the host, and the client's silence is not its result.
 */
export class HostConnectionBrokeError extends Error {
  /**
   Alias of the host whose connection broke.
   */
  readonly alias: string;

  /**
   @param alias - SSH alias of the host
   */
  constructor({ alias, }: { readonly alias: string; },) {
    super(`the kept SSH connection to host ${alias} broke before the command answered; the command may still be running there, and its result is unknown`,);
    this.name = 'HostConnectionBrokeError';
    this.alias = alias;
  }
}
