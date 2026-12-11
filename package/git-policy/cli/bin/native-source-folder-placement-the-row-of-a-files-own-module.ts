/**
 The row the placement rules name for one file, which is the last half of the placement guide's order.

 The planning data's row for the module places a file first, then the split rule, then the one target of the folder the
 file stands in, and last a row of `layout-placement/decided/`. A file no rule places is refused by the sentence that names
 it. A sidecar whose subject has no place takes the same row, which is why a caller asks for it on its own.

 @module
 */

import { folderNamed, } from './native-source-folder-placement-reading-the-planning-data.ts';
import {
  decidedRowOf,
  NO_DECIDED_ROW,
  NO_WHOLE_SOURCE_FOLDER,
  theWholeFolderTheFileStandsIn,
} from './native-source-folder-placement-reading-where-a-file-stands.ts';
import { targetOf, } from './native-source-folder-placement-the-path-a-placed-file-takes.ts';
import type {
  PlacementRow,
  TheFolderAFileStandsIn,
  PlacementData,
  SourceFile,
  FilePlacement,
  PlacementRowAnswer,
} from './native-source-folder-placement.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The call's refusal sentence for a file nothing places.

 @param source - the file's path under `src/`

 @returns the sentence the mover prints and refuses on

 @example
 ```ts
 refusalSentence({ source: 'lock/unknown.rs' });
 ```
 */
function refusalSentence({ source, }: {
  readonly source: string;
},): string {
  return `'${source}' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/`;
}

/**
 The placement a file's own module's rules name, which a sidecar takes when its subject has none.

 The rules are the placement guide's own for a file of a folder: the planning data's row for the module, then the split
 rule, then the one target of the folder the file stands in, then a row of `layout-placement/decided/`, and the refusal
 naming the file when none of them places it.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param folder - the folder the walk was handed

 @param files - the files of that walk

 @param file - the file whose own module's rules are read

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @param own - the folder the file stands in, with the targets the data gives it

 @returns the file's placement, or the sentence that refuses it

 @example
 ```ts
 placeByItsOwnModule({ data, decided, folder, files, file, group, programCrate: 'cli', sourceFolder: 'native', own });
 ```
 */
export function placeByItsOwnModule({
  data,
  decided,
  folder,
  files,
  file,
  group,
  programCrate,
  sourceFolder,
  own,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly file: SourceFile;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
},): FilePlacement | string {
  /**
   The row the rules of the file's own module name, or the sentence that refuses it.
   */
  const answer: PlacementRowAnswer | { readonly refusal: string; } = rowByItsOwnModule({
    data,
    decided,
    folder,
    files,
    file,
    group,
    programCrate,
    sourceFolder,
    own,
  },);
  if ('refusal' in answer) return answer.refusal;
  return targetOf({
    file,
    row: answer.row,
    rule: answer.rule,
    group,
    programCrate,
    sourceFolder,
  },);
}

/**
 The row the rules of one file's own module name, which is the last half of the placement guide's order.

 The planning data's row for the module places it first, then the split rule, then the one target of the folder the file
 stands in, and last a row of `layout-placement/decided/`. A file no rule places is refused by the sentence naming it.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param folder - the walk's folder

 @param files - the files of that walk

 @param file - the file whose own module's rules are read

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @param own - the folder the file stands in, with the targets the data gives it

 @returns the row and its rule, or the sentence that refuses the file

 @example
 ```ts
 rowByItsOwnModule({ data, decided, folder, files, file, group, programCrate: 'cli', sourceFolder: 'native', own });
 ```
 */
export function rowByItsOwnModule({
  data,
  decided,
  folder,
  files,
  file,
  group,
  programCrate,
  sourceFolder,
  own,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly file: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
},): PlacementRowAnswer | { readonly refusal: string; } {
  /**
   The one target the data gives the folder the file stands in, and nothing when it gives that folder none or several.
   */
  const oneTarget = own.targets
    .length
    === 1 ? own.targets[0] : undefined;
  /**
   The row of the data for this module, which places it before any rule does.
   */
  const row = data.placements
    .get(file.module,);
  if (row !== undefined) return {
    row,
    rule: 'the planning data\'s row for this module',
  };
  /**
   The longest placed module of this folder whose name this module begins, which the split rule follows.
   */
  const [split,] = files
    .filter(function isPlacedPrefix(candidate): boolean {
      return (candidate.module !== file.module)
        && (!candidate.sidecar)
        && file.module
          .startsWith(`${candidate.module}_`,)
        && data.placements
          .has(candidate.module,);
    },)
    .map(function moduleName(candidate): string {
      return candidate.module;
    },)
    .toSorted(function longestFirst(
      left,
      right
    ): number {
      return right.length - left.length;
    },);
  if (split !== undefined) {
    /**
     The row that places the module the split rule names, and nothing when the data holds none.
     */
    const placed = data.placements
      .get(split,);
    if (placed !== undefined) {
      return {
        row: {
          crate: placed.crate,
          folder: placed.folder,
          file: file.module,
        },
        rule: `the split rule, which joins ${split}'s row`,
      };
    }
  }
  if (oneTarget !== undefined) {
    /**
     The crate and folder the folder's one target names.
     */
    const one: {
      readonly crate: string;
      readonly folder: string
    } = folderNamed({ target: oneTarget.target, },);
    return {
      row: {
        crate: one.crate,
        folder: one.folder,
        file: file.module,
      },
      rule: `the one target of its source folder ${own.folder}`,
    };
  }
  /**
   The row a round of the decided rows wrote for this file, which places it last: read from its key, the path the file
   came from, and from its own `file`, so a file that already stands where its row sends it is placed there.
   */
  const decidedRow = decidedRowOf({
    file,
    decided,
    data,
    ...(group === undefined ? {} : { group, }),
    programCrate,
    sourceFolder,
  },);
  if (decidedRow !== NO_DECIDED_ROW) {
    return {
      row: decidedRow.row,
      rule: decidedRow.byKey
        ? `the decided row in layout-placement/decided/${folder.split('/')
          .join('__',)}.json`
        : 'the decided row of another folder, which sends this file here already',
    };
  }
  /**
   The row of a source folder the data places whole, when this file stands in the folder that row's one target names: a
   file of a folder the move already wrote stands where its source folder's one target sent it, and the data says that
   folder is the whole of where the source folder's files go.
   */
  const whole = theWholeFolderTheFileStandsIn({
    data,
    ...(group === undefined ? {} : { group, }),
    folder: own.folder,
    sourceFolder,
  },);
  if (whole !== NO_WHOLE_SOURCE_FOLDER) {
    return {
      row: {
        crate: whole.crate,
        folder: whole.folder,
        file: file.module,
      },
      rule: `the one target of the folder the move already wrote, ${own.folder}`,
    };
  }
  return { refusal: refusalSentence({ source: file.path, },), };
}
