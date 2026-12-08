/**
 The lines the loops command prints: the counts first, then every loop with the largest first, then each pair of target
 folders that use each other with the uses of each direction and the word that ends it.

 A reader plans the untangling from these lines
 (`doc/planning/cli-git-source-layout-target-tree.md`,
 "Round 9's real size:
 the folder loop,
 and the group level the move must create"), so a use is printed at the file that defines the item it names, and no
 loop is left out: what the command found is what it prints, and the same reading is what `--json` writes as data.
 */
import { firstFew, } from './the-crate-split-rounds-left-lines.ts';
import type { LoopsReading, } from './the-crate-split-loops-reading-shapes.ts';
import type {
  Unfollowed,
  Use,
} from './the-crate-split-loops-uses.ts';

/**
 One use as a line: the file that writes it, the file that defines what it names, and the item.

 @param use - the use to print

 @returns the line, with its leading spaces

 @example
 ```ts
 const line = useLine({ use: { from: 'native/lib.rs', written: 'crate::lock', item: 'lock', to: 'native/lock/mod.rs' } });
 ```
 */
function useLine({ use, }: {
  readonly use: Use;
},): string {
  return `    ${use.from} -> ${use.to} (${use.item})`;
}

/**
 One unfollowed use as a line: the file that writes it, the path as written, and the kind of stop.

 @param use - the use to print

 @returns the line, with its leading spaces

 @example
 ```ts
 const line = unfollowedLine({ use: { from: 'native/lib.rs', written: 'crate::gone', kind: 'no module of the crate holds the path' } });
 ```
 */
function unfollowedLine({ use, }: {
  readonly use: Unfollowed;
},): string {
  return `  ${use.from}: ${use.written} (${use.kind})`;
}

/**
 The lines counting what the reading read.

 @param reading - the reading to print

 @returns one line per count

 @example
 ```ts
 const lines = countedLines({ reading });
 ```
 */
function countedLines({ reading, }: {
  readonly reading: LoopsReading;
},): readonly string[] {
  /**
   The kinds of use that could not be followed, each with how many uses stopped there.
   */
  const kinds = new Map<string, number>();
  for (const use of reading.unfollowed)
    kinds.set(
      use.kind,
      (kinds.get(use.kind,)
        ?? 0) + 1,
    );
  return [
    'split:loops: the loops between the files, the target folders and the groups of package/git-policy/cli\'s sources,'
      + ' each use followed to the file that defines the item it names',
    `read ${String(reading.read
      .sourceFiles,)} source files: ${
      String(reading.read
        .releaseFiles,)
    } the build compiles and ${String(reading.read
      .testOnlyFiles,)} only a test-gated declaration reaches${
      reading.read
        .unreachedFiles
        .length
        === 0
        ? ''
        : `, and ${String(reading.read
          .unreachedFiles
          .length,)} no \`mod\` declaration reaches`
    }`,
    `wrote ${String(reading.read
      .pathsWritten,)} paths and followed ${String(reading.read
        .usesFollowed,)} uses at the`
      + ` file that defines the item; ${String(reading.read
        .usesInsideOneFile,)} paths named only names of the file that`
      + ` writes them, ${String(reading.read
        .usesNamingAnUnplacedFile,)} named a file no placement covers, and ${
      String(reading.read
        .usesNamingATestOnlyFile,)
    } a file only tests compile`,
    ...(reading.unfollowed
      .length
      === 0 ? ['every use was followed to the file that defines the item'] : [
        `could not follow ${String(reading.unfollowed
          .length,)} uses: ${
        [...kinds.entries(),].map(function counted(entry: readonly [
          string,
          number
        ],) {
          return `${entry[0]}, ${String(entry[1],)}`;
        },)
          .join('; ')
      }`,
        ...reading.unfollowed
          .map(function listed(use) {
            return unfollowedLine({ use, },);
          }),
      ]),
  ];
}

/**
 The lines naming every loop between files, the largest first.

 @param reading - the reading to print

 @returns the count and one line per loop

 @example
 ```ts
 const lines = fileLoopLines({ reading });
 ```
 */
function fileLoopLines({ reading, }: {
  readonly reading: LoopsReading;
},): readonly string[] {
  /**
   How many files the loops between files hold, each file once.
   */
  const held = new Set<string>();
  for (const loop of reading.fileLoops)
    for (const file of loop.files) held.add(file,);
  return [
    `loops between files: ${String(reading.fileLoops
      .length,)} of two or more, holding ${String(held.size,)} of the`
      + ` ${String(reading.read
        .releaseFiles,)} release files`,
    ...reading.fileLoops
      .map(function listed(
        loop,
        at
      ) {
        return `  file loop ${String(at + 1,)}: ${String(loop.size,)} files and ${String(loop.usesInside,)} uses; ${
        firstFew(loop.files,)
      }`;
      },),
  ];
}

/**
 The lines naming every loop between target folders, the largest first.

 @param reading - the reading to print

 @returns the count and one line per loop

 @example
 ```ts
 const lines = folderLoopLines({ reading });
 ```
 */
function folderLoopLines({ reading, }: {
  readonly reading: LoopsReading;
},): readonly string[] {
  /**
   How many folders the loops between folders hold, each once.
   */
  const held = new Set<string>();
  for (const loop of reading.folderLoops)
    for (const folder of loop.folders) held.add(folder,);
  return [
    `loops between target folders: ${String(reading.folderLoops
      .length,)} of two or more, holding ${String(held.size,)}`
      + ` of the ${String(reading.read
        .targetFolders,)} folders the placement data gives the release files`,
    ...reading.folderLoops
      .map(function listed(
        loop,
        at
      ) {
        return `  folder loop ${String(at + 1,)}: ${String(loop.size,)} folders of ${
        loop.crates
          .join(', ',)
      }; ${firstFew(loop.folders,)}`;
      },),
  ];
}

/**
 The lines about the group level: whether the other round's data stands, and the loops between groups when it does.

 @param reading - the reading to print

 @returns the group lines

 @example
 ```ts
 const lines = groupLines({ reading });
 ```
 */
function groupLines({ reading, }: {
  readonly reading: LoopsReading;
},): readonly string[] {
  if (!reading.groups
    .stands) {
    return [
      `loops between groups: the group data does not stand at ${reading.groups
        .file}, so this reading prints the loops`
        + ' between files and between target folders and no group level',
    ];
  }
  return [
    `loops between groups: ${String(reading.groupLoops
      .length,)} of two or more, read from ${reading.groups
        .file}; ${
      String(reading.groups
        .ungroupedFolders
        .length,)
    } folders of the graph are in no group of that data`,
    ...reading.groupLoops
      .map(function listed(
        loop,
        at
      ) {
        return `  group loop ${String(at + 1,)}: ${String(loop.size,)} groups; ${firstFew(loop.groups,)}`;
      },),
  ];
}

/**
 One count of uses with the verb that agrees with it, so a line never reads `1 uses run`.

 @param count - how many uses the direction holds

 @returns the count and its verb, as one phrase

 @example
 ```ts
 const phrase = usesRunning({ count: 1 });
 ```
 */
function usesRunning({ count, }: {
  readonly count: number;
},): string {
  return count === 1 ? '1 use runs' : `${String(count,)} uses run`;
}

/**
 The lines of one pair of target folders that use each other: its two directions' uses and the word that ends it.

 @param pair - the pair to print

 @param at - the pair's place among the pairs

 @param of - how many pairs there are

 @returns the pair's lines

 @example
 ```ts
 const lines = pairLines({ pair, at: 0, of: 63 });
 ```
 */
function pairLines({
  pair,
  at,
  of,
}: {
  readonly pair: LoopsReading['pairs'][number];
  readonly at: number;
  readonly of: number;
},): readonly string[] {
  /**
   What ends the pair, and what a person does about it.

   A row's line ends with the uses of each direction once the named files have moved, because a row ends the pair only
   when one of those two counts is zero.
   */
  const ending = pair.ends === 'CODE'
    ? (pair.why === 'a loop between files'
      ? `CODE ends it: ${String(pair.fileLoop
        .length,)} files stand in one loop between files, ${
        firstFew(pair.fileLoop,)
      }`
      : `CODE ends it: no set of files ends it without moving every file of one folder, which is no placement row`
        + ` (${String(pair.firstToSecond
          .length,)} uses run each way)`)
    : `ROW ends it: ${String(pair.moved
      .length,)} file${pair.moved
        .length
        === 1 ? '' : 's'} move${
      pair.moved
        .length
        === 1 ? 's' : ''
    } to the other folder of the pair, ${pair.moved
      .length
      === 0 ? 'none named' : firstFew(pair.moved,)}, and after the`
      + ` move ${usesRunning({ count: pair.afterTheMove
        .firstToSecond, },)} ${pair.first} -> ${pair.second} and ${
        usesRunning({ count: pair.afterTheMove
          .secondToFirst, },)
      } ${pair.second} -> ${pair.first}`;
  return [
    `folder pair ${String(at + 1,)} of ${String(of,)}: ${pair.first} and ${pair.second}: ${ending}`,
    `  ${pair.first} -> ${pair.second}: ${String(pair.firstToSecond
      .length,)} use${
      pair.firstToSecond
        .length
        === 1 ? '' : 's'
    }`,
    ...pair.firstToSecond
      .map(function listed(use) {
        return useLine({ use, },);
      },),
    `  ${pair.second} -> ${pair.first}: ${String(pair.secondToFirst
      .length,)} use${
      pair.secondToFirst
        .length
        === 1 ? '' : 's'
    }`,
    ...pair.secondToFirst
      .map(function listed(use) {
        return useLine({ use, },);
      },),
  ];
}

/**
 The lines of every pair of target folders that use each other, the pairs a change of code ends first.

 @param reading - the reading to print

 @returns the count and every pair's lines

 @example
 ```ts
 const lines = pairSectionLines({ reading });
 ```
 */
function pairSectionLines({ reading, }: {
  readonly reading: LoopsReading;
},): readonly string[] {
  /**
   How many pairs a change of code ends, and how many a row ends.
   */
  const byCode = reading.pairs
    .filter(function code(pair) {
      return pair.ends === 'CODE';
    },)
    .length;
  /**
   How many of the pairs a change of code ends end that way because a loop between files holds them.
   */
  const byALoop = reading.pairs
    .filter(function loop(pair) {
      return (pair.ends === 'CODE') && (pair.why === 'a loop between files');
    },)
    .length;
  return [
    `pairs of target folders that use each other: ${String(reading.pairs
      .length,)}; CODE ends ${String(byCode,)} (${String(byALoop,)} by a loop between files and ${
      String(byCode - byALoop,)
    } because no set of files ends it without moving every file of one folder), ROW ends ${String(reading.pairs
      .length
      - byCode,)}`,
    ...reading.pairs
      .flatMap(function listed(
        pair,
        at
      ) {
        return pairLines({
          pair,
          at,
          of: reading.pairs
            .length,
        },);
      },),
  ];
}

/**
 Every line the command prints.

 @param reading - the reading to print

 @returns the lines, in the order a reader takes them

 @example
 ```ts
 const lines = linesOf({ reading });
 ```
 */
export function linesOf({ reading, }: {
  readonly reading: LoopsReading;
},): readonly string[] {
  return [
    ...countedLines({ reading, },),
    ...fileLoopLines({ reading, },),
    ...folderLoopLines({ reading, },),
    ...groupLines({ reading, },),
    ...pairSectionLines({ reading, },),
    ...(reading.unplaced
      .length
      === 0 ? ['every release file has a placement row'] : [
        `no placement covers ${String(reading.unplaced
          .length,)} release files: ${firstFew(reading.unplaced,)}`,
      ]),
  ];
}
