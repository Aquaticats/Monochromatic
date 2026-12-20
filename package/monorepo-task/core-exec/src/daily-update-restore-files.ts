/**
 The daily update's file handling: path joins, reading a group's files before it runs, finding which changed, and putting
 files back when a step fails.

 @module
 */

import {
  FILE_NOT_THERE,
  type FileText,
} from './daily-update-file-absence.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import {
  type PathSelector,
  selects,
  type UpdateGroup,
} from './daily-update-plan.ts';

/**
 Joins a repository and a repository-relative path.

 @param repository - absolute repository path

 @param repositoryPath - repository-relative path

 @returns the absolute path

 @example
 ```ts
 absoluteOf({ repository: '/r', repositoryPath: 'a/b', },); // '/r/a/b'
 ```
 */
export function absoluteOf({
  repository,
  repositoryPath,
}: {
  readonly repository: string;
  readonly repositoryPath: string;
},): string {
  return `${repository}/${repositoryPath}`;
}

/**
 The repository-relative part of an absolute path inside the repository.

 @param repository - absolute repository path

 @param absolutePath - absolute path

 @returns the relative path, or the empty string for a path outside the repository

 @example
 ```ts
 relativeOf({ repository: '/r', absolutePath: '/r/a/b', },); // 'a/b'
 ```
 */
export function relativeOf({
  repository,
  absolutePath,
}: {
  readonly repository: string;
  readonly absolutePath: string;
},): string {
  return absolutePath.startsWith(`${repository}/`,) ? absolutePath.slice(repository.length + 1,) : '';
}

/**
 One snapshot entry with named parts, so callbacks destructure properties instead of a positional tuple.
 */
export type SnapshotFile = {
  /**
   Absolute path of the file.
   */
  readonly absolutePath: string;
  /**
   Text the file had when the snapshot was taken, or `FILE_NOT_THERE` when nothing was at that path then.
   */
  readonly text: FileText;
};

/**
 Names the parts of every snapshot entry.

 @param snapshot - absolute path to the text or the absence it had

 @returns one named pair per entry, in snapshot order

 @example
 ```ts
 snapshotFilesOf(new Map([['/r/a', 'x',],],),); // [{ absolutePath: '/r/a', text: 'x', },]
 ```
 */
export function snapshotFilesOf(snapshot: ReadonlyMap<string, FileText>,): readonly SnapshotFile[] {
  /**
   Entries in snapshot order.
   */
  const files: SnapshotFile[] = [];
  for (const [absolutePath, text,] of snapshot) {
    files.push({
      absolutePath,
      text,
    },);
  }
  return files;
}

/**
 The text one snapshot file is put back to: the branch's own text when a merge landed since the snapshot, and the
 snapshot text otherwise.

 @param effects - the outside world

 @param baseHead - the branch head the snapshot was taken at, when the caller named it

 @param currentHead - the branch head now, when the caller named it

 @param repositoryPath - repository-relative path, empty for a file outside the repository

 @param snapshotText - the file's text when the snapshot was taken

 @returns the text to put back
 */
async function restoreTextOf({
  effects,
  baseHead,
  currentHead,
  repositoryPath,
  snapshotText,
}: {
  readonly effects: DailyUpdateEffects;
  readonly baseHead?: string;
  readonly currentHead?: string;
  readonly repositoryPath: string;
  readonly snapshotText: FileText;
},): Promise<FileText> {
  if (baseHead === undefined)
    return snapshotText;
  if (currentHead === undefined)
    return snapshotText;
  if (currentHead === baseHead)
    return snapshotText;
  if (repositoryPath === '')
    return snapshotText;
  /**
   The effects' Git read.
   */
  const { textAtCommit, } = effects;
  if (textAtCommit === undefined)
    throw new Error('the effects cannot read a file at a commit, which the merge guard needs');
  return await textAtCommit({
    commit: currentHead,
    path: repositoryPath,
  },);
}

/**
 Puts files back to the state they had before the group began: a file that was there gets its text back, and a file that
 was not there is removed again, so a group that created one leaves the machine as it found it.

 @param effects - the outside world

 @param snapshot - absolute path to the text or the absence it had

 @param selector - which files to put back; absent means every file in the snapshot, external ones included

 @param baseHead - the branch head the snapshot was taken at; when the branch moved since, a tracked file is put back to
   the branch's own text rather than the pre-merge snapshot so a merge's change is not overwritten

 @returns the absolute paths that had to be written back or removed

 @example
 ```ts
 await restoreFiles({ effects, snapshot, },);
 ```
 */
export async function restoreFiles({
  effects,
  snapshot,
  selector,
  baseHead,
}: {
  readonly effects: DailyUpdateEffects;
  readonly snapshot: ReadonlyMap<string, FileText>;
  readonly selector?: PathSelector;
  readonly baseHead?: string;
},): Promise<readonly string[]> {
  /**
   The branch head now, when the caller named the head the snapshot was taken at.
   */
  const currentHead = (baseHead === undefined) ? undefined : await effects.headCommit();
  /**
   Snapshot files among those to put back.
   */
  const wantedFiles = snapshotFilesOf(snapshot,)
    .filter(function isWanted({ absolutePath, }: SnapshotFile,): boolean {
      return (selector === undefined)
        || selects({
          selector,
          repositoryPath: relativeOf({
            repository: effects.repository,
            absolutePath,
          },),
        },);
    },);
  // Files are independent of each other, so they are checked and written back side by side.
  /**
   Per wanted file: its path when it was written back, empty when it already had its snapshot state.
   */
  const written = await Promise.all(wantedFiles.map(async function putBack({
    absolutePath,
    text,
  }: SnapshotFile,): Promise<readonly string[]> {
    /**
     Repository-relative path, empty for a file outside the repository.
     */
    const repositoryPath = relativeOf({
      repository: effects.repository,
      absolutePath,
    },);
    /**
     The text to put back: the branch's own version of a tracked file when a merge landed since the snapshot, and the
     snapshot itself otherwise.
     */
    const desired = await restoreTextOf({
      effects,
      repositoryPath,
      snapshotText: text,
      ...(baseHead === undefined ? {} : { baseHead, }),
      ...(currentHead === undefined ? {} : { currentHead, }),
    },);
    // Reading before writing keeps untouched files untouched, so their modification times stay.
    if (await effects.readText(absolutePath,) === desired)
      return [];
    if (desired === FILE_NOT_THERE) {
      await effects.removeFile(absolutePath,);
      return [absolutePath,];
    }
    await effects.writeText({
      absolutePath,
      text: desired,
    },);
    return [absolutePath,];
  },),);
  return written.flat();
}

/**
 Reads the text of every file a group may change, before its first command runs. A file that is not there is recorded as
 not there, so putting it back means removing it again.

 @param effects - the outside world

 @param group - the group

 @returns absolute path to the text it had, or to the absence it had

 @example
 ```ts
 const snapshot = await snapshotGroup({ effects, group, },);
 ```
 */
export async function snapshotGroup({
  effects,
  group,
}: {
  readonly effects: DailyUpdateEffects;
  readonly group: UpdateGroup;
},): Promise<ReadonlyMap<string, FileText>> {
  /**
   Tracked files the group owns, then the files outside the repository.
   */
  const absolutePaths: string[] = [];
  for (const repositoryPath of await effects.trackedPaths()) {
    if (selects({
      selector: group.owns,
      repositoryPath,
    },)) {
      absolutePaths.push(absoluteOf({
        repository: effects.repository,
        repositoryPath,
      },),);
    }
  }
  absolutePaths.push(...group.externalFiles,);

  // Reading one file does not depend on reading another, so the files are read side by side.
  /**
   Each file's path paired with its text, or with undefined when nothing is at that path.
   */
  const entries = await Promise.all(absolutePaths.map(async function readOne(absolutePath,): Promise<[
    string,
    FileText
  ]> {
    return [
      absolutePath,
      await effects.readText(absolutePath,),
    ];
  },),);
  return new Map(entries,);
}

/**
 Lists the owned files whose text now differs from the snapshot.

 @param effects - the outside world

 @param snapshot - the text each file had before the group began, or undefined where nothing was

 @returns repository-relative paths

 @example
 ```ts
 const changed = await changedOwnedPaths({ effects, snapshot, },);
 ```
 */
export async function changedOwnedPaths({
  effects,
  snapshot,
}: {
  readonly effects: DailyUpdateEffects;
  readonly snapshot: ReadonlyMap<string, FileText>;
},): Promise<readonly string[]> {
  // Files are independent of each other, so they are read side by side.
  /**
   Per file: its repository-relative path when its text changed, empty for an unchanged or external file.
   */
  const changed = await Promise.all(snapshotFilesOf(snapshot,)
    .map(async function changedPath({
      absolutePath,
      text,
    }: SnapshotFile,): Promise<readonly string[]> {
    /**
     Repository-relative path, empty for an external file.
     */
      const repositoryPath = relativeOf({
        repository: effects.repository,
        absolutePath,
      },);
      if ((repositoryPath !== '') && (await effects.readText(absolutePath,) !== text))
        return [repositoryPath,];
      return [];
    },),);
  return changed.flat();
}
