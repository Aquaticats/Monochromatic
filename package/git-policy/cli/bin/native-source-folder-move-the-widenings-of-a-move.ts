/**
 Every item and field a move widens, and the summary a person reads beside the move's other counts.
 */

import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  widenedTextOf,
} from './native-source-folder-move-a-user-in-another-folder.ts';
import {
  sourceTextsOf,
} from './native-source-folder-move-rewriting-a-files-text.ts';
import type {
  WidenedField,
  Widened,
} from './native-source-folder-move-types.ts';

/**
 Every item and field a move widens, and the counts the dry run prints for them.

 @param options - the crate's root and the files the move places

 @returns the items widened, the fields widened and the three counts

 @example
 ```ts
 const widening = await wideningOfTheMove({ crateRoot, placements });
 ```
 */
export async function wideningOfTheMove({
  crateRoot,
  placements,
  movedSources,
}: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly movedSources?: ReadonlySet<string> | undefined;
},): Promise<{
  readonly widened: readonly Widened[];
  readonly widenedFields: readonly WidenedField[];
  readonly widening: {
    readonly lines: number;
    readonly outsideTests: number;
    readonly fields: number
  };
}> {
  const answer: {
    readonly widened: readonly Widened[];
    readonly fields: readonly WidenedField[]
  } = await wideningsOf({
    crateRoot,
    placements,
    ...(movedSources === undefined ? {} : { movedSources, }),
  },);
  return {
    widened: answer.widened,
    widenedFields: answer.fields,
    widening: wideningSummaryOf({
      widened: answer.widened,
      widenedFields: answer.fields,
    },),
  };
}

/**
 What a move's widening adds, counted: its lines, how many stand in files only tests compile, and its fields.

 A file only tests compile is read by the crate's own names for one: a file whose name ends in `_tests.rs` or `_test.rs`,
 or one standing in a folder named `tests`.

 @param options - the items and fields widened

 @returns the three counts the run prints

 @example
 ```ts
 const summary = wideningSummaryOf({ widened, widenedFields });
 ```
 */
export function wideningSummaryOf({
  widened,
  widenedFields,
}: {
  readonly widened: readonly Widened[];
  readonly widenedFields: readonly WidenedField[];
},): {
  readonly lines: number;
  readonly outsideTests: number;
  readonly fields: number
} {
  return {
    lines: widened.length,
    outsideTests: widened.filter(function outsideTests(one): boolean {
      const at: readonly string[] = one.file
        .split('/',);
      const name: string = at.at(-1,) ?? '';
      return !(name.endsWith('_tests.rs',) || name.endsWith('_test.rs',)
        || at.includes('tests',));
    },)
      .length,
    fields: widenedFields.length,
  };
}

/**
 Every item one move widens, read from the tree without writing anything.

 @param options - the crate's root, the files the move places and the source root's path under `src/`

 @returns every item the move widens, each with the proof that a user reaches it from another target folder

 @example
 ```ts
 const widened = await wideningsOf({ crateRoot, placements, sourceRoot: 'native' });
 ```
 */
export async function wideningsOf({
  crateRoot,
  placements,
  movedSources,
}: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly movedSources?: ReadonlySet<string> | undefined;
}): Promise<{
  readonly widened: readonly Widened[];
  readonly fields: readonly WidenedField[]
}> {
  /**
   Every Rust source of the crate, which a user of an item can stand in.
   */
  const sources: ReadonlyMap<string, string> = await sourceTextsOf({ crateRoot, },);
  /**
   The target folder of each placed file, keyed by its path under the crate's root.
   */
  const folderOf: ReadonlyMap<string, string> = new Map(placements.map(function pair(placement): [
    string,
    string
  ] {
    return [
      `src/${placement.source}`,
      placement.targetFolder,
    ];
  },),);
  const widened: Widened[] = [];
  const fields: WidenedField[] = [];
  for (const placement of placements) {
    if (!placement.source
      .endsWith('.rs',)) continue;
    /**
     The file's own text, and nothing when the reading holds none.
     */
    const text: string | undefined = sources.get(`src/${placement.source}`,);
    if (text === undefined) continue;
    const one = widenedTextOf({
      text,
      source: `src/${placement.source}`,
      placement,
      folderOf,
      oldSourceText: sources,
      ...(movedSources === undefined ? {} : { movedSources, }),
    },);
    widened.push(...one.widened,);
    fields.push(...one.fields,);
  }
  return {
    widened,
    fields,
  };
}
