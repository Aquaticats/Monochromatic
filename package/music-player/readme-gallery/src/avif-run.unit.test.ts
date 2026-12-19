/**
 Tests for the record an AVIF run writes: a run narrowed to one image keeps what an earlier run measured for every other
 image, in the order of the captures.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { carriedAvifRecord, } from './avif-run.ts';
import { sortByPixelAreaDesc, } from './avif-concurrency-limit.ts';
import { selectedGalleryNames, } from './selected-gallery-names.ts';
import type { AvifRecord, } from './records.ts';

/**
 One entry of the record, for an image name and a byte count a test can tell apart.

 @param name - the image the entry names

 @param bytes - the kept file's size, which tells an earlier run's entry from this run's

 @returns the entry

 @example
 ```ts
 entryOf('a', 5,);
 ```
 */
function entryOf(name: string, bytes: number,): AvifRecord['images'][number] {
  /**
   The kept measurement, lossless so it names no lossy axis.
   */
  const chosen = { bytes, score: 100, settings: { kind: 'lossless', } as const, };
  return { chosen, measurements: [chosen,], name, };
}

await describe({
  name: carriedAvifRecord.name,
  children: [
    it({
      name: 'selects each requested image once and rejects a misspelled name before encoding',
      fn: async () => {
        const names = ['first', 'second', 'third',];
        expect(selectedGalleryNames({ only: '', names, },),).toEqual(names,);
        expect(selectedGalleryNames({ only: 'second', names, },),).toEqual(['second',],);
        expect(selectedGalleryNames({ only: 'third,first,third', names, },),).toEqual(['first', 'third',],);
        expect(function unknown() {
          selectedGalleryNames({ only: 'first,typo', names, },);
        },).toThrow('typo',);
      },
    },),
    it({
      name: 'keeps the earlier entry of every image the run did not search, in the order of the captures',
      fn: async () => {
        const record = carriedAvifRecord({
          names: ['a', 'b', 'c',],
          previous: { images: [entryOf('c', 3,), entryOf('a', 1,), entryOf('b', 2,),], },
          searched: [entryOf('b', 20,),],
        },);
        expect(record.images.map(function nameOf(image,) {
          return image.name;
        },),).toEqual(['a', 'b', 'c',],);
        expect(record.images.map(function bytesOf(image,) {
          return image.chosen.bytes;
        },),).toEqual([1, 20, 3,],);
      },
    },),
    it({
      name: 'drops an earlier entry whose image no capture holds and leaves out an image no run measured',
      fn: async () => {
        const record = carriedAvifRecord({
          names: ['a', 'b',],
          previous: { images: [entryOf('gone', 9,), entryOf('a', 1,),], },
          searched: [],
        },);
        expect(record.images.map(function nameOf(image,) {
          return image.name;
        },),).toEqual(['a',],);
      },
    },),
    it({
      name: 'writes only what the run measured when no earlier record exists',
      fn: async () => {
        const record = carriedAvifRecord({
          names: ['a', 'b',],
          previous: { images: [], },
          searched: [entryOf('a', 1,), entryOf('b', 2,),],
        },);
        expect(record.images.length,).toBe(2,);
      },
    },),
    it({
      name: 'orders captures from largest pixel area to smallest without mutating the input',
      fn: async () => {
        const items = [
          { name: 'small', pixelHeight: 100, pixelWidth: 100, },
          { name: 'large', pixelHeight: 2_400, pixelWidth: 3_036, },
          { name: 'medium', pixelHeight: 1_938, pixelWidth: 2_076, },
        ];
        const sorted = sortByPixelAreaDesc(items,);
        expect(sorted.map(function nameOf(item,) {
          return item.name;
        },),).toEqual(['large', 'medium', 'small',],);
        expect(items.map(function nameOf(item,) {
          return item.name;
        },),).toEqual(['small', 'large', 'medium',],);
      },
    },),
  ],
},);
