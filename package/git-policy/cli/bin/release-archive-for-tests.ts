/**
 A release archive a control makes, laid out as the packaging step lays one out.

 The step this control is about is `.github/workflows/cargo-publish.yml`'s `Package binary archive`: it stages
 `{crate}-{version}-{target}/{executable}` beside the crate's README and tars that folder. So a control's archive holds a
 folder named after the archive's own file name, with the entries it asked for inside it, and a control that leaves the
 executable out of that list is the one way an archive can be wrong.

 Every entry is staged into a folder of the fixture's own and packed by the runner's `tar`, so what a control packs is a
 real gzip archive and not a description of one.
 */
import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import {
  answerTextOf,
  runReleaseSmokeCommand,
} from './native-release-smoke-run.ts';
import type { StandInWrapper, } from './stand-in-wrapper-for-release-smoke-tests.ts';

/**
 Permission bits of a program an archive carries, which is what makes it startable once unpacked.
 */
const executableMode = 0o755;

/**
 Milliseconds one `tar` call may take, which a fixture of a few files answers at once.
 */
const tarDeadlineMilliseconds = 60_000;

/**
 The suffix a release archive carries and the folder inside it does not.
 */
const archiveSuffix = '.tar.gz';

/**
 One entry a control stages into an archive.
 */
export type ArchiveEntry =
  | {
    /**
     Marks an executable staged from a stand-in.
     */
    readonly kind: 'executable';
    /**
     The entry's path inside the archive's folder.
     */
    readonly relativePath: string;
    /**
     The stand-in whose bytes become the entry.
     */
    readonly wrapper: StandInWrapper;
  }
    | {
    /**
     Marks a file of the control's own text.
     */
      readonly kind: 'text';
    /**
     The entry's path inside the archive's folder.
     */
      readonly relativePath: string;
    /**
     What the entry holds.
     */
      readonly text: string;
    };

/**
 A release archive a control made, and the folder it holds.
 */
export type StagedReleaseArchive = {
  /**
   Absolute path of the archive file.
   */
  readonly archivePath: string;
  /**
   The one folder inside the archive, named after the archive file.
   */
  readonly folderName: string;
};

/**
 Makes one release archive.

 @param parentFolder - the folder this fixture stages and packs inside

 @param archiveName - the archive's file name, which names the one folder inside it as well

 @param entries - what goes inside that folder

 @returns the archive's path and the name of the folder it holds

 @throws Error when `tar` refused to pack, which no fixture of a few small files does

 @example
 ```ts
 await createReleaseArchive({ parentFolder, archiveName: 'monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz', entries });
 ```
 */
export async function createReleaseArchive({
  parentFolder,
  archiveName,
  entries,
}: {
  readonly parentFolder: string;
  readonly archiveName: string;
  readonly entries: readonly ArchiveEntry[];
},): Promise<StagedReleaseArchive> {
  /**
   The one folder inside the archive: the archive's own name without its suffix.
   */
  const folderName = basename(
    archiveName,
    archiveSuffix,
  );
  /**
   Where the folder is staged, which `tar` is then pointed at.
   */
  const stageFolder = join(
    parentFolder,
    folderName,
  );
  await rm(
    stageFolder,
    {
      recursive: true,
      force: true,
    },
  );
  await Promise.all(entries.map(async function stage(entry,): Promise<void> {
    /**
     The entry's path inside the staged folder.
     */
    const stagedPath = join(
      stageFolder,
      entry.relativePath,
    );
    await mkdir(
      dirname(stagedPath,),
      { recursive: true, },
    );
    if (entry.kind === 'text') {
      await writeFile(
        stagedPath,
        entry.text,
      );
      return;
    }
    // A release's executable is started by its path, so the staged copy keeps the mode that lets it be.
    await writeFile(
      stagedPath,
      await readFile(entry.wrapper
        .programPath,),
      { mode: executableMode, },
    );
  },));
  /**
   The archive's path, which is the name the release publishes.
   */
  const archivePath = join(
    parentFolder,
    archiveName,
  );
  /**
   What `tar` answered when asked to make the archive from the staged folder.
   */
  const packing = await runReleaseSmokeCommand({
    program: 'tar',
    args: [
      '--create',
      '--gzip',
      '--file',
      archivePath,
      '--directory',
      parentFolder,
      folderName,
    ],
    deadlineMilliseconds: tarDeadlineMilliseconds,
  },);
  if (packing.status !== 0) {
    throw new Error(
      `the fixture's tar exited with status ${String(packing.status,)}: ${answerTextOf({ outcome: packing, },)}`,
    );
  }
  return {
    archivePath,
    folderName,
  };
}
