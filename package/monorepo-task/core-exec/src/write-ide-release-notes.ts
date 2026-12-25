#!/usr/bin/env node

/**
 The "Write the release notes" step of `.github/workflows/ide-release.yml`: fills the notes' placeholders with the
 values of the run and the compiler each build leg recorded, writes `notes.md` and prints it.

 Reads `VERSION`, `SHA`, `RUN_URL`, `TAG` and `REPO`, and `toolchain/rustc-x64.txt` and `toolchain/rustc-arm64.txt`,
 the artifacts the release job downloads.

 Imports only `node:` modules and sibling files that do, because the release job runs it on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/write-ide-release-notes.ts
 ```
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import {
  failWith,
  requiredEnvironment,
  runStep,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import {
  compilersSentence,
  ideReleaseNotes,
} from './ide-release-notes.ts';

/**
 Reads the compiler line a build leg uploaded.

 @param arch - The leg's architecture spelling

 @returns The line without its line break

 @throws {@link StepExitError} With status 1 when the file cannot be read

 @example
 ```ts
 const rustc = await compilerOf('x64',);
 ```
 */
async function compilerOf(arch: string,): Promise<string> {
  /**
   Where the release job downloads the toolchain artifacts to.
   */
  const file = `toolchain/rustc-${arch}.txt`;
  try {
    return withoutTrailingLineBreaks(await readFile(
      file,
      'utf8',
    ),);
  }
  catch (error) {
    return failWith({
      message: `::error::${file} could not be read (${String(error,)}). Run this step after the download of the toolchain-* artifacts, from the repository root.`,
      status: 1,
    },);
  }
}

await runStep(async function writeIdeReleaseNotes(): Promise<void> {
  /**
   The notes with every value in place.
   */
  const notes = ideReleaseNotes({
    version: requiredEnvironment('VERSION',),
    sha: requiredEnvironment('SHA',),
    runUrl: requiredEnvironment('RUN_URL',),
    tag: requiredEnvironment('TAG',),
    repository: requiredEnvironment('REPO',),
    rustc: compilersSentence({
      x64: await compilerOf('x64',),
      arm64: await compilerOf('arm64',),
    },),
  },);
  await writeFile(
    'notes.md',
    notes,
    'utf8',
  );
  process.stdout
    .write(notes,);
},);
