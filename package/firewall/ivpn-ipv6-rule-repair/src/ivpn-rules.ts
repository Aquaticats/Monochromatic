// The rules IVPN's split-tunnel script writes, as words this program can compare against and pass back to
// `ip6tables`. Every rule cites the line of `daemon/References/Linux/etc/splittun.sh` (tag `v3.15.15`) that
// writes it; the package README turns those lines into the shapes `chain-shapes.ts` reads chains against.

import {
  CGROUP_FLAG,
  CGROUP_MATCH,
  DNS_PORT,
  INVERSE_TOKEN,
  LOOPBACK_DEVICE,
  MARK_FLAG,
  MATCH_WORD,
  OUT_INTERFACE_FLAG,
  SPLITTUN_MARK,
  TARGET_ACCEPT,
  TARGET_DROP,
  TARGET_MASQUERADE,
  TARGET_RETURN,
} from './limit.ts';
import type { Rule, } from './found.ts';

/**
 The rule that rewrites the source address of the group's packets to the named interface's address
 (`splittun.sh:212`).

 @param device - the interface the rule names

 @param classid - the classid the chains name

 @returns the rule's words

 @example
 ```ts
 ruleMasquerade({ device: 'wlan0', classid: '1230393422', },);
 ```
 */
export function ruleMasquerade({
  device,
  classid,
}: Readonly<{
  device: string;
  classid: string;
}>): Rule {
  return [
    OUT_INTERFACE_FLAG,
    device,
    MATCH_WORD,
    CGROUP_MATCH,
    INVERSE_TOKEN,
    CGROUP_FLAG,
    classid,
    '-j',
    TARGET_MASQUERADE,
  ];
}

/**
 The rule that drops the packets of the VPN-only group (`splittun.sh:242-243`), which the client also writes
 as the interface-absent branch of both filter chains (`splittun.sh:228-229`).

 @param classid - the classid the chains name

 @returns the rule's words

 @example
 ```ts
 ruleGroupDrop({ classid: '1230393422', },);
 ```
 */
export function ruleGroupDrop({ classid, }: Readonly<{ classid: string }>): Rule {
  return [
    MATCH_WORD,
    CGROUP_MATCH,
    CGROUP_FLAG,
    classid,
    '-j',
    TARGET_DROP,
  ];
}

/**
 The rule that lets every packet outside the group through, which inverse mode writes in both filter chains
 (`splittun.sh:222-223`).

 @param classid - the classid the chains name

 @returns the rule's words

 @example
 ```ts
 ruleOutsideAccept({ classid: '1230393422', },);
 ```
 */
export function ruleOutsideAccept({ classid, }: Readonly<{ classid: string }>): Rule {
  return [
    MATCH_WORD,
    CGROUP_MATCH,
    INVERSE_TOKEN,
    CGROUP_FLAG,
    classid,
    '-j',
    TARGET_ACCEPT,
  ];
}

/**
 The rule that ends a filter chain for a packet carrying the group's mark: `ACCEPT` while the client knew an
 interface, `DROP` while it did not (`splittun.sh:224`, `:230`).

 @param target - the target that rule ends with

 @returns the rule's words

 @example
 ```ts
 ruleMark({ target: 'ACCEPT', },);
 ```
 */
export function ruleMark({ target, }: Readonly<{ target: string }>): Rule {
  return [
    MATCH_WORD,
    'mark',
    MARK_FLAG,
    SPLITTUN_MARK,
    '-j',
    target,
  ];
}

/**
 The rule that keeps the group's loopback traffic out of every drop below it (`splittun.sh:248-249`).

 @param flag - `-o` for the output chain, `-i` for the input chain

 @returns the rule's words

 @example
 ```ts
 ruleLoopback({ flag: '-o', },);
 ```
 */
export function ruleLoopback({ flag, }: Readonly<{ flag: string }>): Rule {
  return [
    flag,
    LOOPBACK_DEVICE,
    '-j',
    TARGET_ACCEPT,
  ];
}

/**
 The DNS returns inverse mode inserts before the mark rule, so a lookup is not marked
 (`splittun.sh:236-237`), in the order those inserts leave them.
 */
export const RULES_DNS_RETURN: readonly Rule[] = [
  [
    '-p',
    'udp',
    MATCH_WORD,
    'udp',
    '--dport',
    DNS_PORT,
    '-j',
    TARGET_RETURN,
  ],
  [
    '-p',
    'tcp',
    MATCH_WORD,
    'tcp',
    '--dport',
    DNS_PORT,
    '-j',
    TARGET_RETURN,
  ],
];
