/**
 Writes the invented IVPN split-tunnel chains the recordings start from, in the
 recording container's own network namespace.

 It makes the invented `wg0` interface and IPv6 default route, then loads
 IVPN's six IPv6 chains and two IPv4 chains from `src/client-build-fixture.ts`.
 The nat rule names the missing interface `1`, the IPv6 filter chains lack the
 group's drop rule, and the IPv4 chains hold it, which is the broken state the
 repair recognises.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';

/**

 Programs the repair itself runs, the invented names and IVPN's constants; the container's real kernel programs reject a rule the kernel does not take.

 */
const SETUP = {
  ip: '/usr/sbin/ip',
  ip6tablesRestore: '/usr/sbin/ip6tables-restore',
  iptablesRestore: '/usr/sbin/iptables-restore',
  wantedInterface: 'wg0',
  missingInterface: '1',
  classid: '1230393422',
  mark: '0xca6c',
  lockWait: '5',
} as const;

/**

 The accept that ends every filter chain for packets outside the group.

 */
const OUTSIDE_ACCEPT = `-m cgroup ! --cgroup ${SETUP.classid} -j ACCEPT`;

/**

 The drop rule the IPv4 chains hold while the IPv6 chains lack it.

 */
const GROUP_DROP = `-m cgroup --cgroup ${SETUP.classid} -j DROP`;

/**

 The events module's close arguments for a child process.

 */
type CloseArguments = readonly unknown[];

/**

 The three IPv6 tables, each with its chain declarations and rules top rule first, in the format `ip6tables-restore` reads.

 */
const IPV6_RESTORE = [
  '*filter',
  ':IVPN_ST_OUTPUT - [0:0]',
  '-A IVPN_ST_OUTPUT -o lo -j ACCEPT',
  '-A IVPN_ST_OUTPUT -p udp -m udp --dport 53 -j RETURN',
  '-A IVPN_ST_OUTPUT -p tcp -m tcp --dport 53 -j RETURN',
  `-A IVPN_ST_OUTPUT ${OUTSIDE_ACCEPT}`,
  ':IVPN_ST_INPUT - [0:0]',
  '-A IVPN_ST_INPUT -i lo -j ACCEPT',
  `-A IVPN_ST_INPUT -m mark --mark ${SETUP.mark} -j ACCEPT`,
  `-A IVPN_ST_INPUT ${OUTSIDE_ACCEPT}`,
  'COMMIT',
  '*nat',
  ':IVPN_ST_POSTROUTING - [0:0]',
  `-A IVPN_ST_POSTROUTING -o ${SETUP.missingInterface} -m cgroup ! --cgroup ${SETUP.classid} -j MASQUERADE`,
  'COMMIT',
  '*mangle',
  ':IVPN_ST_POSTROUTING - [0:0]',
  ':IVPN_ST_OUTPUT - [0:0]',
  ':IVPN_ST_PREROUTING - [0:0]',
  'COMMIT',
  '',
].join('\n',);

/**

 The IPv4 filter table of the same build, whose two chains hold the group's drop rule.

 */
const IPV4_RESTORE = [
  '*filter',
  ':IVPN_ST_OUTPUT - [0:0]',
  '-A IVPN_ST_OUTPUT -o lo -j ACCEPT',
  `-A IVPN_ST_OUTPUT ${GROUP_DROP}`,
  '-A IVPN_ST_OUTPUT -p udp -m udp --dport 53 -j RETURN',
  '-A IVPN_ST_OUTPUT -p tcp -m tcp --dport 53 -j RETURN',
  `-A IVPN_ST_OUTPUT ${OUTSIDE_ACCEPT}`,
  ':IVPN_ST_INPUT - [0:0]',
  '-A IVPN_ST_INPUT -i lo -j ACCEPT',
  `-A IVPN_ST_INPUT ${GROUP_DROP}`,
  `-A IVPN_ST_INPUT -m mark --mark ${SETUP.mark} -j ACCEPT`,
  `-A IVPN_ST_INPUT ${OUTSIDE_ACCEPT}`,
  'COMMIT',
  '',
].join('\n',);

/**
 Runs one program and lets a refusal end the setup with its own message.

 @param program - program to run

 @param words - arguments after the program name
 */
async function run({
  program,
  words,
}: Readonly<{
  program: string;
  words: readonly string[];
}>): Promise<void> {
  /**
   The child running the program.
   */
  const child = spawn(
    program,
    words,
    {
      stdio: [
        'ignore',
        'inherit',
        'inherit',
      ],
    },
  );
  /**
   The close arguments the events module hands back.
   */
  const closed: CloseArguments = await once(
    child,
    'close',
  );
  /**
   The exit status, or null when a signal ended the child.
   */
  const status = closed.at(0,);
  if (status !== 0) throw new Error(`${program} exited with ${String(status,)}`,);
}

/**
 Loads one family's rules and lets a refusal end the setup with the kernel's
 message.

 @param program - restore program for that family

 @param text - restore input declaring the tables
 */
async function restore({
  program,
  text,
}: Readonly<{
  program: string;
  text: string;
}>): Promise<void> {
  /**
   The child running the restore program.
   */
  const child = spawn(
    program,
    [
      '-w',
      SETUP.lockWait,
    ],
    {
      stdio: [
        'pipe',
        'inherit',
        'inherit',
      ],
    },
  );
  /**
   The restore input pipe.
   */
  const input = child.stdin;
  if (input === null) throw new Error(`${program} has no input pipe`,);
  input.end(text,);
  /**
   The close arguments the events module hands back.
   */
  const closed: CloseArguments = await once(
    child,
    'close',
  );
  /**
   The exit status, or null when a signal ended the child.
   */
  const status = closed.at(0,);
  if (status !== 0) throw new Error(`${program} exited with ${String(status,)}`,);
}

await run({
  program: SETUP.ip,
  words: `link add ${SETUP.wantedInterface} type wireguard`.split(' ',),
},);
await run({
  program: SETUP.ip,
  words: `link set ${SETUP.wantedInterface} up`.split(' ',),
},);
await run({
  program: SETUP.ip,
  words: `-6 route add default dev ${SETUP.wantedInterface}`.split(' ',),
},);
await restore({
  program: SETUP.ip6tablesRestore,
  text: IPV6_RESTORE,
},);
await restore({
  program: SETUP.iptablesRestore,
  text: IPV4_RESTORE,
},);
