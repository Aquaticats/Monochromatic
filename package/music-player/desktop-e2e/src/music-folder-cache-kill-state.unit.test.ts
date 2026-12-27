/**
 Tests the state rule of the SIGKILL step: kill only while some levels are written and the sweep is still measuring.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { killStateOf, } from './music-folder-cache-kill-state.ts';

await describe({
  name: killStateOf.name,
  children: [
    it({
      name: 'waits before a level is written and kills once one is written while others remain',
      fn: async ({ expect, }) => {
        expect(killStateOf({ written: 0, total: 100, sweepEnded: false, },),).toBe('wait',);
        expect(killStateOf({ written: 1, total: 100, sweepEnded: false, },),).toBe('kill',);
        expect(killStateOf({ written: 99, total: 100, sweepEnded: false, },),).toBe('kill',);
      },
    },),
    it({
      name: 'refuses a run where the sweep ended or every level was written before the kill',
      fn: async ({ expect, }) => {
        expect(killStateOf({ written: 0, total: 100, sweepEnded: true, },),).toBe('too-late',);
        expect(killStateOf({ written: 100, total: 100, sweepEnded: false, },),).toBe('too-late',);
        expect(killStateOf({ written: 100, total: 100, sweepEnded: true, },),).toBe('too-late',);
      },
    },),
  ],
},);
