/**
 Writing one build's checksum file anew, and refusing to when a library it already records has other content now.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  changedContent,
  CHECKSUM_FILE,
  checksumsIn,
  EMPTY_CHECKSUM_FILE,
  withDeclarationsDigest,
} from './checksum-file.ts';
import { declarationsDigest, } from './declarations-moved.ts';

/**
 How much of a failed Gradle run's output the error carries, in lines: its end, where Gradle says what went wrong.
 */
const FAILURE_LINES = 60;

/**
 A file's content, or nothing for a file that is not there.

 @param path - the file

 @returns the content alone in a list, or an empty list

 @example
 ```ts
 await contentOf('/no/such/file',); // []
 ```
 */
async function contentOf(path: string,): Promise<readonly string[]> {
  try {
    return [await readFile(
      path,
      'utf8',
    ),];
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Runs Gradle on a build so that it writes the checksum file.

 @param gradle - the program

 @param cwd - the build's folder

 @param words - what the build is run for

 @param environment - variables added to this process's own

 @returns how it ended and what it printed

 @example
 ```ts
 await gradleWriting({ gradle: './gradlew', cwd: '.', words: ['help'], environment: {}, });
 ```
 */
async function gradleWriting({
  gradle,
  cwd,
  words,
  environment,
}: {
  readonly gradle: string;
  readonly cwd: string;
  readonly words: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
},): Promise<{
  readonly passed: boolean;
  readonly output: string;
}> {
  /**
   The running Gradle.
   */
  const child = spawn(
    gradle,
    [
      '--write-verification-metadata',
      'sha256',
      '--no-daemon',
      '--console=plain',
      ...words,
    ],
    {
      cwd,
      env: {
        ...process.env,
        ...environment,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What it printed so far.
   */
  const printed: string[] = [];
  /**
   Keeps one piece of what it prints.

   @param piece - the piece
   */
  function keep(piece: Buffer,): void {
    printed.push(piece.toString('utf8',),);
  }
  child.stdout
    .on(
    'data',
    keep,
    );
  child.stderr
    .on(
    'data',
    keep,
    );
  /**
   What the program's end reports: the exit status first.
   */
  const ended: unknown[] = await once(
    child,
    'close',
  );
  return {
    passed: ended[0] === 0,
    output: printed.join('',),
  };
}

/**
 What writing one checksum file came to.
 */
export type WrittenChecksums = {
  /**
   How many library files it records.
   */
  readonly files: number;
};

/**
 Writes a build's checksum file from nothing, so that no library it no longer uses stays in it. The old file is put back
 when Gradle fails, and when a library it recorded now has other content.

 @param build - the build's folder

 @param gradle - the `gradle` program or the build's wrapper

 @param words - what the build is run for

 @param declarations - the files that declare the build's libraries, whose digest the file records

 @param environment - variables added to this process's own, as `JAVA_HOME`

 @returns what was written

 @throws {@link Error} When Gradle fails, or a recorded library's content changed under the same version

 @example
 ```ts
 await writeChecksums({ build: '.', gradle: './gradlew', words: ['jar'], declarations: [], environment: {}, });
 ```
 */
export async function writeChecksums({
  build,
  gradle,
  words,
  declarations,
  environment,
}: {
  readonly build: string;
  readonly gradle: string;
  readonly words: readonly string[];
  readonly declarations: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
},): Promise<WrittenChecksums> {
  /**
   The checksum file.
   */
  const file = join(
    build,
    CHECKSUM_FILE,
  );
  /**
   What it held before, when it was there.
   */
  const before = await contentOf(file,);
  /**
   Puts the old file back, or takes the new one away where there was none.
   */
  async function putBack(): Promise<void> {
    /**
     The old content, when there was a file.
     */
    const [old,] = before;
    await (old === undefined ? rm(
      file,
      { force: true, },
    ) : writeFile(
      file,
      old,
    ));
  }
  await writeFile(
    file,
    EMPTY_CHECKSUM_FILE,
  );
  /**
   How Gradle ended.
   */
  const run = await gradleWriting({
    gradle,
    cwd: build,
    words,
    environment,
  },);
  if (!run.passed) {
    await putBack();
    throw new Error(`Gradle failed while writing ${file}, which is left as it was. The end of its output:\n${run.output
      .split('\n',)
      .slice(-FAILURE_LINES,)
      .join('\n',)}`,);
  }
  /**
   What Gradle wrote.
   */
  const after = await readFile(
    file,
    'utf8',
  );
  /**
   Libraries that changed under the same version.
   */
  const changed = changedContent({
    before: before[0] ?? EMPTY_CHECKSUM_FILE,
    after,
  },);
  if (changed.length > 0) {
    await putBack();
    throw new Error(
      `${file} is left as it was: these library files have other content now than it records, under the same version, so \
a repository replaced them or one of the two copies is damaged. Find out which before recording the new content; to \
accept it, delete their entries from the file and run this again.\n${changed.join('\n',)}`,
    );
  }
  await writeFile(
    file,
    withDeclarationsDigest({
      text: after,
      digest: await declarationsDigest({
        build,
        declarations,
      },),
    },),
  );
  return {
    files: checksumsIn(after,)
      .size,
  };
}
