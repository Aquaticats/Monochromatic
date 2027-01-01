import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { assessPolicyRules, } from '../dist/final/node/index.mjs';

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

await describe({
  name: '',
  children: [
    describe({
      name: assessPolicyRules.name,
      children: [
        it({
          name: 'reads the mark rule and the absence of this package\'s suppression rule from the IPv6 rule list',
          fn: async function readsMark() {
            const result = assessPolicyRules({
              lines: [
                LOCAL_RULE,
                MARK_RULE,
                MAIN_RULE,
                DEFAULT_RULE,
              ],
            },);
            expect(typeof result,).toBe('object',);
            if ((typeof result) === 'string') throw new Error(result,);
            expect(result.markPriority,).toEqual({
              found: true,
              value: 32_765,
            },);
            expect(result.ours,).toEqual([],);
            expect(result.theirs,).toEqual([],);
          },
        },),
        it({
          name: 'finds this package\'s suppression rule by its proto 202 tag even when IVPN\'s mark rule stands in front of it',
          fn: async function findsOursBehind() {
            const result = assessPolicyRules({
              lines: [
                LOCAL_RULE,
                '32763:\tfrom all fwmark 0xca6c lookup ivpn-exclude-tbl',
                '32764:\tfrom all lookup main suppress_prefixlength 0 proto 202',
                MAIN_RULE,
              ],
            },);
            expect(typeof result,).toBe('object',);
            if ((typeof result) === 'string') throw new Error(result,);
            expect(result.markPriority,).toEqual({
              found: true,
              value: 32_763,
            },);
            expect(result.ours,).toEqual([32_764,],);
            expect(result.theirs,).toEqual([],);
          },
        },),
        it({
          name: 'keeps a suppression rule IVPN itself writes, without this package\'s tag, out of the rules it owns',
          fn: async function keepsIvpnsRule() {
            const result = assessPolicyRules({
              lines: [
                LOCAL_RULE,
                '32764:\tfrom all lookup main suppress_prefixlength 0',
                MARK_RULE,
                MAIN_RULE,
              ],
            },);
            expect(typeof result,).toBe('object',);
            if ((typeof result) === 'string') throw new Error(result,);
            expect(result.ours,).toEqual([],);
            expect(result.theirs,).toEqual([32_764,],);
          },
        },),
        it({
          name: 'understands WireGuard\'s rule and reports no mark rule when IVPN has none',
          fn: async function understandsWireguard() {
            const result = assessPolicyRules({
              lines: [
                LOCAL_RULE,
                '32764:\tnot from all fwmark 0xca6c lookup 51820',
                MAIN_RULE,
              ],
            },);
            expect(typeof result,).toBe('object',);
            if ((typeof result) === 'string') throw new Error(result,);
            expect(result.markPriority,).toEqual({ found: false, },);
          },
        },),
        it({
          name: 'refuses an IPv6 rule list holding a rule this package does not understand, naming what it met',
          fn: async function refusesStranger() {
            const result = assessPolicyRules({
              lines: [
                LOCAL_RULE,
                '32760:\tfrom 2001:db8::/64 lookup 17',
                MAIN_RULE,
              ],
            },);
            expect(typeof result,).toBe('string',);
            if ((typeof result) !== 'string') throw new Error('expected refusal',);
            expect(result,).toContain('refused:',);
            expect(result,).toContain('from 2001:db8::/64 lookup 17',);
          },
        },),
      ],
    },),
  ],
},);
