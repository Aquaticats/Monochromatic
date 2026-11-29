/**
 What a disposable host fixture's pi sends over the network, measured rather
 than assumed.

 Pi 1.6.0 reported a fresh install and each update to `pi.dev/api/report-install`
 (`pi-coding-agent` 1.6.0 `dist/modes/interactive/interactive-mode.js:1135-1149`,
 called from `:1062` and `:1073`), and this package's fixture passed
 `enableInstallTelemetry: false` to keep that off. Pi 1.7.0 removed the reporting
 and the setting together, so no setting stands in for it now: the guarantee has
 to be that the fixture's pi asks nothing of the network, and that is what these
 cases measure.

 Each case runs a real pi child with a preload that records every outbound
 attempt and refuses any host but loopback, so a request that came back would be
 visible in the record instead of leaving the machine.

 @module
 */
import { spawnSync, } from 'node:child_process';
import { readFile, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { fixtureHome, } from './host-fixture-home.ts';
import { fixtureModel, } from './host-fixture-model.ts';
import { fixtureCredential, HOST_TOKEN, } from './host-fixture-provider.ts';

//region Outbound traffic: record every attempt, refuse every non-loopback host.

/**
 Recorder loaded into a child with `--import`.
 
 Node hands `Socket#connect` two shapes: `connect({ host, port })` arrives as
 `[[{ host, port }, null]]` and `connect(port, host)` as `[port, host]`. The
 loopback case below fails if that reading is wrong, because it asserts the host
 the recorder pulled out of the arguments.
 */
const probeSource = `
import { appendFileSync } from 'node:fs';
import net from 'node:net';
const recordPath = process.env.PROBE_RECORD;
const LOOPBACK = new Set(['127.0.0.1', '::1', 'localhost', '0.0.0.0', '::']);
function record(entry) {
  if (recordPath === undefined) return;
  appendFileSync(recordPath, JSON.stringify({ pid: process.pid, ...entry }) + '\\n');
}
record({ kind: 'loaded' });
const originalFetch = globalThis.fetch;
globalThis.fetch = function probedFetch(input, init) {
  const url = typeof input === 'string' ? input : (input instanceof URL ? input.href : input.url);
  let host;
  try { host = new URL(url).hostname; } catch {}
  record({ kind: 'fetch', url, host });
  if (host === undefined || !LOOPBACK.has(host))
    return Promise.reject(new Error('probe refused fetch to ' + String(host)));
  return originalFetch.call(this, input, init);
};
function addressOf(args) {
  let first = args[0];
  if (Array.isArray(first)) first = first[0];
  if (first !== null && typeof first === 'object')
    return { host: first.host, port: first.port, path: first.path };
  return { host: typeof args[1] === 'string' ? args[1] : undefined, port: first, path: undefined };
}
const originalConnect = net.Socket.prototype.connect;
net.Socket.prototype.connect = function probedConnect(...args) {
  const { host, port, path } = addressOf(args);
  record({ kind: 'connect', host, port, path });
  if (typeof host === 'string' && !LOOPBACK.has(host)) {
    const error = new Error('probe refused connect to ' + host);
    error.code = 'ECONNREFUSED';
    process.nextTick(() => this.destroy(error));
    return this;
  }
  return originalConnect.apply(this, args);
};
`;

/**
 One outbound attempt as the preload wrote it.
 */
type Attempt = {
  readonly pid?: number;
  readonly kind: 'loaded' | 'fetch' | 'connect';
  readonly url?: string;
  readonly host?: string;
  readonly port?: number;
  readonly path?: string;
};

/**
 Read a file the probe may never have written.

 @param path - file the preload appends to

 @returns the file's text, or an empty string when the probe wrote nothing
 */
async function readOptional(path: string,): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT')
      return '';
    throw error;
  }
}

/**
 Read the attempts a child recorded.

 @param recordPath - file the preload appended to

 @returns one entry per recorded line, or an empty list for an absent file
 */
async function readAttempts(recordPath: string,): Promise<Attempt[]> {
  const text = await readOptional(recordPath,);
  return text.trim().split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function parse(line,) {
      return JSON.parse(line,) as Attempt;
    },);
}

/**
 Write the preload into an owned fixture folder.

 @param root - fixture root this test owns

 @returns path to load with `--import`
 */
async function writeProbe(root: string,): Promise<string> {
  const probePath = join(root, 'outbound-probe.mjs',);
  await writeFile(probePath, probeSource,);
  return probePath;
}

/**
 Every recorded attempt that is not the preload announcing itself.

 @param attempts - recorded lines

 @returns outbound attempts, in order
 */
function outbound(attempts: readonly Attempt[],): Attempt[] {
  return attempts.filter(function notLoad(attempt,) {
    return attempt.kind !== 'loaded';
  },);
}

//endregion Outbound traffic

//region The fixture's pi asks nothing of the network.

await describe({
  name: 'fixture outbound traffic',
  children: [
    it({
      name: 'a disposable host fixture pi makes no outbound request',
      fn: async function fixtureStaysOffline() {
        await using home = await fixtureHome();
        /** Resolved host entry anchors the installed CLI and its native resource directory. */
        const hostEntry = new URL(import.meta.resolve('@earendil-works/pi-coding-agent',),);
        /** Fixture model the CLI has to find, so the run reaches the real catalog. */
        const model = fixtureModel({ id: 'outbound-fixture', },);
        /** Synthetic credentials stay inside this fixture's agent directory. */
        await writeFile(join(home.agentDir, 'auth.json',), JSON.stringify({
          'openai-codex': fixtureCredential({ expired: true, },),
        },),);
        await writeFile(home.modelsPath, JSON.stringify({ providers: { 'openai-codex': {
          apiKey: HOST_TOKEN,
          models: [model,],
        }, }, },),);
        /** Settings as this package's fixtures build them after pi 1.7.0. */
        await writeFile(join(home.agentDir, 'settings.json',), JSON.stringify({ packages: [],
          enableAnalytics: false, },),);
        const probePath = await writeProbe(home.root,);
        const recordPath = join(home.root, 'outbound.jsonl',);
        /** `--offline` is left out on purpose: the setting it stands in for is gone. */
        const result = spawnSync(process.execPath, [
          '--import', probePath,
          fileURLToPath(new URL('cli.js', hostEntry,),),
          '--no-approve', '--no-extensions', '--no-skills', '--no-themes',
          '--no-prompt-templates', '--no-context-files',
          '--list-models', model.id,
        ], {
          cwd: home.cwd,
          timeout: 30_000,
          maxBuffer: 1_048_576,
          encoding: 'utf8',
          env: {
            PATH: process.env.PATH ?? '',
            HOME: home.root,
            PI_CODING_AGENT_DIR: home.agentDir,
            PI_PACKAGE_DIR: fileURLToPath(new URL('../', hostEntry,),),
            PROBE_RECORD: recordPath,
          },
        },);
        if (result.error !== undefined)
          throw result.error;
        expect(result.status,).toBe(0,);
        const attempts = await readAttempts(recordPath,);
        /**
         A record proves the preload ran inside the pi child; without it the
         empty result below would mean nothing.
         */
        expect(attempts.length,).toBeGreaterThan(0,);
        /**
         pi 1.7.0 reports no install, so any outbound attempt here is a request
         this package's fixture would be making on its own.
         */
        expect(outbound(attempts,),).toEqual([],);
      },
      timeout: 60_000,
    },),
    //region Detector controls: the same preload must see a request that is there.

    it({
      name: 'the preload records and refuses the install report pi 1.6.0 sent',
      fn: async function recordsRefusedFetch() {
        await using home = await fixtureHome();
        const probePath = await writeProbe(home.root,);
        const recordPath = join(home.root, 'outbound.jsonl',);
        /** The request shape of pi-coding-agent 1.6.0 `interactive-mode.js:1142`. */
        const result = spawnSync(process.execPath, [
          '--import', probePath,
          '--input-type=module',
          '--eval', `void fetch('https://pi.dev/api/report-install?version=1.6.0', {
  headers: { 'User-Agent': 'pi/1.6.0' },
  signal: AbortSignal.timeout(5000),
}).then(() => undefined, () => undefined);`,
        ], {
          cwd: home.root,
          timeout: 30_000,
          encoding: 'utf8',
          env: { PATH: process.env.PATH ?? '', PROBE_RECORD: recordPath, },
        },);
        if (result.error !== undefined)
          throw result.error;
        expect(result.status,).toBe(0,);
        const attempts = outbound(await readAttempts(recordPath,),);
        expect(attempts,).toHaveLength(1,);
        expect(attempts[0]?.kind,).toBe('fetch',);
        expect(attempts[0]?.host,).toBe('pi.dev',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'the preload records a loopback connect and leaves it to the operating system',
      fn: async function recordsLoopbackConnect() {
        await using home = await fixtureHome();
        const probePath = await writeProbe(home.root,);
        const recordPath = join(home.root, 'outbound.jsonl',);
        /** Port 1 has no listener, so the refusal has to be the kernel's own. */
        const result = spawnSync(process.execPath, [
          '--import', probePath,
          '--input-type=module',
          '--eval', `import net from 'node:net';
await new Promise((resolve) => {
  const socket = net.connect({ host: '127.0.0.1', port: 1 }, () => {
    socket.destroy();
    resolve(undefined);
  });
  socket.on('error', (error) => {
    process.stdout.write(String(error.message) + '\\n');
    resolve(undefined);
  });
});`,
        ], {
          cwd: home.root,
          timeout: 30_000,
          encoding: 'utf8',
          env: { PATH: process.env.PATH ?? '', PROBE_RECORD: recordPath, },
        },);
        if (result.error !== undefined)
          throw result.error;
        expect(result.status,).toBe(0,);
        const attempts = outbound(await readAttempts(recordPath,),);
        expect(attempts,).toHaveLength(1,);
        expect(attempts[0]?.kind,).toBe('connect',);
        expect(attempts[0]?.host,).toBe('127.0.0.1',);
        expect(result.stdout,).not.toContain('probe refused',);
      },
      timeout: 60_000,
    },),

    //endregion Detector controls
  ],
},);

//endregion The fixture's pi asks nothing of the network.
