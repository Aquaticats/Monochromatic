import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  chainsOf,
  hasInterface,
  runPass,
  sameRule,
} from '../dist/final/node/index.mjs';
import {
  IVPN_RULES,
  masqueradeRule,
} from './client-build-fixture.ts';
import {
  fakeFirewall,
  type FakeFirewall,
  linesAt,
} from './test-fixtures.ts';

/**
 The interfaces a test's machine has: the two every machine has, and the wireless one this repository's own
 record of 2026-11-29 names.
 */
const DEVICES = [
  'lo',
  'wlan0',
];

/**
 The names a build that ran without an IPv6 default route writes: IVPN's `block` variable slides into the
 interface position of `init_iptables` (`splittun.sh:387`), so the rule names `1` while the daemon passed the
 block argument and `0` while it passed none. Both are in this repository's record of 2026-11-29.
 */
const WRONG_NAMES = [
  '1',
  '0',
];

/**
 The chain keys a test reads back.
 */
const NAT_CHAIN = 'nat/IVPN_ST_POSTROUTING';
const OUTPUT_CHAIN = 'filter/IVPN_ST_OUTPUT';
const INPUT_CHAIN = 'filter/IVPN_ST_INPUT';

/**
 The words a repair's edit passes to `ip6tables`, so a test can say whether a pass changed anything.
 */
const EDITING_WORDS: readonly string[] = [
  ' -D ',
  ' -I ',
  ' -R ',
  ' -6 rule add ',
  ' -6 rule del ',
];

/**
 The kernel's own IPv6 policy rules, as `ip -6 rule show` prints them.
 */
const LOCAL_RULE = '0:\tfrom all lookup local';
const MAIN_RULE = '32766:\tfrom all lookup main';
const DEFAULT_RULE = '32767:\tfrom all lookup default';

/**
 IVPN's IPv6 rule for marked packets, as `ip -6 rule show` prints it.
 */
const MARK_RULE = '32765:\tfrom all fwmark 0xca6c lookup ivpn-exclude-tbl';

/**
 A main-table suppression rule with this package's proto 202 tag, as `ip -6 rule show` prints it.
 */
const OUR_RULE = '32764:\tfrom all lookup main suppress_prefixlength 0 proto 202';

/**
 A main-table suppression rule another writer made, without the proto 202 tag.
 */
const FOREIGN_SUPPRESSION = '32764:\tfrom all lookup main suppress_prefixlength 0';

/**
 Whether a list of commands changed a rule.

 @param commands - the commands a pass ran

 @returns whether any of them edited a chain
 */
function editedAnything(commands: readonly string[],): boolean {
  return commands.some(function edits(command,) {
    return EDITING_WORDS.some(function isEdit(word,) {
      return command.includes(word,);
    },);
  },);
}

/**
 A firewall holding the chains one build of IVPN's script leaves, and the interfaces above.

 @param device - the interface that build named

 @param blocked - whether that build was given the block argument for IPv6

 @param ipv4Blocked - whether it was given the one for IPv4

 @returns the firewall
 */
function firewallOf({
  device,
  blocked,
  ipv4Blocked,
}: Readonly<{
  device: string;
  blocked: boolean;
  ipv4Blocked: boolean;
}>): FakeFirewall {
  return fakeFirewall({
    build: {
      device,
      blocked,
      ipv4Blocked,
    },
    devices: DEVICES,
  },);
}

await describe({
  name: '',
  children: [
    //region Reading one listing

    describe({
      name: chainsOf.name,
      children: [
        it({
          name: 'splits a whole-table listing into chains and rules, in the order the listing declares them',
          fn: async function splits() {
            const text = [
              '-N IVPN_ST_OUTPUT',
              '-A IVPN_ST_OUTPUT -o lo -j ACCEPT',
              '-N IVPN_ST_INPUT',
              '-A IVPN_ST_INPUT -i lo -j ACCEPT',
              '',
            ].join('\n',);
            const chains = chainsOf({ text, },);
            expect(chains.map(function name(chain,) {
              return chain.name;
            },),).toEqual([
              'IVPN_ST_OUTPUT',
              'IVPN_ST_INPUT',
            ],);
            expect(chains[0]?.rules,).toEqual([[
              '-o',
              'lo',
              '-j',
              'ACCEPT',
            ],],);
          },
        },),
        it({
          name: 'answers an empty listing with no chains, which is a machine where the split tunnel is off',
          fn: async function answersEmpty() {
            expect(chainsOf({ text: '', },),).toEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: sameRule.name,
      children: [
        it({
          name: 'treats two rules as one only when every word agrees, so a different interface is a different rule',
          fn: async function comparesBoth() {
            expect(sameRule({
              left: [
                '-o',
                'wlan0',
              ],
              right: [
                '-o',
                'wlan0',
              ],
            },),).toBe(true,);
            expect(sameRule({
              left: [
                '-o',
                'wlan0',
              ],
              right: [
                '-o',
                '1',
              ],
            },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: hasInterface.name,
      children: [
        it({
          name: 'answers for a name no interface folder holds, which is what makes a rule wrong',
          fn: async function answersAbsent() {
            expect(hasInterface({
              interfaces: DEVICES,
              name: '1',
            },),).toBe(false,);
            expect(hasInterface({
              interfaces: DEVICES,
              name: 'wlan0',
            },),).toBe(true,);
          },
        },),
      ],
    },),

    //endregion Reading one listing

    //region The controls a pass answers to

    describe({
      name: runPass.name,
      children: [
        ...WRONG_NAMES.map(function repairOne(name,) {
          return it({
            name: `repairs a masquerade rule naming ${name}, which no interface folder holds, and logs one line`,
            fn: async function repairs() {
              const firewall = firewallOf({
                device: name,
                blocked: false,
                ipv4Blocked: false,
              },);
              await runPass({
                machine: firewall.machine,
                checkOnly: false,
              },);
              expect(firewall.chainText(NAT_CHAIN,),).toEqual([
                masqueradeRule({ device: 'wlan0', },).join(' ',),
              ],);
              const written = linesAt({
                lines: firewall.lines,
                level: 'info',
              },);
              expect(written,).toHaveLength(1,);
              expect(written[0],).toContain(`where it named ${name}`,);
              expect(written[0],).toContain('wlan0',);
            },
          },);
        },),
        it({
          name: 'leaves chains that already name an interface of this machine alone, and writes nothing above debug',
          fn: async function leavesAlone() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: true,
            },);
            const before = firewall.chainText(OUTPUT_CHAIN,);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            expect(firewall.chainText(OUTPUT_CHAIN,),).toEqual(before,);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'info',
            },),).toHaveLength(0,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'warn',
            },),).toHaveLength(0,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'debug',
            },).length,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'changes nothing while the machine has no IPv6 default route, because no interface is the right one to name',
          fn: async function noRoute() {
            const firewall = firewallOf({
              device: '0',
              blocked: false,
              ipv4Blocked: true,
            },);
            firewall.clearDefaultRoute();
            const before = firewall.chainText(NAT_CHAIN,);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            expect(firewall.chainText(NAT_CHAIN,),).toEqual(before,);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'info',
            },),).toHaveLength(0,);
          },
        },),
        it({
          name: 'refuses a chain holding a rule the script never writes, naming the chain and the rule it met',
          fn: async function refusesStranger() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: false,
            },);
            const machine = {
              ...firewall.machine,
              run: async function runWithStranger(words: readonly string[],) {
                if (!words.includes('-S',)) return firewall.machine.run(words,);
                if (!words.join(' ',).includes('-t filter',)) return firewall.machine.run(words,);
                const answer = await firewall.machine.run(words,);
                if (!answer.ok) return answer;
                const withStranger: typeof answer = {
                  ok: true,
                  text: `${answer.text}-A IVPN_ST_OUTPUT -p tcp --dport 22 -j ACCEPT\n`,
                };
                return withStranger;
              },
            };
            await runPass({
              machine,
              checkOnly: false,
            },);
            const refused = linesAt({
              lines: firewall.lines,
              level: 'warn',
            },);
            expect(refused,).toHaveLength(1,);
            expect(refused[0],).toContain('IVPN_ST_OUTPUT',);
            expect(refused[0],).toContain('--dport 22',);
            expect(editedAnything(firewall.commands,),).toBe(false,);
          },
        },),
        it({
          name: 'adds the group\'s drop rule to both chains where this build\'s IPv4 chains hold it, at the position the script writes it',
          fn: async function addsBlocks() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: true,
            },);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const drop = IVPN_RULES.groupDrop.join(' ',);
            expect(firewall.chainText(OUTPUT_CHAIN,),).toEqual([
              IVPN_RULES.loopbackOutput.join(' ',),
              drop,
              IVPN_RULES.dnsUdp.join(' ',),
              IVPN_RULES.dnsTcp.join(' ',),
              IVPN_RULES.outsideAccept.join(' ',),
            ],);
            expect(firewall.chainText(INPUT_CHAIN,),).toEqual([
              IVPN_RULES.loopbackInput.join(' ',),
              drop,
              IVPN_RULES.markAccept.join(' ',),
              IVPN_RULES.outsideAccept.join(' ',),
            ],);
          },
        },),
        it({
          name: 'adds no drop rule where the IPv4 chains lack it, because a missing IPv4 rule proves nothing about this build',
          fn: async function addsNoBlocks() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: false,
            },);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const drop = IVPN_RULES.groupDrop.join(' ',);
            expect(firewall.chainText(OUTPUT_CHAIN,).includes(drop,),).toBe(false,);
            expect(firewall.chainText(INPUT_CHAIN,).includes(drop,),).toBe(false,);
          },
        },),
        it({
          name: 'leaves one rule when the client rebuilds between the read and the replace, so the chain never has two and never has none',
          fn: async function rebuildBeforeReplace() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: true,
            },);
            firewall.rebuildBefore(' -R ', {
              device: 'wlan0',
              blocked: true,
              ipv4Blocked: true,
            },);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            expect(firewall.chainText(NAT_CHAIN,),).toEqual([
              masqueradeRule({ device: 'wlan0', },).join(' ',),
            ],);
            const drop = IVPN_RULES.groupDrop.join(' ',);
            expect(firewall.chainText(OUTPUT_CHAIN,).filter(function isDrop(rule,) {
              return rule === drop;
            },),).toHaveLength(1,);
            expect(firewall.chainText(INPUT_CHAIN,).filter(function isDrop(rule,) {
              return rule === drop;
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'removes the second copy of the drop rule when the client rebuilds between the guard read and the insert',
          fn: async function rebuildBeforeInsert() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: true,
            },);
            firewall.rebuildBefore(` -I IVPN_ST_OUTPUT `, {
              device: 'wlan0',
              blocked: true,
              ipv4Blocked: true,
            },);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const drop = IVPN_RULES.groupDrop.join(' ',);
            expect(firewall.chainText(OUTPUT_CHAIN,).filter(function isDrop(rule,) {
              return rule === drop;
            },),).toHaveLength(1,);
            expect(firewall.chainText(INPUT_CHAIN,).filter(function isDrop(rule,) {
              return rule === drop;
            },),).toHaveLength(1,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'info',
            },).join(' ',),).toContain('second copy',);
          },
        },),
        it({
          name: 'changes nothing the second time it runs, because the repair leaves what the client\'s script writes',
          fn: async function twice() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: true,
            },);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const after = [
              ...firewall.chainText(NAT_CHAIN,),
              ...firewall.chainText(OUTPUT_CHAIN,),
              ...firewall.chainText(INPUT_CHAIN,),
            ];
            firewall.commands.length = 0;
            firewall.lines.length = 0;
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'info',
            },),).toHaveLength(0,);
            expect([
              ...firewall.chainText(NAT_CHAIN,),
              ...firewall.chainText(OUTPUT_CHAIN,),
              ...firewall.chainText(INPUT_CHAIN,),
            ],).toEqual(after,);
          },
        },),
        it({
          name: 'reports what it would do and runs no editing command under --check',
          fn: async function checkOnly() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: true,
            },);
            await runPass({
              machine: firewall.machine,
              checkOnly: true,
            },);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            const written = linesAt({
              lines: firewall.lines,
              level: 'info',
            },);
            expect(written,).toHaveLength(1,);
            expect(written[0],).toContain('would repaired:',);
          },
        },),
        it({
          name: 'adds the IPv6 main-table suppression rule this package tags proto 202 in front of IVPN\'s mark rule',
          fn: async function addsSuppression() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            firewall.setPolicyRules([
              LOCAL_RULE,
              MARK_RULE,
              MAIN_RULE,
              DEFAULT_RULE,
            ],);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const rules = firewall.policyRules();
            const ourAt = rules.findIndex(function isOurs(rule,) {
              return rule.includes('from all lookup main suppress_prefixlength 0 proto 202',);
            },);
            const markAt = rules.findIndex(function isMark(rule,) {
              return rule.includes('from all fwmark 0xca6c lookup ivpn-exclude-tbl',);
            },);
            expect(ourAt,).toBeGreaterThanOrEqual(0,);
            expect(markAt,).toBeGreaterThan(ourAt,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'info',
            },).join(' ',),).toContain('main-table suppression rule',);
          },
        },),
        it({
          name: 'moves this package\'s suppression rule back in front when IVPN\'s mark rule stands ahead of it',
          fn: async function movesBack() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            firewall.setPolicyRules([
              LOCAL_RULE,
              '32763:\tfrom all fwmark 0xca6c lookup ivpn-exclude-tbl',
              '32764:\tfrom all lookup main suppress_prefixlength 0 proto 202',
              MAIN_RULE,
            ],);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const rules = firewall.policyRules();
            const ourAt = rules.findIndex(function isOurs(rule,) {
              return rule.includes('proto 202',);
            },);
            const markAt = rules.findIndex(function isMark(rule,) {
              return rule.includes('from all fwmark 0xca6c lookup ivpn-exclude-tbl',);
            },);
            expect(ourAt,).toBeGreaterThanOrEqual(0,);
            expect(markAt,).toBeGreaterThan(ourAt,);
          },
        },),
        it({
          name: 'removes this package\'s suppression rule when IVPN\'s IPv6 mark rule is gone',
          fn: async function removesWhenMarkGone() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            firewall.setPolicyRules([
              LOCAL_RULE,
              OUR_RULE,
              MAIN_RULE,
            ],);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            expect(firewall.policyRules().some(function isOurs(rule,) {
              return rule.includes('proto 202',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'removes this package\'s suppression rule when the split tunnel is off and leaves a rule another writer made',
          fn: async function removesWhenOff() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            firewall.clearChains();
            firewall.setPolicyRules([
              LOCAL_RULE,
              FOREIGN_SUPPRESSION,
              '32765:\tfrom all lookup main suppress_prefixlength 0 proto 202',
              MAIN_RULE,
            ],);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const rules = firewall.policyRules();
            expect(rules.some(function isOurs(rule,) {
              return rule.includes('proto 202',);
            },),).toBe(false,);
            expect(rules.includes(FOREIGN_SUPPRESSION,),).toBe(true,);
          },
        },),
        it({
          name: 'removes this package\'s rule when another main-table suppression rule already stands in front of IVPN\'s mark rule',
          fn: async function yieldsToAnother() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            firewall.setPolicyRules([
              LOCAL_RULE,
              FOREIGN_SUPPRESSION,
              MARK_RULE,
              '32766:\tfrom all lookup main suppress_prefixlength 0 proto 202',
              '32767:\tfrom all lookup main',
            ],);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const rules = firewall.policyRules();
            expect(rules.some(function isOurs(rule,) {
              return rule.includes('proto 202',);
            },),).toBe(false,);
            expect(rules,).toContain(FOREIGN_SUPPRESSION,);
          },
        },),
        it({
          name: 'leaves an IPv6 rule list with a rule it does not understand alone, naming what it met',
          fn: async function refusesPolicy() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            const stranger = '32760:\tfrom 2001:db8::/64 lookup 17';
            const before = [
              LOCAL_RULE,
              stranger,
              MARK_RULE,
              MAIN_RULE,
            ];
            firewall.setPolicyRules(before,);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const refused = linesAt({
              lines: firewall.lines,
              level: 'warn',
            },);
            expect(refused,).toHaveLength(1,);
            expect(refused[0],).toContain('refused:',);
            expect(refused[0],).toContain('from 2001:db8::/64 lookup 17',);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            expect(firewall.policyRules(),).toEqual(before,);
          },
        },),
        it({
          name: 'repairs IVPN\'s chains also when the IPv6 rule list holds a rule it does not understand',
          fn: async function repairsBesideStranger() {
            const firewall = firewallOf({
              device: '1',
              blocked: false,
              ipv4Blocked: false,
            },);
            const before = [
              LOCAL_RULE,
              '32760:\tfrom 2001:db8::/64 lookup 17',
              MARK_RULE,
              MAIN_RULE,
            ];
            firewall.setPolicyRules(before,);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            expect(firewall.chainText(NAT_CHAIN,),).toEqual([
              masqueradeRule({ device: 'wlan0', },).join(' ',),
            ],);
            expect(firewall.policyRules(),).toEqual(before,);
            const warned = linesAt({
              lines: firewall.lines,
              level: 'warn',
            },);
            expect(warned,).toHaveLength(1,);
            expect(warned[0],).toContain('from 2001:db8::/64 lookup 17',);
          },
        },),
        it({
          name: 'reports under --check that it would add the suppression rule and changes no rule',
          fn: async function checkPolicyAdd() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            const before = [
              LOCAL_RULE,
              MARK_RULE,
              MAIN_RULE,
            ];
            firewall.setPolicyRules(before,);
            await runPass({
              machine: firewall.machine,
              checkOnly: true,
            },);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            const written = linesAt({
              lines: firewall.lines,
              level: 'info',
            },);
            expect(written,).toHaveLength(1,);
            expect(written[0],).toContain('would ',);
            expect(written[0],).toContain('main-table suppression rule',);
            expect(firewall.policyRules(),).toEqual(before,);
          },
        },),
        it({
          name: 'reports under --check that it would remove the suppression rule and leaves it in place',
          fn: async function checkPolicyRemove() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            const before = [
              LOCAL_RULE,
              OUR_RULE,
              MAIN_RULE,
            ];
            firewall.setPolicyRules(before,);
            await runPass({
              machine: firewall.machine,
              checkOnly: true,
            },);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            const written = linesAt({
              lines: firewall.lines,
              level: 'info',
            },);
            expect(written,).toHaveLength(1,);
            expect(written[0],).toContain('would ',);
            expect(written[0],).toContain('removed',);
            expect(firewall.policyRules(),).toEqual(before,);
          },
        },),
        it({
          name: 'changes nothing and prints nothing new on the pass after it put the suppression rule in place',
          fn: async function policyTwice() {
            const firewall = firewallOf({
              device: 'wlan0',
              blocked: false,
              ipv4Blocked: false,
            },);
            firewall.setPolicyRules([
              LOCAL_RULE,
              MARK_RULE,
              MAIN_RULE,
            ],);
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            const after = firewall.policyRules();
            expect(after.some(function isOurs(rule,) {
              return rule.includes('proto 202',);
            },),).toBe(true,);
            firewall.commands.length = 0;
            firewall.lines.length = 0;
            await runPass({
              machine: firewall.machine,
              checkOnly: false,
            },);
            expect(editedAnything(firewall.commands,),).toBe(false,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'info',
            },),).toHaveLength(0,);
            expect(linesAt({
              lines: firewall.lines,
              level: 'warn',
            },),).toHaveLength(0,);
            expect(firewall.policyRules(),).toEqual(after,);
          },
        },),
      ],
    },),

    //endregion The controls a pass answers to
  ],
},);
