/**
 A driver waiting for work a run left running reads the run's feed once while the feed file is unchanged.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { feedTextReaderOf, } from '../dist/final/node/index.mjs';

await describe({
  name: feedTextReaderOf.name,
  children: [
    it({
      name: 'reads the feed once while its metadata is unchanged, and again when the file changes',
      fn: async () => {
        /**
         How many times the feed was read, which is the open count the stand-in measures.
         */
        let reads = 0;
        /**
         The metadata stamp the stand-in answers.
         */
        let stamp = 'first';
        /**
         The reader under test.
         */
        const readTheFeed = feedTextReaderOf({
          feedFile: '/feeds/feed.jsonl',
          read: async function readTheFeedFile() {
            reads += 1;
            return `feed text ${String(reads,)}`;
          },
          stamp: async function stampTheFeedFile() {
            return stamp;
          },
        },);
        expect(await readTheFeed(),).toBe('feed text 1',);
        expect(await readTheFeed(),).toBe('feed text 1',);
        expect(reads,).toBe(1,);
        stamp = 'second';
        expect(await readTheFeed(),).toBe('feed text 2',);
        expect(await readTheFeed(),).toBe('feed text 2',);
        expect(reads,).toBe(2,);
      },
    },),
    it({
      name: 'reads once while the file is not there, and reads it when it appears',
      fn: async () => {
        /**
         How many times the feed was read.
         */
        let reads = 0;
        /**
         The metadata stamp the stand-in answers, absent while the file is not there.
         */
        let stamp: string | undefined;
        /**
         The reader under test.
         */
        const readTheFeed = feedTextReaderOf({
          feedFile: '/feeds/feed.jsonl',
          read: async function readTheFeedFile() {
            reads += 1;
            return (stamp === undefined) ? '' : 'written line\n';
          },
          stamp: async function stampTheFeedFile() {
            return stamp;
          },
        },);
        expect(await readTheFeed(),).toBe('',);
        expect(await readTheFeed(),).toBe('',);
        expect(reads,).toBe(1,);
        stamp = 'appeared';
        expect(await readTheFeed(),).toBe('written line\n',);
        expect(reads,).toBe(2,);
      },
    },),
  ],
},);
