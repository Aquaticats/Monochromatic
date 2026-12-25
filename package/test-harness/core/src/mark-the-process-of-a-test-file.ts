/**
 Marks the process that runs a test file, so that a process the file starts stays quiet.

 A child process inherits the environment. The first process that loads the harness writes its own process number
 there, and a process that finds another's number was started by it: its tests are not the file's tests, so it prints
 no line and fails no file.

 No `node:` import appears here because the platform-neutral build loads this in browsers, where nothing is written.

 @module
 */

/**
 Name of the environment variable holding the process number of the process that runs the test file.
 */
export const TEST_FILE_PROCESS_VARIABLE = 'MONOCHROMATIC_TEST_FILE_PROCESS';

/**
 Writes this process's number where its children find it, unless a parent wrote its own there already.

 `index.ts` calls it as the entry loads, so a child a file starts before its first suite runs finds the mark too.

 @example
 ```ts
 markTheProcessOfATestFile();
 ```
 */
export function markTheProcessOfATestFile(): void {
  if ((typeof process) === 'undefined')
    return;
  /**
   Live environment the children of this process are handed.
   */
  const { env, } = process;
  if (env === undefined)
    return;
  env[TEST_FILE_PROCESS_VARIABLE] ??= String(process.pid,);
}

/**
 Whether this process is the one that runs the test file, rather than one a test file started.

 @returns true when the mark holds this process's own number

 @example
 ```ts
 markTheProcessOfATestFile();
 if (isTheProcessOfTheTestFile()) { /* speak for the file *\/ }
 ```
 */
export function isTheProcessOfTheTestFile(): boolean {
  return process.env[TEST_FILE_PROCESS_VARIABLE] === String(process.pid,);
}
