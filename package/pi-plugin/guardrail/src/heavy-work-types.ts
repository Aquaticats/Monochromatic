/**
 Shapes the note before heavy work is made of.

 @module
 */

//region Types

/**
 What kind of heavy work a command starts, which decides where the note says to run it instead.
 */
type HeavyWorkKind =
  | 'build-or-test'
    | 'container'
    | 'emulator'
    | 'journal-pattern'
    | 'local-virtual-machine'
    | 'repository-root-search'
    | 'worktree-add';

/**
 One heavy work a command line starts.
 */
type HeavyWork = {
  readonly kind: HeavyWorkKind;
  /**
   Words of the heavy program as the shell passes them, without the wrappers around it
   (`timeout`, `systemd-run`, `mise exec --`).
   */
  readonly words: readonly string[];
  /**
   Settings and words as the command spells them, quotes and all, so that a copied command means the same.
   */
  readonly spelled: readonly string[];
  /**
   Folder the program starts in, after the `cd` steps spelled before it.
   */
  readonly cwd: string;
  /**
   Whether that folder can be told: a `cd` to a computed folder leaves it unknown.
   */
  readonly folderKnown: boolean;
};

/**
 What reading a command line asks the file system.
 */
type HeavyWorkFiles = {
  /**
   Whether anything stands at a path.
   */
  readonly exists: (path: string,) => Promise<boolean>;
  /**
   Home folder, which a leading `~` names.
   */
  readonly home: string;
};

//endregion Types

export type {
  HeavyWork,
  HeavyWorkFiles,
  HeavyWorkKind,
};
