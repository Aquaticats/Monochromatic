/**
 Error classes of the end-to-end runner.
 
 @example
 ```ts
 import { CheckFailureError, } from './errors.ts';
 
 throw new CheckFailureError('the ring is off',);
 ```
 
 @packageDocumentation
 */

/**
 A check did not hold. The runner records it as a FAIL outcome and goes on with the next check.
 
 @example
 ```ts
 throw new CheckFailureError('route Settings',);
 ```
 */
export class CheckFailureError extends Error {
  /**
   Names the error so a recorded outcome shows its kind.
   
   @param message - why the check fails
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'CheckFailureError';
  }
}

/**
 A routing fault that ends the whole run at once: nothing may play anywhere but the private sink.
 
 @example
 ```ts
 throw new SafetyStopError('SAFETY STOP: the app stream links elsewhere',);
 ```
 */
export class SafetyStopError extends Error {
  /**
   Names the error so a run ending shows its kind.
   
   @param message - which stream linked where
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'SafetyStopError';
  }
}

/**
 The compositor accepted a control connection but sent no answer line within the deadline.
 
 @example
 ```ts
 throw new ControlReplyTimeoutError({ socket: '/run/user/1000/nws.sock', line: 'ping', timeoutMs: 6_000, });
 ```
 */
export class ControlReplyTimeoutError extends Error {
  /**
   Names the socket, command and deadline so a stuck compositor is diagnosable.
   
   @param socket - path of the compositor's control socket
   
   @param line - command line the compositor did not answer
   
   @param timeoutMs - milliseconds waited for the answer line
   */
  constructor({
    socket,
    line,
    timeoutMs,
  }: {
    readonly line: string;
    readonly socket: string;
    readonly timeoutMs: number;
  },) {
    super(
      `the compositor did not answer "${line}" on socket ${socket} within ${String(timeoutMs,)} ms`,
    );
    this.name = 'ControlReplyTimeoutError';
  }
}

/**
 A condition inside a check that must hold, else the check fails.
/**
 A condition inside a check that must hold, else the check fails.
 
 @param condition - what must hold
 
 @param message - why the check fails when the condition does not hold
 
 @throws CheckFailureError when the condition does not hold
 
 @example
 ```ts
 expect({ condition: state.route === 'Player', message: `route ${state.route}`, },);
 ```
 */
export function expect(
  {
    condition,
    message,
  }: {
    readonly condition: boolean;
    readonly message: string;
  },
): void {
  if (!condition)
    throw new CheckFailureError(message,);
}
