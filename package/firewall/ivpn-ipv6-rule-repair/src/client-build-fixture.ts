// What one build of IVPN's split-tunnel script leaves in the chains, in both families, quoted from the
// listing the repository's record of this machine on 2026-11-29 holds.
//
// This is a stand-in for the client, not for the kernel: `doc/what-ivpn-writes-and-what-this-repairs.md`
// quotes the same lines from the script and from that record, and `control/repair-against-real-ip6tables.integration.test.ts`
// runs the repair against the real `ip6tables` with the same shapes.

import type { Rule, } from '../dist/final/node/index.mjs';

/**
 IVPN's cgroup classid as `ip6tables -S` prints it (`splittun.sh:28`, `0x4956504e` in decimal).
 */
export const CLASSID = '1230393422';

/**
 The mark IVPN's script sets on the group's packets (`splittun.sh:60`).
 */
export const MARK = '0xca6c';

/**
 What the client's next rebuild writes: the interface it names, and whether it was given the block argument.
 */
export type ClientBuild = Readonly<{
  device: string;
  blocked: boolean;
  ipv4Blocked: boolean;
}>;

/**
 Every rule IVPN's script writes that a test reads, as a listing prints it, each with the line that writes it.
 */
export const IVPN_RULES: Readonly<{
  loopbackOutput: Rule;
  loopbackInput: Rule;
  groupDrop: Rule;
  dnsTcp: Rule;
  dnsUdp: Rule;
  outsideAccept: Rule;
  markAccept: Rule;
}> = {
  /**
   `splittun.sh:248`.
   */
  loopbackOutput: [
    '-o',
    'lo',
    '-j',
    'ACCEPT',
  ],
  /**
   `splittun.sh:249`.
   */
  loopbackInput: [
    '-i',
    'lo',
    '-j',
    'ACCEPT',
  ],
  /**
   `splittun.sh:242`.
   */
  groupDrop: [
    '-m',
    'cgroup',
    '--cgroup',
    CLASSID,
    '-j',
    'DROP',
  ],
  /**
   `splittun.sh:236`.
   */
  dnsTcp: [
    '-p',
    'tcp',
    '-m',
    'tcp',
    '--dport',
    '53',
    '-j',
    'RETURN',
  ],
  /**
   `splittun.sh:237`.
   */
  dnsUdp: [
    '-p',
    'udp',
    '-m',
    'udp',
    '--dport',
    '53',
    '-j',
    'RETURN',
  ],
  /**
   `splittun.sh:222`.
   */
  outsideAccept: [
    '-m',
    'cgroup',
    '!',
    '--cgroup',
    CLASSID,
    '-j',
    'ACCEPT',
  ],
  /**
   `splittun.sh:224`.
   */
  markAccept: [
    '-m',
    'mark',
    '--mark',
    MARK,
    '-j',
    'ACCEPT',
  ],
};

/**
 The masquerade rule a build writes, naming one interface.

 @param device - the interface the build names

 @returns the rule's words

 @example
 ```ts
 masqueradeRule({ device: 'wlan0', },);
 ```
 */
export function masqueradeRule({ device, }: Readonly<{ device: string }>): Rule {
  return [
    '-o',
    device,
    '-m',
    'cgroup',
    '!',
    '--cgroup',
    CLASSID,
    '-j',
    'MASQUERADE',
  ];
}

/**
 The chains one build of IVPN's script leaves behind, in every table the repair reads.

 @param build - what that build was given

 @returns each chain's rules, keyed as `<table>/<chain>`

 @example
 ```ts
 chainsOfBuild({ build: { device: 'wlan0', blocked: false, ipv4Blocked: false, }, },);
 ```
 */
export function chainsOfBuild({ build, }: Readonly<{ build: ClientBuild }>): Readonly<
  Record<string, Rule[]>
  > {
  /**
   The group's drop rule, which both families write.
   */
  const drop = IVPN_RULES.groupDrop;
  /**
   The drop rule the IPv6 chains hold, when that build was given the block argument.
   */
  const blocked = build.blocked ? [drop,] : [];
  /**
   The drop rule the IPv4 chains hold, which is the only proof of that build's intent.
   */
  const ipv4 = build.ipv4Blocked ? [drop,] : [];
  return {
    'filter/IVPN_ST_OUTPUT': [
      IVPN_RULES.loopbackOutput,
      ...blocked,
      IVPN_RULES.dnsUdp,
      IVPN_RULES.dnsTcp,
      IVPN_RULES.outsideAccept,
    ],
    'filter/IVPN_ST_INPUT': [
      IVPN_RULES.loopbackInput,
      ...blocked,
      IVPN_RULES.markAccept,
      IVPN_RULES.outsideAccept,
    ],
    'nat/IVPN_ST_POSTROUTING': [
      masqueradeRule({ device: build.device, },),
    ],
    'mangle/IVPN_ST_POSTROUTING': [],
    'mangle/IVPN_ST_OUTPUT': [],
    'mangle/IVPN_ST_PREROUTING': [],
    'ipv4/IVPN_ST_OUTPUT': [
      IVPN_RULES.loopbackOutput,
      ...ipv4,
      IVPN_RULES.dnsUdp,
      IVPN_RULES.dnsTcp,
      IVPN_RULES.outsideAccept,
    ],
    'ipv4/IVPN_ST_INPUT': [
      IVPN_RULES.loopbackInput,
      ...ipv4,
      IVPN_RULES.markAccept,
      IVPN_RULES.outsideAccept,
    ],
  };
}
