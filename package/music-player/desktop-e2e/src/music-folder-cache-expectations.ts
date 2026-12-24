/**
 Comparisons the music-folder-cache checks make: unchanged library files, equal stored levels and expected row titles.

 @packageDocumentation
 */



import type { LibraryFileSnapshot, } from './library-snapshot.ts';
import type { CachedLevel, } from './music-folder-cache-files.ts';
import { expect, } from './errors.ts';

/**
 Describes the paths whose snapshots differ between two reads.
 
 @param before - snapshot before the action
 
 @param after - snapshot after the action
 
 @returns one line per differing path, empty when the snapshots match
 
 @example
 ```ts
 snapshotDifferences({ before, after });
 ```
 */
export function snapshotDifferences(
  {
    before,
    after,
  }: {
    readonly after: readonly LibraryFileSnapshot[];
    readonly before: readonly LibraryFileSnapshot[];
  },
): readonly string[] {
  /**
   Snapshots by relative path on each side.
   */
  const beforeByPath = new Map(before.map(function byPath(file,): [
    string,
    LibraryFileSnapshot
  ] {
    return [
      file.path,
      file,
    ];
  },),);
  /**
   Snapshots of the after side by relative path.
   */
  const afterByPath = new Map(after.map(function byPath(file,): [
    string,
    LibraryFileSnapshot
  ] {
    return [
      file.path,
      file,
    ];
  },),);
  /**
   All paths seen on either side.
   */
  const paths = [...new Set([
    ...beforeByPath.keys(),
    ...afterByPath.keys(),
  ],),].toSorted();
  return paths.flatMap(function difference(path,): readonly string[] {
    /**
     Entry on each side.
     */
    const left = beforeByPath.get(path,);
    /**
     Entry on the after side.
     */
    const right = afterByPath.get(path,);
    if ((left !== undefined) && (right !== undefined)
      && (JSON.stringify(left,) === JSON.stringify(right,)))
      return [];
    return [`${path}: ${JSON.stringify(left,) ?? 'absent'} -> ${JSON.stringify(right,) ?? 'absent'}`,];
  },);
}

/**
 Fails when any file under the snapshot changed or appeared, naming each differing path.
 
 @param before - snapshot before the action
 
 @param after - snapshot after the action
 
 @param what - action the snapshot proves left the files alone
 
 @throws CheckFailureError when a path differs
 
 @example
 ```ts
 expectUnchangedSnapshot({ before, after, what: 'the unchanged restart', });
 ```
 */
export function expectUnchangedSnapshot(
  {
    before,
    after,
    what,
  }: {
    readonly after: readonly LibraryFileSnapshot[];
    readonly before: readonly LibraryFileSnapshot[];
    readonly what: string;
  },
): void {
  /**
   One line per file that differs.
   */
  const differences = snapshotDifferences({
    before,
    after,
  },);
  expect({
    condition: differences.length === 0,
    message: `${what} changed ${String(differences.length,)} files: ${differences.join('; ',)}`,
  },);
}

/**
 Formats stored levels in path order, so two reads compare as text and a failure shows what differed.
 
 @param levels - stored level of each relative track path
 
 @returns one line per path with its gain, peak, decision kind and measuring identity
 
 @example
 ```ts
 formatLevels(levels);
 ```
 */
export function formatLevels(levels: ReadonlyMap<string, CachedLevel>,): string {
  return [...levels.entries(),]
    .toSorted(function byPath(
      left: readonly [
        string,
        CachedLevel
      ],
      right: readonly [
        string,
        CachedLevel
      ],
    ): number {
      return left[0]
        .localeCompare(right[0],);
    },)
    .map(function describe(entry: readonly [
      string,
      CachedLevel
    ],): string {
      return `${entry[0]} gain=${String(entry[1]
        .gain,)} peak=${String(entry[1]
          .measuredPeak,)} kind=${
        String(entry[1]
          .decisionKind,)
      } by=${entry[1]
        .measuredByIdentity}`;
    },)
    .join('\n',);
}

/**
 Fails when two stored level maps differ, quoting both when they do.
 
 @param left - levels from one device or launch
 
 @param right - levels from the other device or launch
 
 @param what - comparison the check makes
 
 @throws CheckFailureError when any path's level differs
 
 @example
 ```ts
 expectSameLevels({ left: deviceALevels, right: deviceBLevels, what: 'device B took over device A levels', });
 ```
 */
export function expectSameLevels(
  {
    left,
    right,
    what,
  }: {
    readonly left: ReadonlyMap<string, CachedLevel>;
    readonly right: ReadonlyMap<string, CachedLevel>;
    readonly what: string;
  },
): void {
  /**
   Formatted levels on each side.
   */
  const leftText = formatLevels(left,);
  /**
   Formatted levels of the right side.
   */
  const rightText = formatLevels(right,);
  expect({
    condition: leftText === rightText,
    message: `${what}: levels differ\nleft:\n${leftText}\nright:\n${rightText}`,
  },);
}
