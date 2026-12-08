/**
 Rounds 1 and 6 of the crate split, read out of the crate's own code: the named changes of step 2 that round 1 places and
 re-points, and the re-exports outside an index file that round 6 deletes the last of.

 Round 6 reads the crate and, beside it, the packages a lift has taken a library into, because a re-export line that left
 the crate with the file it stands in has not been deleted
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the
 crate").
 */
import { basename, } from 'node:path';

import {
  reExportedPathOf,
  textOutsideItsCommentsAndLiterals,
} from './the-crate-split-rounds-left-code-scans.ts';
import { moduleShapeOf, } from './the-crate-split-rounds-left-inline-modules-in-a-text.ts';
import { reExportsANameOfAnInlineModule, } from './the-crate-split-rounds-left-whether-a-path-stays-inside-a-body.ts';
import {
  firstFew,
  linesOf,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  type CrateSources,
  INDEX_FILE_NAMES,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import {
  isDirectory,
  manifestStands,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';
import {
  liftedLibraryFilesOf,
  readLiftedLibrarySources,
} from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
import { libraryManifestPathOf, } from './the-crate-split-rounds-left-whether-a-library-has-left.ts';

/**
 The changes of the plan's step 2 that round 1 places and re-points, each read by the name the tree spells.

 They are read by name and never by path, because round 7 moves every file again: a round that read done stays done when
 its reading names the item rather than the file the item sat in.
 */
const STEP_TWO_CHANGES: readonly string[] = [
  'worktree_command_facts',
  'copy_file_exclusive',
  'rename_noreplace',
  'engine_failure_hint',
  'push_hint_field',
];

/**
 Round 1, `refactor/git-policy-cli-split-single-item-moves`: the rest of step 2.

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when every named change of step 2 is somewhere in the crate's code

 @example
 ```ts
 const reading = roundOne({ sources });
 ```
 */
export function roundOne({
  sources,
}: {
  readonly sources: CrateSources;
},): RoundReading {
  /**
   The names no source file of the crate spells, which is what a not-done reading lists.
   */
  const absent = STEP_TWO_CHANGES.filter(function missing(name) {
    for (const text of sources.texts
      .values()) {
      if (text.includes(name,))
        return false;
    }
    return true;
  },);
  return {
    number: 1,
    round: 'split-single-item-moves',
    done: absent.length === 0,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: absent.length === 0
      ? `every one of the ${String(STEP_TWO_CHANGES.length,)} named changes of step 2 is in the code`
      : `${String(absent.length,)} of ${String(STEP_TWO_CHANGES.length,)} named changes are absent: ${
        absent.join(', ',)
      }`,
  };
}

/**
 One file of one of the two places a file of the split stands in, as the line counts it: the name the line prints for it,
 and the text it holds.
 */
type FileOfAPlace = {
  /**
   The path the line prints for the file: a crate file's path under the crate's `src` folder, and a package's path in the
   tree, which names the library it belongs to.
   */
  readonly named: string;
  /**
   The file's whole text, read once by the walk that listed it.
   */
  readonly text: string;
};

/**
 One place's re-export lines: how many lines of another file's name its files hold, and the files that hold one.
 */
type ReExportsOfAPlace = {
  /**
   How many re-export lines the place's files hold.
   */
  readonly lines: number;
  /**
   The files that hold one, each named as the line prints it.
   */
  readonly files: readonly string[];
};

/**
 How many lines of one file's text re-export another file's name.

 @param text - the whole text of one file of the crate or of a lifted package

 @returns how many of its lines re-export another file's name, an index file's line counted too: the caller asks
 whether the file is an index file

 @example
 ```ts
 const counted = reExportLinesOf({ text: 'pub use crate::one_module::thing;\n' });
 ```
 */
function reExportLinesOf({ text, }: {
  readonly text: string;
},): number {
  /**
   The file's text with its comments and its literals blanked, which is the code the round reads.
   */
  const code = textOutsideItsCommentsAndLiterals({ text, },);
  /**
   The `mod` declarations this file's code writes, with the body each stands in and the body it opens, the body each
   of its lines starts in, and the `macro_rules!` bodies its bodies hold.
   */
  const shape = moduleShapeOf({ text: code, },);
  return linesOf({ text: code, },)
    .filter(function reExports(
      line,
      index,
    ) {
      /**
       The path the line re-exports, with the place in the code it begins at, because a brace list may run past the
       line's own end.
       */
      const written = reExportedPathOf(line,);
      if (written.at === undefined)
        return false;
      return !reExportsANameOfAnInlineModule({
        code,
        at: (shape.offsetOfLine[index] ?? 0) + written.at,
        enclosing: shape.enclosingOfLine[index] ?? (-1),
        shape,
      },);
    },)
    .length;
}

/**
 How many re-export lines one place's files hold, and which of them hold one.

 @param files - each file of one place that is no index file, with the name the line prints for it and its text

 @returns the count of re-export lines there, and the files that hold one

 @example
 ```ts
 const cratePlace = reExportsOfAPlace({ files: [{ named: 'one_module.rs', text },] });
 ```
 */
function reExportsOfAPlace({ files, }: {
  readonly files: readonly FileOfAPlace[];
},): ReExportsOfAPlace {
  return files.reduce(
    function counted(
      place: ReExportsOfAPlace,
      file,
    ) {
      /**
       How many re-export lines this file writes of another file's names.
       */
      const here = reExportLinesOf({ text: file.text, },);
      return here === 0
        ? place
        : {
          lines: place.lines + here,
          files: [
            ...place.files,
            file.named,
          ],
        };
    },
    {
      lines: 0,
      files: [],
    },
  );
}

/**
 Round 6, `refactor/git-policy-cli-split-flat-re-exports`: step 6's deletion of the flat re-exports.

 The line counts one kind of defect, so it reads the crate and the lifted packages: a re-export line that left the crate
 with the file it stands in has not been deleted, and a count that fell because a file left the crate would read the
 goal as reached while the package's own files still hold every line of it
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the
 crate"). The plan's decision names the libraries and this file names none of them: each library's package is read where
 the decision puts it, `package/<job>/core-rust/src`, through the walk the crate's own sources are walked by, and a
 library whose package does not stand is read as not there, because a folder no manifest declares is no crate.

 Two lines are no re-export of another file's name and are not counted: a line inside a string, raw string, character
 literal or comment, which is the text a fixture is given or a note about it rather than a statement, and a path that
 stays inside the module bodies this file declares around the line, which names no other file and cannot go. The rule
 for the second is in `reExportsANameOfAnInlineModule`'s own doc. A lifted package's files are read by the same rule and
 the same index-file names, so a `lib.rs` of a package is no finding as the crate's own is none.

 The count is every Rust source the line read, in the crate and in the packages, and the sentence says how many
 re-export lines stand in how many files of each place. A tree on which no lifted package's file was read reads what the
 line read before it read the packages at all.

 @param root - repository root the lifted packages are read from

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when no file but an index file re-exports a name, in the crate or in a lifted package

 @example
 ```ts
 const reading = await roundSix({ root: '/repo', sources });
 ```
 */
export async function roundSix({
  root,
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The folder the crate's sources sit in, which the line names a crate file by.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   Every lifted library's own sources, read in the packages the plan's decision names and in no folder of the crate.
   */
  const libraries = await readLiftedLibrarySources({ root, },);
  /**
   Every file those packages hold, each with the library it belongs to and its text.
   */
  const packageFiles = liftedLibraryFilesOf({ libraries, },);
  /**
   The crate's own sources, which the line counts as read even where it counts no line of one.
   */
  const crateSources = sources.sources;
  /**
   The crate's re-export lines, and the files that hold one, each named by its path under the crate's `src` folder.
   */
  const cratePlace = reExportsOfAPlace({
    files: crateSources
      .filter(function notAnIndexFile(path) {
        return !INDEX_FILE_NAMES.includes(basename(path,),);
      },)
      .map(function named(path) {
        return {
          named: nameInTree({
            root: sourceRoot,
            path,
          },),
          text: sources.texts
            .get(path,)
            ?? '',
        };
      },),
  },);
  /**
   The same for the files of the lifted packages, each named by its path in the tree.
   */
  const packagePlace = reExportsOfAPlace({
    files: packageFiles
      .filter(function notAnIndexFile(file) {
        return !INDEX_FILE_NAMES.includes(basename(file.file,),);
      },)
      .map(function named(file) {
        return {
          named: nameInTree({
            root,
            path: file.file,
          },),
          text: file.text,
        };
      },),
  },);
  /**
   The crate's re-export lines, and the files of the crate that hold one.
   */
  const {
    lines: crateLines,
    files: crateHolding,
  } = cratePlace;
  /**
   The lifted packages' re-export lines, and the files of those packages that hold one.
   */
  const {
    lines: packageLines,
    files: packagesHolding,
  } = packagePlace;
  /**
   The package folders of the lifted libraries that hold no manifest declaring a package, whose files this reading walks
   none of: a folder no manifest declares is no crate, and nothing compiles it. A folder a lift has written nothing in
   yet is not named, so a tree nothing has been lifted from reads what it read before the packages were read at all.
   */
  const foldersNoPackageDeclares = (await Promise.all(libraries.map(async function ask(one) {
    /**
     The library's own sources, which the walk read.
     */
    const held = one.sources;
    if (held.length > 0)
      return [];
    if (!await isDirectory({ path: one.packageFolder, },))
      return [];
    /**
     Whether a manifest stands in that folder and declares a package.
     */
    const stands = await manifestStands({
      path: libraryManifestPathOf({
        root,
        library: one.library,
      },),
    },);
    return stands
      ? []
      : [nameInTree({
        root,
        path: one.packageFolder,
      },),];
  },),))
    .flat();
  /**
   Every re-export line the reading counted, wherever it stands.
   */
  const lines = crateLines + packageLines;
  /**
   How many files hold a re-export line, in the two places together, which the sentence says as one count.
   */
  const holding = crateHolding.length + packagesHolding.length;
  /**
   The line's one sentence, clause by clause: what stands as a re-export, the places it stands in; the files that hold
   the first few; and the packages read as not there.
   */
  const said: string[] = [];
  if (lines === 0) {
    said.push(packageFiles.length === 0
      ? 'no re-export stands outside an index file'
      : `no re-export stands outside an index file, in ${String(crateSources.length,)} files of the crate and ${
        String(packageFiles.length,)
      } files of the lifted packages`);
  }
  else if (packageFiles.length === 0) {
    said.push(`${String(lines,)} re-export lines in ${String(holding,)} files stand outside an index file`,);
  }
  else {
    said.push(
      `${String(lines,)} re-export lines in ${String(holding,)} files stand outside an index file: ${
        String(crateLines,)
      } in ${String(crateHolding.length,)} files of the crate and ${String(packageLines,)} in ${
        String(packagesHolding.length,)
      } files of the lifted packages`,
    );
    if (crateHolding.length > 0)
      said.push(`first in the crate: ${firstFew(crateHolding,)}`,);
    if (packagesHolding.length > 0)
      said.push(`first in the lifted packages: ${firstFew(packagesHolding,)}`,);
  }
  if (foldersNoPackageDeclares.length > 0) {
    said.push(
      `a package folder that holds no manifest declaring a package is read as not there: ${
        firstFew(foldersNoPackageDeclares,)
      }`,
    );
  }
  return {
    number: 6,
    round: 'split-flat-re-exports',
    done: lines === 0,
    read: {
      count: crateSources.length + packageFiles.length,
      noun: 'source files',
    },
    reason: said.join('; ',),
  };
}
