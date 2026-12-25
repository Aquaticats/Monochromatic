/**
 The archive steps of the build job of `.github/workflows/cargo-publish.yml`: package the binaries the entry names with
 the files their release must hold, then extract them as a consumer would and check what came out.

 The layout is `<crate>-<version>-<target>/<binary>`, the `bin-dir` of `[package.metadata.binstall]`, and the archive name
 is its `pkg-url` file name. The licenses sit beside the binary where the entry says so, because the crate is
 LGPL-3.0-or-later and the archive is a redistribution.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  copyFile,
  mkdir,
  mkdtemp,
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  failWith,
  isExecutable,
  pathFacts,
  requiredEnvironment,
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
import { gitPolicySmokeArguments, } from './crate-release-smoke.ts';
import {
  checkVersionLine,
  smokeKindOf,
} from './crate-release-smoke-run.ts';

/**
 Folder the archives are made in, below the repository root.
 */
const DIST = 'dist';

/**
 License texts an archive of a licensed entry must hold, the two files of the LGPL-3.0-or-later grant.
 */
const REQUIRED_LICENSES = [
  'LICENSES/LGPL-3.0-or-later.txt',
  'LICENSES/GPL-3.0-or-later.txt',
] as const;

/**
 The line the log shows for the program extracted from an archive.

 @param got - What the program printed

 @returns The line

 @example
 ```ts
 printedForExtracted({ got: 'a 1.0.0', },);
 ```
 */
function printedForExtracted({ got, }: { readonly got: string; },): readonly string[] {
  return [`extracted binary: ${got}`,];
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
 Extracts the archive as a consumer would, proves it holds every file of the release, and checks the extracted program,
 so a wrong layout or a program damaged by packaging fails here and not at install time.

 @param leg - The matrix entry

 @param archivePath - Path of the archive

 @throws {@link StepExitError} With the status of the extraction or of the program, and 1 for a missing file

 @example
 ```ts
 await verifyArchive({ leg, archivePath: 'dist/a-1.0.0-x86_64-unknown-linux-gnu.tar.gz', },);
 ```
 */
export async function verifyArchive(
  {
    leg,
    archivePath,
  }: {
    readonly leg: Leg;
    readonly archivePath: string;
  },
): Promise<void> {
  /**
   Whether the archive is a `.zip`.
   */
  const windows = isWindowsLeg(leg,);
  // A relative folder on Windows, because 7z is a Windows program and does not read Git Bash's /tmp paths.
  /**
   Where the archive is extracted.
   */
  const checkFolder = windows
    ? `check-${legText({
      leg,
      key: 'target',
    },)}`
    : await mkdtemp(join(
      requiredEnvironment('RUNNER_TEMP',),
      'crate-archive-',
    ),);
  if (windows) {
    await mkdir(checkFolder,);
    /**
     The `7z` run, whose progress text is not wanted.
     */
    const extracted = await runProgram({
      file: '7z',
      args: [
        'x',
        archivePath,
        `-o${checkFolder}`,
      ],
      cwd: process.cwd(),
      captureStdout: true,
    },);
    if (extracted.status !== 0) {
      say(extracted.stdout,);
      throw new StepExitError(extracted.status,);
    }
  }
  else
    await runProgramOrEnd({
      file: 'tar',
      args: [
        '--extract',
        '--gzip',
        '--file',
        archivePath,
        '--directory',
        checkFolder,
      ],
      cwd: process.cwd(),
    },);
  /**
   The archive's own folder inside the extraction.
   */
  const folder = join(
    checkFolder,
    legText({
      leg,
      key: 'stage',
    },),
  );
  /**
   The README, which an optional one is only when the crate has it.
   */
  const readme = (!legFlag({
    leg,
    key: 'readmeOptional',
  },)) || (await pathFacts(join(
    legText({
      leg,
      key: 'directory',
    },),
    'README.md',
  ),)).isFile;
  /**
   Every binary of the release.
   */
  const bins = binsOf(leg,);
  /**
   Every file the release archive must hold.
   */
  const members = [
    ...bins.map(function programOf(bin,) {
      return programName({
        leg,
        bin,
      },);
    },),
    ...(readme ? ['README.md',] : []),
    ...(legFlag({
      leg,
      key: 'licenses',
    },) ? REQUIRED_LICENSES : []),
  ];
  for (const member of members) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the first missing file in the list is the one reported.
    if (!(await pathFacts(join(
      folder,
      member,
    ),)).isFile)
      failWith({
        message: `::error::${archivePath} holds no ${member} in its folder ${folder}, which the release of this crate must hold.`,
        status: 1,
      },);
  }
  /**
   Every binary as extracted, below the working directory or absolute, with its name.
   */
  const extracted = bins.map(function extractedProgram(bin,) {
    return {
      bin,
      program: join(
        folder,
        programName({
          leg,
          bin,
        },),
      ),
    };
  },);
  for (const { program, } of extracted) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the first one that cannot run is the one reported.
    if (!(await isExecutable(program,)))
      failWith({
        message: `::error::${program}, extracted from ${archivePath}, is not executable.`,
        status: 1,
      },);
  }
  if (smokeKindOf(leg,) === 'git-policy-release-smoke') {
    // The wrapper's own checks take one program, which is the first the entry names.
    for (const { program, } of extracted.slice(
      0,
      1,
    ))
      // oxlint-disable-next-line eslint/no-await-in-loop -- one program, listed above.
      await runProgramOrEnd({
        file: 'cargo',
        args: gitPolicySmokeArguments({
          binary: program,
          version: legText({
            leg,
            key: 'version',
          },),
        },),
        cwd: process.cwd(),
      },);
    return;
  }
  for (const {
    bin,
    program,
  } of extracted)
    // oxlint-disable-next-line eslint/no-await-in-loop -- each binary's lines print together, in the entry's order.
    await checkVersionLine({
      leg,
      bin,
      program,
      printed: printedForExtracted,
    },);
}
