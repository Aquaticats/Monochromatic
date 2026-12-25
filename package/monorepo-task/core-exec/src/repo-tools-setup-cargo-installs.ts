/**
 The cargo-install route of `.github/actions/repo-tools-setup`: a locked tool whose own row in `chromapm.lock.json`
 names no archive is installed through the release archive of the locked `cargo-binstall`, at the version the lock
 records.

 `cargo nextest` is such a tool: its row's route is `cargo-binstall`, so the lock holds its version and no archive
 (`chromapm.lock.json`, `.tools."cargo:cargo-nextest"`). The installer's own row does name an archive, with a URL and a
 SHA-256, and that archive is what this module downloads and checks; it then runs the installer with the locked version,
 so no version is typed anywhere but the lock. `.github/workflows/music-player-release.yml` is the other place in this
 repository that installs a crate this way, and it reads the same two rows.

 Both archives lay their program at the archive root and not inside a folder (measured on the real assets on
 2026-11-29, the `cargo-nextest` 0.9.152 Linux archives and `cargo-binstall` 1.29.0's), so nothing is stripped while
 extracting: `tar --strip-components=1` over such an archive extracts no file and still exits 0.

 Imports only `node:` modules and sibling files that do, because the action runs on a runner with no dependencies
 installed.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  fetchLockedArchive,
  type PlatformNames,
} from './repo-tools-setup-archives.ts';
import {
  jsonAt,
  pathFacts,
  runProgram,
  runProgramOrEnd,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  lockedProgram,
  lockedVersion,
} from './repo-tools-setup-lock-rows.ts';

//region The tools this route installs

/**
 Name the `tools` input takes for each locked tool this route installs, and the crate each one is.
 */
export const CARGO_INSTALL_TOOLS: ReadonlyMap<string, string> = new Map([
  [
    'nextest',
    'cargo-nextest',
  ],
  [
    'cargo-dylint',
    'cargo-dylint',
  ],
  [
    'dylint-link',
    'dylint-link',
  ],
  [
    'slint-viewer',
    'slint-viewer',
  ],
],);

/**
 Words that tell `cargo-binstall` where a crate's release archive is, for a crate whose manifest does not say.

 `slint-viewer`'s `Cargo.toml` has no `[package.metadata.binstall]` table (1.19.1, read from the published crate), and
 the release names its Linux archive `slint-viewer-linux.tar.gz`, with no target triple, so none of
 `cargo-binstall`'s guesses finds it and only the switched-off compile would be left. The archive holds the program in
 its `slint-viewer` folder. The words are templates `cargo-binstall` fills; the version stays the lock's.
 */
const BINSTALL_SOURCE_ARGUMENTS: ReadonlyMap<string, readonly string[]> = new Map([
  [
    'slint-viewer',
    [
      '--pkg-url',
      '{ repo }/releases/download/v{ version }/slint-viewer-linux.tar.gz',
      '--pkg-fmt',
      'tgz',
      '--bin-dir',
      'slint-viewer/{ bin }{ binary-ext }',
    ],
  ],
],);

/**
 Lock row of the installer, whose archive the lock records with a URL and a SHA-256.
 */
const BINSTALL_ROW = 'cargo-binstall';

/**
 Program inside the installer's archive, which is also the program this module runs.
 */
const BINSTALL_PROGRAM = 'cargo-binstall';

/**
 Installer flags every install runs with: no questions asked, and no fallback that builds the crate from source.

 The last one keeps a prebuilt-archive download the only way this route installs anything: a release whose archives are
 missing then fails the step and names the crate, rather than spending minutes of a job's budget compiling it.
 */
const BINSTALL_FLAGS = [
  '--no-confirm',
  '--disable-strategies',
  'compile,quick-install',
] as const;

/**
 First part of a program's name that makes it a subcommand of Cargo.
 */
const CARGO_SUBCOMMAND_PREFIX = 'cargo-';

/**
 The words that make an installed program print its version.

 Cargo starts `cargo-<subcommand>` with the subcommand as its first word, and a program may accept no other start:
 `cargo-dylint` 6.7.0 refuses a bare `--version`.

 @param program - Installed program's name

 @returns The words after the program's name

 @example
 ```ts
 versionArgumentsOf('cargo-dylint',); // ['dylint', '--version']
 versionArgumentsOf('dylint-link',); // ['--version']
 ```
 */
function versionArgumentsOf(program: string,): readonly string[] {
  return program.startsWith(CARGO_SUBCOMMAND_PREFIX,)
    ? [
      program.slice(CARGO_SUBCOMMAND_PREFIX.length,),
      '--version',
    ]
    : ['--version',];
}

//endregion The tools this route installs

//region Reading the row's compile switches

/**
 Read whether the crate's row asks for its default features off, which the installer passes as `--no-default-features`.

 `cargo-binstall` takes effect with that flag only when it compiles the crate, and {@link BINSTALL_FLAGS} turns
compiling off, so this route's install of an archived crate is the same either way. It is still passed: one row then means
one thing on the local sync, which does compile crates with no archive, and in CI, and a row that asked for the switch is not
silently ignored here. A row that leaves the field out installs with its default features on, which is what every row did
before the field existed, so a missing field is `false` and not an error.

 @param lock - Parsed `chromapm.lock.json`

 @param crate - Crate name, whose row is `cargo:<crate>`

 @returns Whether the lock records the switch for this crate

 @example
 ```ts
 const off = cargoNoDefaultFeatures({ lock, crate: 'ssimulacra2_rs', },); // true
 ```
 */
function cargoNoDefaultFeatures(
  {
    lock,
    crate,
  }: {
    readonly lock: unknown;
    readonly crate: string;
  },
): boolean {
  // The lock writes the switch as a JSON boolean (`package/chromapm/cli/src/toolchain/model_encode.rs`), so any other
  // kind reads as `false`: a text `"true"` is what a hand edit of the lock would leave, and the compile it asks for is
  // not one this route can prove.
  return jsonAt({
    value: lock,
    keys: [
      'tools',
      `cargo:${crate}`,
      'options',
      'cargoNoDefaultFeatures',
    ],
  },) === true;
}

//endregion Reading the row's compile switches

//region Checking an archive whose program sits at its root

/**
 Extracts the program of an archive that lays it at the archive root, then checks the file is there.

 @param archive - Checked archive

 @param directory - Folder that receives the program

 @param program - Program name, which is the archive member's whole name

 @param archiveLabel - How the archive is named in a message: the row it came from

 @throws {@link StepExitError} With status 1 and a message when the extracted member is not a file, or with `tar`'s own
   status

 @example
 ```ts
 await unpackRootProgram({ archive, directory, program: 'cargo-binstall', archiveLabel: 'cargo-binstall', },);
 ```
 */
async function unpackRootProgram(
  {
    archive,
    directory,
    program,
    archiveLabel,
  }: {
    readonly archive: string;
    readonly directory: string;
    readonly program: string;
    readonly archiveLabel: string;
  },
): Promise<void> {
  /**
   The archive's member names, one per line.
   */
  const listing = await runProgram({
    file: 'tar',
    args: [
      '--list',
      '--gzip',
      '--file',
      archive,
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (!listing.stdout
    .split('\n',)
    .includes(program,)) {
    sayOnStandardError(
      `::error::repo-tools-setup: the archive of ${archiveLabel} holds no file named ${program} at its root, so nothing was installed. The lock names the archive; open it and check where the release lays its files out, which this route expects at the root.`,
    );
    throw new StepExitError(1,);
  }
  if (listing.status !== 0)
    throw new StepExitError(listing.status,);
  await mkdir(
    directory,
    { recursive: true, },
  );
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      directory,
      program,
    ],
    cwd: process.cwd(),
  },);
  /**
   Where the program should be now.
   */
  const installed = join(
    directory,
    program,
  );
  if (!(await pathFacts(installed,)).isFile) {
    sayOnStandardError(
      `::error::repo-tools-setup: the archive of ${archiveLabel} said it holds ${program} and left no file of that name in ${directory}, so nothing was installed.`,
    );
    throw new StepExitError(1,);
  }
}

//endregion Checking an archive whose program sits at its root

//region Installing one tool

/**
 Installs one locked tool through the locked installer, and proves the installed program runs.

 @param lock - Parsed `chromapm.lock.json`

 @param crate - Crate to install, the value of one of {@link CARGO_INSTALL_TOOLS}

 @param platform - Names this runner platform has in the lock

 @param cabinet - Cargo root the program is installed into, one per run

 @param work - Empty folder to download the installer's archive into

 @returns The folder that holds the installed program, which the caller puts on `PATH`

 @throws {@link StepExitError} With status 1 for a lock without the installer's archive row or the crate's version, or
   with the status of the failing download, check, installer or program

 @example
 ```ts
 const binFolder = await installCargoInstallTool({
   lock,
   crate: 'cargo-nextest',
   platform,
   cabinet,
   work,
 },);
 ```
 */
export async function installCargoInstallTool(
  {
    lock,
    crate,
    platform,
    cabinet,
    work,
  }: {
    readonly lock: unknown;
    readonly crate: string;
    readonly platform: PlatformNames;
    readonly cabinet: string;
    readonly work: string;
  },
): Promise<string> {
  // Both fields are read before anything is downloaded, so a lock that names no version or no program fails the step
  // instead of after a download.
  /**
   The version the lock records for the crate.
   */
  const version = lockedVersion({
    lock,
    row: `cargo:${crate}`,
  },);
  /**
   The program the crate's row names.
   */
  const program = lockedProgram({
    lock,
    row: `cargo:${crate}`,
  },);
  /**
   Whether the crate's row asks for its default features off, which decides whether the compile fallback builds the
   crate the way the row's crate needs.
   */
  const noDefaultFeatures = cargoNoDefaultFeatures({
    lock,
    crate,
  },);
  /**
   Folder the installer is unpacked into.
   */
  const installerFolder = join(
    work,
    BINSTALL_PROGRAM,
  );
  await unpackRootProgram({
    archive: await fetchLockedArchive({
      lock,
      rowId: BINSTALL_ROW,
      tool: BINSTALL_PROGRAM,
      platform,
      work,
    },),
    directory: installerFolder,
    program: BINSTALL_PROGRAM,
    archiveLabel: BINSTALL_ROW,
  },);
  await runProgramOrEnd({
    file: join(
      installerFolder,
      BINSTALL_PROGRAM,
    ),
    args: [
      ...BINSTALL_FLAGS,
      '--version',
      version,
      '--root',
      cabinet,
      // The switch sits before the crate name, the way `cargo install` and `cargo-binstall` both read their own
      // arguments; the list is spread so a row without it passes nothing.
      ...(noDefaultFeatures ? ['--no-default-features',] : []),
      ...(BINSTALL_SOURCE_ARGUMENTS.get(crate,) ?? []),
      crate,
    ],
    cwd: process.cwd(),
  },);
  /**
   Where the installer leaves the crate's programs.
   */
  const binFolder = join(
    cabinet,
    'bin',
  );
  await runProgramOrEnd({
    file: join(
      binFolder,
      program,
    ),
    args: versionArgumentsOf(program,),
    cwd: process.cwd(),
  },);
  return binFolder;
}

//endregion Installing one tool
