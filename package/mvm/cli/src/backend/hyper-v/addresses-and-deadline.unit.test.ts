/**
 Hyper-V guest addresses and a create that ends when its deadline passed or its
 machine is gone: DHCP in the seed, reading the address by the machine's own
 hardware address, and the two end sentences of readiness.

 Every host program is the stand-in `fixture.ssh-stand-in.ts`.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  findGuestAddress,
  parseGuestAddressLookup,
  parseStartedMachineMac,
  seedIsoBytes,
  startMachineScript,
  waitForHyperVSshReady,
} from '../../../dist/final/node/index.mjs';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 Stand-in ssh program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  '../hosts/fixture.ssh-stand-in.ts',
);

await mkdir(join(homedir(), 'temp', 'agent',), { recursive: true, },);
const ROOT = await mkdtemp(join(homedir(), 'temp', 'agent', 'hvaddr-',),);
const STATE = join(ROOT, 'state',);
await mkdir(STATE, { recursive: true, },);
const SHORT_RUNTIME = await mkdtemp(join(homedir(), 'temp', 'agent', 'mh-',),);
await writeFile(
  join(ROOT, 'guest-ssh.mjs',),
  [
    "import { readFileSync, writeFileSync, } from 'node:fs';",
    `const path = ${JSON.stringify(join(STATE, 'probes.json',),)};`,
    "let probes = [];",
    "try { probes = JSON.parse(readFileSync(path, 'utf8')); } catch {}",
    "const first = probes.length === 0;",
    "probes.push(process.argv.slice(2));",
    "writeFileSync(path, JSON.stringify(probes));",
    "process.exit(first ? 1 : 0);",
  ].join('\n',),
);

const ENV = {
  MVM_FAKE_HOST_ALIAS: 'x13-win',
  MVM_FAKE_SSH_DIR: STATE,
  MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
  MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
  MVM_HOST_CONNECTION_PROBE_MS: '500',
  MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
  MVM_HYPER_V_GUEST_SSH_COMMAND: JSON.stringify([
    process.execPath,
    join(ROOT, 'guest-ssh.mjs',),
  ],),
  XDG_RUNTIME_DIR: SHORT_RUNTIME,
};

async function withEnv<T>(fn: () => Promise<T>,): Promise<T> {
  const prior = new Map<string, string>();
  for (const [key, value,] of Object.entries(ENV,)) {
    prior.set(key, process.env[key] ?? '',);
    process.env[key] = value;
  }
  using restore = {
    [Symbol.dispose]() {
      for (const [key, value,] of prior) {
        if (value === '')
          Reflect.deleteProperty(process.env, key,);
        else
          process.env[key] = value;
      }
    },
  };
  return await fn();
}

async function writeWorld(world: unknown,): Promise<void> {
  await writeFile(
    join(STATE, 'x13-win.json',),
    JSON.stringify(world,),
  );
}

function textOf(bytes: Uint8Array,): string {
  return Buffer.from(bytes,)
    .toString('latin1',);
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'the seed carries DHCP rather than one chosen address for two names with the same character sum',
      fn: async () => {
        const first = textOf(seedIsoBytes({
          hostname: 'mvm-ad',
          publicKey: 'ssh-ed25519 AAAA mvm',
        },),);
        const second = textOf(seedIsoBytes({
          hostname: 'mvm-bc',
          publicKey: 'ssh-ed25519 AAAA mvm',
        },),);
        expect(first,).toContain('dhcp4: true',);
        expect(second,).toContain('dhcp4: true',);
        expect(first,).not.toContain('addresses:',);
        expect(second,).not.toContain('addresses:',);
      },
    },),
    it({
      name: 'two names with the same character sum read different addresses by their own hardware address',
      fn: async () => {
        await writeWorld({
          mode: 'ok',
          neighbors: [
            { address: '172.25.208.61', mac: '00-15-5D-00-00-01', },
            { address: '172.25.208.62', mac: '00-15-5D-00-00-02', },
          ],
          vms: {
            'id-ad': {},
            'id-bc': {},
          },
        },);
        const folder = join(ROOT, 'attempt',);
        await withEnv(async () => {
          const first = await findGuestAddress({
            alias: 'x13-win',
            folder,
            machineId: 'id-ad',
            machineMac: '00155D000001',
          },);
          const second = await findGuestAddress({
            alias: 'x13-win',
            folder,
            machineId: 'id-bc',
            machineMac: '00155D000002',
          },);
          expect(first,).toEqual({ state: 'address', address: '172.25.208.61', },);
          expect(second,).toEqual({ state: 'address', address: '172.25.208.62', },);
        },);
        expect(parseGuestAddressLookup('MACHINE_GONE\n').state,).toBe('gone',);
        expect(parseGuestAddressLookup('WAITING\n').state,).toBe('waiting',);
      },
    },),
    it({
      name: 'a later lookup answering another address ends the old relay and starts one for the new address',
      fn: async () => {
        await rm(join(STATE, 'relays.jsonl',), { force: true, },);
        await rm(join(STATE, 'probes.json',), { force: true, },);
        await writeWorld({
          mode: 'ok',
          vms: {
            'id-relay': {
              addresses: [
                '172.25.208.61',
                '172.25.208.62',
              ],
            },
          },
        },);
        await withEnv(async () => {
          await waitForHyperVSshReady({
            alias: 'x13-win',
            deadlineMs: Date.now() + 60_000,
            folder: join(ROOT, 'attempt-relay',),
            machineId: 'id-relay',
            machineMac: '00155D000001',
            name: 'relay-1',
          },);
        },);
        const relayLines = (await readFile(join(STATE, 'relays.jsonl',), 'utf8',))
          .split('\n',)
          .filter(Boolean,)
          .map(function parsed(line,) {
            return JSON.parse(line,) as { readonly address?: string; readonly event: string; readonly pid?: number; };
          },);
        const starts = relayLines.filter(function started(entry,) {
          return entry.event === 'start';
        },);
        expect(starts.map(function address(entry) {
          return entry.address;
        },),).toEqual(['172.25.208.61', '172.25.208.62',],);
        const stopAt = relayLines.findIndex(function stopped(entry,) {
          return (entry.event === 'stop') && (entry.pid === starts[0]?.pid);
        },);
        const secondStartAt = relayLines.findIndex(function second(entry,) {
          return (entry.event === 'start') && (entry.pid === starts[1]?.pid);
        },);
        expect(stopAt,).toBeGreaterThanOrEqual(0,);
        expect(stopAt,).toBeLessThan(secondStartAt,);
        const probes = JSON.parse(await readFile(join(STATE, 'probes.json',), 'utf8',),) as readonly (readonly string[])[];
        expect(probes,).toHaveLength(2,);
        expect(probes[0]?.join(' '),).not.toBe(probes[1]?.join(' ',));
      },
      timeout: 15_000,
    },),
    it({
      name: 'a deadline that passed ends at once saying the time ran out and nothing is left',
      fn: async () => {
        expect(parseStartedMachineMac('STARTED 00155D000001\n'),).toBe('00155D000001',);
        expect(startMachineScript({ machineId: 'id-ad', },),).toContain('Get-VMNetworkAdapter',);
        await writeWorld({ mode: 'ok', vms: {}, },);
        const started = Date.now() - 25_000;
        let caught: unknown;
        const begun = Date.now();
        try {
          await withEnv(async () => {
            await waitForHyperVSshReady({
              alias: 'x13-win',
              deadlineMs: Date.now() - 10,
              folder: join(ROOT, 'attempt-deadline',),
              machineId: 'id-ad',
              machineMac: '00155D000001',
              name: 'ad',
              startedAt: started,
            },);
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        const message = String(caught,);
        expect(message,).toContain('the time given ran out',);
        expect(message,).toContain('the start had taken',);
        expect(message,).toContain('so far',);
        expect(message,).toContain('nothing is left',);
        expect(Date.now() - begun,).toBeLessThan(5_000,);
      },
      timeout: 15_000,
    },),
    it({
      name: 'a machine gone on the host ends the create at once saying nothing is left',
      fn: async () => {
        await writeWorld({ mode: 'ok', vms: {}, },);
        let caught: unknown;
        const begun = Date.now();
        try {
          await withEnv(async () => {
            await waitForHyperVSshReady({
              alias: 'x13-win',
              deadlineMs: Date.now() + 60_000,
              folder: join(ROOT, 'attempt-gone',),
              machineId: 'id-ad',
              machineMac: '00155D000001',
              name: 'ad',
              startedAt: Date.now() - 3_000,
            },);
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        const message = String(caught,);
        expect(message,).toContain('is gone before it answered SSH',);
        expect(message,).toContain('the start had taken',);
        expect(message,).toContain('nothing is left',);
        expect(Date.now() - begun,).toBeLessThan(5_000,);
      },
      timeout: 15_000,
    },),
  ],
},);
