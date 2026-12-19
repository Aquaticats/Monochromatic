// The control that proves the repair's rule texts are ones the kernel takes, and that its edits hold when the
// client rebuilds between two of them.
//
// It runs inside a container of its own with no part of this machine's network (`--network=none`) and only
// the capability a network namespace of its own needs. Everything it asserts comes from the real `ip6tables`
// of that namespace: the chains it writes are the kernel's, and the rule texts are the ones `splittun.sh`
// writes, so a text the kernel refuses ends the control with the kernel's own refusal.
//
// Every control prints one line. The first two are the red and the green of the same fault: a pass that only
// reports leaves a rule naming an interface that does not exist, and a pass that repairs names the interface
// the machine's IPv6 default route uses.
//
// It is named like the integration tests the repository runs by hand rather than by the suite, because it can
// only run inside a container of its own: `pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:control.real-ip6tables`
// builds that container, and no `pants --no-pantsd export-codegen //package/firewall/ivpn-ipv6-rule-repair:test` finds this file.

import { spawn, } from 'node:child_process';
import { readdir, } from 'node:fs/promises';

import {
  chainsOf,
  hasInterface,
  type Machine,
  type Rule,
  runPass,
  runProgram,
} from '../dist/final/node/index.mjs';

/**
 IVPN's cgroup classid in the decimal form `ip6tables -S` prints for `0x4956504e` (`splittun.sh:28`).
 */
export const CLASSID = '1230393422';

/**
 The filter chain names, so a control can assert the drop rule's position by name.
 */
export const OUTPUT = 'IVPN_ST_OUTPUT';
export const INPUT = 'IVPN_ST_INPUT';
export const POSTROUTING = 'IVPN_ST_POSTROUTING';

/**
 The prerouting chain of the mangle table, which the repair only requires to exist.
 */
const PREROUTING = 'IVPN_ST_PREROUTING';

/**
 The lock wait every command takes, as the program does.
 */
const LOCK_WAIT = '5';

/**
 The two programs that read and write one family's rules.
 */
const IP6TABLES = '/usr/sbin/ip6tables';
const IPTABLES = '/usr/sbin/iptables';

/**
 How long one command may take, which bounds a stuck `ip6tables` inside the namespace.
 */
export const CONTROL_DEADLINE_MILLISECONDS = 20_000;

/**
 What one build of IVPN's script was given, which decides the chains it writes.
 */
export type Build = Readonly<{
  device: string;
  blocked: boolean;
  ipv4Blocked: boolean;
}>;

/**
 One chain this control builds or reads.
 */
export type ChainUnderTest = Readonly<{
  binary: string;
  table: string;
  chain: string;
}>;

/**
 Every chain the repair reads, in both families.
 */
export const CHAINS: readonly ChainUnderTest[] = [
  {
    binary: IP6TABLES,
    table: 'filter',
    chain: OUTPUT,
  },
  {
    binary: IP6TABLES,
    table: 'filter',
    chain: INPUT,
  },
  {
    binary: IP6TABLES,
    table: 'nat',
    chain: POSTROUTING,
  },
  {
    binary: IP6TABLES,
    table: 'mangle',
    chain: POSTROUTING,
  },
  {
    binary: IP6TABLES,
    table: 'mangle',
    chain: OUTPUT,
  },
  {
    binary: IP6TABLES,
    table: 'mangle',
    chain: PREROUTING,
  },
  {
    binary: IPTABLES,
    table: 'filter',
    chain: OUTPUT,
  },
  {
    binary: IPTABLES,
    table: 'filter',
    chain: INPUT,
  },
];

/**
 Runs one action per item, in order and one at a time.
 A control must see the effect of one command before it starts the next, so this is deliberately sequential
 rather than concurrent.
 @param items - what to act on, in order
 @param act - what to do with each item
 @param index - the position to act on next
 @returns nothing, once every item has had its turn
 */
async function inOrder<T,>({
  items,
  act,
  index = 0,
}: Readonly<{
  items: readonly T[];
  act: (item: T,) => Promise<void>;
  index?: number;
}>): Promise<void> {
  const item = items[index];
  if (item === undefined) return;
  await act(item,);
  return inOrder({ items, act, index: index + 1, },);
}

/**
 Runs one program to its end, and answers its output whether or not it succeeded.
 This is a control harness, so the bridge is written once here rather than through `promisify`, which this
 repository's lints read as a void-returning callback.
 @param words - the program and its words
 @returns its standard output and standard error, together
 */
export async function runToEnd(words: readonly string[],): Promise<string> {
  const [program, ...rest] = words;
  if (program === undefined) throw new Error('a command was asked for with no program',);
  /**
   What the command printed, and whether it answered, in one object the handlers share.
   */
  const printed = {
    text: '',
  };
  /**
   Appends one chunk of the command's output.
   @param chunk - the bytes it wrote
   */
  function collect(chunk: Buffer,): void {
    printed.text += chunk.toString('utf8',);
  }
  /**
   The command's process.
   */
  const child = spawn(program, rest, {
    stdio: [
      'ignore',
      'pipe',
      'pipe',
    ],
  },);
  child.stdout
    .on('data', collect,);
  child.stderr
    .on('data', collect,);
  return await new Promise<string>(function settle(resolve,) {
    child.once('error', function unrun(error: Error,) {
      resolve(`${printed.text}${String(error,)}`,);
    },);
    child.once('close', function closed(status,) {
      resolve(status === 0 ? printed.text : `${printed.text}it exited with ${String(status,)}`,);
    },);
  },);
}

/**
 Runs one rule command and answers what the kernel said about it.

 @param binary - the family's program

 @param words - the words after the program

 @returns the command's output, which a command the kernel took leaves empty
 */
async function firewall({
  binary,
  words,
}: Readonly<{
  binary: string;
  words: readonly string[];
}>): Promise<string> {
  return runToEnd([
    binary,
    '-w',
    LOCK_WAIT,
    ...words,
  ],);
}

/**
 Deletes every chain this control builds, so each control starts from a machine that has none of them.
 */
export async function resetChains(): Promise<void> {
  await inOrder({
    items: CHAINS,
    act: async function resetOne(one,) {
      await inOrder({
        items: [
          '-F',
          '-X',
        ],
        act: async function resetWord(word,) {
          await firewall({
            binary: one.binary,
            words: [
              '-t',
              one.table,
              word,
              one.chain,
            ],
          },);
        },
      },);
    },
  },);
}

/**
 The rules one build of IVPN's script writes, table by table and chain by chain, top rule first.

 @param build - what that build was given

 @returns each chain's rules, with the table and family that hold them
 */
export function rulesOfBuild({ build, }: Readonly<{ build: Build }>): readonly Readonly<{
  binary: string;
  table: string;
  chain: string;
  rules: readonly Rule[];
}>[] {
  /**
   The group's drop rule, the loopback rules, the two DNS returns, the inverse-mode accept and the mark rule:
   every text `splittun.sh` writes, in the order its inserts leave them.
   */
  const drop: Rule = [
    '-m',
    'cgroup',
    '--cgroup',
    CLASSID,
    '-j',
    'DROP',
  ];
  const loopbackOut: Rule = [
    '-o',
    'lo',
    '-j',
    'ACCEPT',
  ];
  const loopbackIn: Rule = [
    '-i',
    'lo',
    '-j',
    'ACCEPT',
  ];
  const udp: Rule = [
    '-p',
    'udp',
    '-m',
    'udp',
    '--dport',
    '53',
    '-j',
    'RETURN',
  ];
  const tcp: Rule = [
    '-p',
    'tcp',
    '-m',
    'tcp',
    '--dport',
    '53',
    '-j',
    'RETURN',
  ];
  const outside: Rule = [
    '-m',
    'cgroup',
    '!',
    '--cgroup',
    CLASSID,
    '-j',
    'ACCEPT',
  ];
  const mark: Rule = [
    '-m',
    'mark',
    '--mark',
    '0xca6c',
    '-j',
    'ACCEPT',
  ];
  const blocked6 = build.blocked ? [drop,] : [];
  const blocked4 = build.ipv4Blocked ? [drop,] : [];
  function filtered(binary: string, blocked: readonly Rule[],) {
    return [
      {
        binary,
        table: 'filter',
        chain: OUTPUT,
        rules: [
          loopbackOut,
          ...blocked,
          udp,
          tcp,
          outside,
        ],
      },
      {
        binary,
        table: 'filter',
        chain: INPUT,
        rules: [
          loopbackIn,
          ...blocked,
          mark,
          outside,
        ],
      },
    ];
  }
  return [
    ...filtered(IPTABLES, blocked4,),
    ...filtered(IP6TABLES, blocked6,),
    {
      binary: IP6TABLES,
      table: 'nat',
      chain: POSTROUTING,
      rules: [[
        '-o',
        build.device,
        '-m',
        'cgroup',
        '!',
        '--cgroup',
        CLASSID,
        '-j',
        'MASQUERADE',
      ],],
    },
    {
      binary: IP6TABLES,
      table: 'mangle',
      chain: POSTROUTING,
      rules: [],
    },
    {
      binary: IP6TABLES,
      table: 'mangle',
      chain: OUTPUT,
      rules: [],
    },
    {
      binary: IP6TABLES,
      table: 'mangle',
      chain: PREROUTING,
      rules: [],
    },
  ].map(function withChains(one,) {
    return {
      binary: one.binary,
      table: one.table,
      chain: one.chain,
      rules: one.rules as readonly Rule[],
    };
  },);
}

/**
 Writes the chains one build of IVPN's script leaves, with the kernel's own programs and no stand-in.

 @param build - what that build was given

 @throws when the kernel refuses a chain's creation or one of its rules, naming that rule
 */
export async function writeBuild({ build, }: Readonly<{ build: Build }>): Promise<void> {
  await resetChains();
  await inOrder({
    items: rulesOfBuild({ build, },),
    act: async function writeOne(one,) {
      const created = await firewall({
        binary: one.binary,
        words: [
          '-t',
          one.table,
          '-N',
          one.chain,
        ],
      },);
      if (created.trim() !== '') {
        throw new Error(`creating ${one.chain} in ${one.table}: ${created.trim()}`,);
      }
      await inOrder({
        items: one.rules,
        act: async function writeRule(rule,) {
          const answer = await firewall({
            binary: one.binary,
            words: [
              '-t',
              one.table,
              '-A',
              one.chain,
              ...rule,
            ],
          },);
          if (answer.trim() !== '') {
            throw new Error(`${one.chain} refused "${rule.join(' ',)}": ${answer.trim()}`,);
          }
        },
      },);
    },
  },);
}

/**
 The IPv6 nat chain's rules, which hold the one masquerade rule the repair rewrites.

 @returns the chain's rules, in order
 */
export function natRules(): Promise<readonly string[]> {
  return chainRules({
    table: 'nat',
    chain: POSTROUTING,
  },);
}

/**
 The IPv6 output chain's rules.

 @returns the chain's rules, in order
 */
export function outputRules(): Promise<readonly string[]> {
  return chainRules({
    table: 'filter',
    chain: OUTPUT,
  },);
}

/**
 The IPv6 input chain's rules.

 @returns the chain's rules, in order
 */
export function inputRules(): Promise<readonly string[]> {
  return chainRules({
    table: 'filter',
    chain: INPUT,
  },);
}

/**
 Reads one chain of this namespace as a whole-table listing prints it.

 @param table - the table the chain is in

 @param chain - the chain's name

 @returns its rules, in order, as one text each
 */
export async function chainRules({
  table,
  chain,
}: Readonly<{
  table: string;
  chain: string;
}>): Promise<readonly string[]> {
  const listing = await firewall({
    binary: IP6TABLES,
    words: [
      '-t',
      table,
      '-S',
    ],
  },);
  const found = chainsOf({ text: listing, },).find(function isNamed(one,) {
    return one.name === chain;
  },);
  return (found?.rules ?? []).map(function asText(rule,) {
    return rule.join(' ',);
  },);
}

/**
 A rebuild a control stages: the command it waits for, and the chains the client writes instead.
 */
export type Injection = Readonly<{
  needle: string;
  build: Build;
}>;

/**
 Builds the machine the repair runs against: the real programs of this namespace, the namespace's interfaces,
 and a hook that rebuilds the client's chains just before one command.

 @param injections - the rebuilds to stage

 @param lines - where the repair's journal lines go

 @returns the machine
 */
function machineWith({
  injections,
  lines,
}: Readonly<{
  injections: readonly Injection[];
  lines: string[];
}>): Machine {
  const fired = new Set<string>();
  return {
    run: async function run(words,) {
      const line = words.join(' ',);
      await inOrder({
        items: injections,
        act: async function inject(one,) {
          if (fired.has(one.needle,) || (!line.includes(one.needle,))) return;
          fired.add(one.needle,);
          await writeBuild({ build: one.build, },);
        },
      },);
      return runProgram({
        words,
        signal: AbortSignal.timeout(CONTROL_DEADLINE_MILLISECONDS,),
      },);
    },
    interfaces: async function interfaces() {
      return readdir('/sys/class/net',);
    },
    write: function write(line,) {
      lines.push(line,);
    },
  };
}

/**
 Runs one pass of the repair against this namespace.

 @param options - the rebuilds to stage, and whether the pass may only report

 @returns the lines the pass wrote
 */
export async function repair({
  injections = [],
  checkOnly = false,
}: Readonly<{
  injections?: readonly Injection[];
  checkOnly?: boolean;
}> = {},): Promise<string[]> {
  const lines: string[] = [];
  await runPass({
    machine: machineWith({
      injections,
      lines,
    },),
    checkOnly,
  },);
  return lines;
}

/**
 The lines one pass wrote at one level, without the tag.

 @param lines - the lines the pass wrote

 @param level - the level to keep

 @returns the sentences at that level
 */
export function atLevel({
  lines,
  level,
}: Readonly<{
  lines: readonly string[];
  level: string;
}>): readonly string[] {
  return lines.filter(function isLevel(line,) {
    return line.includes(`] ${level}: `,);
  },);
}

/**
 Whether one chain is a single masquerade rule naming one interface.

 @param rules - the chain's rules, as the kernel printed them

 @param device - the interface the rule should name

 @returns whether the chain holds exactly that one rule
 */
export function masqueradeNames({
  rules,
  device,
}: Readonly<{
  rules: readonly string[];
  device: string;
}>): boolean {
  return (rules.length === 1) && (rules[0]?.startsWith(`-o ${device} `,) === true);
}

/**
 Says whether one control held, and fails the process when it did not.

 @param name - the control's name

 @param held - whether what it asserted is true

 @param detail - what it saw, for a reader of a failure
 */
export function report({
  name,
  held,
  detail,
}: Readonly<{
  name: string;
  held: boolean;
  detail: string;
}>): void {
  process.stdout.write(`${held ? 'PASS' : 'FAIL'} ${name}${held ? '' : `: ${detail}`}\n`,);
  if (!held) process.exitCode = 1;
}

/**
 The interface this control's namespace has, which its IPv6 default route names.
 */
const WIRELESS = 'wlan0';

/**
 The build whose rule names a value the block argument takes, which no interface folder holds.
 */
const OPEN: Build = {
  device: '1',
  blocked: false,
  ipv4Blocked: true,
};

/**
 The group's drop rule, as this build's classid words it and as a listing prints it.
 */
const DROP = `-m cgroup --cgroup ${CLASSID} -j DROP`;

/**
 Sets the namespace up: the wireless interface the default route uses, and the IPv6 route itself.
 */
async function setUpNetwork(): Promise<void> {
  await inOrder({
    items: [
      [
        'link',
        'add',
        WIRELESS,
        'type',
        'dummy',
      ],
      [
        'link',
        'set',
        WIRELESS,
        'up',
      ],
      [
        '-6',
        'addr',
        'add',
        'fd00::1/64',
        'dev',
        WIRELESS,
      ],
      [
        '-6',
        'route',
        'add',
        'default',
        'dev',
        WIRELESS,
      ],
    ],
    act: async function set(words,) {
      await runToEnd([
        '/usr/sbin/ip',
        ...words,
      ],);
    },
  },);
}

/**
 Runs the red and the green of the fault the repair stands in front of: a wrong interface left in place by a
 pass that only reports, and repaired by a pass that acts.
 */
async function theSameFault(): Promise<void> {
  await writeBuild({ build: OPEN, },);
  const reported = await repair({ checkOnly: true, },);
  const stillWrong = await natRules();
  report({
    name: 'RED: a pass that only reports leaves the rule naming 1 where the kernel took it',
    held: masqueradeNames({
      rules: stillWrong,
      device: '1',
    },) && (atLevel({
      lines: reported,
      level: 'info',
    },).length === 1),
    detail: `nat: ${stillWrong.join(' | ')}; lines: ${reported.join(' | ')}`,
  },);

  await writeBuild({ build: OPEN, },);
  const repaired = await repair();
  const nat = await natRules();
  const output = await outputRules();
  const input = await inputRules();
  report({
    name: 'GREEN: the repair names the interface the IPv6 default route uses, and the kernel took the rule',
    held: masqueradeNames({
      rules: nat,
      device: WIRELESS,
    },) && (atLevel({
      lines: repaired,
      level: 'info',
    },).length === 1),
    detail: `nat: ${nat.join(' | ')}; lines: ${repaired.join(' | ')}`,
  },);
  report({
    name: 'GREEN: the drop rule is added where the IPv4 chains hold it, at the position the script writes it',
    held: (output[1] === DROP) && (input[1] === DROP),
    detail: `output: ${output.join(' | ')}; input: ${input.join(' | ')}`,
  },);
}

/**
 Runs the controls about the other wrong name, and about chains that are already right.
 */
async function otherNamesAndRightChains(): Promise<void> {
  await writeBuild({
    build: {
      device: '0',
      blocked: false,
      ipv4Blocked: false,
    },
  },);
  await repair();
  const natZero = await natRules();
  const outputZero = await outputRules();
  report({
    name: 'GREEN: a rule naming 0, the other value the block argument takes, is repaired too, and no drop rule is added where IPv4 lacks it',
    held: masqueradeNames({
      rules: natZero,
      device: WIRELESS,
    },) && (!outputZero.includes(DROP,)),
    detail: `nat: ${natZero.join(' | ')}; output: ${outputZero.join(' | ')}`,
  },);

  await writeBuild({
    build: {
      device: WIRELESS,
      blocked: false,
      ipv4Blocked: true,
    },
  },);
  const untouched = await repair();
  const natRight = await natRules();
  const outputRight = await outputRules();
  report({
    name: 'GREEN: chains naming an interface of this machine are left exactly as the client wrote them',
    held: masqueradeNames({
      rules: natRight,
      device: WIRELESS,
    },) && (!outputRight.includes(DROP,))
      && (atLevel({
        lines: untouched,
        level: 'info',
      },).length === 0)
      && (atLevel({
        lines: untouched,
        level: 'warn',
      },).length === 0),
    detail: `nat: ${natRight.join(' | ')}; lines: ${untouched.join(' | ')}`,
  },);
}

/**
 Runs the controls about a machine with no IPv6 route, and about a chain another writer has touched.
 */
async function noRouteAndStrangers(): Promise<void> {
  await writeBuild({ build: OPEN, },);
  const route = [
    '/usr/sbin/ip',
    '-6',
    'route',
  ];
  await runToEnd([
    ...route,
    'del',
    'default',
  ],);
  const withoutRoute = await repair();
  const natNoRoute = await natRules();
  report({
    name: 'GREEN: with no IPv6 default route the chains are left alone, because no interface is the right one to name',
    held: masqueradeNames({
      rules: natNoRoute,
      device: '1',
    },) && (atLevel({
      lines: withoutRoute,
      level: 'info',
    },).length === 0),
    detail: `nat: ${natNoRoute.join(' | ')}; lines: ${withoutRoute.join(' | ')}`,
  },);
  await runToEnd([
    ...route,
    'add',
    'default',
    'dev',
    WIRELESS,
  ],);

  await writeBuild({ build: OPEN, },);
  await runToEnd([
    '/usr/sbin/ip6tables',
    '-w',
    '5',
    '-t',
    'filter',
    '-A',
    OUTPUT,
    '-p',
    'tcp',
    '--dport',
    '22',
    '-j',
    'ACCEPT',
  ],);
  const refused = await repair();
  const natRefused = await natRules();
  const refusal = atLevel({
    lines: refused,
    level: 'warn',
  },);
  report({
    name: 'GREEN: a chain holding a rule IVPN never writes is refused by name, and nothing is edited',
    held: (refusal.length === 1)
      && (refusal[0]?.includes(OUTPUT,) === true)
      && (refusal[0]?.includes('--dport 22',))
      && masqueradeNames({
        rules: natRefused,
        device: '1',
      },),
    detail: `refusal: ${refusal.join(' | ')}; nat: ${natRefused.join(' | ')}`,
  },);
}

/**
 Runs the controls that stage a client rebuild between two of the repair's own steps.
 */
async function rebuildsBetweenSteps(): Promise<void> {
  await writeBuild({ build: OPEN, },);
  const replaced = await repair({
    injections: [
      {
        needle: ' -R ',
        build: {
          device: WIRELESS,
          blocked: true,
          ipv4Blocked: true,
        },
      },
    ],
  },);
  const natRebuilt = await natRules();
  const outputRebuilt = await outputRules();
  report({
    name: 'GREEN: a client rebuild between the read and the replace leaves one masquerade rule and one drop rule, never two and never none',
    held: masqueradeNames({
      rules: natRebuilt,
      device: WIRELESS,
    },) && (outputRebuilt.filter(function isDrop(rule,) {
      return rule === DROP;
    },).length === 1),
    detail: `nat: ${natRebuilt.join(' | ')}; output: ${outputRebuilt.join(' | ')}; lines: ${replaced.join(' | ')}`,
  },);

  await writeBuild({ build: OPEN, },);
  const doubled = await repair({
    injections: [
      {
        needle: ` -I ${OUTPUT} `,
        build: {
          device: WIRELESS,
          blocked: true,
          ipv4Blocked: true,
        },
      },
    ],
  },);
  const outputDoubled = await outputRules();
  const inputDoubled = await inputRules();
  report({
    name: 'GREEN: a client rebuild between the guard read and the insert leaves one drop rule per chain, because the next round removes the copy this repair added',
    held: (outputDoubled.filter(function isDrop(rule,) {
      return rule === DROP;
    },).length === 1) && (inputDoubled.filter(function isDrop(rule,) {
      return rule === DROP;
    },).length === 1),
    detail: `output: ${outputDoubled.join(' | ')}; input: ${inputDoubled.join(' | ')}; lines: ${doubled.join(' | ')}`,
  },);
}

/**
 Runs the controls about a second pass over the same chains, and about the built program the unit runs.
 */
async function twiceAndTheEntryPoint(): Promise<void> {
  const before = [
    ...await natRules(),
    ...await outputRules(),
  ];
  const second = await repair();
  const after = [
    ...await natRules(),
    ...await outputRules(),
  ];
  report({
    name: 'GREEN: the second pass over repaired chains changes nothing and says nothing above debug',
    held: (before.join('|',) === after.join('|',))
      && (atLevel({
        lines: second,
        level: 'info',
      },).length === 0),
    detail: `before: ${before.join(' | ')}; after: ${after.join(' | ')}`,
  },);

  await writeBuild({ build: OPEN, },);
  const fromTheEntryPoint = await runToEnd([
    process.execPath,
    '/package/dist/final/node/repair.mjs',
  ],);
  const natEntry = await natRules();
  report({
    name: 'GREEN: the built program the unit runs repairs the chains by itself and writes one line',
    held: masqueradeNames({
      rules: natEntry,
      device: WIRELESS,
    },) && fromTheEntryPoint.includes('[ivpn-ipv6-rule-repair] info: repaired:',),
    detail: `nat: ${natEntry.join(' | ')}; output: ${fromTheEntryPoint.trim()}`,
  },);
}

/**
 Runs every control, in order.

 @returns the process's status: 0 when every control held, 1 otherwise
 */
async function main(): Promise<number> {
  await setUpNetwork();
  const devices = await readdir('/sys/class/net',);
  report({
    name: 'the namespace has the wireless interface and no interface named 1 or 0',
    held: hasInterface({
      interfaces: devices,
      name: WIRELESS,
    },) && (!hasInterface({
      interfaces: devices,
      name: '1',
    },)),
    detail: `interfaces: ${devices.join(' ',)}`,
  },);
  await theSameFault();
  await otherNamesAndRightChains();
  await noRouteAndStrangers();
  await rebuildsBetweenSteps();
  await twiceAndTheEntryPoint();
  const nat = await natRules();
  const output = await outputRules();
  process.stdout.write(`the repaired chains, as the kernel printed them:\n  ${nat.join('\n  ',)}\n  ${output.join('\n  ',)}\n`,);
  return process.exitCode === 1 ? 1 : 0;
}

process.exitCode = await main();
