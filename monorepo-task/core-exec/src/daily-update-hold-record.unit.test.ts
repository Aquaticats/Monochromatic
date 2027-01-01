/**
 Tests for what a run writes down about the families it held back: keeping the night a hold started, tolerating a record
 that cannot be read, and taking the record away when nothing is held.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FILE_NOT_THERE,
  firstHeldAtOf,
  holdRecordOf,
  NO_FIRST_HELD_AT,
  NO_HOLD_RECORD,
  NO_HOLDS,
  recordText,
  withHolds,
} from '../dist/final/node/testing.mjs';

/**
 One family as an earlier night wrote it down.
 */
const RECORD: string = '{\n  "holds": [\n    {\n      "packages": [\n        "@luma.gl/engine"\n      ],\n'
  + '      "kept": {\n        "@luma.gl/engine": "9.4.2"\n      },\n      "firstHeldAt": "2026-11-29T22:55:39-05:00"\n'
  + '    }\n  ]\n}\n';

await describe({
  name: 'the record of what a run held back',
  children: [
    describe({
      name: holdRecordOf.name,
      children: [
        it({
          name: 'reads a record a night wrote',
          fn: async () => {
            expect(holdRecordOf(RECORD,),).toEqual({
              holds: [{
                packages: ['@luma.gl/engine',],
                kept: { '@luma.gl/engine': '9.4.2', },
                firstHeldAt: '2026-11-29T22:55:39-05:00',
              },],
            },);
          },
        },),
        it({
          name: 'holds nothing for a machine that never wrote one, a file that cannot be read, or entries of another shape',
          fn: async () => {
            expect(holdRecordOf(FILE_NOT_THERE,),).toEqual(NO_HOLDS,);
            expect(holdRecordOf('not json at all',),).toEqual(NO_HOLDS,);
            expect(holdRecordOf('{"holds": "no"}',),).toEqual(NO_HOLDS,);
            expect(holdRecordOf('{"holds": [{"packages": 3}]}',),).toEqual(NO_HOLDS,);
            expect(holdRecordOf('{}',),).toEqual(NO_HOLDS,);
          },
        },),
      ],
    },),
    describe({
      name: recordText.name,
      children: [
        it({
          name: 'writes the record as a person reads it and reads back to what it wrote',
          fn: async () => {
            /**
             The record a night wrote.
             */
            const record = holdRecordOf(RECORD,);
            expect(recordText(record,),).toBe(RECORD,);
            expect(
              holdRecordOf(recordText(record,),),
            ).toEqual(record,);
          },
        },),
      ],
    },),
    describe({
      name: withHolds.name,
      children: [
        it({
          name: 'keeps the night an earlier record gave a family and dates a family it has not seen',
          fn: async () => {
            expect(withHolds({
              record: holdRecordOf(RECORD,),
              held: [{
                name: '@luma.gl/engine',
                installed: '10.0.0',
                kept: '9.4.2',
                declared: '>=9.4.2',
              },],
              now: new Date('2026-11-30T07:04:13-05:00',),
            },),).toEqual({
              holds: [{
                packages: ['@luma.gl/engine',],
                kept: { '@luma.gl/engine': '9.4.2', },
                firstHeldAt: '2026-11-29T22:55:39-05:00',
              },],
            },);
            /**
             What a first night's record holds.
             */
            const first = withHolds({
              record: NO_HOLDS,
              held: [{
                name: '@luma.gl/engine',
                installed: '10.0.0',
                kept: '9.4.2',
                declared: '>=9.4.2',
              },],
              now: new Date('2026-11-30T07:04:13-05:00',),
            },);
            if (first === NO_HOLD_RECORD)
              throw new Error('a first night wrote no record',);
            expect(first.holds[0]?.firstHeldAt,).toBe('2026-11-30T12:04:13.000Z',);
          },
        },),
        it({
          name: 'answers nothing for a night that held nothing, which leaves no record behind',
          fn: async () => {
            expect(withHolds({
              record: holdRecordOf(RECORD,),
              held: [],
              now: new Date('2026-11-30T07:04:13-05:00',),
            },),).toBe(NO_HOLD_RECORD,);
          },
        },),
      ],
    },),
    describe({
      name: firstHeldAtOf.name,
      children: [
        it({
          name: 'names the earliest night a record carrying one of these packages holds',
          fn: async () => {
            expect(firstHeldAtOf({
              record: holdRecordOf(RECORD,),
              names: ['@luma.gl/engine',],
            },),).toBe('2026-11-29T22:55:39-05:00',);
            expect(firstHeldAtOf({
              record: holdRecordOf(RECORD,),
              names: ['@deck.gl/layers',],
            },),).toBe(NO_FIRST_HELD_AT,);
          },
        },),
      ],
    },),
  ],
},);
