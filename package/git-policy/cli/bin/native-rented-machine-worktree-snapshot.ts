/**
 The worktree as a rented machine receives it when its remote cannot be fetched: the names this crate and its path
 crates are listed by, the archive made from the worktree itself, and its push into the machine's shared folder. The
 normal route checks out the pushed commit from its anonymous public remote on the machine and never makes this archive;
 this archive is the fallback, kept as it was.

 The list is the container gate's own (`bin/native-wrapper-snapshot.ts`), so a crate this one links reaches a rented
 machine exactly as it reaches the gate, and a linked crate the list misses fails that module's control rather than
 arriving absent here.

 The archive is made from the worktree rather than from a copied snapshot of it. A copy takes the day's modification
 times for every file, and a `cargo` on the machine compares a source's time with the time it recorded at its last build:
 every source would read as changed, and a second call would compile the whole crate again instead of what the round
 changed. `tar` from the worktree keeps each file's own time, which is what the machine's compile output is compared
 against.

 Unapproved and non-final: the owner declares completion.
 */
import { writeFile, } from 'node:fs/promises';
import {
  isAbsolute,
  relative,
  resolve,
} from 'node:path';

import { LOG_FILE_MODE, } from './mvm-guest-bounds.ts';
import { guestBackend, } from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { host as runHostCommand, } from './mvm-guest-host-command.ts';
import { ensureTheGuestSharedFolder, } from './mvm-guest-shared-folder.ts';
import { repositorySettingsFileName, } from './native-test-settings-file.ts';
import {
  type SnapshotEntry,
  wrapperSnapshotEntries,
} from './native-wrapper-snapshot.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 The snapshot's name inside the machine's shared folder, which is where `mvm push` writes it.
 */
export const SNAPSHOT_ARCHIVE = 'subject.tar.gz';

/**
 The file the worktree's snapshot entries are listed in on this host, which `tar` reads them from.
 */
const SNAPSHOT_LIST = 'snapshot-files.txt';

/**
 The planning data the placement of every source file is read from, as one path below the worktree's root.

 `src/source_guard/no_lifted_library_file_names_a_program_text_helper_tests.rs` reads it to answer which
 library a source file's folder goes to, so a machine that carries the crate carries the data beside it.
 */
const planningDataName = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The files the crate list does not hold, which its tests and format checks still read from the repository.

 `src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/config_repository_tests.rs` reads the repository's own settings file, and the container gate's
 snapshot copies it for that reason (`bin/native-test-snapshot.ts`); the root `clippy.toml` is copied beside it there,
 and the root `rustfmt.toml` governs `cargo fmt --check` on the rented machine so formatting matches this repository.
 `planningDataName` is the planning data round 7's mover places every source file by, which stands under
 `doc/planning`, and both `source_guard` checks that place a release file read it at run time from the repository it
 stands in, so a machine without it fails each with "could not be read" where a checkout holds the path.

 @param root - the worktree's own folder

 @returns the entries, each named by its own path below the worktree

 @example
 ```ts
 await repositoryRootEntries({ root: '/work' });
 ```
 */
export async function repositoryRootEntries({ root, }: { readonly root: string; },): Promise<readonly SnapshotEntry[]> {
  /**
   The repository's settings file name, which this repository may still keep under its earlier name.
   */
  const settingsFile = await repositorySettingsFileName({ root, },);
  return [
    'clippy.toml',
    planningDataName,
    'rustfmt.toml',
    settingsFile,
  ].map(function entryOf(name: string,): SnapshotEntry {
    return {
      from: resolve(
        root,
        name,
      ),
      to: resolve(
        root,
        name,
      ),
    };
  },);
}

/**
 The fuzz sidecar beside the wrapper crate, as a directory below `package`.

 The check action compiles it (`bin/native-rented-machine-command.ts`, `SIDECAR_CHECK_WORDS`), so the machine needs its
 sources as well as the wrapper's.
 */
export const sidecarCrate = 'git-policy/cli.fuzz';

/**
 The sidecar's own files that the machine's compile and the sidecar's generator controls read.

 `Cargo.toml` and `Cargo.lock` are the crate and the versions its lock pins; `src/` and `fuzz_targets/` are every
 target the compile builds; `examples/` holds the seed writer, which `--all-targets` compiles; and `seed/` is read by
 `src/controls_tests.rs` through `CARGO_MANIFEST_DIR`, so the generator controls fail without it. Nothing else the
 sidecar holds is read by a compile or a control: its `bin/` scripts start containers, which no action here does.
 */
const sidecarEntryNames = [
  'Cargo.lock',
  'Cargo.toml',
  'examples',
  'fuzz_targets',
  'seed',
  'src',
] as const;

/**
 The sidecar's entries, each named by its path below the worktree.

 @param root - the worktree's own folder

 @returns one entry per file or folder the sidecar's compile reads

 @example
 ```ts
 sidecarEntriesOf({ root: '/work' }); // [{ from: '/work/package/git-policy/cli.fuzz/Cargo.toml', to: '/work/…' }]
 ```
 */
export function sidecarEntriesOf({ root, }: {
  readonly root: string;
},): readonly SnapshotEntry[] {
  return sidecarEntryNames.map(function entryOf(name: string,): SnapshotEntry {
    /**
     The sidecar's own path, which the entry is read from and unpacked into.
     */
    const path = resolve(
      root,
      'package',
      sidecarCrate,
      name,
    );
    return {
      from: path,
      to: path,
    };
  },);
}

/**
 Every entry this worktree's snapshot holds: the crates the wrapper links, the repository root's files, and the fuzz
 sidecar the check action compiles.

 @param root - the worktree's own folder, which every path is read from

 @returns the entries, in the order the snapshot lists them

 @example
 ```ts
 const entries = await rentedSnapshotEntries({ root: '/work' });
 ```
 */
export async function rentedSnapshotEntries({ root, }: {
  readonly root: string;
},): Promise<readonly SnapshotEntry[]> {
  return [
    ...wrapperSnapshotEntries({ context: root, },),
    ...await repositoryRootEntries({ root, },),
    ...sidecarEntriesOf({ root, },),
  ];
}

/**
 The worktree-relative name of every file and folder a rented machine is given, in the order the snapshot lists them.

 @param root - the worktree's own folder, which the names are relative to

 @param entries - the snapshot's entries, as `wrapperSnapshotEntries` lists them

 @returns each entry's worktree-relative path

 @throws RentedMachineError when an entry sits outside the worktree

 @example
 ```ts
 const names = snapshotEntryNames({ root: '/work', entries });
 ```
 */
export function snapshotEntryNames({
  root,
  entries,
}: {
  readonly root: string;
  readonly entries: readonly SnapshotEntry[];
},): readonly string[] {
  return entries.map(function named(entry: SnapshotEntry,): string {
    /**
     This entry's path below the worktree's own folder.
     */
    const name = relative(
      root,
      entry.from,
    );
    if (isAbsolute(name,) || name.startsWith('..',))
      throw new RentedMachineError(`the snapshot entry ${entry.from} is not inside the worktree ${root}`);
    return name;
  },);
}

/**
 The words `tar` is given to write the worktree's snapshot from the worktree itself.

 @param archivePath - where the archive is written on this host

 @param listPath - the file holding one worktree-relative name per line

 @param root - the worktree's own folder, which `tar` reads the names from

 @returns `tar`'s words, each one whole

 @example
 ```ts
 const words = snapshotTarWordsOf({ archivePath: '/logs/subject.tar.gz', listPath: '/logs/snapshot-files.txt', root: '/work' });
 ```
 */
export function snapshotTarWordsOf({
  archivePath,
  listPath,
  root,
}: {
  readonly archivePath: string;
  readonly listPath: string;
  readonly root: string;
},): readonly string[] {
  return [
    '--create',
    '--gzip',
    '--file',
    archivePath,
    '--directory',
    root,
    '--files-from',
    listPath,
  ];
}

/**
 Push this worktree's snapshot into the machine's shared folder, ready for the action's script to unpack.

 @param chosen - the machine the call drives and its host-side log folder

 @param root - the worktree's own folder, which the snapshot is read from

 @throws RentedMachineError when `tar` or `mvm push` refused, through the step commands' own refusals

 @example
 ```ts
 await pushTheWorktreeSnapshot({ chosen, root: '/work' });
 ```
 */
export async function pushTheWorktreeSnapshot({
  chosen,
  root,
}: {
  readonly chosen: GuestFacts;
  readonly root: string;
}): Promise<void> {
  /**
   Where the archive of the worktree's own files is written on this host.
   */
  const archivePath = resolve(
    chosen.logDir,
    SNAPSHOT_ARCHIVE,
  );
  /**
   The file the worktree-relative names are listed in, which `tar` reads them from.
   */
  const listPath = resolve(
    chosen.logDir,
    SNAPSHOT_LIST,
  );
  /**
   Every file and folder the snapshot copies, as the container gate lists them and with the repository root's own
   files beside them, named below the worktree.
   */
  const names = snapshotEntryNames({
    root,
    entries: await rentedSnapshotEntries({ root, },),
  },);
  await writeFile(
    listPath,
    `${names.join('\n',)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  await runHostCommand({
    chosen,
    command: 'tar',
    args: snapshotTarWordsOf({
      archivePath,
      listPath,
      root,
    },),
    log: 'host-package.log',
  },);
  /**
   The backend this call drives, which decides where `mvm push` writes the archive.
   */
  const backend = guestBackend();
  // A backend that mounts no share has no folder for the push to land in until this makes one.
  await ensureTheGuestSharedFolder({ chosen, },);
  await runHostCommand({
    chosen,
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'push',
      chosen.name,
      archivePath,
      backend.pushDestinationOf(SNAPSHOT_ARCHIVE,),
    ],
    log: 'guest-push.log',
  },);
}
