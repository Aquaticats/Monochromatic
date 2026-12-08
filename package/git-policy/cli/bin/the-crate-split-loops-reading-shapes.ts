/**
 What one reading of the crate's loops answers: the loops between files, between target folders and between groups, every
 pair of target folders that use each other with what ends it, and the counts a reader checks the reading by.

 These are the shapes the command prints and writes as data, so a reader of `--json` reads the same words the printed lines
 carry.

 @module
 */

import type {
  Unfollowed,
  Use,
} from './the-crate-split-loops-uses.ts';

/**
 One loop between files, with every use of it.
 */
export type FileLoop = {
  readonly size: number;
  readonly files: readonly string[];
  readonly usesInside: number;
};

/**
 One loop between target folders.
 */
export type FolderLoop = {
  readonly size: number;
  readonly folders: readonly string[];
  readonly crates: readonly string[];
};

/**
 One loop between groups of target folders.
 */
export type GroupLoop = {
  readonly size: number;
  readonly groups: readonly string[];
};

/**
 One pair of target folders that use each other, with the uses of each direction and what ends the pair.
 */
export type FolderPair = {
  /**
   The first folder of the pair, in code unit order.
   */
  readonly first: string;
  /**
   The second folder of the pair, in code unit order.
   */
  readonly second: string;
  /**
   What ends the pair: moving files, or a change of code.
   */
  readonly ends: 'ROW' | 'CODE';
  /**
   Why a change of code ends the pair: a loop between files holds two of its files, or no set of files ends it without
   moving every file of one folder. A row ends a pair for neither reason, and its `why` is the empty text.
   */
  readonly why: 'a loop between files' | 'every file of one folder' | '';
  /**
   The files whose move to the other folder of the pair ends it, when a row ends it.
   */
  readonly moved: readonly string[];
  /**
   The loop between files that holds two of the pair's files, when a change of code ends it.
   */
  readonly fileLoop: readonly string[];
  /**
   The uses of each direction once the named files have moved, which is what says a row ends the pair: one of the two
   counts is zero.
   */
  readonly afterTheMove: {
    /**
     The uses running from the first folder into the second once the named files have moved.
     */
    readonly firstToSecond: number;
    /**
     The uses running from the second folder into the first once the named files have moved.
     */
    readonly secondToFirst: number;
  };
  /**
   The uses running from the first folder into the second.
   */
  readonly firstToSecond: readonly Use[];
  /**
   The uses running from the second folder into the first.
   */
  readonly secondToFirst: readonly Use[];
};

/**
 What one reading of the tree read and found.
 */
export type LoopsReading = {
  /**
   What the reading counted.
   */
  readonly read: {
    /**
     Every `.rs` file under the crate's source folder.
     */
    readonly sourceFiles: number;
    /**
     The files the release build compiles.
     */
    readonly releaseFiles: number;
    /**
     The files only a test-gated declaration reaches.
     */
    readonly testOnlyFiles: number;
    /**
     The `.rs` files no `mod` declaration reaches.
     */
    readonly unreachedFiles: readonly string[];
    /**
     How many paths the release files wrote.
     */
    readonly pathsWritten: number;
    /**
     How many of those paths named only names of the file that writes them.
     */
    readonly usesInsideOneFile: number;
    /**
     How many of those paths named another crate: a path of the standard library or of a dependency, which this reading
     counts nowhere because it reads this crate's own files and nothing else.
     */
    readonly pathsOfAnotherCrate: number;
    /**
     Every target folder the placement data gives the release files.
     */
    readonly targetFolders: number;
    /**
     How many pairs of target folders use each other.
     */
    readonly mutualPairs: number;
    /**
     How many uses were followed to the file that defines the item.
     */
    readonly usesFollowed: number;
    /**
     How many of those named a file no placement covers, which no folder of the move holds.
     */
    readonly usesNamingAnUnplacedFile: number;
    /**
     How many named a file outside the release build.
     */
    readonly usesNamingATestOnlyFile: number;
  };
  /**
   Every use the reading followed, both of its ends in a folder the placement covers.
   */
  readonly uses: readonly Use[];
  /**
   Every use the reading could not follow, in source order.
   */
  readonly unfollowed: readonly Unfollowed[];
  /**
   The loops between files, the largest first.
   */
  readonly fileLoops: readonly FileLoop[];
  /**
   The loops between target folders, the largest first.
   */
  readonly folderLoops: readonly FolderLoop[];
  /**
   The group data, whether it stood, and the folders no group of it names.
   */
  readonly groups: {
    readonly stands: boolean;
    readonly file: string;
    readonly ungroupedFolders: readonly string[];
  };
  /**
   The loops between groups, when the group data stood.
   */
  readonly groupLoops: readonly GroupLoop[];
  /**
   Every pair of target folders that use each other, the pairs a change of code ends first.
   */
  readonly pairs: readonly FolderPair[];
  /**
   The release files no placement row covers.
   */
  readonly unplaced: readonly string[];
  /**
   The release files no loop of any kind stands over, which is what the command's exit status reads.
   */
  readonly anyLoop: boolean;
};
