/**
 Verifies how `wg addconf` receives the reconstructed configuration:
 through the shell pipeline to `/dev/stdin`, with no private key in any argument,
 log, error message or environment, and with an actionable message when the
 system refuses to open the pipe.
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type { WireguardConfig, } from '../dist/final/node/config.mjs';
import {
  OPENSNITCH_CONFIG_ENVIRONMENT,
  OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT,
} from '../dist/final/node/opensnitch.mjs';
import { up, } from '../dist/final/node/tunnel.mjs';
import {
  FLOCK_STAND_IN_SOURCE,
  standInProgram,
} from './fixture.stand-in-programs.ts';

/**
 Interface name this file's fixtures use.
 */
const INTERFACE = 'wgpeerpipe';

/**
 Private key value the fixture config carries.
 It must never appear in an argument, a log, an error message or this test's output.
 */
const PRIVATE_KEY = 'private-key-must-stay-off-every-surface=';

/**
 Peer public key value the fixture config carries.
 */
const PEER_PUBLIC_KEY = 'peer-public-key-for-the-fixture=';

/**
 Reconstructed WireGuard config handed to `wg addconf` in the fixture.
 */
const WG_CONFIG = `[Interface]\nPrivateKey = ${PRIVATE_KEY}\n\n[Peer]\nPublicKey = ${PEER_PUBLIC_KEY}\nAllowedIPs = 10.0.0.0/8\n`;

/**
 Stand-in `ip`, answering the link and rule queries `up` makes around `wg addconf`.
 */
const STAND_IN_IP = `#!${process.execPath}
import { existsSync, rmSync, writeFileSync } from 'node:fs';
const words = process.argv.slice(2);
const state = process.env.WG_TEST_LINK_STATE;
if (words.includes('-json') && words.includes('rule'))
  process.stdout.write('[]');
if (words[0] === 'link' && words[1] === 'show')
  process.exit(existsSync(state) ? 0 : 1);
if (words[0] === 'link' && words[1] === 'add') {
  writeFileSync(state, '');
  process.exit(0);
}
if (words[0] === 'link' && words[1] === 'delete') {
  rmSync(state, { force: true });
  process.exit(0);
}
process.exit(0);
`;

/**
 Stand-in `nft`, listing no tables so the traffic-block check sees none.
 */
const STAND_IN_NFT = `#!${process.execPath}
const words = process.argv.slice(2);
if (words.includes('--json') || words.includes('-j')) {
  process.stdout.write(JSON.stringify({ nftables: [], }));
  process.exit(0);
}
process.exit(0);
`;

/**
 Stand-in for a command that succeeds.
 */
const SUCCEEDING_PROGRAM = `#!${process.execPath}\nprocess.exit(0,);\n`;

/**
 Builds the stand-in `wg` that records how `addconf` was invoked.

 @param mode - Whether `addconf` succeeds or reports the permission refusal.

 @param recordFile - File the stand-in writes its observations to.

 @returns Source of the stand-in.

 @example
 ```ts
 standInWg({ mode: 'succeed', recordFile: '/scratch/record.json' });
 ```
 */
function standInWg(
  {
    mode,
    recordFile,
  }: {
    readonly mode: 'succeed' | 'refuse';
    readonly recordFile: string;
  },
): string {
  return `#!${process.execPath}
import { fstatSync, readFileSync, writeFileSync } from 'node:fs';
const words = process.argv.slice(2);
if (words[0] === 'show' && words[2] === 'fwmark') {
  process.stdout.write('off\\n');
  process.exit(0);
}
if (words[0] === 'show' && words[2] === 'allowed-ips') {
  process.stdout.write('peer-key\\t0.0.0.0/0\\n');
  process.exit(0);
}
if (words[0] === 'addconf') {
  const key = ${JSON.stringify(PRIVATE_KEY,)};
  let isFifo = false;
  let isSocket = false;
  try {
    const stats = fstatSync(0);
    isFifo = stats.isFIFO();
    isSocket = stats.isSocket();
  }
  catch {
    // No standard-in descriptor to inspect.
  }
  let config = null;
  try {
    config = readFileSync(words[2], 'utf8');
  }
  catch {
    config = null;
  }
  let parentArgHasKey = false;
  try {
    const parent = readFileSync('/proc/' + String(process.ppid) + '/cmdline', 'utf8');
    parentArgHasKey = parent.includes(key);
  }
  catch {
    parentArgHasKey = false;
  }
  writeFileSync(${JSON.stringify(recordFile)}, JSON.stringify({
    args: words,
    keyInArgs: words.some((word) => word.includes(key)),
    parentArgHasKey,
    isFifo,
    isSocket,
    configMatches: config === ${JSON.stringify(WG_CONFIG)},
  }));
  if (${JSON.stringify(mode)} === 'refuse') {
    process.stderr.write('fopen: Permission denied\\n');
    process.exit(1);
  }
  process.exit(0);
}
process.exit(0);
`;
}

/**
 Builds the stand-in `sh` that reports a missing `wg` through the same shape a shell
 reports an executable it could not find.

 @returns Source of the stand-in.

 @example
 ```ts
 standInMissingWgShell();
 ```
 */
function standInMissingWgShell(): string {
  return `#!${process.execPath}
process.stderr.write('sh: 1: wg: not found\\n');
process.exit(127);
`;
}

/**
 Builds the fixture config passed to `up`.

 @returns The config.

 @example
 ```ts
 configOf();
 ```
 */
function configOf(): WireguardConfig {
  return {
    interfaceName: INTERFACE,
    addresses: [],
    dns: [],
    dnsSearch: [],
    table: 'off',
    endpointPorts: [],
    allowedFromFiles: [],
    preUp: [],
    postUp: [],
    preDown: [],
    postDown: [],
    wgConfig: WG_CONFIG,
  };
}

/**
 What the stand-ins recorded for one run.
 */
type RunRecord = {
  readonly args: readonly string[];
  readonly keyInArgs: boolean;
  readonly parentArgHasKey: boolean;
  readonly isFifo: boolean;
  readonly isSocket: boolean;
  readonly configMatches: boolean;
};

/**
 Runs `up` with stand-ins and answers what the stand-in programs observed and what `up` threw.

 @param options - Fixture mode and whether to capture the process output.

 @returns The stand-ins' records, the thrown error and the captured output.

 @example
 ```ts
 await runUp({ mode: 'succeed' });
 ```
 */
async function runUp(
  {
    mode,
    shMode = 'run',
  }: {
    readonly mode: 'succeed' | 'refuse';
    readonly shMode?: 'run' | 'missing-wg';
  },
): Promise<{
  readonly record: RunRecord;
  readonly thrown: Error | undefined;
  readonly printed: string;
}> {
  /**
   Scratch directory of this case.
   */
  const scratch = await mkdtemp(join(scratchRoot(), 'wg-quicker-peer-config-',),);
  /**
   Stand-in programs directory.
   */
  const bin = join(scratch, 'bin',);
  /**
   File the stand-in `ip` keeps the link state in.
   */
  const linkState = join(scratch, 'link',);
  /**
   File the stand-in `wg` records its observations in.
   */
  const wgRecordFile = join(scratch, 'wg-record.json',);
  await mkdir(bin,);
  await mkdir(join(scratch, 'run',),);
  /**
   Stand-ins every case uses.
   */
  const programs: [string, string][] = [
    ['flock', standInProgram({ source: FLOCK_STAND_IN_SOURCE, },),],
    ['ip', STAND_IN_IP,],
    ['nft', STAND_IN_NFT,],
    ['wg', standInWg({ mode: mode === 'refuse' ? 'refuse' : 'succeed', recordFile: wgRecordFile, },),],
    ['resolvectl', SUCCEEDING_PROGRAM,],
    ['sysctl', SUCCEEDING_PROGRAM,],
    ['systemd-cat', SUCCEEDING_PROGRAM,],
    ['busctl', SUCCEEDING_PROGRAM,],
  ];
  if (shMode === 'missing-wg')
    programs.push(['sh', standInMissingWgShell(),],);
  await Promise.all(
    programs.map(async function writeOne([name, text,],): Promise<void> {
      const path = join(bin, name,);
      await writeFile(path, text,);
      await chmod(path, 0o700,);
    },),
  );
  /**
   The settings this case had before it started.
   */
  const previous = {
    PATH: process.env.PATH,
    WG_QUICKER_RUNTIME_DIRECTORY: process.env.WG_QUICKER_RUNTIME_DIRECTORY,
    [OPENSNITCH_CONFIG_ENVIRONMENT]: process.env[OPENSNITCH_CONFIG_ENVIRONMENT],
    [OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT]: process.env[OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT],
    WG_TEST_LINK_STATE: process.env.WG_TEST_LINK_STATE,
  };
  process.env.PATH = `${bin}${delimiter}${process.env.PATH ?? '/usr/bin:/bin'}`;
  process.env.WG_QUICKER_RUNTIME_DIRECTORY = join(scratch, 'run',);
  process.env[OPENSNITCH_CONFIG_ENVIRONMENT] = join(scratch, 'no-system-fw.json',);
  process.env[OPENSNITCH_DAEMON_CONFIG_ENVIRONMENT] = join(scratch, 'no-daemon.json',);
  process.env.WG_TEST_LINK_STATE = linkState;
  /**
   Output written while `up` runs, captured rather than shown so a key that leaked into it cannot reach the test output.
   */
  const printedChunks: string[] = [];
  const originalStdoutWrite = process.stdout.write.bind(process.stdout,);
  const originalStderrWrite = process.stderr.write.bind(process.stderr,);
  const capture = function capture(chunk: string | Uint8Array,): boolean {
    printedChunks.push(String(chunk,),);
    return true;
  };
  process.stdout.write = capture as typeof process.stdout.write;
  process.stderr.write = capture as typeof process.stderr.write;
  await using restore = {
    async [Symbol.asyncDispose](): Promise<void> {
      process.stdout.write = originalStdoutWrite;
      process.stderr.write = originalStderrWrite;
      for (const [name, value,] of Object.entries(previous,)) {
        if (value === undefined)
          Reflect.deleteProperty(process.env, name,);
        else
          process.env[name] = value;
      }
      await rm(scratch, { force: true, recursive: true, },);
    },
  };
  /**
   What `up` threw, when it threw.
   */
  const thrown = { error: undefined as Error | undefined, };
  try {
    await up({ config: configOf(), },);
  }
  catch (error: unknown) {
    thrown.error = Error.isError(error,) ? error : new Error(String(error,),);
  }
  /**
   What the stand-in shell and `wg` recorded.
   */
  const empty = {
    args: [],
    keyInArgs: false,
    parentArgHasKey: false,
    isFifo: false,
    isSocket: false,
    configMatches: false,
  };
  let record: RunRecord = empty;
  try {
    record = JSON.parse(await readFile(wgRecordFile, 'utf8',),) as RunRecord;
  }
  catch {
    record = empty;
  }
  return {
    record,
    thrown: thrown.error,
    printed: printedChunks.join('',),
  };
}

await describe({
  name: INTERFACE,
  concurrency: 1,
  children: [
    it({
      name: 'hands wg addconf the configuration through /dev/stdin and the shell pipeline, with the private key in no argument, environment, log or written path',
      fn: async () => {
        const { record, printed, thrown, } = await runUp({ mode: 'succeed', },);
        expect(thrown?.message,).toBeUndefined();
        expect(record.args,).toEqual(['addconf', INTERFACE, '/dev/stdin',],);
        expect(record.keyInArgs,).toBe(false,);
        expect(record.parentArgHasKey,).toBe(false,);
        expect(record.isFifo,).toBe(true,);
        expect(record.isSocket,).toBe(false,);
        expect(record.configMatches,).toBe(true,);
        expect(printed.includes(PRIVATE_KEY,),).toBe(false,);
      },
    },),
    it({
      name: 'explains an AppArmor refusal of the pipe in words a person can act on, without the private key',
      fn: async () => {
        const { record, printed, thrown, } = await runUp({ mode: 'refuse', },);
        expect(record.keyInArgs,).toBe(false,);
        expect(record.parentArgHasKey,).toBe(false,);
        expect(thrown?.name,).toBe('PeerConfigReadError',);
        expect(thrown?.message,).toContain('fopen: Permission denied',);
        expect(thrown?.message,).toContain('/dev/stdin',);
        expect(thrown?.message,).toContain('AppArmor',);
        expect(thrown?.message,).toContain('/etc/apparmor.d/local/wg',);
        expect(thrown?.message,).toContain('apparmor_parser',);
        expect(thrown?.message,).toContain(`wg-quicker up ${INTERFACE}`,);
        expect(thrown?.message.includes(PRIVATE_KEY,),).toBe(false,);
        expect(printed.includes(PRIVATE_KEY,),).toBe(false,);
      },
    },),
    it({
      name: 'names wg and the package that provides it when the shell cannot find wg, instead of blaming the shell',
      fn: async () => {
        const { thrown, printed, } = await runUp({ mode: 'succeed', shMode: 'missing-wg', },);
        expect(thrown?.name,).toBe('CommandSpawnError',);
        expect(thrown?.message,).toContain('wg');
        expect(thrown?.message,).toContain('wireguard-tools');
        expect(thrown?.message.includes(PRIVATE_KEY,),).toBe(false,);
        expect(printed.includes(PRIVATE_KEY,),).toBe(false,);
      },
    },),
  ],
},);
