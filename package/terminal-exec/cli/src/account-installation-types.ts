/**
 Shapes passed between the account launcher installation modules.

 @module
 */

import type { Stats, } from 'node:fs';

import type {
  ENTRY_ABSENT,
  FILE_ABSENT,
  NO_MANIFEST,
} from './account-installation-constants.ts';

//region Records

/**
 Digests of the files an installation wrote, stored in the bundle manifest.
 */
export type InstalledManifest = {
  readonly files: Readonly<Record<string, string>>;
};

/**
 Manifest read result: a parsed manifest, or the sentinel for none.
 */
export type ManifestRead = InstalledManifest | typeof NO_MANIFEST;

//endregion Records

//region Build output

/**
 One module read from the built output.
 */
export type BuiltFile = {
  readonly name: string;
  readonly bytes: Uint8Array;
  readonly sha256: string;
  readonly mode: number;
};

//endregion Build output

//region Filesystem state

/**
 Metadata of a path, or the sentinel for a missing entry.
 */
export type EntryState = Stats | typeof ENTRY_ABSENT;

/**
 File bytes, or the sentinel for a missing file.
 */
export type FileBytes = Uint8Array | typeof FILE_ABSENT;

/**
 What is already at the target of a built module.
 */
export type ExistingFileState =
  | { readonly kind: 'absent'; }
    | { readonly kind: 'foreign'; }
    | {
      readonly kind: 'build';
      readonly bytes: Uint8Array;
    };

/**
 One built module and what the task will do with it.
 */
export type PlannedFile = {
  readonly file: BuiltFile;
  readonly target: string;
  readonly action: 'create' | 'replace' | 'keep';
};

/**
 One account link and what the task will do with it.
 */
export type PlannedLink = {
  readonly linkPath: string;
  readonly action: 'create' | 'keep';
};

//endregion Filesystem state

//region Entry options and result

/**
 One change the task made, described for the account holder.
 */
export type AccountInstallationResult = {
  readonly changes: readonly string[];
  readonly current: boolean;
};

/**
 Inputs for installing the built launcher into one home folder.
 */
export type InstallLauncherOptions = {
  readonly home: string;
  readonly builtDirectory: string;
  readonly preManifestBuildSha256?: ReadonlyMap<string, string>;
  readonly beforeEntryPointSwitch?: () => Promise<void>;
};

//endregion Entry options and result
