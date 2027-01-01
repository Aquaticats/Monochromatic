/**
 What a command of the machine answers and how its refusal is read: the complaint a failure line carries, and which refusal means the
 manager does not know the unit.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  absentUnit,
  complaintOf,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The lines a manager answered, captured in
 `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.
 */
const UNIT_DOES_NOT_EXIST = 'Failed to disable unit: Unit pi-plugins-refresh.path does not exist';
const UNIT_NOT_LOADED = 'Unit pi-plugins-refresh.path not loaded.';
const MANAGER_DID_NOT_ANSWER = 'Failed to connect to bus: No medium found';

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: absentUnit.name,
      children: [
        it({
          name: 'reads a refusal that does not know the unit as the unit already gone',
          fn: async () => {
            expect(absentUnit(UNIT_DOES_NOT_EXIST,),).toBe(true,);
            expect(absentUnit(UNIT_NOT_LOADED,),).toBe(true,);
            expect(absentUnit('Failed to disable unit: Unit x.timer not found',),).toBe(true,);
          },
        },),
        it({
          name: 'does not take a manager that did not answer for a unit that is gone',
          fn: async () => {
            expect(absentUnit(MANAGER_DID_NOT_ANSWER,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: complaintOf.name,
      children: [
        it({
          name: 'takes the first line of standard error, then standard output, and cuts it short',
          fn: async () => {
            expect(complaintOf({
              answered: {
                status: 1,
                stdout: 'output line',
                stderr: '\n  first complaint  \nsecond line',
              },
            },),).toBe('first complaint',);
            expect(complaintOf({
              answered: {
                status: 1,
                stdout: 'output complaint',
                stderr: '',
              },
            },),).toBe('output complaint',);
            expect(complaintOf({
              answered: {
                status: 5,
                stdout: '',
                stderr: '',
              },
            },),).toBe('the command exited with status 5',);
          },
        },),
        it({
          name: 'keeps the complaint at the line limit',
          fn: async () => {
            expect(complaintOf({
              answered: {
                status: 1,
                stdout: '',
                stderr: 'x'.repeat(500,),
              },
            },),).toHaveLength(240,);
          },
        },),
      ],
    },),
  ],
},);
