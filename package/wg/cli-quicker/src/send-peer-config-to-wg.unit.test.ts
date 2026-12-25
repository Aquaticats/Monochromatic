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
import { join, } from 'node:path';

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
 What the stand-in shell finds on its search path.
 */
type ShellMode = 'run' | 'missing-wg' | 'missing-cat';

/**
 Builds the stand-in `sh` that records the hand-off and then runs the command it was given in the system's own shell,
 or reports a missing `wg` in the words a shell uses.

 @param mode - Whether the command finds both programs, no `wg` or no `cat`.

 @param shRecordFile - File the stand-in writes its observations to.

 @returns Source of the stand-in.

 @example
 ```ts
 standInSh({ mode: 'run', shRecordFile: '/scratch/sh-record.json' });
 ```
 */
function standInSh(
  {
    mode,
    shRecordFile,
  }: {
    readonly mode: ShellMode;
    readonly shRecordFile: string;
  },
): string {
  /**
   Where the system keeps `cat`, left out when the shell is to find none.
   */
  const systemFolders = mode === 'missing-cat' ? '' : ':/usr/bin:/bin';
  return `#!${process.execPath}
import { readFileSync, writeFileSync } from 'node:fs';
import { spawn } from 'node:child_process';
const args = process.argv.slice(2);
const input = readFileSync(0, 'utf8');
const key = ${JSON.stringify(PRIVATE_KEY,)};
writeFileSync(${JSON.stringify(shRecordFile,)}, JSON.stringify({
  args,
  argHasKey: args.some((word) => word.includes(key)),
  inputHasKey: input.includes(key),
}));
if (${JSON.stringify(mode,)} === 'missing-wg') {
  process.stderr.write('sh: 1: wg: not found\\n');
  process.exit(127);
}
const child = spawn('/bin/sh', args, {
  stdio: ['pipe', 'inherit', 'inherit'],
  env: { ...process.env, PATH: process.env.PATH + ${JSON.stringify(systemFolders,)} },
});
// A shell that finds no cat ends without reading.
child.stdin.on('error', () => {});
child.stdin.end(input);
child.on('close', (code) => process.exit(code ?? 1));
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
 What the stand-ins recorded for one run; `wg` records nothing when the shell does not reach it.
 */
type RunRecord = {
  readonly sh: {
    readonly args: readonly string[];
    readonly argHasKey: boolean;
    readonly inputHasKey: boolean;
  };
  readonly wg?: {
    readonly args: readonly string[];
    readonly keyInArgs: boolean;
    readonly parentArgHasKey: boolean;
    readonly isFifo: boolean;
    readonly isSocket: boolean;
    readonly configMatches: boolean;
  };
};

/**
 Runs `up` with the fixture config.

 @returns What it threw, when it threw.

 @example
 ```ts
 await errorOfUp();
 ```
 */
async function errorOfUp(): Promise<{ readonly thrown?: Error; }> {
  try {
    await up({ config: configOf(), },);
    return {};
  }
  catch (error: unknown) {
    return { thrown: Error.isError(error,) ? error : new Error(String(error,),), };
  }
}

/**
 Runs `up` with stand-ins and answers what the stand-in programs observed and what `up` threw.

 @param mode - Whether `wg addconf` succeeds or reports the pipe refusal.

 @param shMode - What the shell finds on its search path.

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
    readonly shMode?: ShellMode;
  },
): Promise<{
  readonly record: RunRecord;
  readonly thrown?: Error;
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
  /**
   File the stand-in `sh` records its observations in.
   */
  const shRecordFile = join(scratch, 'sh-record.json',);
  await mkdir(bin,);
  await mkdir(join(scratch, 'run',),);
  /**
   Stand-ins every case uses.
   */
  const programs: [string, string][] = [
    ['flock', standInProgram({ source: FLOCK_STAND_IN_SOURCE, },),],
    ['ip', STAND_IN_IP,],
    ['nft', STAND_IN_NFT,],
    ['wg', standInWg({ mode, recordFile: wgRecordFile, },),],
    ['resolvectl', SUCCEEDING_PROGRAM,],
    ['sysctl', SUCCEEDING_PROGRAM,],
    ['systemd-cat', SUCCEEDING_PROGRAM,],
    ['busctl', SUCCEEDING_PROGRAM,],
    ['sh', standInSh({ mode: shMode, shRecordFile, },),],
  ];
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
  process.env.PATH = bin;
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
  /**
   Keeps what is written instead of showing it.

   @param chunk - Text or bytes written.

   @returns Always true, as a stream that takes more does.

   @example
   ```ts
   capture('text');
   ```
   */
  function capture(chunk: string | Uint8Array,): boolean {
    printedChunks.push(String(chunk,),);
    return true;
  }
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
  const outcome = await errorOfUp();
  /**
   What the stand-in shell recorded.
   */
  const sh = JSON.parse(await readFile(shRecordFile, 'utf8',),) as RunRecord['sh'];
  /**
   What the stand-in `wg` recorded, which it does only behind a shell that finds both programs.
   */
  const wg = shMode === 'run'
    ? { wg: JSON.parse(await readFile(wgRecordFile, 'utf8',),) as NonNullable<RunRecord['wg']>, }
    : {};
  return {
    record: {
      sh,
      ...wg,
    },
    ...outcome,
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
        expect(record.sh.args.slice(0, 4,),).toEqual([
          '-c',
          'command -v cat > /dev/null || exit 127; cat | wg addconf "$1" /dev/stdin',
          'wg-quicker-addconf',
          INTERFACE,
        ],);
        expect(record.sh.argHasKey,).toBe(false,);
        expect(record.sh.inputHasKey,).toBe(true,);
        expect(record.wg?.args,).toEqual(['addconf', INTERFACE, '/dev/stdin',],);
        expect(record.wg?.keyInArgs,).toBe(false,);
        expect(record.wg?.parentArgHasKey,).toBe(false,);
        expect(record.wg?.isFifo,).toBe(true,);
        expect(record.wg?.isSocket,).toBe(false,);
        expect(record.wg?.configMatches,).toBe(true,);
        expect(printed.includes(PRIVATE_KEY,),).toBe(false,);
      },
    },),
    it({
      name: 'explains an AppArmor refusal of the pipe in words a person can act on, without the private key',
      fn: async () => {
        const { record, printed, thrown, } = await runUp({ mode: 'refuse', },);
        expect(record.sh.argHasKey,).toBe(false,);
        expect(record.wg?.keyInArgs,).toBe(false,);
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
        const { record, thrown, printed, } = await runUp({ mode: 'succeed', shMode: 'missing-wg', },);
        expect(record.sh.argHasKey,).toBe(false,);
        expect(thrown?.name,).toBe('CommandSpawnError',);
        expect(thrown?.message,).toContain('wg');
        expect(thrown?.message,).toContain('wireguard-tools');
        expect(thrown?.message.includes(PRIVATE_KEY,),).toBe(false,);
        expect(printed.includes(PRIVATE_KEY,),).toBe(false,);
      },
    },),
    it({
      name: 'names cat when the shell cannot find it, instead of reporting a tunnel that has no peers',
      fn: async () => {
        const { record, thrown, printed, } = await runUp({ mode: 'succeed', shMode: 'missing-cat', },);
        expect(record.sh.argHasKey,).toBe(false,);
        expect(record.sh.inputHasKey,).toBe(true,);
        expect(thrown?.name,).toBe('CommandSpawnError',);
        expect(thrown?.message,).toContain('sh finds no cat',);
        expect(thrown?.message,).toContain('coreutils',);
        expect(thrown?.message.includes(PRIVATE_KEY,),).toBe(false,);
        expect(printed.includes(PRIVATE_KEY,),).toBe(false,);
      },
    },),
  ],
},);
