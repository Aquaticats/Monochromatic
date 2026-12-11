#!/usr/bin/env node
/**
 Move every source folder the placement data places, one folder at a time, in the order the plan gives.

 The order is the plan's own (`doc/planning/cli-git-source-layout-target-tree.md`, section "Move order", step 7: "one
 commit per source folder of the rescan's list, bottom first"). A folder's `uses/` links name the folders its code uses
 (`AGENTS.md`, rule `LYD`), so a folder comes after every folder it uses and before the folders that use it: the bottom
 of the tree moves first. A folder that stands under a group folder comes before that group, because the group's move
 rewrites the paths its children stand under. The tree holds one loop of folders, and no order can satisfy a loop: a
 folder already on the walk's own stack is left where the walk found it, and the run prints the order it took.

 The `mise` task that starts it is `native:move:every-source-folder` in `package/git-policy/cli/mise.toml`, and the
 task for one folder is `native:move:source-folder`.

 One folder's move is whole or undone (`bin/native-source-folder-move.ts`): it refuses before its first write when a path
 it will write holds an uncommitted change, it puts every path it wrote back to the commit it started from when it stops,
 and it makes the folder's one commit. So this command ends at the first refusal or failed check, having moved and
 committed nothing after it, and leaves every folder it had finished committed and every folder it had not started
 untouched.

 Before its first folder, and before each folder, it reads the tree through `refuseDirtyTree`, which refuses a source root
 or allow list that holds a path differing from `HEAD` or standing untracked and prints the commands that put the tree
 back: a kill between a move's renames and its commit leaves a folder a later run would read as finished.

 A folder the data's placement table does not name and no row under `layout-placement/decided/` places a file of, and the
 order therefore never visits, is printed as `UNNAMED <path>`, and the run ends with a status that is not 0 while one
 stands, so no sweep can end "nothing left" with folders it never looked at.

 The words are `--dry-run`, `--check-command <words>`, the five paths a fixture names (`--crate-root`,
 `--repository-root`, `--data`, `--decided`, `--target-tree-files`, and `--lifts`), `--beside-the-crate <path>` for a
 folder beside the crate whose TypeScript and `mise.toml` name source paths, and `--message-prefix <text>` for the words
 each folder's commit message begins with.

 ## The files this module's code stands in

 This file is the module's public surface: its header, the two roots a run's words default to, the re-exports every
 caller imports, and the start of the command. The code stands in the files beside it, one concern each, in this order
 of use, and a file uses only the files above it:

 1. `bin/native-move-every-source-folder-the-words-a-run-reads.ts`: the words one run reads, and the type of them.
 2. `bin/native-move-every-source-folder-what-stands-at-one-path.ts`: whether an entry stands at a path, the names of a
 folder's entries, and the kernel's answer that nothing stands there.
 3. `bin/native-move-every-source-folder-the-folders-the-data-places.ts`: the group file, every folder a move may put a
 file in, and whether a folder's files already stand at their targets.
 4. `bin/native-move-every-source-folder-the-folders-standing-under-the-source-root.ts`: the folders the source root
 holds with Rust files in them, and the data's own folder keys resolved against them.
 5. `bin/native-move-every-source-folder-the-folders-a-sweep-visits.ts`: the folders one sweep moves, and the folders
 standing that its order leaves out.
 6. `bin/native-move-every-source-folder-the-order-the-sweep-takes.ts`: the `uses/` graph and the order read from it.
 7. `bin/native-move-every-source-folder-a-refusal-this-walk-records.ts`: the two refusals this command records, and
 their sentence.
 8. `bin/native-move-every-source-folder-printing-the-sweep.ts`: what one run prints, and whether it failed.
 9. `bin/native-move-every-source-folder-reading-the-sweep.ts`: everything a run reads before its first folder moves.
 10. `bin/native-move-every-source-folder-walking-the-folders.ts`: the walk over the folders, one move at a time.
 11. `bin/native-move-every-source-folder-sweeping-every-folder.ts`: the command that reads, walks, prints and exits.

 Unapproved and non-final: the owner declares completion.
 */
import { resolve, } from 'node:path';

import { main, } from './native-move-every-source-folder-sweeping-every-folder.ts';

export {
  alreadyAtItsTarget,
  namedFolders,
  rowFoldersOf,
  targetFoldersOf,
} from './native-move-every-source-folder-the-folders-the-data-places.ts';
export {
  foldersHoldingPlacedRust,
  foldersStanding,
  resolvedSourceFolders,
} from './native-move-every-source-folder-the-folders-standing-under-the-source-root.ts';
export {
  foldersNamed,
  foldersPlaced,
  unnamedFolders,
} from './native-move-every-source-folder-the-folders-a-sweep-visits.ts';
export {
  folderUses,
  foldersBottomFirst,
} from './native-move-every-source-folder-the-order-the-sweep-takes.ts';

/**
 The crate's root, which is the folder this command's `bin/` sits in.

 `package/git-policy/cli`.
 */
const crateRoot = resolve(
  import.meta.dirname,
  '..',
);

/**
 The repository's root, which is three folders above the crate's own.
 */
const repositoryRoot = resolve(
  crateRoot,
  '..',
  '..',
  '..',
);

if (import.meta.main) await main({
  crateRoot,
  repositoryRoot,
},);
