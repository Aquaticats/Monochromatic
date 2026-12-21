/**
 The private rollback record written before settings installation changes any target.

 It stores prior snapshots and installed text so interruption and a later rollback can restore what
 this package changed.
 */

import type {
  FileSnapshot,
  LinkSnapshot,
} from './install-settings-paths.ts';

//region Constants

/**
 The only rollback record schema version this module accepts.
 */
export const EVIDENCE_VERSION = 1;

//endregion Constants

//region Types

/**
 A file snapshot written the way the rollback record stores it.
 */
export type StoredFileSnapshot =
  | { readonly kind: 'absent' }
    | {
      readonly kind: 'present';
      readonly text: string;
      readonly mode: number;
    };

/**
 A launcher link snapshot written the way the rollback record stores it.
 */
export type StoredLinkSnapshot =
  | { readonly kind: 'absent' }
    | {
      readonly kind: 'symlink';
      readonly target: string;
    };

/**
 One target's prior and installed contents.
 */
export type RecordedFile = {
  /**
   Snapshot taken before installation.
   */
  readonly before: FileSnapshot;

  /**
   Snapshot expected after installation.
   */
  readonly after: StoredFileSnapshot;
};

/**
 The complete private rollback record.
 */
export type RollbackEvidence = {
  /**
   Record schema version.
   */
  readonly version: typeof EVIDENCE_VERSION;

  /**
   Normalized Pi agent directory.
   */
  readonly agentDirectory: string;

  /**
   Normalized package directory.
   */
  readonly packageDirectory: string;

  /**
   Normalized launcher artifact path.
   */
  readonly launcherPath: string;

  /**
   Normalized process shell artifact path.
   */
  readonly processShellPath: string;

  /**
   Recorded settings target snapshots.
   */
  readonly settings: RecordedFile;

  /**
   Recorded processes target snapshots.
   */
  readonly processes: RecordedFile;

  /**
   Recorded launcher target snapshots.
   */
  readonly launcher: {
    /**
     Launcher link snapshot before installation.
     */
    readonly before: LinkSnapshot;

    /**
     Launcher target published by installation.
     */
    readonly afterTarget: string;
  };

  /**
   Directories created during installation.
   */
  readonly createdDirectories: readonly string[];
};

//endregion Types

//region Encoding

/**
 Encodes a rollback record as readable JSON.

 @param evidence - record to encode

 @param indent - indentation used for the private file

 @returns the complete record text

 @example
 ```ts
 const text = evidenceTextOf({ evidence, indent: '  ' });
 ```
 */
export function evidenceTextOf({
  evidence,
  indent,
}: {
  readonly evidence: RollbackEvidence;
  readonly indent: string;
},): string {
  return JSON.stringify(
    evidence,
    null,
    indent,
  );
}

//endregion Encoding
