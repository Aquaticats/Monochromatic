/**
 mvm's own IAP tunnel against a local stand-in tunnel server: data both ways
 and large, a cut connection taken up again, a refused token, a server that
 never answers, and the tunnel process killed. Nothing here is a claim about
 Google's real service; the stand-in is written by hand in
 `fixture.iap-tunnel-server.ts`.
 */

import { spawn, } from 'node:child_process';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ackFrame,
  connectUrl,
  dataFrame,
  GCLOUD_LOCAL_TEST_TOKEN,
  IAP_TUNNEL_MAX_DATA_FRAME,
  createIapTunnel,
  IapTunnelRefusedError,
  isIapLookupFailedError,
  parseServerFrame,
  reconnectUrl,
} from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';
import { untilTheChildHasDone, } from '../../fixture.wait-with-an-end.ts';
import { until, } from './fixture.gcloud-ended-run.ts';
import {
  startIapTunnelServer,
} from './fixture.iap-tunnel-server.ts';

/**
 Milliseconds that tell a bound a test passed from the 60 seconds that hold without one: half of those.
 A tighter limit would time the start of a process on a busy machine, which took 2,072 ms once in 50 runs.
 */
const WELL_BEFORE_THE_DEFAULT_BOUND_MS = 30_000;

const CLI_PATH = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'dist',
  'final',
  'node',
  'cli.mjs',
);

await describe({
  name: 'mvm own IAP tunnel',
  concurrency: 1,
  children: [
    it({
      name: 'encodes and decodes the protocol frames and URLs',
      fn: async () => {
        const frame = dataFrame(Buffer.from('abc',),);
        expect(frame.length,).toBe(9,);
        const parsed = parseServerFrame(frame,);
        expect(parsed.tag,).toBe('data',);
        if (parsed.tag === 'data')
          expect(Buffer.from(parsed.data).toString('utf8',),).toBe('abc',);
        const ack = parseServerFrame(ackFrame(42,),);
        expect(ack,).toEqual({ bytes: 42, tag: 'ack', },);
        const url = connectUrl({
          instance: 'mvm-dev',
          port: 22,
          project: 'proj-123',
          zone: 'z',
        },);
        expect(url,).toContain('/v4/connect?',);
        expect(url,).toContain('instance=mvm-dev',);
        const reconnect = reconnectUrl({
          ackBytes: 12,
          sid: new TextEncoder().encode('sid',),
          zone: 'z',
        },);
        expect(reconnect,).toContain('/v4/reconnect?',);
      },
    },),
    it({
      name: 'carries data both ways and large data in frames',
      fn: async () => {
        await using server = await startIapTunnelServer({
          token: 'test-token',
        },);
        const received: Uint8Array[] = [];
        const tunnel = createIapTunnel({
          baseUrl: server.url,
          instance: 'mvm-dev',
          onData: (data,) => {
            received.push(data,);
          },
          port: 22,
          project: 'proj-123',
          tokenOf: () => Promise.resolve('test-token',),
          zone: 'northamerica-northeast1-a',
        },);
        await tunnel.open();
        const large = new Uint8Array((IAP_TUNNEL_MAX_DATA_FRAME * 3) + 100,);
        for (let index = 0; index < large.length; index += 1)
          large[index] = index % 251;
        tunnel.send(large,);
        await until({
          afterMilliseconds: WELL_BEFORE_THE_DEFAULT_BOUND_MS,
          holds: () => received.reduce(
            function bytesSoFar(total, chunk,) {
              return total + chunk.length;
            },
            0,
          ) >= large.length,
          what: 'the tunnel to receive every byte of the large data',
        },);
        tunnel.close();
        const got = Buffer.concat(received.map((chunk,) => Buffer.from(chunk,)),);
        expect(got.length,).toBe(large.length,);
        expect(
          Buffer.from(got).equals(Buffer.from(large)),
        ).toBe(true,);
      },
    },),
    it({
      name: 'takes a cut connection up again and sends unconfirmed bytes',
      fn: async () => {
        await using server = await startIapTunnelServer({
          cutAfterDataFrames: 1,
          token: 'test-token',
        },);
        const tunnel = createIapTunnel({
          baseUrl: server.url,
          instance: 'mvm-dev',
          onData: () => {},
          port: 22,
          project: 'proj-123',
          reconnectInitialDelayMs: 20,
          tokenOf: () => Promise.resolve('test-token',),
          zone: 'z',
        },);
        await tunnel.open();
        const large = new Uint8Array(IAP_TUNNEL_MAX_DATA_FRAME * 4,);
        large.fill(7,);
        tunnel.send(large,);
        await until({
          afterMilliseconds: WELL_BEFORE_THE_DEFAULT_BOUND_MS,
          holds: () => (server.connections() >= 2) && (server.sent.length >= 2),
          what: 'the cut tunnel to reconnect and send bytes',
        },);
        tunnel.close();
        expect(server.connections(),).toBeGreaterThanOrEqual(2,);
        expect(server.sent.length,).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'asks again when IAP does not know the instance yet and opens once it does',
      fn: async () => {
        await using server = await startIapTunnelServer({
          token: 'test-token',
          unknownInstanceTimes: 2,
        },);
        const tunnel = createIapTunnel({
          baseUrl: server.url,
          instance: 'mvm-dev',
          notKnownRetryPauseMs: 20,
          notKnownRetryBoundMs: 5_000,
          onData: () => {},
          port: 22,
          project: 'proj-123',
          tokenOf: () => Promise.resolve('test-token',),
          zone: 'z',
        },);
        const startedAt = Date.now();
        await tunnel.open();
        const elapsedMs = Date.now() - startedAt;
        tunnel.close();
        expect(server.connections(),).toBeGreaterThanOrEqual(3,);
        // The control that times the wait: two pauses of 20 ms had to pass before the third ask.
        expect(elapsedMs,).toBeGreaterThanOrEqual(40,);
      },
    },),
    it({
      name: 'ends at the bound with the lookup failure when IAP never knows the instance',
      fn: async () => {
        await using server = await startIapTunnelServer({
          token: 'test-token',
          unknownInstanceTimes: 1_000,
        },);
        const tunnel = createIapTunnel({
          baseUrl: server.url,
          instance: 'mvm-dev',
          notKnownRetryPauseMs: 30,
          notKnownRetryBoundMs: 200,
          onData: () => {},
          port: 22,
          project: 'proj-123',
          tokenOf: () => Promise.resolve('test-token',),
          zone: 'z',
        },);
        const startedAt = Date.now();
        /**
         The failure the bound ended with.
         */
        const caught = { value: undefined as unknown, };
        try {
          await tunnel.open();
        }
        catch (error: unknown) {
          caught.value = error;
        }
        const elapsedMs = Date.now() - startedAt;
        expect(isIapLookupFailedError(caught.value,),).toBe(true,);
        expect(String(caught.value,),).toContain('4047',);
        expect(String(caught.value,),).toContain('Failed to lookup instance',);
        expect(elapsedMs,).toBeGreaterThanOrEqual(200,);
        expect(elapsedMs,).toBeLessThan(WELL_BEFORE_THE_DEFAULT_BOUND_MS,);
        expect(server.connections(),).toBeGreaterThanOrEqual(2,);
      },
    },),
    it({
      name: 'asks again twice and starts no gcloud when the tunnel process opens',
      fn: async () => {
        await using server = await startIapTunnelServer({
          token: GCLOUD_LOCAL_TEST_TOKEN,
          unknownInstanceTimes: 2,
        },);
        const started = spawn(
          process.execPath,
          [
            CLI_PATH,
            '--internal-iap-tunnel',
            'project-id-secret',
            'z',
            'mvm-dev',
            '22',
          ],
          {
            env: {
              ...process.env,
              MVM_GCLOUD_COMMAND: JSON.stringify([process.execPath, '-e', 'process.exit(9)',],),
              MVM_GCLOUD_IAP_NOT_KNOWN_PAUSE_MS: '20',
              MVM_GCLOUD_IAP_NOT_KNOWN_BOUND_MS: '5000',
              MVM_GCLOUD_IAP_TUNNEL_URL: server.url,
            },
            stdio: [
              'pipe',
              'pipe',
              'pipe',
            ],
          },
        );
        let stderr = '';
        started.stderr.on('data', (chunk: Buffer,) => {
          stderr += chunk.toString('utf8',);
        });
        started.stdin.end();
        const status = await new Promise<number>((resolve,) => {
          started.once('close', (code,) => {
            resolve(code ?? 1,);
          },);
        },);
        expect(status,).toBe(0,);
        expect(server.connections(),).toBeGreaterThanOrEqual(3,);
        expect(stderr,).not.toContain('so gcloud makes it',);
        expect(stderr,).not.toContain('project-id-secret',);
      },
    },),
    it({
      name: 'ends the tunnel process at the bound with the reason and starts no gcloud when IAP never knows the instance',
      fn: async () => {
        await using server = await startIapTunnelServer({
          token: GCLOUD_LOCAL_TEST_TOKEN,
          unknownInstanceTimes: 1_000,
        },);
        const started = spawn(
          process.execPath,
          [
            CLI_PATH,
            '--internal-iap-tunnel',
            'project-id-secret',
            'z',
            'mvm-dev',
            '22',
          ],
          {
            env: {
              ...process.env,
              MVM_GCLOUD_COMMAND: JSON.stringify([process.execPath, '-e', 'process.exit(9)',],),
              MVM_GCLOUD_IAP_NOT_KNOWN_PAUSE_MS: '20',
              MVM_GCLOUD_IAP_NOT_KNOWN_BOUND_MS: '180',
              MVM_GCLOUD_IAP_TUNNEL_URL: server.url,
            },
            stdio: [
              'pipe',
              'pipe',
              'pipe',
            ],
          },
        );
        let stderr = '';
        started.stderr.on('data', (chunk: Buffer,) => {
          stderr += chunk.toString('utf8',);
        });
        started.stdin.end();
        const startedAt = Date.now();
        const status = await new Promise<number>((resolve,) => {
          started.once('close', (code,) => {
            resolve(code ?? 1,);
          },);
        },);
        const elapsedMs = Date.now() - startedAt;
        expect(status,).toBe(1,);
        expect(stderr,).toContain('4047',);
        expect(stderr,).toContain('Failed to lookup instance',);
        expect(stderr,).not.toContain('so gcloud makes it',);
        expect(elapsedMs,).toBeGreaterThanOrEqual(180,);
        expect(elapsedMs,).toBeLessThan(WELL_BEFORE_THE_DEFAULT_BOUND_MS,);
        expect(stderr,).not.toContain('project-id-secret',);
      },
    },),
    it({
      name: 'reports a refused token as a refusal',
      fn: async () => {
        await using server = await startIapTunnelServer({
          token: 'right-token',
        },);
        const tunnel = createIapTunnel({
          baseUrl: server.url,
          instance: 'mvm-dev',
          onData: () => {},
          port: 22,
          project: 'proj-123',
          tokenOf: () => Promise.resolve('wrong-token',),
          zone: 'z',
        },);
        await expect(tunnel.open(),).rejects.toBeInstanceOf(IapTunnelRefusedError,);
      },
    },),
    it({
      name: 'gives up when the server never answers the connect',
      fn: async () => {
        await using server = await startIapTunnelServer({
          neverAnswer: true,
          token: 'test-token',
        },);
        const tunnel = createIapTunnel({
          baseUrl: server.url,
          connectTimeoutMs: 200,
          instance: 'mvm-dev',
          onData: () => {},
          port: 22,
          project: 'proj-123',
          tokenOf: () => Promise.resolve('test-token',),
          zone: 'z',
        },);
        await expect(tunnel.open(),).rejects.toThrow('no tunnel answer',);
      },
    },),
    it({
      name: 'the tunnel process falls back to gcloud on one masked line when the server refuses the token',
      fn: async () => {
        await using server = await startIapTunnelServer({
          token: 'right-token',
        },);
        const child = spawn(
          process.execPath,
          [
            CLI_PATH,
            '--internal-iap-tunnel',
            'project-id-secret',
            'z',
            'mvm-dev',
            '22',
          ],
          {
            env: {
              ...process.env,
              MVM_GCLOUD_COMMAND: JSON.stringify([process.execPath, '-e', 'process.exit(0)',],),
              MVM_GCLOUD_IAP_TUNNEL_URL: server.url,
              MVM_FAKE_TOKEN_NOT_RIGHT: 'wrong',
            },
            stdio: [
              'pipe',
              'pipe',
              'pipe',
            ],
          },
        );
        let stderr = '';
        child.stderr.on('data', (chunk: Buffer,) => {
          stderr += chunk.toString('utf8',);
        });
        child.stdin.end();
        const status = await new Promise<number>((resolve,) => {
          child.once('close', (code,) => {
            resolve(code ?? 1,);
          },);
        },);
        expect(stderr,).toContain('so gcloud makes it',);
        expect(stderr,).not.toContain('project-id-secret',);
        expect(status,).toBe(0,);
      },
    },),
    it({
      name: 'ends when the tunnel process is killed',
      fn: async () => {
        await using server = await startIapTunnelServer({
          neverAnswer: true,
          token: GCLOUD_LOCAL_TEST_TOKEN,
        },);
        const child = spawn(
          process.execPath,
          [
            CLI_PATH,
            '--internal-iap-tunnel',
            'proj',
            'z',
            'mvm-dev',
            '22',
          ],
          {
            env: {
              ...process.env,
              MVM_GCLOUD_IAP_TUNNEL_URL: server.url,
            },
            stdio: [
              'pipe',
              'pipe',
              'pipe',
            ],
          },
        );
        // The server saw the tunnel process: only then does the kill meet a tunnel, and not a process still starting.
        await untilTheChildHasDone({
          child,
          seen: async () => server.connections() > 0,
        },);
        expect(child.kill('SIGKILL',),).toBe(true,);
        const result = await new Promise<{ code: unknown; signal: unknown }>((resolve,) => {
          child.once('close', (code, signal,) => {
            resolve({
              code,
              signal,
            },);
          },);
        },);
        expect(result.signal,).toBe('SIGKILL',);
      },
    },),
  ],
},);
