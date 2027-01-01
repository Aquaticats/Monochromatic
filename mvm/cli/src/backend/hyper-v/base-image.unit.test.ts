/**
 The read-only Hyper-V base disk: made once, asked for without work, waited for
 in one line while another maker holds the host, cleared after a maker died,
 renewed after 30 days only once no child disk names the old one, and refused in
 one line on a checksum mismatch.

 Every host program is the stand-in `fixture.ssh-stand-in.ts`, qemu-img is a
 stand-in here, and the cloud image and its checksum list come from a local
 HTTP server this file starts on 127.0.0.1.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type ServerResponse,
} from 'node:http';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Disposable home and cache

/**
 Scratch folder of this test file.
 */
await mkdir(
  join(
    homedir(),
    'temp',
    'agent',
  ),
  { recursive: true, },
);
const SCRATCH = await mkdtemp(join(
  homedir(),
  'temp',
  'agent',
  'mvm-hyperv-base-',
),);

/**
 Short runtime folder a hold socket path fits in.
 */
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

/**
 Home directory for this test process, set before the package loads so its
 image cache lives inside it.
 */
const home = join(
  SCRATCH,
  'home',
);
await mkdir(
  home,
  { recursive: true, },
);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);

const {
  HOST_ROOT_FOLDER_ENV,
  HOST_SCP_COMMAND_ENV,
  hostsForBackend,
  HOSTS_FILE_ENV,
  HYPERV_BASE_FOLDER_NAME,
  HYPERV_BASE_IMAGE_URL_ENV,
  HYPERV_BASE_MAKING_FILE,
  hyperVBaseDigestOf,
  hyperVBaseOf,
  NOT_HYPERV_BASE_RECORD,
  parseHyperVBaseRecord,
} = await import('../../../dist/final/node/index.mjs');

//endregion Disposable home and cache

//region Fixtures

/**
 Stand-in ssh and scp program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  '../hosts/fixture.ssh-stand-in.ts',
);

/**
 Image bytes the local server publishes, made up for this test.
 */
const CLOUD_IMAGE_BYTES = 'stand-in cloud image bytes\n'.repeat(16,);

/**
 VHDX bytes the stand-in qemu-img writes, made up for this test.
 */
const VHDX_BYTES = 'stand-in dynamic vhdx bytes\n'.repeat(32,);

/**
 Name of the cloud image the Ubuntu registry entry asks for.
 */
const CLOUD_IMAGE_NAME = 'resolute-server-cloudimg-amd64.img';

/**
 SHA-256 of one text.

 @param text - bytes to hash

 @returns lower-case hexadecimal digest
 */
function sha256Of(text: string,): string {
  return createHash('sha256',)
    .update(text,)
    .digest('hex',);
}

/**
 Checksum list text the server answers with.
 */
const SUMS_TEXT = `${sha256Of(CLOUD_IMAGE_BYTES,)} *${CLOUD_IMAGE_NAME}\n`;

/**
 Local HTTP server serving the cloud image and its checksum list.
 */
const server = createServer(function handle(request, response: ServerResponse,) {
  response.end(request.url === '/SHA256SUMS' ? SUMS_TEXT : CLOUD_IMAGE_BYTES,);
},);
await new Promise<void>(function listen(resolve,) {
  server.listen(
    0,
    '127.0.0.1',
    resolve,
  );
},);
/**
 Port the local server listens on.
 */
const address = server.address();
const PORT = ((typeof address) === 'object') && (address !== null) ? address.port : 0;
/**
 Address of the stand-in cloud image.
 */
const CLOUD_IMAGE_URL = `http://127.0.0.1:${String(PORT,)}/${CLOUD_IMAGE_NAME}`;


/**
 Stand-in qemu-img program path writing made-up conversion results.
 */
const QEMU_IMG = join(
  SCRATCH,
  'qemu-img',
);
await writeFile(
  QEMU_IMG,
  `#!${process.execPath}
const { writeFileSync } = require('node:fs');
const args = process.argv.slice(2);
const target = args.at(-1);
const formatIndex = args.indexOf('-O');
const format = formatIndex === -1 ? '' : args[formatIndex + 1];
writeFileSync(target, format === 'vhdx' ? process.env.MVM_FAKE_VHDX_BYTES : 'raw-bytes');
`,
  { mode: 0o755, },
);

/**
 Environment installed for every call of one case.
 */
function envOf({
  root,
  state,
}: {
  readonly root: string;
  readonly state: string;
},): Readonly<Record<string, string>> {
  return {
    [HOST_ROOT_FOLDER_ENV]: root,
    [HOST_SCP_COMMAND_ENV]: JSON.stringify([
      STAND_IN_RUNTIME,
      SSH_STAND_IN,
      '--scp',
    ],),
    [HOSTS_FILE_ENV]: join(
      state,
      'hosts.jsonc',
    ),
    [HYPERV_BASE_IMAGE_URL_ENV]: CLOUD_IMAGE_URL,
    MVM_HYPER_V_BASE_BAKE_START: '0',
    MVM_FAKE_HOST_ALIAS: 'x13-win',
    MVM_FAKE_SCP_LOG: join(
      state,
      'scp-calls.log',
    ),
    MVM_FAKE_SSH_DIR: state,
    MVM_FAKE_VHDX_BYTES: VHDX_BYTES,
    // Every stand-in here answers, so a busy test machine gets all the time it takes.
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      SSH_STAND_IN,
    ],),
    MVM_QEMU_IMG_COMMAND: JSON.stringify([
      process.execPath,
      QEMU_IMG,
    ],),
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
  };
}

/**
 Installs environment variables for one callback and restores them after.

 @param env - variables to set

 @param fn - callback that runs with them

 @returns what the callback answered
 */
async function withEnv<T>(
  env: Readonly<Record<string, string>>,
  fn: () => Promise<T>,
): Promise<T> {
  /**
   Prior values of the variables set.
   */
  const prior = new Map<string, string>();
  for (const [key, value,] of Object.entries(env,)) {
    prior.set(
      key,
      process.env[key] ?? '',
    );
    process.env[key] = value;
  }
  using _restore = {
    [Symbol.dispose](): void {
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

/**
 Builds one fresh stand-in world for a case.

 @param mode - alias world mode

 @returns host root, ssh state folder, and the host entry
 */
async function worldOf(mode: string = 'ok',): Promise<{
  readonly root: string;
  readonly state: string;
}> {
  /**
   Folder this case owns.
   */
  const folder = await mkdtemp(join(SCRATCH, 'case-',),);
  /**
   Host root stand-in.
   */
  const root = join(
    folder,
    'host-root',
  );
  /**
   SSH stand-in state folder.
   */
  const state = join(
    folder,
    'ssh-state',
  );
  await mkdir(
    join(
      root,
      HYPERV_BASE_FOLDER_NAME,
    ),
    { recursive: true, },
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'x13-win.json',
    ),
    JSON.stringify({ mode, },),
  );
  await writeFile(
    join(
      state,
      'hosts.jsonc',
    ),
    JSON.stringify({ hosts: { 'x13-win': { backends: ['hyper-v',], }, }, },),
  );
  return {
    root,
    state,
  };
}

/**
 The host entry the calls name.

 @returns host entry for x13-win
 */
async function hostEntry(): Promise<Awaited<ReturnType<typeof hostsForBackend>>[number]> {
  /**
   Hosts the file names for hyper-v.
   */
  const [entry] = await hostsForBackend({
    backend: 'hyper-v',
    host: 'x13-win',
  },);
  if (entry === undefined)
    throw new Error('the hosts file names no x13-win entry',);
  return entry;
}

/**
 Base folder of one host root.

 @param root - host root folder

 @returns base folder path
 */
function baseFolderOf(root: string,): string {
  return join(
    root,
    HYPERV_BASE_FOLDER_NAME,
  );
}

/**
 Writes a whole base and its record, as a maker or a past run left it.

 @param folder - base folder path

 @param fileName - base disk file name

 @param madeAt - moment its record names

 @param bytes - disk bytes
 */
async function seedBase({
  bytes,
  fileName,
  folder,
  madeAt,
}: {
  readonly bytes: string;
  readonly fileName: string;
  readonly folder: string;
  readonly madeAt: string;
},): Promise<string> {
  /**
   Base disk path seeded.
   */
  const path = join(
    folder,
    fileName,
  );
  await writeFile(
    path,
    bytes,
  );
  await chmod(path, 0o444,);
  await writeFile(
    `${path}.json`,
    JSON.stringify({
      fileName,
      madeAt,
      sha256: sha256Of(bytes,),
      size: Buffer.byteLength(bytes,),
    },),
  );
  return path;
}

//endregion Fixtures

await describe({
  name: 'Hyper-V base image',
  concurrency: 1,
  children: [
    it({
      name: 'makes the base once and a second call does no work',
      fn: async () => {
        const { root, state, } = await worldOf();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           First call's lines.
           */
          const firstLines: string[] = [];
          /**
           Path the first call answered.
           */
          const first = await hyperVBaseOf({
            host: await hostEntry(),
            onLine: function collect(line,) {
              firstLines.push(line,);
            },
          },);
          expect(first,).toContain(HYPERV_BASE_FOLDER_NAME,);
          expect(first.includes('/ubuntu-26.04-amd64',),).toBe(true,);
          expect(first.endsWith('.vhdx',),).toBe(true,);
          expect(firstLines.some(function making(line,) {
            return line.startsWith('making the Hyper-V base',);
          },),).toBe(true,);
          expect(firstLines.some(function made(line,) {
            return line.startsWith('made the Hyper-V base',);
          },),).toBe(true,);
          expect(await readFile(first, 'utf8',),).toBe(VHDX_BYTES,);
          /**
           Record the maker wrote beside the base.
           */
          const record = parseHyperVBaseRecord(await readFile(
            `${first}.json`,
            'utf8',
          ),);
          expect(typeof record,).toBe('object',);
          if ((typeof record) === 'object')
            expect(record.sha256,).toBe(sha256Of(VHDX_BYTES,),);
          expect((await stat(first,)).mode & 0o222,).toBe(0,);
          expect(
            await readdir(baseFolderOf(root,),),
          ).not.toContain(HYPERV_BASE_MAKING_FILE,);
          /**
           Second call's lines.
           */
          const secondLines: string[] = [];
          /**
           Path the second call answered.
           */
          const second = await hyperVBaseOf({
            host: await hostEntry(),
            onLine: function collect(line,) {
              secondLines.push(line,);
            },
          },);
          expect(second,).toBe(first,);
          expect(secondLines.some(function note(line,) {
            return line.startsWith('no fresh Hyper-V dev-tools base',);
          },),).toBe(true,);
          /**
           Copies the stand-in scp logged.
           */
          const copied = (await readFile(
            join(
              state,
              'scp-calls.log',
            ),
            'utf8',
          ))
            .split('\n',)
            .filter(Boolean,);
          expect(copied.length,).toBe(1,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'tells a second caller in one line that it waits and makes nothing twice',
      fn: async () => {
        const { root, state, } = await worldOf();
        process.env.MVM_FAKE_SCP_DELAY_MS = '700';
        using _unsetDelay = {
          [Symbol.dispose](): void {
            Reflect.deleteProperty(process.env, 'MVM_FAKE_SCP_DELAY_MS',);
          },
        };
        await withEnv(envOf({ root, state, },), async () => {
          /**
           First caller's lines.
           */
          const firstLines: string[] = [];
          /**
           Second caller's lines.
           */
          const secondLines: string[] = [];
          /**
           Both calls running at once.
           */
          const host = await hostEntry();
          /**
           Answers once the first call holds the host and starts making the base.
           */
          const firstMakes = Promise.withResolvers<void>();
          const firstCall = hyperVBaseOf({
            host,
            onLine: function collect(line,) {
              firstLines.push(line,);
              if (line.startsWith('making the Hyper-V base',))
                firstMakes.resolve();
            },
          },);
          // A first call that ends without making the base ends the wait too, and the checks of its lines then fail.
          await Promise.race([
            firstMakes.promise,
            firstCall,
          ],);
          const secondCall = hyperVBaseOf({
            host,
            onLine: function collect(line,) {
              secondLines.push(line,);
            },
          },);
          /**
           Both paths answered.
           */
          const [first, second,] = await Promise.all([
            firstCall,
            secondCall,
          ],);
          expect(second,).toBe(first,);
          expect(secondLines.some(function waiting(line,) {
            return line.startsWith('waiting for the Hyper-V base on host x13-win',);
          },),).toBe(true,);
          expect(firstLines.filter(function making(line,) {
            return line.startsWith('making the Hyper-V base',);
          },),).toHaveLength(1,);
          /**
           Copies the stand-in scp logged.
           */
          const copied = (await readFile(
            join(
              state,
              'scp-calls.log',
            ),
            'utf8',
          ))
            .split('\n',)
            .filter(Boolean,);
          expect(copied.length,).toBe(1,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'names and clears the half-made base a maker that died left',
      fn: async () => {
        const { root, state, } = await worldOf();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           Base folder of the stand-in host.
           */
          const folder = baseFolderOf(root,);
          /**
           Base file name a dead maker left.
           */
          const deadName = 'ubuntu-26.04-amd64-20260101T000000Z.vhdx';
          await writeFile(
            join(
              folder,
              deadName,
            ),
            'half uploaded bytes',
          );
          await writeFile(
            join(
              folder,
              HYPERV_BASE_MAKING_FILE,
            ),
            JSON.stringify({
              fileName: deadName,
              startedAt: '2026-01-01T00:00:00.000Z',
            },),
          );
          /**
           Lines the next call printed.
           */
          const lines: string[] = [];
          /**
           Path the next call answered.
           */
          const path = await hyperVBaseOf({
            host: await hostEntry(),
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(lines.some(function clearing(line,) {
            return line.includes('clearing the half-made Hyper-V base')
              && line.includes(deadName,);
          },),).toBe(true,);
          expect(path.endsWith(deadName,),).toBe(false,);
          expect(await readdir(folder,),).not.toContain(deadName,);
          expect(await readdir(folder,),).not.toContain(HYPERV_BASE_MAKING_FILE,);
          expect(await readFile(path, 'utf8',),).toBe(VHDX_BYTES,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'renews a base older than a day beside the run and keeps it until no child stands on it',
      fn: async () => {
        const { root, state, } = await worldOf();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           Base folder of the stand-in host.
           */
          const folder = baseFolderOf(root,);
          /**
           Hours the seeded base is old, past the one-day renewal age.
           */
          const OLD_HOURS = 25;
          /**
           Old base file name.
           */
          const oldName = 'ubuntu-26.04-amd64-20251101T000000Z.vhdx';
          /**
           Old base path.
           */
          const oldPath = await seedBase({
            bytes: 'old base bytes',
            fileName: oldName,
            folder,
            madeAt: new Date(
              Date.now() - (OLD_HOURS * 3_600_000),
            ).toISOString(),
          },);
          /**
           Lines the call printed.
           */
          const lines: string[] = [];
          /**
           Path the call answered.
           */
          const path = await hyperVBaseOf({
            host: await hostEntry(),
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(path,).toBe(oldPath,);
          expect((await readdir(folder,)).includes(oldName,),).toBe(true,);
          expect(lines.some(function note(line,) {
            return line.startsWith('no fresh Hyper-V dev-tools base',);
          },),).toBe(true,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'spares the newest plain base and removes older plain and tool bases when no child stands',
      fn: async () => {
        const { root, state, } = await worldOf();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           Digest of the recipe this checkout makes.
           */
          const digest = await hyperVBaseDigestOf();
          if ((typeof digest) === 'symbol')
            throw new Error('the worktree holds no lock digest',);
          /**
           Base folder of the stand-in host.
           */
          const folder = baseFolderOf(root,);
          /**
           Old plain base file name.
           */
          const oldPlain = 'ubuntu-26.04-amd64-20251101T000000Z.vhdx';
          const oldPlainPath = await seedBase({
            bytes: 'old plain bytes',
            fileName: oldPlain,
            folder,
            madeAt: new Date(Date.now() - (31 * 86_400_000)).toISOString(),
          },);
          /**
           Newest plain base file name.
           */
          const newPlain = 'ubuntu-26.04-amd64-20251220T000000Z.vhdx';
          await seedBase({
            bytes: 'new plain bytes',
            fileName: newPlain,
            folder,
            madeAt: new Date(Date.now() - (86_400_000)).toISOString(),
          },);
          /**
           Old tool base file name.
           */
          const oldTool = 'ubuntu-26.04-amd64-20251226T000000Z-aaaaaaaaaaaa.vhdx';
          const oldToolPath = await seedBase({
            bytes: 'old tool bytes',
            fileName: oldTool,
            folder,
            madeAt: new Date(Date.now() - (25 * 3_600_000)).toISOString(),
          },);
          await writeFile(`${oldToolPath}.json`, JSON.stringify({
            digest: 'b'.repeat(32,),
            fileName: oldTool,
            madeAt: new Date(Date.now() - (25 * 3_600_000)).toISOString(),
            sha256: sha256Of('old tool bytes',),
            size: Buffer.byteLength('old tool bytes',),
          },),);
          /**
           Young tool base of another recipe, kept despite the newer current one.
           */
          const youngOther = 'ubuntu-26.04-amd64-20261227T000000Z-cccccccccccc.vhdx';
          const youngOtherPath = await seedBase({
            bytes: 'young other bytes',
            fileName: youngOther,
            folder,
            madeAt: new Date(Date.now() - 3_600_000).toISOString(),
          },);
          await writeFile(`${youngOtherPath}.json`, JSON.stringify({
            digest: 'c'.repeat(32,),
            fileName: youngOther,
            madeAt: new Date(Date.now() - 3_600_000).toISOString(),
            sha256: sha256Of('young other bytes',),
            size: Buffer.byteLength('young other bytes',),
          },),);
          /**
           Fresh base of the current recipe.
           */
          const newName = 'ubuntu-26.04-amd64-20261226T000000Z-0123456789ab.vhdx';
          const newPath = await seedBase({
            bytes: 'new base bytes',
            fileName: newName,
            folder,
            madeAt: new Date().toISOString(),
          },);
          await writeFile(`${newPath}.json`, JSON.stringify({
            digest,
            fileName: newName,
            madeAt: new Date().toISOString(),
            sha256: sha256Of('new base bytes',),
            size: Buffer.byteLength('new base bytes',),
          },),);
          const lines: string[] = [];
          const path = await hyperVBaseOf({
            host: await hostEntry(),
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(path,).toBe(newPath,);
          const names = await readdir(folder,);
          expect(names.includes(newPlain,),).toBe(true,);
          expect(names.includes(oldPlain,),).toBe(false,);
          expect(names.includes(oldTool,),).toBe(false,);
          expect(names.includes(youngOther,),).toBe(true,);
          expect(oldPlainPath,).not.toBe(newPlain,);
          expect(lines.some(function kept(line,) {
            return line.includes('kept the newest plain Hyper-V base',)
              && line.includes(newPlain,);
          },),).toBe(true,);
          expect(lines.some(function removed(line,) {
            return line.includes('removed the old Hyper-V base',)
              && line.includes(oldPlain,);
          },),).toBe(true,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'hands out the recipe tools base when one stands even beside a younger plain base',
      fn: async () => {
        const { root, state, } = await worldOf();
        await withEnv(envOf({ root, state, },), async () => {
          const digest = await hyperVBaseDigestOf();
          if ((typeof digest) === 'symbol')
            throw new Error('the worktree holds no lock digest',);
          const folder = baseFolderOf(root,);
          const plainName = 'ubuntu-26.04-amd64-20261227T000000Z.vhdx';
          await seedBase({
            bytes: 'plain bytes',
            fileName: plainName,
            folder,
            madeAt: new Date().toISOString(),
          },);
          const toolName = 'ubuntu-26.04-amd64-20261226T000000Z-0123456789ab.vhdx';
          const toolPath = await seedBase({
            bytes: 'tool bytes',
            fileName: toolName,
            folder,
            madeAt: new Date(Date.now() - 3_600_000).toISOString(),
          },);
          await writeFile(`${toolPath}.json`, JSON.stringify({
            digest,
            fileName: toolName,
            madeAt: new Date(Date.now() - 3_600_000).toISOString(),
            sha256: sha256Of('tool bytes',),
            size: Buffer.byteLength('tool bytes',),
          },),);
          const path = await hyperVBaseOf({
            host: await hostEntry(),
            onLine: function ignore() {},
          },);
          expect(path,).toBe(toolPath,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'keeps an old base while a child disk names it as its parent',
      fn: async () => {
        const { root, state, } = await worldOf();
        await withEnv(envOf({ root, state, },), async () => {
          /**
           Digest of the recipe this checkout makes.
           */
          const digest = await hyperVBaseDigestOf();
          if ((typeof digest) === 'symbol')
            throw new Error('the worktree holds no lock digest',);
          /**
           Base folder of the stand-in host.
           */
          const folder = baseFolderOf(root,);
          /**
           Old tool base file name.
           */
          const oldName = 'ubuntu-26.04-amd64-20251220T000000Z-aaaaaaaaaaaa.vhdx';
          /**
           Old base path a child disk stands on.
           */
          const oldPath = await seedBase({
            bytes: 'old base bytes',
            fileName: oldName,
            folder,
            madeAt: new Date(
              Date.now() - (86_400_000),
            ).toISOString(),
          },);
          await writeFile(`${oldPath}.json`, JSON.stringify({
            digest: 'b'.repeat(32,),
            fileName: oldName,
            madeAt: new Date(Date.now() - 86_400_000).toISOString(),
            sha256: sha256Of('old base bytes',),
            size: Buffer.byteLength('old base bytes',),
          },),);
          /**
           Fresh base of the current recipe.
           */
          const newName = 'ubuntu-26.04-amd64-20261226T000000Z-0123456789ab.vhdx';
          const newPath = await seedBase({
            bytes: 'new base bytes',
            fileName: newName,
            folder,
            madeAt: new Date().toISOString(),
          },);
          await writeFile(
            `${newPath}.json`,
            JSON.stringify({
              digest,
              fileName: newName,
              madeAt: new Date().toISOString(),
              sha256: sha256Of('new base bytes',),
              size: Buffer.byteLength('new base bytes',),
            },),
          );
          /**
           Folder of a machine whose differencing disk stands on the old base.
           */
          const machineFolder = join(
            root,
            'some-machine',
          );
          await mkdir(
            machineFolder,
            { recursive: true, },
          );
          /**
           Stand-in differencing disk.
           */
          const child = join(
            machineFolder,
            'disk.vhdx',
          );
          await writeFile(
            child,
            'child bytes',
          );
          await writeFile(
            `${child}.parent`,
            oldPath,
          );
          /**
           Lines the call printed.
           */
          const lines: string[] = [];
          /**
           Path the call answered.
           */
          const path = await hyperVBaseOf({
            host: await hostEntry(),
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(path,).toBe(newPath,);
          expect((await readdir(folder,)).includes(oldName,),).toBe(true,);
          expect(lines.some(function kept(line,) {
            return line.includes('kept the old Hyper-V base',)
              && line.includes(oldName,);
          },),).toBe(true,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'refuses a wrong checksum in one line and leaves nothing',
      fn: async () => {
        const { root, state, } = await worldOf('wrong-hash',);
        await withEnv(envOf({ root, state, },), async () => {
          /**
           What the call threw.
           */
          let refused: unknown;
          try {
            await hyperVBaseOf({
              host: await hostEntry(),
              onLine: function ignore() {},
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(refused,).toBeInstanceOf(Error,);
          /**
           Error text.
           */
          const {message} = (refused as Error);
          expect(message,).toContain('checksum mismatch',);
          expect(message.includes('\n',),).toBe(false,);
          /**
           Entries left in the base folder.
           */
          const entries = await readdir(baseFolderOf(root,),);
          expect(entries.filter(function baseDisk(entry,) {
            return entry.endsWith('.vhdx',) || entry.endsWith('.json',);
          },),).toEqual([],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'parses a base record and answers a sentinel for text that is not one',
      fn: async () => {
        expect(parseHyperVBaseRecord('not json',),).toBe(NOT_HYPERV_BASE_RECORD,);
        expect(parseHyperVBaseRecord('{"fileName":"a"}',),).toBe(NOT_HYPERV_BASE_RECORD,);
        expect(
          parseHyperVBaseRecord(JSON.stringify({
            fileName: 'a.vhdx',
            madeAt: '2026-12-25T22:00:00.000Z',
            sha256: 'abc',
            size: 12,
          },),),
        ).toEqual({
          fileName: 'a.vhdx',
          madeAt: '2026-12-25T22:00:00.000Z',
          sha256: 'abc',
          size: 12,
        },);
      },
    },),
  ],
},);

server.close();
