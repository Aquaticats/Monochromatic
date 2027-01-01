/**
 The source package of a library's GitHub release, in the build job of `.github/workflows/cargo-publish.yml`: the
 `.crate` cargo makes, which a project outside this repository unpacks and names as a path dependency.

 Cargo packs it without its lock file and without compiling it. Writing the lock file would look up every crate the
 library builds on at crates.io, where the other libraries of this repository are not while they are alphas, and a
 library's lock file means nothing to the project that takes it. An alpha is not compiled because it waits for no extra
 work, and every other version is tested by the run's test job.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import {
  copyFile,
  mkdir,
  mkdtemp,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  announceArchive,
  DIST,
} from './crate-release-archive.ts';
import {
  type Leg,
  legFlag,
  legText,
} from './crate-release-leg.ts';
import { REQUIRED_LICENSES, } from './crate-release-verify.ts';
import {
  failWith,
  pathFacts,
  requiredEnvironment,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';

/**
 Whether an entry is a source package, whose steps differ from those of a binary archive.

 @param leg - The matrix entry

 @returns True for a source package

 @example
 ```ts
 isSourcePackage(leg,);
 ```
 */
export function isSourcePackage(leg: Leg,): boolean {
  return legFlag({
    leg,
    key: 'sourcePackage',
  },);
}

/**
 Packs the crate's source into `dist/<crate>-<version>.crate` and names the archive in the step's outputs.

 @param leg - The matrix entry

 @throws {@link StepExitError} With the status of `cargo`

 @example
 ```ts
 await packageSource(leg,);
 ```
 */
export async function packageSource(leg: Leg,): Promise<void> {
  /**
   Folder of the crate.
   */
  const directory = legText({
    leg,
    key: 'directory',
  },);
  /**
   File name of the archive, which is the one cargo gives it.
   */
  const archive = legText({
    leg,
    key: 'archive',
  },);
  await runProgramOrEnd({
    file: 'cargo',
    args: [
      'package',
      '--no-verify',
      '--exclude-lockfile',
    ],
    cwd: directory,
  },);
  await mkdir(
    DIST,
    { recursive: true, },
  );
  await copyFile(
    join(
      directory,
      'target',
      'package',
      archive,
    ),
    join(
      DIST,
      archive,
    ),
  );
  await announceArchive(archive,);
}

/**
 Extracts the source package as a consumer would and proves that it holds one folder, named as cargo names it, with the
 manifest, the README and the license texts.

 @param leg - The matrix entry

 @param archivePath - Path of the archive

 @throws {@link StepExitError} With the status of `tar`, and 1 when something is missing or stands beside the folder

 @example
 ```ts
 await verifySource({ leg, archivePath: 'dist/a-1.0.0.crate', },);
 ```
 */
export async function verifySource(
  {
    leg,
    archivePath,
  }: {
    readonly leg: Leg;
    readonly archivePath: string;
  },
): Promise<void> {
  /**
   Where the archive is extracted.
   */
  const checkFolder = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'crate-source-',
  ),);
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
   Folder the archive must hold.
   */
  const stage = legText({
    leg,
    key: 'stage',
  },);
  /**
   What the archive holds beside it.
   */
  const others = (await readdir(checkFolder,)).filter(function isElsewhere(name,) {
    return name !== stage;
  },);
  if (others.length > 0)
    failWith({
      message: `::error::${archivePath} holds ${others.join(', ',)} beside its folder ${stage}, so it is not the package cargo makes of this crate.`,
      status: 1,
    },);
  /**
   Whether the package must hold a README, which an optional one is only when the crate has it.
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
  for (const member of [
    'Cargo.toml',
    ...(readme ? ['README.md',] : []),
    ...(legFlag({
      leg,
      key: 'licenses',
    },) ? REQUIRED_LICENSES : []),
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the first missing file in the list is the one reported.
    if (!(await pathFacts(join(
      checkFolder,
      stage,
      member,
    ),)).isFile)
      failWith({
        message: `::error::${archivePath} holds no ${member} in its folder ${stage}, which the source package of this crate must hold.`,
        status: 1,
      },);
  }
  say(`${archivePath} holds the source of ${stage}.`,);
}
