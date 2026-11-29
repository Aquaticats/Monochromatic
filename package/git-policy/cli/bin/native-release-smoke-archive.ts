/**
 What a release archive must hold, and where its executable is once it is unpacked.

 The smoke step of `.github/workflows/cargo-publish.yml` runs before the binary is packaged, so it is handed the build's
 own path. A check of a released archive is the other direction: the archive either holds the one executable its crate
 declares or it is not a release, and cargo-binstall refuses an archive that lacks a `[[bin]]` of the crate, so an
 archive that lost it fails every install that does not compile. `--archive` is what runs this over a real release's
 archives, which is how the step's rewrite was proved against `0.6.1-alpha.55` before a release depended on it.

 The packaging step writes `{crate}-{version}-{target}/{executable}` beside the crate's README, so the executable is
 found by its own name below whatever the archive's top folder is called: this check holds the archive to one file of that
 name and to nothing about the folder around it. A folder name is the packaging step's own promise, and a check of it here
 would fail an archive whose name this program guessed wrongly.
 */
import {
  mkdir,
  mkdtemp,
  readdir,
  rm,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  answerTextOf,
  runReleaseSmokeCommand,
} from './native-release-smoke-run.ts';
import { NativeReleaseSmokeError, } from './native-release-smoke-error.ts';

/**
 The executable a release archive carries: the crate's only `[[bin]]`, which is also the name the archive's folder
 repeats (`Cargo.toml`; `bin/native-release-bins.unit.test.ts` holds the crate to one executable).
 */
export const archiveExecutableName = 'monochromatic-git-policy-cli';

/**
 The program that unpacks an archive, which is the runner's own `tar`.
 */
const tarProgram = 'tar';

/**
 Permission bits that give the owner alone access, for the folder an extraction is made in.
 */
const ownerOnlyMode = 0o700;

/**
 Milliseconds one extraction may take.

 A release archive of this crate was 12,928,453 bytes and the extraction of it took well under a second on this machine
 (measured 2026-11-29 from the `0.6.1-alpha.55` release); two minutes bounds a runner whose disk has stopped answering
 without leaving a step of the release waiting forever.
 */
const extractionDeadlineMilliseconds = 120_000;

/**
 A release archive, unpacked into a folder of its own, holding the executable it carried.
 */
export type ExtractedArchive = AsyncDisposable & {
  /**
   Absolute path of the executable the archive holds.
   */
  readonly executablePath: string;
};

/**
 Every file below one unpacked folder whose name is the crate's executable, as absolute paths.

 An entry that is a link is not one of them: an archive that carried a link where its executable belongs holds no
 executable, and following it would read a path outside the extraction folder.

 @param folder - the folder the archive was unpacked into

 @returns the paths, in the order the listing gives them

 @example
 ```ts
 await executableFilesBelow({ folder: '/tmp/native-release-smoke-abc' });
 ```
 */
async function executableFilesBelow({ folder, }: { readonly folder: string; },): Promise<readonly string[]> {
  /**
   Every entry of the tree, typed by the listing itself so no entry's type is read by a second look that follows links.
   */
  const entries = await readdir(
    folder,
    {
      recursive: true,
      withFileTypes: true,
    },
  );
  return entries
    .filter(function isExecutableFile(entry,) {
      return entry.isFile() && (entry.name === archiveExecutableName);
    },)
    .map(function absolutePath(entry,) {
      return resolve(
        folder,
        entry.parentPath,
        entry.name,
      );
    },);
}

/**
 Unpacks one release archive and answers the executable it holds.

 The archive is unpacked into a folder of its own inside a parent the caller names, never into the system temporary
 directory, whose backing device is unknowable (`AGENTS.md`, rule `XTD`): a runner names its own temporary folder, and a
 run on this machine names `${HOME}/temp/agent`.

 @param archivePath - the archive to unpack

 @param parentFolder - the folder the extraction's own folder is made in

 @returns the executable, inside a folder of its own that the caller removes by disposing this

 @throws NativeReleaseSmokeError when the archive cannot be unpacked, holds no executable, or holds more than one

 @example
 ```ts
 await using extracted = await extractReleaseArchive({ archivePath: '/w/dist/monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz', parentFolder: '/w/tmp' });
 ```
 */
export async function extractReleaseArchive({
  archivePath,
  parentFolder,
}: {
  readonly archivePath: string;
  readonly parentFolder: string;
},): Promise<ExtractedArchive> {
  await mkdir(
    parentFolder,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The folder this archive is unpacked into, which the caller's disposal removes however this ends.
   */
  const folder = await mkdtemp(join(
    resolve(parentFolder,),
    'native-release-smoke-',
  ),);
  try {
    /**
     What `tar` answered when asked to unpack the archive.
     */
    const unpacking = await runReleaseSmokeCommand({
      program: tarProgram,
      args: [
        '--extract',
        '--gzip',
        '--file',
        resolve(archivePath,),
        '--directory',
        folder,
      ],
      deadlineMilliseconds: extractionDeadlineMilliseconds,
    },);
    if (unpacking.status !== 0) {
      throw new NativeReleaseSmokeError(
        `the archive ${archivePath} could not be unpacked (tar exited with status ${String(unpacking.status,)}): ${
           answerTextOf({ outcome: unpacking, },)}`,
      );
    }
    /**
     Every executable the archive carried.
     */
    const executables = await executableFilesBelow({ folder, },);
    if (executables.length === 0) {
      throw new NativeReleaseSmokeError(
        `the archive ${archivePath} holds no ${archiveExecutableName}: a release of this crate carries that one `
          + 'executable beside its README, and an archive without it fails every install that does not compile',
      );
    }
    if (executables.length > 1) {
      throw new NativeReleaseSmokeError(
        `the archive ${archivePath} holds ${String(executables.length,)} files named ${archiveExecutableName}, and a `
          + `release carries one: ${executables.join(', ')}`,
      );
    }
    /**
     The one executable the archive holds.
     */
    const [executablePath,] = executables;
    if (executablePath === undefined)
      throw new NativeReleaseSmokeError(`the archive ${archivePath} holds no executable to run`);
    return {
      executablePath,
      async [Symbol.asyncDispose](): Promise<void> {
        await rm(
          folder,
          {
            recursive: true,
            force: true,
          },
        );
      },
    };
  }
  catch (error) {
    // The folder is this call's alone, so a refusal leaves it no more than a passing run does.
    await rm(
      folder,
      {
        recursive: true,
        force: true,
      },
    );
    throw error;
  }
}
