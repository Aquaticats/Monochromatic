/**
 Unit tests for the addresses the branch scan reports: the words it must still see
 as an address, and the words it must leave alone because they reach no machine.

 The case that made this file is a control-group path's own line, `0::` and the
 unified path under it, which the reader read as a version-6 address and reported as
 a place a branch must mend. On 2026-11-30 a round's branch carried four such lines
 and the scan named all four, the whole helper this package ships among them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  holdsIpv4Address,
  holdsIpv6Address,
} from '../dist/final/node/index.mjs';

/**
 The line `/proc/<pid>/cgroup` begins with, which the helper matches on.
 */
const A_CONTROL_GROUP_FIRST_LINE = [
  '0',
  '',
  '*)',
].join(':',);

/**
 The unified control group of one process, which is the line under that one.
 */
const A_UNIFIED_CONTROL_GROUP = [
  '0',
  '',
  '/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash',
].join(':',);

/**
 An address of the documentation range, which reaches nothing.
 */
const A_DOCUMENTATION_ADDRESS = [
  '2001',
  'db8',
  '',
  '1',
].join(':',);

/**
 An address outside every range that reaches nothing, joined from its own groups so
 this file holds none whole.
 */
const AN_ADDRESS_THAT_REACHES_A_MACHINE = [
  '2a03',
  'f00d',
  '1bad',
  'c0de',
  '',
  '1',
].join(':',);

/**
 An address of a private range, joined from its own numbers, which the scan leaves
 alone.
 */
const A_PRIVATE_ADDRESS = [
  '10',
  '0',
  '0',
  '1',
].join('.',);

/**
 An address outside every range that reaches nothing, joined from its own numbers.
 */
const A_PUBLIC_ADDRESS = [
  '111',
  '222',
  '33',
  '44',
].join('.',);

await describe({
  name: 'the addresses a branch scan reports',
  children: [
    describe({
      name: 'a control-group line',
      children: [
        it({
          name: 'is not an address, though its colons and its digit look like one',
          fn: async () => {
            expect(holdsIpv6Address(A_CONTROL_GROUP_FIRST_LINE,),).toBe(false,);
          },
        },),
        it({
          name: 'is not an address under the first line either',
          fn: async () => {
            expect(holdsIpv6Address(A_UNIFIED_CONTROL_GROUP,),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: 'a version-6 address',
      children: [
        it({
          name: 'is still reported when it reaches a machine',
          fn: async () => {
            expect(
              holdsIpv6Address(`it answered on [${AN_ADDRESS_THAT_REACHES_A_MACHINE}]`,),
            ).toBe(true,);
          },
        },),
        it({
          name: 'is left alone when it stands in the documentation range',
          fn: async () => {
            expect(holdsIpv6Address(`it answered on [${A_DOCUMENTATION_ADDRESS}]`,),).toBe(
              false,
            );
          },
        },),
      ],
    },),

    describe({
      name: 'a version-4 address',
      children: [
        it({
          name: 'is still reported when it reaches a machine',
          fn: async () => {
            expect(holdsIpv4Address(`it answered on ${A_PUBLIC_ADDRESS}`,),).toBe(true,);
          },
        },),
        it({
          name: 'is left alone when it stands in a private range',
          fn: async () => {
            expect(holdsIpv4Address(`it answered on ${A_PRIVATE_ADDRESS}`,),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
