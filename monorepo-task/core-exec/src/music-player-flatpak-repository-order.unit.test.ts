/**
 Exercises the upload order of the Flatpak repository release step as built:
 new content-addressed files before configuration and the root description
 files, `repo/summary.idx.sig` before `repo/summary.idx`, `repo/summary.sig`
 before `repo/summary`, and `repo/summary` last.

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
  SUMMARY_INDEX_PATH,
} from '../dist/final/node/testing-release-step-programs.mjs';

//region Fixtures

const OBJECT_PATH = 'repo/objects/ab/cdef0123.filez';
const DELTA_PATH = 'repo/deltas/ab/cdef/0123456789.commitmeta';
const DELTA_INDEX_PATH = 'repo/delta-indexes/ab/cdef/0123456789.idx';
const SUMMARY_ARCHIVE_PATH = 'repo/summaries/0123456789abcdef.gz';
const CONFIG_PATH = 'repo/config';
const REF_PATH = 'repo/refs/heads/app/dev.monochromatic.musicplayer/x86_64/stable';
const FLATPAKREPO_PATH = 'music-player.flatpakrepo';
const FLATPAKREF_PATH = 'music-player.flatpakref';
const SUMMARY_PATH = 'repo/summary';
const SUMMARY_SIGNATURE_PATH = 'repo/summary.sig';
const SUMMARY_INDEX_SIGNATURE_PATH = 'repo/summary.idx.sig';

const CHANGED_PATHS: readonly string[] = [
  SUMMARY_INDEX_PATH,
  SUMMARY_INDEX_SIGNATURE_PATH,
  SUMMARY_SIGNATURE_PATH,
  SUMMARY_PATH,
  REF_PATH,
  CONFIG_PATH,
  FLATPAKREF_PATH,
  FLATPAKREPO_PATH,
  SUMMARY_ARCHIVE_PATH,
  OBJECT_PATH,
  DELTA_PATH,
  DELTA_INDEX_PATH,
];

const SUMMARY_AND_INDEX: readonly string[] = [
  SUMMARY_INDEX_PATH,
  SUMMARY_PATH,
];

//endregion Fixtures

await describe({
  name: 'the Flatpak repository upload order',
  children: [
    it({
      name: 'puts every new content-addressed file before configuration, refs and summary files',
      fn: async () => {
        const ordered = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
        const firstOther = ordered.findIndex(function isOther(path: string,): boolean {
          return !isImmutableRepositoryPath(path,);
        },);
        const immutablePositions = ordered
          .map(function toIndex(path: string,): number {
            return isImmutableRepositoryPath(path,) ? ordered.indexOf(path,) : -1;
          },)
          .filter(function found(index: number,): boolean {
            return index !== (-1);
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
      },
    },),
    it({
      name: 'puts repo/summary last because its presence marks a complete publication for ostree pull',
      fn: async () => {
        const ordered = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
        const repositoryPaths = ordered.filter(function isRepository(path: string,): boolean {
          return path.startsWith('repo/',);
        },);
        expect(repositoryPaths.at(-1,),).toBe(SUMMARY_PATH,);
        expect(ordered.at(-1,),).toBe(SUMMARY_PATH,);
        expect(ordered.slice(-4,),).toEqual([
          SUMMARY_INDEX_SIGNATURE_PATH,
          SUMMARY_INDEX_PATH,
          SUMMARY_SIGNATURE_PATH,
          SUMMARY_PATH,
        ],);
      },
    },),
    it({
      name: 'uploads summary.idx.sig before summary.idx and summary.sig before summary',
      fn: async () => {
        expect(
          flatpakRepositoryUploadOrder([
            SUMMARY_PATH,
            SUMMARY_SIGNATURE_PATH,
            SUMMARY_INDEX_PATH,
            SUMMARY_INDEX_SIGNATURE_PATH,
          ],),
        ).toEqual([
          SUMMARY_INDEX_SIGNATURE_PATH,
          SUMMARY_INDEX_PATH,
          SUMMARY_SIGNATURE_PATH,
          SUMMARY_PATH,
        ],);
      },
    },),
    it({
      name: 'uploads the root description files before any summary file',
      fn: async () => {
        const ordered = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
        expect(ordered.indexOf(FLATPAKREPO_PATH,),).toBeLessThan(ordered.indexOf(SUMMARY_PATH,),);
        expect(ordered.indexOf(FLATPAKREF_PATH,),).toBeLessThan(ordered.indexOf(SUMMARY_PATH,),);
      },
    },),
    it({
      name: 'gives the same order whatever order the changed paths arrive in',
      fn: async () => {
        const forward = flatpakRepositoryUploadOrder(CHANGED_PATHS,);
        const backward = flatpakRepositoryUploadOrder([...CHANGED_PATHS].toReversed(),);
        const rotated = flatpakRepositoryUploadOrder([
          ...CHANGED_PATHS.slice(5,),
          ...CHANGED_PATHS.slice(0, 5).toReversed(),
        ],);
        expect(backward,).toEqual(forward,);
        expect(rotated,).toEqual(forward,);
        expect(forward.length,).toBe(CHANGED_PATHS.length,);
      },
    },),
    it({
      name: 'keeps a subset upload in the same relative order',
      fn: async () => {
        const subset = flatpakRepositoryUploadOrder([
          SUMMARY_PATH,
          SUMMARY_INDEX_PATH,
          DELTA_PATH,
          OBJECT_PATH,
        ],);
        expect(subset,).toEqual([
          DELTA_PATH,
          OBJECT_PATH,
          SUMMARY_INDEX_PATH,
          SUMMARY_PATH,
        ],);
        expect(flatpakRepositoryUploadOrder([OBJECT_PATH,],),).toEqual([OBJECT_PATH,],);
        expect(flatpakRepositoryUploadOrder([],),).toEqual([],);
      },
    },),
    it({
      name: 'classifies content-addressed and mutable repository paths apart',
      fn: async () => {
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
      },
    },),
  ],
},);
