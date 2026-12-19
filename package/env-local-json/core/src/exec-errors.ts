/**
 Named failures raised by the child launcher command.

 Messages name keys, programs and paths only; secret values never reach them.

 @module
 */

//region Usage failure

/**
 Raised when an `env-local-json` invocation has malformed arguments.

 @example
 ```ts
 try {
   parseCliArguments({ argv: ['exec'] });
 }
 catch (error) {
   if (error instanceof EnvLocalJsonUsageError) console.error(error.message);
 }
 ```
 */
export class EnvLocalJsonUsageError extends Error {
  /**
   Distinguishes usage failures in the CLI entry point.
   */
  override readonly name = 'EnvLocalJsonUsageError';

  /**
   Creates one usage failure.

   @param message - plain explanation of the malformed invocation

   @example
   ```ts
   throw new EnvLocalJsonUsageError({ message: 'a command is required' });
   ```
   */
  public constructor({
    message,
  }: {
    readonly message: string;
  },) {
    super(message,);
  }
}

//endregion Usage failure

//region Child failure

/**
 Raised when the child launcher cannot start or finish a child process.

 @example
 ```ts
 throw new EnvLocalJsonExecError({ message: 'could not start program: ENOENT' });
 ```
 */
export class EnvLocalJsonExecError extends Error {
  /**
   Distinguishes child launcher failures in the CLI entry point.
   */
  override readonly name = 'EnvLocalJsonExecError';

  /**
   Creates one child launcher failure.

   @param message - plain explanation of the failure

   @param cause - underlying failure, when available

   @example
   ```ts
   throw new EnvLocalJsonExecError({ message: 'could not start node: ENOENT' });
   ```
   */
  public constructor({
    message,
    cause,
  }: {
    readonly message: string;
    readonly cause?: unknown;
  },) {
    super(
      message,
      cause === undefined
        ? {}
        : { cause, },
    );
  }
}

//endregion Child failure
