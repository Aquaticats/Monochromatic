/**
 Returns the working directory neutral code resolves relative paths against.

 @module
 */

/**
 Working directory used as the base of relative resolution: the process
 working directory where a `process.cwd` function exists (Deno, or a Node
 consumer whose bundler resolved the `default` condition), otherwise `/`.

 @returns Absolute base directory, or `/` where no process working directory exists

 @example
 ```ts
 defaultWorkingDirectory(); // '/' in a browser
 ```
 */
export function defaultWorkingDirectory(): string {
  if (((typeof process) !== 'undefined') && ((typeof process.cwd) === 'function'))
    return process.cwd();
  return '/';
}
