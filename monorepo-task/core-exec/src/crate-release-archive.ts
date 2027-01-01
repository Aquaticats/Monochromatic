/**
 The packaging step of the build job of `.github/workflows/cargo-publish.yml`: the binaries the entry names go into one
 archive with the files their release must hold. `crate-release-verify.ts` then extracts it and checks what came out.

 The layout is `<crate>-<version>-<target>/<binary>`, the `bin-dir` of `[package.metadata.binstall]`, and the archive name
 is its `pkg-url` file name. The licenses sit beside the binary where the entry says so, because the crate is
 LGPL-3.0-or-later and the archive is a redistribution.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  copyFile,
  mkdir,
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  pathFacts,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  type Leg,
  legFlag,
  legText,
} from './crate-release-leg.ts';
import {
  binsOf,
  builtProgram,
  isWindowsLeg,
  programName,
} from './crate-release-paths.ts';

/**
 Folder the archives are made in, below the repository root.
 */
export const DIST = 'dist';

/**
 Names an archive in the step's outputs `archive_path` and `archive_name`, and lists the folder it is in for the log.

 @param archive - File name of the archive

 @example
 ```ts
 await announceArchive('a-1.0.0-x86_64-unknown-linux-gnu.tar.gz',);
 ```
 */
export async function announceArchive(archive: string,): Promise<void> {
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `archive_path=${DIST}/${archive}\narchive_name=${archive}\n`,
  },);
  for (const name of (await readdir(DIST,)).toSorted())
    // A listing for the log, one line at a time in name order.
    // oxlint-disable-next-line eslint/no-await-in-loop -- the lines print in name order.
    say(`${String((await stat(join(
      DIST,
      name,
    ),)).size,)}\t${DIST}/${name}`,);
}

/**
 Copies the files one archive holds into its folder.

 @param leg - The matrix entry

 @param folder - The folder to fill

 @throws {@link Error} When a required file cannot be copied

 @example
 ```ts
 await stageArchiveFiles({ leg, folder: 'dist/a-1.0.0-x86_64-unknown-linux-gnu', },);
 ```
 */
async function stageArchiveFiles(
  {
    leg,
    folder,
  }: {
    readonly leg: Leg;
    readonly folder: string;
  },
): Promise<void> {
  /**
   Folder of the crate.
   */
  const directory = legText({
    leg,
    key: 'directory',
  },);
  /**
   Whether the archive holds the license texts.
   */
  const licenses = legFlag({
    leg,
    key: 'licenses',
  },);
  await mkdir(
    licenses ? join(
      folder,
      'LICENSES',
    ) : folder,
    { recursive: true, },
  );
  await Promise.all(binsOf(leg,)
    .map(async function copyProgram(bin,) {
      await copyFile(
        builtProgram({
          leg,
          bin,
        },),
        join(
          folder,
          programName({
            leg,
            bin,
          },),
        ),
      );
    },),);
  /**
   The crate's README.
   */
  const readme = join(
    directory,
    'README.md',
  );
  // An optional README is left out when it moved or was renamed, so the binary still ships.
  if ((!legFlag({
    leg,
    key: 'readmeOptional',
  },)) || (await pathFacts(readme,)).isFile)
    await copyFile(
      readme,
      join(
        folder,
        'README.md',
      ),
    );
  if (!licenses)
    return;
  /**
   The crate's license texts, every `.txt` of its `LICENSES` folder.
   */
  const texts = (await readdir(join(
    directory,
    'LICENSES',
  ),)).filter(function isText(name,) {
    return name.endsWith('.txt',);
  },);
  await Promise.all(texts.map(async function copyLicense(name,) {
    await copyFile(
      join(
        directory,
        'LICENSES',
        name,
      ),
      join(
        folder,
        'LICENSES',
        name,
      ),
    );
  },),);
}

/**
 Packages the built binaries into `dist/<crate>-<version>-<target>.tar.gz`, or `.zip` for Windows, and names the archive in
 the step's outputs `archive_path` and `archive_name`.

 @param leg - The matrix entry

 @throws {@link StepExitError} With the status of `tar` or `7z`

 @example
 ```ts
 await packageArchive(leg,);
 ```
 */
export async function packageArchive(leg: Leg,): Promise<void> {
  /**
   Folder the archive holds.
   */
  const stage = legText({
    leg,
    key: 'stage',
  },);
  /**
   File name of the archive.
   */
  const archive = legText({
    leg,
    key: 'archive',
  },);
  await stageArchiveFiles({
    leg,
    folder: join(
      DIST,
      stage,
    ),
  },);
  if (isWindowsLeg(leg,)) {
    /**
     The `7z` run, whose progress text is not wanted.
     */
    const packed = await runProgram({
      file: '7z',
      args: [
        'a',
        archive,
        stage,
      ],
      cwd: join(
        process.cwd(),
        DIST,
      ),
      captureStdout: true,
    },);
    if (packed.status !== 0) {
      say(packed.stdout,);
      throw new StepExitError(packed.status,);
    }
  }
  else
    await runProgramOrEnd({
      file: 'tar',
      args: [
        '--create',
        '--gzip',
        '--file',
        archive,
        stage,
      ],
      cwd: join(
        process.cwd(),
        DIST,
      ),
    },);
  await announceArchive(archive,);
}
