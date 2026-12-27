/**
 The Windows dev-tools base under Hyper-V against the shared ssh stand-in: a
 create never waits for a bake while any Windows base stands, a bake makes a
 layer over the plain base and keeps the plain one whole, a failed or cut-off
 bake leaves its machine, disk and folder behind neither, old bases follow the
 Linux removal rule and a base a machine stands on stays, a renewed tool list
 bakes over the same plain base without repeating the Windows installation, the
 host calls carry their own deadlines, and neither the base nor its script
 carries a host path, the host alias or the base password.

 Every stand-in answer is emulated here and no claim about real Windows rests on
 it.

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
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

//region Disposable home and runtime folder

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
  'mvm-hyperv-wintools-',
),);

/**
 Short runtime folder a hold socket path fits in.
 */
const SHORT_RUNTIME = await mkdtemp(join(
  homedir(),
  'temp',
  'agent',
  'mwt-',
),);

/**
 Home directory for this test process, set before the package loads.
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
  HOSTS_FILE_ENV,
  HYPERV_BASE_FOLDER_NAME,
  MS_PER_DAY,
  WINDOWS_MACHINE_MARKER_FILE,
  bakeWindowsBaseDevTools,
  baseFileNameAtWindows,
  windowsBaseDevToolsDigestOf,
  windowsBaseDevToolsRecipeOf,
  windowsBaseOf,
} = await import('../../../dist/final/node/index.mjs');

//endregion Disposable home and runtime folder

//region Fixtures

/**
 Stand-in ssh and scp program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  '../hosts/fixture.ssh-stand-in.ts',
);

/**
 Alias the stand-in world answers under.
 */
const HOST_ALIAS = 'win-host';

/**
 Host entry the maker is asked for.
 */
const HOST_ENTRY = {
  alias: HOST_ALIAS,
  backends: ['hyper-v',],
} as const;

/**
 Repository lock file the recipe pins read, copied into scratch folders so a
 case's changed pins reach no other case.
 */
const REPOSITORY_LOCK = join(
  import.meta.dirname,
  '../../../../../../chromapm.lock.json',
);

/**
 A base password made up for the stand-in's credentials file, standing for no
 real base.
 */
const STAND_IN_PASSWORD = 'Stand-In-Password-1234';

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
 Environment installed for every call of one case.

 @param options - host root, ssh state folder, lock folder and extra variables

 @returns variables to set
 */
function envOf({
  extra,
  lockRoot,
  root,
  state,
}: {
  readonly root: string;
  readonly state: string;
  readonly lockRoot: string;
  readonly extra?: Readonly<Record<string, string>>;
},): Readonly<Record<string, string>> {
  return {
    [HOST_ROOT_FOLDER_ENV]: root,
    [HOST_SCP_COMMAND_ENV]: JSON.stringify([
      process.execPath,
      SSH_STAND_IN,
      '--scp',
    ],),
    [HOSTS_FILE_ENV]: join(
      state,
      'hosts.jsonc',
    ),
    MVM_DEV_TOOLS_LOCK_ROOT: lockRoot,
    MVM_FAKE_HOST_ALIAS: HOST_ALIAS,
    MVM_FAKE_SCP_LOG: join(
      state,
      'scp-calls.log',
    ),
    MVM_FAKE_SSH_DIR: state,
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([
      process.execPath,
      SSH_STAND_IN,
    ],),
    MVM_HYPER_V_WINDOWS_BASE_BAKE_START: '0',
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
    ...extra,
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
 Writes one folder holding a lock file with the pins the recipe reads.

 @param name - folder name inside the case

 @param changeNodeRelease - node version word to write instead of the lock's own, when given

 @returns lock folder path
 */
async function lockRootOf({
  changeNodeRelease,
  folder,
}: {
  readonly folder: string;
  readonly changeNodeRelease?: string;
},): Promise<string> {
  /**
   Folder holding the lock copy.
   */
  const lockRoot = join(
    folder,
    'lock',
  );
  await mkdir(
    lockRoot,
    { recursive: true, },
  );
  /**
   Lock text read from this checkout.
   */
  const text = await readFile(REPOSITORY_LOCK, 'utf8',);
  /**
   Lock text this case uses.
   */
  const finalText = (changeNodeRelease === undefined)
    ? text
    : (function changed(): string {
      /**
       Parsed lock value.
       */
      const parsed = JSON.parse(text,) as {
        tools: Record<string, { version?: string; }>;
      };
      /**
       Node row of the lock.
       */
      const nodeRow = parsed.tools.node;
      if ((nodeRow === undefined) || ((typeof nodeRow.version) !== 'string'))
        throw new Error('the lock holds no node row',);
      nodeRow.version = changeNodeRelease;
      return JSON.stringify(parsed,);
    })();
  await writeFile(
    join(
      lockRoot,
      'chromapm.lock.json',
    ),
    finalText,
  );
  return lockRoot;
}

/**
 Writes a stand-in `systemd-run` that records its arguments and exits 0.

 @param state - stand-in state folder

 @returns executable folder and call log path
 */
async function fakeSystemdRunOf({
  state,
}: {
  readonly state: string;
},): Promise<{
  readonly bin: string;
  readonly log: string;
}> {
  /**
   Folder holding the stand-in executable.
   */
  const bin = join(
    state,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  /**
   Path of the stand-in executable.
   */
  const path = join(
    bin,
    'systemd-run',
  );
  await writeFile(
    path,
    `#!${process.execPath}
const { appendFileSync } = require('node:fs');
appendFileSync(process.env.MVM_FAKE_SYSTEMD_RUN_LOG, JSON.stringify(process.argv.slice(2)) + '\\n');
`,
  );
  await chmod(
    path,
    0o700,
  );
  return {
    bin,
    log: join(
      state,
      'systemd-run-calls.jsonl',
    ),
  };
}

/**
 Builds one fresh stand-in world for a case.

 @param options - world flags

 @returns host root, ssh state folder and lock folder
 */
async function worldOf(options: {
  readonly toolsBakeFailAt?: string;
  readonly toolsInstallDelayMs?: number;
  readonly toolsInstallFail?: boolean;
} = {},): Promise<{
  readonly lockRoot: string;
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
      `${HOST_ALIAS}.json`,
    ),
    JSON.stringify(options,),
  );
  await writeFile(
    join(
      state,
      'hosts.jsonc',
    ),
    JSON.stringify({ hosts: { [HOST_ALIAS]: { backends: ['hyper-v',], }, }, },),
  );
  return {
    lockRoot: await lockRootOf({ folder, },),
    root,
    state,
  };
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
 Writes a whole base and its record, as a past bake or maker left it.

 @param options - base folder, file name, made moment, bytes and recipe digest

 @returns base disk path
 */
async function seedBase({
  bytes = 'stand-in windows base disk bytes\n',
  digest,
  fileName,
  folder,
  madeAt,
}: {
  readonly folder: string;
  readonly fileName: string;
  readonly madeAt: string;
  readonly bytes?: string;
  readonly digest?: string;
}): Promise<{
  readonly path: string;
  readonly sha256: string;
  readonly size: number;
}> {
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
  /**
   Length of the seeded bytes.
   */
  const size = Buffer.byteLength(bytes,);
  /**
   Digest the seeded bytes carry.
   */
  const sha256 = sha256Of(bytes,);
  await writeFile(
    `${path}.json`,
    JSON.stringify({
      ...(digest === undefined ? {} : { digest, }),
      fileName,
      madeAt,
      sha256,
      size,
    },),
  );
  return {
    path,
    sha256,
    size,
  };
}

/**
 Writes the credentials file a bake's host scripts read.

 @param folder - base folder path
 */
async function seedCredentials(folder: string,): Promise<void> {
  await writeFile(
    join(
      folder,
      'windows-credentials.json',
    ),
    JSON.stringify({ password: STAND_IN_PASSWORD, },),
  );
}

/**
 Stand-in host's machine records file for the case's alias.

 @param state - ssh state folder

 @returns path of the stand-in machine list
 */
function vmsFileOf(state: string,): string {
  return join(
    state,
    HOST_ALIAS,
    'hyperv-vms.json',
  );
}

/**
 Reads the stand-in host's machine records.

 @param state - ssh state folder

 @returns machine records, empty when none were written
 */
async function vmsOf(state: string,): Promise<readonly Record<string, unknown>[]> {
  try {
    return JSON.parse(await readFile(vmsFileOf(state,), 'utf8',),) as Record<string, unknown>[];
  }
  catch (error: unknown) {
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 Guest file path inside the stand-in guest's filesystem.

 @param state - ssh state folder

 @param guestPath - Windows guest path

 @returns stand-in host path
 */
function guestFileOf({
  guestPath,
  state,
}: {
  readonly state: string;
  readonly guestPath: string;
}): string {
  /**
   Path with separators normalized and the drive colon removed.
   */
  const normalized = guestPath.replaceAll(
    '\\',
    '/',
  )
    .replaceAll(
    ':',
    '',
    );
  return join(
    state,
    HOST_ALIAS,
    'hyperv-guest',
    normalized.split('/',)
      .filter(function nonEmpty(part,) {
        return part !== '';
      },)
      .join('/',),
  );
}

//endregion Fixtures

await describe({
  name: 'Windows dev-tools base',
  concurrency: 1,
  children: [
    it({
      name: 'never waits for a bake while any Windows base stands and prefers a base of its own recipe',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        /**
         Plain base standing, fresh, older than nothing.
         */
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          /**
           Digest this checkout's recipe carries over the plain base.
           */
          const digest = await windowsBaseDevToolsDigestOf({
            plain: {
              fileName: plainName,
              size: plain.size,
            },
          },);
          if ((typeof digest) === 'symbol')
            throw new Error('the checkout holds no lock digest',);
          /**
           Tool base carrying this checkout's recipe.
           */
          const toolName = baseFileNameAtWindows({
            digest,
            madeAt: new Date(),
          },);
          const tool = await seedBase({
            digest,
            fileName: toolName,
            folder,
            madeAt: new Date(Date.now() + 1_000,).toISOString(),
          },);
          /**
           Lines the call printed.
           */
          const lines: string[] = [];
          const chosen = await windowsBaseOf({
            host: HOST_ENTRY,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(chosen,).toBe(tool.path,);
          expect(chosen,).not.toBe(plain.path,);
          expect(lines.some(function waited(line,) {
            return line.startsWith('no fresh Hyper-V Windows dev-tools base',);
          },),).toBe(false,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'uses a plain base at once with one line saying a bake starts beside it',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          const lines: string[] = [];
          const chosen = await windowsBaseOf({
            host: HOST_ENTRY,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(chosen.endsWith(plainName,),).toBe(true,);
          expect(lines.some(function note(line,) {
            return line.startsWith('no fresh Hyper-V Windows dev-tools base',)
              && line.includes(plainName,)
              && (line.includes('could not start a Windows dev-tools base bake') || line.includes('started a Windows dev-tools base bake'));
          },),).toBe(true,);
          /**
           Disks standing after the call.
           */
          const disks = (await readdir(folder,))
            .filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },);
          expect(disks,).toEqual([plainName,],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'bakes a dev-tools layer over the plain base, keeps the plain base whole and leaves no machine, folder or guest secret',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          const digest = await windowsBaseDevToolsDigestOf({
            plain: {
              fileName: plainName,
              size: plain.size,
            },
          },);
          if ((typeof digest) === 'symbol')
            throw new Error('the checkout holds no lock digest',);
          const lines: string[] = [];
          const baked = await bakeWindowsBaseDevTools({
            alias: HOST_ALIAS,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(baked,).toContain(`-${digest.slice(0, 12,)}.vhdx`,);
          /**
           Record the bake wrote beside the finished base.
           */
          const recordText = await readFile(
            `${baked}.json`,
            'utf8',
          );
          const record = JSON.parse(recordText,) as {
            digest: string;
            fileName: string;
            madeAt: string;
            sha256: string;
            size: number;
          };
          expect(record.digest,).toBe(digest,);
          expect(record.size,).toBe((await stat(baked,)).size,);
          expect(record.sha256,).toHaveLength(64,);
          expect((await stat(baked,)).mode & 0o222,).toBe(0,);
          expect(lines.some(function made(line,) {
            return line.startsWith('made the Windows dev-tools base');
          },),).toBe(true,);
          /**
           Files standing in the base folder.
           */
          const entries = await readdir(folder,);
          const disks = entries.filter(function disk(name,) {
            return name.endsWith('.vhdx',);
          },);
          expect(disks.toSorted(function byName(left, right) {
            return left.localeCompare(right,);
          },),).toEqual([
            plainName,
            baked.slice(
              Math.max(
                baked.lastIndexOf('/'),
                baked.lastIndexOf('\\',),
              ) + 1,
            ),
          ].toSorted(function byName(left, right) {
            return left.localeCompare(right,);
          },),);
          expect(entries.includes('making-tools.json',),).toBe(false,);
          expect(entries.filter(function work(name,) {
            return name.startsWith('mvm-windows-tools-',);
          },),).toEqual([],);
          expect(await readFile(plain.path, 'utf8',),)
            .toBe('stand-in windows base disk bytes\n',);
          expect(await vmsOf(state,),).toEqual([],);
          /**
           Guest manifest the recipe wrote.
           */
          const manifest = await readFile(
            guestFileOf({
              guestPath: String.raw`C:\mvm-dev-tools\manifest`,
              state,
            },),
            'utf8',
          );
          expect(manifest,).toContain(`digest=${digest}`,);
          expect(manifest,).toContain('git=',);
          expect(manifest,).toContain('node=',);
          /**
           Recipe script actually pushed into the guest.
           */
          const pushed = await readFile(
            join(
              state,
              HOST_ALIAS,
              'tools-pushed-recipe.ps1',
            ),
            'utf8',
          );
          for (const forbidden of [
            root,
            lockRoot,
            HOST_ALIAS,
            STAND_IN_PASSWORD,
            'C:\\Users\\',
            '/home/',
          ])
            expect(pushed.includes(forbidden,),).toBe(false,);
          for (const forbidden of [
            root,
            HOST_ALIAS,
            STAND_IN_PASSWORD,
          ]) {
            expect(recordText.includes(forbidden,),).toBe(false,);
            expect(manifest.includes(forbidden,),).toBe(false,);
          }
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'leaves the old base whole and no machine, disk or folder behind when the bake fails',
      fn: async () => {
        for (const failAt of ['copy', 'machine', 'install', 'finish',]) {
          // oxlint-disable-next-line no-await-in-loop -- each failure case is built in turn
          const { lockRoot, root, state, } = await worldOf({ toolsBakeFailAt: failAt, },);
          const folder = baseFolderOf(root,);
          const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
          // oxlint-disable-next-line no-await-in-loop -- each failure case is built in turn
          const plain = await seedBase({
            fileName: plainName,
            folder,
            madeAt: new Date().toISOString(),
          },);
          // oxlint-disable-next-line no-await-in-loop -- each failure case is built in turn
          await seedCredentials(folder,);
          // oxlint-disable-next-line no-await-in-loop -- each failure case is built in turn
          await withEnv(envOf({ lockRoot, root, state, },), async () => {
            let caught: unknown;
            try {
              await bakeWindowsBaseDevTools({
                alias: HOST_ALIAS,
                onLine: function ignore() {},
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect(await readFile(plain.path, 'utf8',),)
              .toBe('stand-in windows base disk bytes\n',);
            const entries = await readdir(folder,);
            expect(entries.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },),).toEqual([plainName,],);
            expect(entries.filter(function record(name,) {
              return name.endsWith('.vhdx.json',);
            },),).toEqual([`${plainName}.json`,],);
            expect(entries).toContain('windows-credentials.json',);
            expect(entries.filter(function work(name,) {
              return name.startsWith('mvm-windows-tools-',);
            },),).toEqual([],);
            expect(entries.includes('making-tools.json',),).toBe(false,);
            expect(await vmsOf(state,),).toEqual([],);
          },);
        }
      },
      timeout: 120_000,
    },),
    it({
      name: 'clears what a cut-off bake left before baking and keeps the old base whole',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        /**
         File name of the tool base the dead bake named.
         */
        const deadName = 'windows-server-2025-eval-20261226T000000Z-aaaaaaaaaaaa.vhdx';
        const workFolder = join(
          folder,
          'mvm-windows-tools-dead',
        );
        const diskPath = join(
          workFolder,
          'disk.vhdx',
        );
        const machineFolder = join(
          workFolder,
          'machine',
        );
        await mkdir(
          machineFolder,
          { recursive: true, },
        );
        await writeFile(
          diskPath,
          'half copied disk bytes\n',
        );
        await writeFile(
          join(
            folder,
            deadName,
          ),
          'half baked base bytes\n',
        );
        await writeFile(
          join(
            folder,
            'making-tools.json',
          ),
          JSON.stringify({
            diskPath,
            fileName: deadName,
            machineFolder,
            startedAt: '2026-12-26T00:00:00.000Z',
            workFolder,
          },),
        );
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          const lines: string[] = [];
          const baked = await bakeWindowsBaseDevTools({
            alias: HOST_ALIAS,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(lines.some(function cleared(line,) {
            return line.includes('clearing the half-baked Windows dev-tools base',)
              && line.includes(deadName,);
          },),).toBe(true,);
          const entries = await readdir(folder,);
          expect(entries.includes(deadName,),).toBe(false,);
          expect(entries.includes('making-tools.json',),).toBe(false,);
          expect(entries.filter(function work(name,) {
            return name.startsWith('mvm-windows-tools-',);
          },),).toEqual([],);
          expect((await readdir(folder,)).includes(plainName,),).toBe(true,);
          expect(await readFile(plain.path, 'utf8',),)
            .toBe('stand-in windows base disk bytes\n',);
          expect(baked.includes(deadName,),).toBe(false,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'removes old bases by the Linux rule and keeps one a machine disk stands on',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        const now = Date.now();
        /**
         Old plain base, older than the one spared.
         */
        const oldPlain = 'windows-server-2025-eval-20250101T000000Z.vhdx';
        await seedBase({
          bytes: 'very old plain bytes\n',
          fileName: oldPlain,
          folder,
          madeAt: new Date(now - (31 * MS_PER_DAY),).toISOString(),
        },);
        /**
         Newest plain base, which stays for the next bake.
         */
        const newestPlain = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          bytes: 'plain base disk bytes\n',
          fileName: newestPlain,
          folder,
          madeAt: new Date(now - 60_000,).toISOString(),
        },);
        /**
         Old tool base of another recipe, older than a day.
         */
        const oldTool = 'windows-server-2025-eval-20251201T000000Z-bbbbbbbbbbbb.vhdx';
        const oldToolPath = await seedBase({
          bytes: 'old tool base bytes\n',
          digest: 'b'.repeat(32,),
          fileName: oldTool,
          folder,
          madeAt: new Date(now - (2 * MS_PER_DAY),).toISOString(),
        },);
        /**
         Machine folder with a differencing disk standing on the old tool base.
         */
        const machineFolder = join(
          root,
          'mvm-old-machine',
        );
        await mkdir(
          machineFolder,
          { recursive: true, },
        );
        /**
         Stand-in differencing disk of a machine.
         */
        const childDisk = join(
          machineFolder,
          'disk.vhdx',
        );
        await writeFile(
          childDisk,
          'child disk bytes\n',
        );
        await writeFile(
          `${childDisk}.parent`,
          oldToolPath.path,
        );
        await writeFile(
          join(
            machineFolder,
            WINDOWS_MACHINE_MARKER_FILE,
          ),
          JSON.stringify({
            computerName: 'mvm-old-machine',
            credentialsPath: join(
              folder,
              'windows-credentials.json',
            ),
          },),
        );
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          const digest = await windowsBaseDevToolsDigestOf({
            plain: {
              fileName: newestPlain,
              size: plain.size,
            },
          },);
          if ((typeof digest) === 'symbol')
            throw new Error('the checkout holds no lock digest',);
          /**
           Fresh tool base of this checkout's recipe.
           */
          const newTool = baseFileNameAtWindows({
            digest,
            madeAt: new Date(),
          },);
          const newToolPath = await seedBase({
            digest,
            fileName: newTool,
            folder,
            madeAt: new Date().toISOString(),
          },);
          const lines: string[] = [];
          const chosen = await windowsBaseOf({
            host: HOST_ENTRY,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
          expect(chosen,).toBe(newToolPath.path,);
          const names = await readdir(folder,);
          expect(names.includes(newestPlain,),).toBe(true,);
          expect(names.includes(oldPlain,),).toBe(false,);
          expect(names.includes(oldTool,),).toBe(true,);
          expect(names.includes(childDisk,),).toBe(false,);
          expect(lines.some(function kept(line,) {
            return line.includes('kept the old Hyper-V base',)
              && line.includes(oldTool,);
          },),).toBe(true,);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'bakes a new layer over the same plain base when the tool list changes and removes the old layer',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          fileName: plainName,
          folder,
          madeAt: '2026-12-27T00:00:00.000Z',
        },);
        const plainRecordBefore = await readFile(
          `${plain.path}.json`,
          'utf8',
        );
        await seedCredentials(folder,);
        /**
         Lock folder whose tool list changed.
         */
        const changedLockRoot = await lockRootOf({
          changeNodeRelease: '99.9.9',
          folder: await mkdtemp(join(SCRATCH, 'changed-lock-',),),
        },);
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          const first = await bakeWindowsBaseDevTools({
            alias: HOST_ALIAS,
            onLine: function ignore() {},
          },);
          /**
           Record of the first layer, made older than a day so the removal rule
           takes it once the new layer stands.
           */
          const firstRecord = JSON.parse(
            await readFile(`${first}.json`, 'utf8',),
          ) as Record<string, unknown>;
          firstRecord.madeAt = new Date(Date.now() - (2 * MS_PER_DAY),).toISOString();
          await writeFile(`${first}.json`, JSON.stringify(firstRecord,),);
          await withEnv({ MVM_DEV_TOOLS_LOCK_ROOT: changedLockRoot, }, async () => {
            /**
             Digest the changed tool list carries over the same plain base.
             */
            const newDigest = await windowsBaseDevToolsDigestOf({
              plain: {
                fileName: plainName,
                size: plain.size,
              },
            },);
            if ((typeof newDigest) === 'symbol')
              throw new Error('the changed lock holds no digest',);
            const lines: string[] = [];
            const second = await bakeWindowsBaseDevTools({
              alias: HOST_ALIAS,
              onLine: function collect(line,) {
                lines.push(line,);
              },
            },);
            expect(second,).not.toBe(first,);
            expect(second,).toContain(`-${newDigest.slice(0, 12,)}.vhdx`,);
            /**
             Whole bases standing after the second bake.
             */
            const names = await readdir(folder,);
            const disks = names.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },);
            expect(disks.toSorted(function byName(left, right) {
              return left.localeCompare(right,);
            },),).toEqual([
              plainName,
              second.slice(
                Math.max(
                  second.lastIndexOf('/'),
                  second.lastIndexOf('\\',),
                ) + 1,
              ),
            ].toSorted(function byName(left, right) {
              return left.localeCompare(right,);
            },),);
            expect(
              names.includes(first.slice(
                Math.max(
                  first.lastIndexOf('/'),
                  first.lastIndexOf('\\',),
                ) + 1,
              ),),
            ).toBe(false,);
            /**
             Plain base record and bytes, unchanged by the second bake.
             */
            expect(await readFile(
              `${plain.path}.json`,
              'utf8',
            ),).toBe(plainRecordBefore,);
            expect(await readFile(plain.path, 'utf8',),)
              .toBe('stand-in windows base disk bytes\n',);
            expect(lines.some(function made(line,) {
              return line.startsWith('made the Windows dev-tools base');
            },),).toBe(true,);
            /**
             Choosing again now prefers the new tool layer.
             */
            const chosen = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            expect(chosen,).toBe(second,);
          },);
        },);
      },
      timeout: 120_000,
    },),
    it({
      name: 'gives the host call that runs the install script a deadline of its own',
      fn: async () => {
        /**
         Milliseconds the stand-in takes to answer the install host call.
         */
        const INSTALL_DELAY_MS = 2_500;
        /**
         Default host command bound, far below the install call's own time.
         */
        const SHORT_DEFAULT_MS = 800;
        const { lockRoot, root, state, } = await worldOf({ toolsInstallDelayMs: INSTALL_DELAY_MS, },);
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        await withEnv(envOf({
          extra: {
            MVM_HOST_COMMAND_TIMEOUT_MS: String(SHORT_DEFAULT_MS,),
          },
          lockRoot,
          root,
          state,
        },), async () => {
          /**
           Digest of the baked layer.
           */
          const digest = await windowsBaseDevToolsDigestOf({
            plain: {
              fileName: plainName,
              size: plain.size,
            },
          },);
          if ((typeof digest) === 'symbol')
            throw new Error('the checkout holds no lock digest',);
          const baked = await bakeWindowsBaseDevTools({
            alias: HOST_ALIAS,
            onLine: function ignore() {},
          },);
          expect(baked,).toContain(`-${digest.slice(0, 12,)}.vhdx`,);
          expect(await readFile(baked, 'utf8',),).toBeTruthy();
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'hands the lock folder the create found to the background bake unit',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        await seedBase({
          fileName: 'windows-server-2025-eval-20261227T000000Z.vhdx',
          folder,
          madeAt: new Date().toISOString(),
        },);
        const fake = await fakeSystemdRunOf({ state, },);
        await withEnv({
          ...envOf({ lockRoot, root, state, },),
          MVM_FAKE_SYSTEMD_RUN_LOG: fake.log,
          MVM_HYPER_V_WINDOWS_BASE_BAKE_START: '1',
          PATH: `${fake.bin}:${process.env.PATH ?? ''}`,
        }, async () => {
          await windowsBaseOf({
            host: HOST_ENTRY,
            onLine: function ignore() {},
          },);
        },);
        const calls = (await readFile(fake.log, 'utf8',))
          .trim()
          .split('\n',)
          .map(function parseCall(line,) {
            return JSON.parse(line,) as string[];
          },);
        expect(calls,).toHaveLength(1,);
        expect(calls[0],).toContain(`--setenv=MVM_WINDOWS_DEV_TOOLS_BAKE_ROOT=${lockRoot}`,);
        expect(calls[0],).toContain('bake-dev-tools-template',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'starts no bake and says so when the create finds no lock file',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        await seedBase({
          fileName: 'windows-server-2025-eval-20261227T000000Z.vhdx',
          folder,
          madeAt: new Date().toISOString(),
        },);
        const noLock = join(
          folder,
          'no-lock',
        );
        await mkdir(
          noLock,
          { recursive: true, },
        );
        const fake = await fakeSystemdRunOf({ state, },);
        const lines: string[] = [];
        await withEnv({
          ...envOf({ lockRoot, root, state, },),
          MVM_DEV_TOOLS_LOCK_ROOT: noLock,
          MVM_FAKE_SYSTEMD_RUN_LOG: fake.log,
          MVM_HYPER_V_WINDOWS_BASE_BAKE_START: '1',
          PATH: `${fake.bin}:${process.env.PATH ?? ''}`,
        }, async () => {
          await windowsBaseOf({
            host: HOST_ENTRY,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
        },);
        expect(lines.some(function noLockLine(line,) {
          return line.includes('no chromapm.lock.json was found',)
            && line.includes('starts no Windows dev-tools base bake');
        },),).toBe(true,);
        expect(await readdir(state,),).not.toContain('systemd-run-calls.jsonl',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'says the last bake failed with its reason and starts the bake again',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf({ toolsBakeFailAt: 'install', },);
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          let caught: unknown;
          try {
            await bakeWindowsBaseDevTools({
              alias: HOST_ALIAS,
              onLine: function ignore() {},
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
        },);
        expect(await readFile(
          join(
            folder,
            'windows-base-bake-failure.json',
          ),
          'utf8',
        ),).toContain('installing the Windows dev tools',);
        const fake = await fakeSystemdRunOf({ state, },);
        const lines: string[] = [];
        await withEnv({
          ...envOf({ lockRoot, root, state, },),
          MVM_FAKE_SYSTEMD_RUN_LOG: fake.log,
          MVM_HYPER_V_WINDOWS_BASE_BAKE_START: '1',
          PATH: `${fake.bin}:${process.env.PATH ?? ''}`,
        }, async () => {
          await windowsBaseOf({
            host: HOST_ENTRY,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
        },);
        expect(lines.some(function failedLine(line,) {
          return line.startsWith(`the last Windows dev-tools base bake on host ${HOST_ALIAS} failed:`,)
            && line.includes('installing the Windows dev tools');
        },),).toBe(true,);
        expect(await readFile(fake.log, 'utf8',),).toContain('--unit=mvm-hyper-v-windows-base-bake',);
        expect(await readdir(folder,),).not.toContain('windows-base-bake-failure.json',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'fails with a sentence, removes machine and disk, and keeps the old base when the guest does not confirm its shutdown',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf({ toolsBakeFailAt: 'shutdown', },);
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          let caught: unknown;
          try {
            await bakeWindowsBaseDevTools({
              alias: HOST_ALIAS,
              onLine: function ignore() {},
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(Error.isError(caught,),).toBe(true,);
          if (Error.isError(caught,))
            expect(caught.message,).toContain('did not confirm its own shutdown',);
        },);
        expect(await readFile(plain.path, 'utf8',),).toBe('stand-in windows base disk bytes\n',);
        const entries = await readdir(folder,);
        expect(entries.filter(function disk(name,) {
          return name.endsWith('.vhdx',);
        },),).toEqual([plainName,],);
        expect(entries.filter(function work(name,) {
          return name.startsWith('mvm-windows-tools-',);
        },),).toEqual([],);
        expect(entries.includes('making-tools.json',),).toBe(false,);
        expect(await vmsOf(state,),).toEqual([],);
      },
      timeout: 60_000,
    },),
    it({
      name: 'succeeds when a native program writes to standard error and exits 0',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf({ toolsBakeFailAt: 'native-stderr', },);
        const folder = baseFolderOf(root,);
        const plain = await seedBase({
          fileName: 'windows-server-2025-eval-20261227T000000Z.vhdx',
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        const lines: string[] = [];
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          await expect(bakeWindowsBaseDevTools({
            alias: HOST_ALIAS,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },),).resolves.toContain('-');
        },);
        expect(await readFile(plain.path, 'utf8',),).toBe('stand-in windows base disk bytes\n',);
        expect(lines.some(function stepDone(line,) {
          return line.includes('mvm dev tools: step done rust');
        },),).toBe(true,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'fails naming the step and exit code when a native program exits 3',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf({ toolsBakeFailAt: 'native-exit-3', },);
        const folder = baseFolderOf(root,);
        await seedBase({
          fileName: 'windows-server-2025-eval-20261227T000000Z.vhdx',
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          let caught: unknown;
          try {
            await bakeWindowsBaseDevTools({
              alias: HOST_ALIAS,
              onLine: function ignore() {},
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(Error.isError(caught,),).toBe(true,);
          if (Error.isError(caught,)) {
            expect(caught.message,).toContain('step rust',);
            expect(caught.message,).toContain('exit code 3',);
            expect(caught.message,).not.toContain('CLIXML',);
          }
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'logs one line per step from the guest install output',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf({ toolsInstallDelayMs: 200, },);
        const folder = baseFolderOf(root,);
        await seedBase({
          fileName: 'windows-server-2025-eval-20261227T000000Z.vhdx',
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        const lines: string[] = [];
        await withEnv(envOf({ lockRoot, root, state, },), async () => {
          await bakeWindowsBaseDevTools({
            alias: HOST_ALIAS,
            onLine: function collect(line,) {
              lines.push(line,);
            },
          },);
        },);
        expect(lines.some(function stepDone(line,) {
          return line.includes('mvm dev tools: step done node 1.2s');
        },),).toBe(true,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'a bake started below a checkout finds the lock upward like the other bakes',
      fn: async () => {
        const { lockRoot, root, state, } = await worldOf();
        const folder = baseFolderOf(root,);
        const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
        const plain = await seedBase({
          fileName: plainName,
          folder,
          madeAt: new Date().toISOString(),
        },);
        await seedCredentials(folder,);
        const nested = join(
          lockRoot,
          'package',
          'below',
        );
        await mkdir(
          nested,
          { recursive: true, },
        );
        const env: Record<string, string> = {
          ...envOf({ lockRoot, root, state, },),
        };
        Reflect.deleteProperty(env, 'MVM_DEV_TOOLS_LOCK_ROOT',);
        /**
         Folder this process started in.
         */
        const originalCwd = process.cwd();
        using _restoreCwd = {
          [Symbol.dispose](): void {
            process.chdir(originalCwd,);
          },
        };
        process.chdir(nested,);
        await withEnv(env, async () => {
          /**
           Digest the lock names.
           */
          const digest = await withEnv({ MVM_DEV_TOOLS_LOCK_ROOT: lockRoot, }, async () => {
            return await windowsBaseDevToolsDigestOf({
              plain: {
                fileName: plainName,
                size: plain.size,
              },
            },);
          },);
          if ((typeof digest) === 'symbol')
            throw new Error('the checkout holds no lock digest',);
          const baked = await bakeWindowsBaseDevTools({
            alias: HOST_ALIAS,
            onLine: function ignore() {},
          },);
          expect(baked,).toContain(`-${digest.slice(0, 12,)}.vhdx`,);
        },);
        expect(await readFile(plain.path, 'utf8',),).toBe('stand-in windows base disk bytes\n',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'names a dev-tools base with its recipe digest and joins the tools making record path',
      fn: async () => {
        /**
         Recipe digest the name carries.
         */
        const digest = '0123456789abcdef0123456789abcdef';
        expect(baseFileNameAtWindows({
          digest,
          madeAt: new Date('2026-01-02T03:04:05.000Z',),
        },),).toBe('windows-server-2025-eval-20260102T030405Z-0123456789ab.vhdx',);
        const { recipe, } = await (async function made(): Promise<{ recipe: Awaited<ReturnType<typeof windowsBaseDevToolsRecipeOf>>; }> {
          const lockRoot = await lockRootOf({ folder: join(SCRATCH, 'name-case',), },);
          return {
            recipe: await withEnv({ MVM_DEV_TOOLS_LOCK_ROOT: lockRoot, }, async () => {
              return await windowsBaseDevToolsRecipeOf({
                plain: {
                  fileName: 'windows-server-2025-eval-20260102T030405Z.vhdx',
                  size: 123,
                },
              },);
            },),
          };
        })();
        if ((typeof recipe) === 'symbol')
          throw new Error('the checkout holds no lock digest',);
        expect(recipe.script,).toContain(`digest=${recipe.digest}`,);
        expect(recipe.script,).toContain('core.symlinks',);
        expect(recipe.script,).toContain('core.autocrlf',);
        expect(recipe.script,).toContain('core.longpaths',);
        expect(recipe.script,).toContain('LongPathsEnabled',);
        expect(recipe.script,).toContain('--retry-all-errors',);
        expect(recipe.script,).toContain('Invoke-MvmNative -Name \'download\' -FilePath \'curl.exe\'',);
      },
      timeout: 60_000,
    },),
  ],
},);
