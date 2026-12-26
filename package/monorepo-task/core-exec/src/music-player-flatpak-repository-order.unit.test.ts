/**
 Exercises the upload order of the Flatpak repository release step as built: new
 content-addressed files before configuration and the root description files,
 the legacy summary files before `repo/summary.idx`, and the repository index
 after every repository file.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  flatpakRepositoryUploadOrder,
  isImmutableRepositoryPath,
  isMutableRepositoryPath,
  REPOSITORY_INDEX_PATH,
  SUMMARY_INDEX_PATH,
} from '../dist/final/node/testing-release-step-programs.mjs';

//region Fixtures

/**
 One content-addressed object file.
 */
const OBJECT_PATH = 'repo/objects/ab/cdef0123.filez';

/**
 One content-addressed static delta.
 */
const DELTA_PATH = 'repo/deltas/ab/cdef/0123456789.commitmeta';

/**
 One content-addressed delta index.
 */
const DELTA_INDEX_PATH = 'repo/delta-indexes/ab/cdef/0123456789.idx';

/**
 One content-addressed summary archive.
 */
const SUMMARY_ARCHIVE_PATH = 'repo/summaries/0123456789abcdef.gz';

/**
 The repository configuration.
 */
const CONFIG_PATH = 'repo/config';

/**
 The app ref.
 */
const REF_PATH = 'repo/refs/heads/app/dev.monochromatic.musicplayer/x86_64/stable';

/**
 The repository description file uploaded at the root.
 */
const FLATPAKREPO_PATH = 'music-player.flatpakrepo';

/**
 The application description file uploaded at the root.
 */
const FLATPAKREF_PATH = 'music-player.flatpakref';

/**
 Legacy summary file.
 */
const SUMMARY_PATH = 'repo/summary';

/**
 Legacy summary signature.
 */
const SUMMARY_SIGNATURE_PATH = 'repo/summary.sig';

/**
 Legacy summary index signature.
 */
const SUMMARY_INDEX_SIGNATURE_PATH = 'repo/summary.idx.sig';

/**
 Every kind of changed path, deliberately not in upload order.
 */
const CHANGED_PATHS: readonly string[] = [
  REPOSITORY_INDEX_PATH,
  SUMMARY_INDEX_PATH,
  SUMMARY_INDEX_SIGNATURE_PATH,
  FLATPAKREF_PATH,
  SUMMARY_SIGNATURE_PATH,
  REF_PATH,
  SUMMARY_ARCHIVE_PATH,
  FLATPAKREPO_PATH,
  SUMMARY_PATH,
  DELTA_PATH,
  CONFIG_PATH,
  OBJECT_PATH,
  DELTA_INDEX_PATH,
];

/**
 Only the two summary files and the index, for the last-file checks.
 */
const SUMMARY_AND_INDEX: readonly string[] = [
  REPOSITORY_INDEX_PATH,
  SUMMARY_INDEX_PATH,
  SUMMARY_PATH,
];

//endregion Fixtures

await describe('the Flatpak repository upload order', async () => {
  it('puts every new content-addressed file before configuration, refs and summary files', async () => {
    /**
     Ordered upload list.
     */
    const ordered = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
    /**
     Position of the first non-content-addressed file.
     */
    const firstOther = ordered.findIndex(function isOther(path: string,): boolean {
      return !isImmutableRepositoryPath(path,);
    },);
    /**
     Indexes of the content-addressed files.
     */
    const immutablePositions = ordered
      .map(function toIndex(path: string,): number {
        return isImmutableRepositoryPath(path,) ? ordered.indexOf(path,) : -1;
      },)
      .filter(function found(index: number,): boolean {
        return index !== -1;
      },);
    expect(immutablePositions.length,).toBe(4,);
    for (const position of immutablePositions) {
      expect(position,).toBeLessThan(firstOther,);
    }
    expect(ordered.slice(0, 4,),).toEqual([
      DELTA_INDEX_PATH,
      DELTA_PATH,
      OBJECT_PATH,
      SUMMARY_ARCHIVE_PATH,
    ],);
  },);

  it('puts repo/summary.idx after every other repository file', async () => {
    /**
     Ordered upload list.
     */
    const ordered = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
    /**
     Repository files in upload order.
     */
    const repositoryPaths = ordered.filter(function isRepository(path: string,): boolean {
      return path.startsWith('repo/',);
    },);
    expect(repositoryPaths.at(-1,),).toBe(SUMMARY_INDEX_PATH,);
    expect(ordered.at(-1,),).toBe(REPOSITORY_INDEX_PATH,);
  },);

  it('uploads the legacy summary files in their declared order before the summary index', async () => {
    /**
     Ordered summary files and index.
     */
    const ordered = flatpakRepositoryUploadOrder(SUMMARY_AND_INDEX,);
    expect(ordered,).toEqual([
      SUMMARY_PATH,
      SUMMARY_INDEX_PATH,
      REPOSITORY_INDEX_PATH,
    ],);
    expect(
      flatpakRepositoryUploadOrder([
        SUMMARY_INDEX_SIGNATURE_PATH,
        SUMMARY_SIGNATURE_PATH,
        SUMMARY_PATH,
        REPOSITORY_INDEX_PATH,
        SUMMARY_INDEX_PATH,
      ],),
    ).toEqual([
      SUMMARY_PATH,
      SUMMARY_SIGNATURE_PATH,
      SUMMARY_INDEX_SIGNATURE_PATH,
      SUMMARY_INDEX_PATH,
      REPOSITORY_INDEX_PATH,
    ],);
  },);

  it('uploads the root description files before any summary file', async () => {
    /**
     Ordered upload list.
     */
    const ordered = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
    expect(ordered.indexOf(FLATPAKREPO_PATH,),).toBeLessThan(ordered.indexOf(SUMMARY_PATH,),);
    expect(ordered.indexOf(FLATPAKREF_PATH,),).toBeLessThan(ordered.indexOf(SUMMARY_PATH,),);
  },);

  it('gives the same order whatever order the changed paths arrive in', async () => {
    /**
     Order for the listed paths.
     */
    const forward = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
    /**
     Order for the reversed paths.
     */
    const backward = flatpakRepositoryUploadOrder([...CHANGED_PATHS].reverse(),);
    /**
     Order for an arbitrarily rotated and reversed list.
     */
    const rotated = flatpakRepositoryUploadOrder([
      ...CHANGED_PATHS.slice(5,),
      ...CHANGED_PATHS.slice(0, 5).reverse(),
    ],);
    expect(backward,).toEqual(forward,);
    expect(rotated,).toEqual(forward,);
    expect(forward.length,).toBe(CHANGED_PATHS.length,);
  },);

  it('keeps a subset upload in the same relative order', async () => {
    /**
     Subset in worst-case input order.
     */
    const subset = flatpakRepositoryUploadOrder([
      REPOSITORY_INDEX_PATH,
      SUMMARY_INDEX_PATH,
      DELTA_PATH,
      OBJECT_PATH,
    ],);
    expect(subset,).toEqual([
      OBJECT_PATH,
      DELTA_PATH,
      SUMMARY_INDEX_PATH,
      REPOSITORY_INDEX_PATH,
    ],);
    expect(flatpakRepositoryUploadOrder([OBJECT_PATH,],),).toEqual([OBJECT_PATH,],);
    expect(flatpakRepositoryUploadOrder([],),).toEqual([],);
  },);

  it('classifies content-addressed and mutable repository paths apart', async () => {
    expect(isImmutableRepositoryPath(OBJECT_PATH,),).toBe(true,);
    expect(isImmutableRepositoryPath(DELTA_PATH,),).toBe(true,);
    expect(isImmutableRepositoryPath(DELTA_INDEX_PATH,),).toBe(true,);
    expect(isImmutableRepositoryPath(SUMMARY_ARCHIVE_PATH,),).toBe(true,);
    expect(isImmutableRepositoryPath(SUMMARY_INDEX_PATH,),).toBe(false,);
    expect(isImmutableRepositoryPath(CONFIG_PATH,),).toBe(false,);
    expect(isMutableRepositoryPath(SUMMARY_PATH,),).toBe(true,);
    expect(isMutableRepositoryPath(SUMMARY_INDEX_PATH,),).toBe(true,);
    expect(isMutableRepositoryPath(CONFIG_PATH,),).toBe(true,);
    expect(isMutableRepositoryPath(REF_PATH,),).toBe(true,);
    expect(isMutableRepositoryPath(OBJECT_PATH,),).toBe(false,);
    expect(isMutableRepositoryPath(FLATPAKREPO_PATH,),).toBe(false,);
  },);
},);
