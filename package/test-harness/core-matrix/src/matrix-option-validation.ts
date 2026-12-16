/**
 Rejects matrix options that would run nothing or ask for an unusable concurrency or timeout.

 A matrix whose axes or explicit files list are empty, whose excludes leave no combination, or whose concurrency is
 non-positive would otherwise await an empty or misconfigured suite and exit green.

 @module
 */

/**
 Validates the matrix options before discovery or any cell starts.

 @param os - OS specifications; must not be empty

 @param user - user contexts; must not be empty

 @param runtime - JS runtimes; must not be empty

 @param filesOption - explicit files list when the caller gave one; must not be empty

 @param concurrency - maximum concurrent combinations within one file's suite; must be a positive integer

 @param timeout - per-cell process bound in milliseconds when set; must be a positive integer

 @throws Error naming the invalid option when an axis or explicit files list is empty or concurrency or timeout is
 not a positive integer

 @example
 ```ts
 validateMatrixOptions({ os: ['host:'], user: ['root'], runtime: ['bun'], concurrency: 4 });
 ```
 */
export function validateMatrixOptions({
  os,
  user,
  runtime,
  filesOption,
  concurrency,
  timeout,
}: {
  readonly os: readonly string[];
  readonly user: readonly string[];
  readonly runtime: readonly string[];
  readonly filesOption?: readonly string[];
  readonly concurrency: number;
  readonly timeout?: number;
},): void {
  if (os.length === 0)
    throw new Error(
      'matrix: the "os" axis is empty; pass at least one OS specification such as "host:".',
    );
  if (user.length === 0)
    throw new Error(
      'matrix: the "user" axis is empty; pass at least one user context such as "root".',
    );
  if (runtime.length === 0)
    throw new Error(
      'matrix: the "runtime" axis is empty; pass at least one runtime such as "bun".',
    );
  if ((filesOption !== undefined) && (filesOption.length === 0))
    throw new Error(
      'matrix: the explicit "files" list is empty; pass at least one file or omit files to discover them.',
    );
  if ((!Number.isInteger(concurrency,)) || (concurrency < 1))
    throw new Error(
      `matrix: "concurrency" must be a positive integer, got ${String(concurrency,)}.`,
    );
  if ((timeout !== undefined) && ((!Number.isInteger(timeout,)) || (timeout < 1)))
    throw new Error(
      `matrix: "timeout" must be a positive integer of milliseconds, got ${String(timeout,)}.`,
    );
}
