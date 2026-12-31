import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  assess,
  type Chain,
} from '../dist/final/node/index.mjs';
import { chainsOfBuild, } from './client-build-fixture.ts';

/**
 The interfaces a test's machine has.
 */
const DEVICES = [
  'lo',
  'wlan0',
];

/**
 The chains of one right build, used to build a snapshot whose chains are known.
 */
const BUILD = {
  device: 'wlan0',
  blocked: false,
  ipv4Blocked: false,
};

/**
 The words `ip -6 rule show` prints for the kernel's default list.
 */
const LOCAL_RULE = '0:\tfrom all lookup local';
const MAIN_RULE = '32766:\tfrom all lookup main';
const DEFAULT_RULE = '32767:\tfrom all lookup default';

/**
 The words `ip -6 rule show` prints for IVPN's mark rule.
 */
const MARK_RULE = '32765:\tfrom all fwmark 0xca6c lookup ivpn-exclude-tbl';

/**
 One table's chains, read from the fixture build.
 @param prefix - the table key prefix, with its slash
 @returns the chains of that table
 */
function chainsFor(prefix: string,): readonly Chain[] {
  return Object.entries(chainsOfBuild({ build: BUILD, },),)
    .filter(function inTable([key,],) {
      return key.startsWith(prefix,);
    },)
    .map(function toChain([key, rules,],) {
      return {
        name: key.slice(prefix.length,),
        rules,
      };
    },);
}

/**
 A snapshot holding the right chains and the given policy rule list.
 @param rules - the lines `ip -6 rule show` printed
 @returns the snapshot
 */
function snapshotWith(rules: readonly string[],) {
  return {
    filter: chainsFor('filter/',),
    nat: chainsFor('nat/',),
    mangle: chainsFor('mangle/',),
    ipv4Filter: chainsFor('ipv4/',),
    interfaces: DEVICES,
    defaultDevice: {
      found: true,
      value: 'wlan0',
    },
    rules,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: assess.name,
      children: [
        it({
          name: 'reads the mark rule and the absence of this package\'s suppression rule from the IPv6 rule list',
          fn: async function readsMark() {
            const result = assess({
              snapshot: snapshotWith([
                LOCAL_RULE,
                MARK_RULE,
                MAIN_RULE,
                DEFAULT_RULE,
              ],),
            },);
            expect(result.kind,).toBe('known',);
            if (result.kind !== 'known') throw new Error('expected known',);
            expect(result.policy.markPriority,).toEqual({
              found: true,
              value: 32765,
            },);
            expect(result.policy.ours,).toEqual([],);
            expect(result.policy.suppressionInFront,).toBe(false,);
          },
        },),
        it({
          name: 'finds this package\'s suppression rule by its proto 202 tag even when IVPN\'s mark rule stands in front of it',
          fn: async function findsOursBehind() {
            const result = assess({
              snapshot: snapshotWith([
                LOCAL_RULE,
                '32763:\tfrom all fwmark 0xca6c lookup ivpn-exclude-tbl',
                '32764:\tfrom all lookup main suppress_prefixlength 0 proto 202',
                MAIN_RULE,
              ],),
            },);
            expect(result.kind,).toBe('known',);
            if (result.kind !== 'known') throw new Error('expected known',);
            expect(result.policy.markPriority,).toEqual({
              found: true,
              value: 32763,
            },);
            expect(result.policy.ours,).toEqual([32764,],);
            expect(result.policy.suppressionInFront,).toBe(false,);
          },
        },),
        it({
          name: 'keeps a suppression rule IVPN itself writes, without this package\'s tag, out of the rules it owns',
          fn: async function keepsIvpnsRule() {
            const result = assess({
              snapshot: snapshotWith([
                LOCAL_RULE,
                '32764:\tfrom all lookup main suppress_prefixlength 0',
                MARK_RULE,
                MAIN_RULE,
              ],),
            },);
            expect(result.kind,).toBe('known',);
            if (result.kind !== 'known') throw new Error('expected known',);
            expect(result.policy.ours,).toEqual([],);
            expect(result.policy.suppressionInFront,).toBe(true,);
          },
        },),
        it({
          name: 'understands WireGuard\'s rule and reports no mark rule when IVPN has none',
          fn: async function understandsWireguard() {
            const result = assess({
              snapshot: snapshotWith([
                LOCAL_RULE,
                '32764:\tnot from all fwmark 0xca6c lookup 51820',
                MAIN_RULE,
              ],),
            },);
            expect(result.kind,).toBe('known',);
            if (result.kind !== 'known') throw new Error('expected known',);
            expect(result.policy.markPriority,).toEqual({ found: false, },);
          },
        },),
        it({
          name: 'refuses an IPv6 rule list holding a rule this package does not understand, naming what it met',
          fn: async function refusesStranger() {
            const result = assess({
              snapshot: snapshotWith([
                LOCAL_RULE,
                '32760:\tfrom 2001:db8::/64 lookup 17',
                MAIN_RULE,
              ],),
            },);
            expect(result.kind,).toBe('refused',);
            if (result.kind !== 'refused') throw new Error('expected refused',);
            expect(result.line,).toContain('refused:',);
            expect(result.line,).toContain('from 2001:db8::/64 lookup 17',);
          },
        },),
        it({
          name: 'still reads this package\'s suppression rule when the split tunnel chains are absent',
          fn: async function absentWithRule() {
            const result = assess({
              snapshot: {
                filter: [],
                nat: [],
                mangle: [],
                ipv4Filter: [],
                interfaces: DEVICES,
                defaultDevice: {
                  found: true,
                  value: 'wlan0',
                },
                rules: [
                  LOCAL_RULE,
                  '32764:\tfrom all lookup main suppress_prefixlength 0 proto 202',
                  MAIN_RULE,
                ],
              },
            },);
            expect(result.kind,).toBe('absent',);
            if (result.kind !== 'absent') throw new Error('expected absent',);
            expect(result.policy.ours,).toEqual([32764,],);
          },
        },),
      ],
    },),
  ],
},);
