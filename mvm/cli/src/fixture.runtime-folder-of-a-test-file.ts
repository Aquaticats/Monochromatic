/**
 The runtime folder the test harness gave this test file.
 */

/**
 Reads the runtime folder of this test file. The harness makes it empty and
 directly inside the file's own home, so the socket paths below it stay under
 the 107 bytes a socket address holds, whatever the real home is called. A
 folder made below that home's `temp/agent` is too long for them.

 @returns absolute path of the folder

 @throws Error when no harness gave the file a runtime folder

 @example
 ```ts
 const runtime = runtimeFolderOfThisTestFile();
 ```
 */
export function runtimeFolderOfThisTestFile(): string {
  /**
   Folder the harness named before the file's imports ran.
   */
  const { XDG_RUNTIME_DIR: folder = '', } = process.env;
  if (folder === '')
    throw new Error('XDG_RUNTIME_DIR names no folder: import the test harness before this fixture',);
  return folder;
}
