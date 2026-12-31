// Everything this program learns about the machine, and the one seam a test stands in for: four table
// listings, the interface names `/sys/class/net` holds, and the interface of the IPv6 default route.

import { spawn, } from 'node:child_process';
import { readdir, } from 'node:fs/promises';
import {
  ABSENT,
  chainsOf,
  type Chain,
  type Found,
  type Rule,
  valueAfter,
} from './found.ts';
import {
  FILTER_TABLE,
  INTERFACE_FOLDER,
  IP,
  IP6TABLES,
  IPTABLES,
  LOCK_WAIT_SECONDS,
  MANGLE_TABLE,
  MAX_OUTPUT_BYTES,
  NAT_TABLE,
  PROGRAM_NAME,
  ROUTE_DEVICE_WORD,
} from './limit.ts';

/**
 What running one command gave: its output, and why it did not answer when it did not.
 */
export type RunResult = Readonly<{
  ok: true;
  text: string;
}> | Readonly<{
  ok: false;
  text: string;
  why: string;
}>;

/**
 Everything one read of the machine holds, as the decision needs it.
 */
export type Snapshot = Readonly<{
  filter: readonly Chain[];
  nat: readonly Chain[];
  mangle: readonly Chain[];
  ipv4Filter: readonly Chain[];
  interfaces: readonly string[];
  defaultDevice: Found<string>;
  rules: readonly string[];
}>;

/**
 The machine this program stands on: the real commands, the real interface list and the journal. A test
 stands in for all three, so the code under test is the code the unit runs.
 */
export type Machine = Readonly<{
  run: (words: Rule) => Promise<RunResult>;
  interfaces: () => Promise<readonly string[]>;
  write: (line: string) => void;
}>;


/**
 Runs one command with no shell between the words, and answers what it printed.

 @param words - the program and its words

 @param signal - the pass's deadline

 @returns the output, and whether the command answered

 @throws when the words name no program at all

 @example
 ```ts
 await runProgram({ words: ['/usr/bin/true'], signal: AbortSignal.timeout(5_000,), },);
 ```
 */
export async function runProgram({
  words,
  signal,
}: Readonly<{
  words: Rule;
  signal: AbortSignal;
}>): Promise<RunResult> {
  /**
   The program and the words after it, as the command was spelled.
   */
  const [program, ...rest] = words;
  if (program === undefined) {
    throw new Error(`${PROGRAM_NAME}: a command was asked for with no program`,);
  }
  /**
   The command's process, with its output piped and its input unused.
   */
  const child = spawn(
    program,
    rest,
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   What the command printed, in one property so both streams and the close handler share it.
   */
  const printed = {
    text: '',
  };
  /**
   Appends one chunk of the command's output, up to the cap.
   
   @param chunk - the bytes the command wrote
   */
  function collect(chunk: Buffer,): void {
    if (printed.text
      .length
      >= MAX_OUTPUT_BYTES) return;
    printed.text += chunk.toString('utf8',);
  }
  /**
   Ends the child when the pass's deadline fires.
   */
  function abortChild(): void {
    child.kill();
  }
  signal.addEventListener(
    'abort',
    abortChild,
    { once: true, },
  );
  child.stdout
    .on(
    'data',
    collect,
    );
  child.stderr
    .on(
    'data',
    collect,
    );
  // a child process reports its end through events, and this bridge settles once, which AGENTS.md PP1 allows
  // at a callback-API boundary
  // oxlint-disable-next-line promise/avoid-new
  return await new Promise<RunResult>(function settle(resolve,) {
    child.once(
      'error',
      function unrun(error: Error,) {
        resolve({
          ok: false,
          text: printed.text,
          why: `it could not be started: ${String(error,)}`,
        },);
      },
    );
    child.once(
      'close',
      function closed(status,) {
        signal.removeEventListener(
          'abort',
          abortChild,
        );
        if (status === 0) {
          resolve({
            ok: true,
            text: printed.text,
          },);
          return;
        }
        resolve({
          ok: false,
          text: printed.text,
          why: status === null
            ? 'it was ended by a signal before it exited'
            : `it exited with ${String(status,)}`,
        },);
      },
    );
  },);
}

/**
 Reads one whole table's rules.

 @param binary - the program that reads that table's family

 @param table - the table's name

 @param machine - where the command goes

 @returns the table's chains

 @throws when the table cannot be read at all, naming the command and what it answered

 @example
 ```ts
 await readTable({ binary: IP6TABLES, table: FILTER_TABLE, machine: thisMachine({ signal, },), },);
 ```
 */
export async function readTable({
  binary,
  table,
  machine,
}: Readonly<{
  binary: string;
  table: string;
  machine: Machine;
}>): Promise<readonly Chain[]> {
  /**
   The listing command for one table.
   */
  const words: Rule = [
    binary,
    '-w',
    LOCK_WAIT_SECONDS,
    '-t',
    table,
    '-S',
  ];
  /**
   What it printed, or why it did not answer.
   */
  const result = await machine.run(words,);
  if (!result.ok) {
    throw new Error(
      `${PROGRAM_NAME}: \`${words.join(' ',)}\` did not answer (${result.why}): ${result.text
        .trim()}`,
    );
  }
  return chainsOf({ text: result.text, },);
}

/**
 Reads the interface of this machine's IPv6 default route, and nothing else about the route.

 @param machine - where the command goes

 @returns the interface name, or the absence when this machine has no IPv6 default route

 @throws when `ip` cannot read the route table

 @example
 ```ts
 await readDefaultDevice({ machine: thisMachine({ signal, },), },);
 ```
 */
export async function readDefaultDevice({ machine, }: Readonly<{ machine: Machine }>): Promise<
  Found<string>
  > {
  /**
   The command that reads this machine's IPv6 default route.
   */
  const words: Rule = [
    IP,
    '-6',
    'route',
    'show',
    'default',
  ];
  /**
   What it printed, or why it did not answer.
   */
  const result = await machine.run(words,);
  if (!result.ok) {
    throw new Error(
      `${PROGRAM_NAME}: \`${words.join(' ',)}\` did not answer (${result.why}): ${result.text
        .trim()}`,
    );
  }
  for (const line of result.text
    .split('\n',)) {
    /**
     The interface name of one default-route line, when it names one.
     */
    const device = valueAfter({
      words: line.split(' ',),
      flag: ROUTE_DEVICE_WORD,
    },);
    if (device.found) return device;
  }
  return ABSENT;
}

/**
 Reads this machine's IPv6 policy rule list.

 @param machine - where the command goes

 @returns the lines `ip -6 rule show` printed

 @throws when `ip` cannot read the rule table

 @example
 ```ts
 await readPolicyRules({ machine: thisMachine({ signal, },), },);
 ```
 */
export async function readPolicyRules({ machine, }: Readonly<{ machine: Machine }>): Promise<readonly string[]> {
  /**
   The command that reads this machine's IPv6 policy rules.
   */
  const words: Rule = `${IP} -6 rule show`.split(' ',);
  /**
   What it printed, or why it did not answer.
   */
  const result = await machine.run(words,);
  if (!result.ok) throw new Error(`${PROGRAM_NAME}: \`${words.join(' ',)}\` did not answer (${result.why}): ${result.text
    .trim()}`,);
  return result.text
    .split('\n',);
}

/**
 Reads everything one round decides from.

 @param machine - where the commands and the interface list go

 @returns one snapshot of the machine

 @throws when a table, the route or the rule list cannot be read

 @example
 ```ts
 await readSnapshot({ machine: thisMachine({ signal, },), },);
 ```
 */
export async function readSnapshot({ machine, }: Readonly<{ machine: Machine }>): Promise<
  Snapshot
  > {
  /**
   The four tables, the interface list, the default route and the rule list, read together.
   */
  const [filter, nat, mangle, ipv4Filter, interfaces, defaultDevice, rules] = await Promise.all([
    readTable({
      binary: IP6TABLES,
      table: FILTER_TABLE,
      machine,
    },),
    readTable({
      binary: IP6TABLES,
      table: NAT_TABLE,
      machine,
    },),
    readTable({
      binary: IP6TABLES,
      table: MANGLE_TABLE,
      machine,
    },),
    readTable({
      binary: IPTABLES,
      table: FILTER_TABLE,
      machine,
    },),
    machine.interfaces(),
    readDefaultDevice({ machine, },),
    readPolicyRules({ machine, },),
  ],);
  return {
    filter,
    nat,
    mangle,
    ipv4Filter,
    interfaces,
    defaultDevice,
    rules,
  };
}

/**
 The machine this program runs on: the real commands, the real interface list and the journal.

 @param signal - the pass's deadline

 @returns the machine

 @example
 ```ts
 thisMachine({ signal: AbortSignal.timeout(5_000,), },).interfaces();
 ```
 */
export function thisMachine({ signal, }: Readonly<{ signal: AbortSignal }>): Machine {
  return {
    run: function run(words,): Promise<RunResult> {
      return runProgram({
        words,
        signal,
      },);
    },
    interfaces: interfacesOfThisMachine,
    write: writeToStandardError,
  };
}

/**
 This machine's interface names, from the folder Linux keeps one per interface in.

 @returns the names `/sys/class/net` holds
 */
function interfacesOfThisMachine(): Promise<readonly string[]> {
  return readdir(INTERFACE_FOLDER,);
}

/**
 Writes one line to standard error, which the unit's journal keeps.

 @param line - the line, with its tag and level
 */
function writeToStandardError(line: string,): void {
  process.stderr
    .write(line,);
}
