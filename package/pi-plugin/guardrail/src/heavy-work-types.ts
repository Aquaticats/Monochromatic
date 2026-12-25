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
   Words of the heavy program, with the wrappers around it (`timeout`, `systemd-run`) taken off.
   */
  readonly words: readonly string[];
  /**
   Folder the program starts in, after the `cd` steps spelled before it.
   */
  readonly cwd: string;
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
