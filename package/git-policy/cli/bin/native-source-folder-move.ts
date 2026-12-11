/**
 Move one source folder of this crate into the target folders the placement data names, and bring every path with it.

 Round 7 of the crate split moves every source file of `src` into a target folder, and the project decided on
 2026-12-07T19:51:43-05:00 that a tool makes each move rather than a person
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "How round 7 runs: one placement table and one mover").
 This module is that tool's writing half: `bin/native-source-folder-placement.ts` decides where each file goes, and this
 one moves the files, rewrites every path that names the folder, writes the target folders' indexes, rewrites the two
 lists the layout rules and the published surface read, and makes the folder's one commit.

 The ten kinds of change a move makes are the ten the hand move of `src/native/zfs_compatibility_gate/` into
 `src/the_zfs_kernel_gate/` measured (`1a3fe5a33e` against `0ee04cbb5a`): the moved files and their sidecars, the
 folder's index, `src/lib.rs`, every `crate::<folder>::<module>` path in `use` trees and bodies, the `super::`
 paths between files that end in different folders, the `uses/` links, the two lists under `layout-allow-list/`, the
 published-name list, the planted-control tables and the paths in `mise.toml` and `e2e/`, and the two release documents.

 What the tool refuses, and the sentence it refuses with: a file no row and no rule places, a target path that already
 holds a file, two source files that would end at one target name, a line of a folder's index that the splitting module
 cannot split, a target folder no record gives a sentence for, an allow-list line the move would add without the file
 pair that proves the use stood before, and a file that writes one moved path two ways, whose refusals name the file and
 both spellings (`spellingsThatDisagree`).

 The tool writes an index's file list only where the moved list names a file the folder no longer holds, leaves a file
 out, or lists a file before a file it uses. The order it writes is then the dependency order the top-doc rule reads,
 and the block's own order is reported beside it. The block's folder job sentence is reported too; the index keeps the
 hand-written top doc that says the same job at greater length.

 A folder whose files go to several target folders keeps no index of its own: the splitting module
 (`bin/native-one-index-per-target-folder.ts`) answers one index for each target folder that receives a module of it, and
 the move writes each one where its folder holds none, merges the carried `mod` lines, `use` items and list entries into
 an index that already stands, and removes the old `mod.rs` in the same commit. A path that named an item through the old
 index's re-exports takes the folder that now carries it. The old index's `What:`/`Why:` paragraph is carried into no new
 index, and the move appends it, under the old folder's path and the commit, to
 `doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md`, so no sentence of an old index is lost
 (`doc/the-mover-splits-an-index-into-one-index-for-each-target-folder-2026-12-08.md`).

 A move is whole or undone: before its first write it refuses, naming them, the paths Git reports an uncommitted change
 in; it records every write it makes, and a stop after the first write puts exactly those paths back to the commit it
 started from, says how many and which, and leaves every other path as it stands (`UndoLog`). After it rewrites a file's
 paths and before the check command, it formats every Rust file it wrote with `rustfmt`, so no move leaves an import out
 of order. The program crate's name, the crate's source root and its edition are read from the planning data, the
 libraries file and `Cargo.toml` (`bin/native-source-layout.ts`), never typed here. The two commands that start it are
 `bin/native-move-source-folder.ts` for one folder and `bin/native-move-every-source-folder.ts` for every folder the data
 places.

 Unapproved and non-final: the owner declares completion.


 ## The order the module is split into

 Every file this list names imports only the files the list names after it, and no two files import each other. The list
 runs from the module surface's own two commands down to the records and the options every one of them reads.

1.  `native-source-folder-move-moving-one-folder.ts`
2.  `native-source-folder-move-moving-named-files.ts`
3.  `native-source-folder-move-planning-the-move.ts`
4.  `native-source-folder-move-the-widenings-of-a-move.ts`
5.  `native-source-folder-move-the-new-text-of-every-file.ts`
6.  `native-source-folder-move-a-user-in-another-folder.ts`
7.  `native-source-folder-move-widening-the-visibility.ts`
8.  `native-source-folder-move-the-top-docs-of-the-indexes-a-move-replaced.ts`
9.  `native-source-folder-move-the-paths-a-move-writes.ts`
10. `native-source-folder-move-the-reexports-of-the-old-indexes.ts`
11. `native-source-folder-move-the-published-name-list.ts`
12. `native-source-folder-move-the-crate-roots-text-of-a-move.ts`
13. `native-source-folder-move-the-crate-root-and-its-reexports.ts`
14. `native-source-folder-move-the-top-docs-of-a-shelf.ts`
15. `native-source-folder-move-the-path-attributes-a-file-declares.ts`
16. `native-source-folder-move-planning-the-indexes.ts`
17. `native-source-folder-move-the-indexes-of-a-split-folder.ts`
18. `native-source-folder-move-the-index-of-one-target-folder.ts`
19. `native-source-folder-move-the-files-a-target-folder-holds.ts`
20. `native-source-folder-move-making-the-move.ts`
21. `native-source-folder-move-formatting-the-rust-files-a-move-wrote.ts`
22. `native-source-folder-move-applying-a-move.ts`
23. `native-source-folder-move-undoing-a-stopped-move.ts`
24. `native-source-folder-move-rewriting-a-files-text.ts`
25. `native-source-folder-move-a-file-that-writes-a-folder-twice.ts`
26. `native-source-folder-move-the-spellings-a-file-writes.ts`
27. `native-source-folder-move-planning-the-allow-list.ts`
28. `native-source-folder-move-the-allow-list-lines.ts`
29. `native-source-folder-move-reconciling-the-allow-list.ts`
30. `native-source-folder-move-a-two-ended-line-in-the-allow-list.ts`
31. `native-source-folder-move-a-missing-link-in-the-allow-list.ts`
32. `native-source-folder-move-a-link-in-the-allow-list.ts`
33. `native-source-folder-move-the-proof-of-an-allow-list-line.ts`
34. `native-source-folder-move-the-link-moves-of-a-move.ts`
35. `native-source-folder-move-the-links-of-a-move.ts`
36. `native-source-folder-move-the-folder-paths-of-a-move.ts`
37. `native-source-folder-move-the-allow-list-graph.ts`
38. `native-source-folder-move-a-group-line-in-the-allow-list.ts`
39. `native-source-folder-move-summary-missing-lines.ts`
40. `native-source-folder-move-a-use-that-proves-a-line.ts`
41. `native-source-folder-move-a-folder-named-in-the-allow-list.ts`
42. `native-source-folder-move-the-folders-a-line-names.ts`
43. `native-source-folder-move-includes-and-path-attributes.ts`
44. `native-source-folder-move-the-path-rewrites-of-a-move.ts`
45. `native-source-folder-move-the-path-attributes-of-a-file.ts`
46. `native-source-folder-move-the-files-a-move-rewrites.ts`
47. `native-source-folder-move-the-files-a-folder-leaves.ts`
48. `native-source-folder-move-refusing-an-uncommitted-tree.ts`
49. `native-source-folder-move-reading-the-placement.ts`
50. `native-source-folder-move-refusing-a-taken-target.ts`
51. `native-source-folder-move-an-indexs-file-list.ts`
52. `native-source-folder-move-reading-the-target-blocks.ts`
53. `native-source-folder-move-committing-a-move.ts`
54. `native-source-folder-move-types.ts`
55. `native-source-folder-move-the-files-a-folder-keeps.ts`
56. `native-source-folder-move-the-path-of-each-move.ts`

 @module
 */

export {
  spellingsThatDisagree,
} from './native-source-folder-move-a-file-that-writes-a-folder-twice.ts';

export {
  widenedTextOf,
} from './native-source-folder-move-a-user-in-another-folder.ts';

export {
  dependencyOrder,
} from './native-source-folder-move-an-indexs-file-list.ts';

export {
  changedLines,
  includeRewritesOf,
} from './native-source-folder-move-includes-and-path-attributes.ts';

export {
  pathAttributeRewritesOf,
} from './native-source-folder-move-the-path-attributes-of-a-file.ts';

export {
  moveSourceFiles,
} from './native-source-folder-move-moving-named-files.ts';

export {
  moveSourceFolder,
} from './native-source-folder-move-moving-one-folder.ts';

export {
  readGroup,
  readLayout,
  readPlacement,
} from './native-source-folder-move-reading-the-placement.ts';

export {
  readTargetBlocks,
} from './native-source-folder-move-reading-the-target-blocks.ts';

export {
  refuseDirtyTree,
} from './native-source-folder-move-refusing-an-uncommitted-tree.ts';

export {
  rewriteText,
} from './native-source-folder-move-rewriting-a-files-text.ts';

export {
  type FilesLeavingAnswer,
  type TheFilesLeaving,
  stayingPlacement,
} from './native-source-folder-move-the-files-a-folder-keeps.ts';

export {
  filesLeavingWith,
  readFilesLeaving,
} from './native-source-folder-move-the-files-a-folder-leaves.ts';

export {
  wideningsOf,
} from './native-source-folder-move-the-widenings-of-a-move.ts';

export {
  type AddedAllowLine,
  type AllowListReport,
  type CarriedFolder,
  type IndexReport,
  type MadeLink,
  type MoveOptions,
  type MoveReport,
  type MovedPath,
  type RewrittenFile,
  SourceFolderMoveRefusalError,
  type UndoAnswer,
  type Widened,
  type WidenedField,
  type WritePlan,
} from './native-source-folder-move-types.ts';
export type {
  SourceLayout,
} from './native-source-layout.ts';
