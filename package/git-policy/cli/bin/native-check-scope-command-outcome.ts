/**
 What one check scope's command answered, before the runner adds how long it ran and what the scope counted.

 It lives apart from the runner so the runner of the scope's client can answer it without importing the runner that
 imports the client.
 */

//region What one scoped command answered

/**
 One scoped command's status, both streams, whether its deadline stopped it, and why it never ran when it never did.
 */
export type ScopeCommandOutcome = {
  /**
   Status the command exited with, or minus one when it never ran to an exit.
   */
  readonly status: number;
  /**
   What it printed on standard output.
   */
  readonly stdout: string;
  /**
   What it printed on standard error.
   */
  readonly stderr: string;
  /**
   Whether its deadline stopped it instead of it ending by itself.
   */
  readonly timedOut: boolean;
  /**
   Why it never ran to an exit, when it never did.
   */
  readonly problem?: string;
};

/**
 The moment a scoped command's client exited, which a caller acts on before it reads the streams those processes may
 still hold open.
 */
export type ScopeProgramExit = {
  /**
   Status the client exited with, or minus one when no exit status was given.
   */
  readonly status: number;
  /**
   Whether its deadline stopped the client instead of its program ending by itself.
   */
  readonly timedOut: boolean;
  /**
   Why the client never ran to an exit, when it never did.
   */
  readonly problem?: string;
  /**
   What the client printed, once its streams closed.
   */
  readonly output: () => Promise<{
    readonly stdout: string;
    readonly stderr: string;
  }>;
};

//endregion What one scoped command answered
