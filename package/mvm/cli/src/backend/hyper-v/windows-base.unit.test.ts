/**
 The Windows Hyper-V base: the answer file, the password made for each base,
 the host scripts that never carry it on a command line, the evaluation clock,
 the stall picture and the disc release, and the maker against the shared ssh
 stand-in: made once, asked for without work, renewed after 30 days, refused
 after 180, and cleaned after a dead maker.

 The host programs are the stand-in `../hosts/fixture.ssh-stand-in.ts`; this
 test says what each stand-in answers and no claim about real Windows rests on
 it.

 @module
 */

import {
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
  'mvm-hyperv-win-',
),);

/**
 Short runtime folder a hold socket path fits in.
 */
const SHORT_RUNTIME = await mkdtemp(join(
  homedir(),
  'temp',
  'agent',
  'mw-',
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
  baseFileNameAtWindows,
  downloadWindowsIsoScript,
  finishWindowsBaseScript,
  hashBaseOnHost,
  installWindowsBaseScript,
  listWindowsBaseCandidates,
  makeWindowsBasePassword,
  parseWindowsBaseReadySize,
  parseWindowsCredentials,
  parseWindowsDirectLook,
  parseWindowsInstallMachineId,
  parseWindowsStallLines,
  pressWindowsBootKeyScript,
  shutdownWindowsGuestScript,
  storeWindowsBaseCredentialsScript,
  waitWindowsDirectScript,
  windowsBaseAnswerFile,
  windowsBaseAnswerIso,
  windowsBaseNeedsRenewal,
  windowsBaseOf,
  windowsBaseRanOut,
  windowsCredentialsPathOf,
  windowsIsoPathOf,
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
 Stand-in evaluation ISO bytes kept on the stand-in host, made up here.
 */
const STAND_IN_ISO_BYTES = 'stand-in windows evaluation iso bytes\n';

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
 Environment installed for every call of one case.

 @param options - host root, ssh state folder and extra variables

 @returns variables to set
 */
function envOf({
  extra,
  root,
  state,
}: {
  readonly root: string;
  readonly state: string;
  readonly extra?: Readonly<Record<string, string>>;
},): Readonly<Record<string, string>> {
  /**
   Host stand-in environment without the callback's extras.
   */
  const base: Readonly<Record<string, string>> = {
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
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
  };
  if (extra === undefined)
    return base;
  return Object.fromEntries([
    ...Object.entries(base,),
    ...Object.entries(extra,),
  ],);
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

 @param options - world flags

 @returns host root and ssh state folder
 */
async function worldOf(options: {
  readonly directMode?: string;
  readonly hashDelayMs?: number;
  readonly windowsIsoSource?: string;
} = {},): Promise<{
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
    root,
    state,
  };
}

/**
 File name at the end of a path, under either separator.

 @param path - path to take the last part of

 @returns last path part
 */
function fileNameOf(path: string,): string {
  return path.slice(
    Math.max(
      path.lastIndexOf('/',),
      path.lastIndexOf('\\',),
    ) + 1,
  );
}

/**
 Writes a stand-in file holding a stand-in evaluation ISO, and answers its path.

 @returns ISO path inside the scratch folder
 */
async function isoSource(): Promise<string> {
  /**
   Path the stand-in fetches the ISO from.
   */
  const path = join(
    SCRATCH,
    `iso-${String(Math.random(),)}`,
  );
  await writeFile(
    path,
    STAND_IN_ISO_BYTES,
  );
  return path;
}

//endregion Fixtures

//region Pure pieces

await describe({
  name: 'windows base facts',
  concurrency: 1,
  children: [
    it({
      name: 'names the base after its moment with its own prefix',
      fn: async () => {
        expect(
          baseFileNameAtWindows(new Date('2026-01-02T03:04:05.000Z',),),
        )
          .toBe('windows-server-2025-eval-20260102T030405Z.vhdx',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'joins the ISO and credentials paths under either separator',
      fn: async () => {
        expect(windowsIsoPathOf(String.raw`C:\ProgramData\mvm\base`,),)
          .toBe(String.raw`C:\ProgramData\mvm\base\windows-server-2025-eval.iso`,);
        expect(windowsCredentialsPathOf('C:/mvm/base',),)
          .toBe('C:/mvm/base/windows-credentials.json',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'renews after 30 days and refuses after 180',
      fn: async () => {
        expect(windowsBaseNeedsRenewal({
          madeAt: 0,
          now: 30 * MS_PER_DAY,
        },),).toBe(false,);
        expect(windowsBaseNeedsRenewal({
          madeAt: 0,
          now: 31 * MS_PER_DAY,
        },),).toBe(true,);
        expect(windowsBaseRanOut({
          madeAt: 0,
          now: 180 * MS_PER_DAY,
        },),).toBe('',);
        expect(windowsBaseRanOut({
          madeAt: 0,
          now: 181 * MS_PER_DAY,
        },),).toContain('180',);
      },
      timeout: 60_000,
    },),
  ],
});

await describe({
  name: 'windows base password',
  concurrency: 1,
  children: [
    it({
      name: 'makes 24 characters with every class Windows asks for',
      fn: async () => {
        const password = makeWindowsBasePassword();
        expect(password,).toHaveLength(24,);
        expect(password.split('').some(function upper(character,) {
          return (character >= 'A') && (character <= 'Z');
        },),).toBe(true,);
        expect(password.split('').some(function lower(character,) {
          return (character >= 'a') && (character <= 'z');
        },),).toBe(true,);
        expect(password.split('').some(function digit(character,) {
          return (character >= '0') && (character <= '9');
        },),).toBe(true,);
        expect(password.split('').some(function symbol(character,) {
          return (character === '-') || (character === '_');
        },),).toBe(true,);
        expect(password,).not.toBe(makeWindowsBasePassword(),);
      },
      timeout: 60_000,
    },),
    it({
      name: 'parses the stored credentials and refuses damaged text',
      fn: async () => {
        expect(parseWindowsCredentials('{"password":"abc"}',),).toBe('abc',);
        expect(parseWindowsCredentials('[]',),).toBe('',);
        expect(parseWindowsCredentials('{"password":3}',),).toBe('',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'never puts the password into a host command line',
      fn: async () => {
        const password = 'Secret-Password-11aaBB';
        const scripts = [
          downloadWindowsIsoScript({
            isoPath: String.raw`C:\b\windows.iso`,
            sha256: 'ab'.repeat(32),
            url: 'https://example.invalid/eval.iso',
          },),
          installWindowsBaseScript({
            answerIsoPath: String.raw`C:\b\answer.iso`,
            diskPath: String.raw`C:\b\mvm-windows-install\disk.vhdx`,
            folder: String.raw`C:\b\mvm-windows-install`,
            isoPath: String.raw`C:\b\windows.iso`,
            machineName: 'mvm-windows-base-install',
            memoryGiB: 4,
            vcpus: 4,
          },),
          pressWindowsBootKeyScript({
            machineId: '11111111-2222-3333-4444-555555555555',
            seconds: 20,
          },),
          waitWindowsDirectScript({
            diskPath: String.raw`C:\b\mvm-windows-install\disk.vhdx`,
            machineId: '11111111-2222-3333-4444-555555555555',
            picturePath: String.raw`C:\b\stall.png`,
            releaseAfterBytes: 1_073_741_824,
            stallSeconds: 90,
            waitSeconds: 30,
          },),
          shutdownWindowsGuestScript({
            machineId: '11111111-2222-3333-4444-555555555555',
            waitSeconds: 30,
          },),
          finishWindowsBaseScript({
            answerIsoPath: String.raw`C:\b\answer.iso`,
            diskPath: String.raw`C:\b\mvm-windows-install\disk.vhdx`,
            finalPath: String.raw`C:\b\windows.vhdx`,
            folder: String.raw`C:\b\mvm-windows-install`,
          },),
          storeWindowsBaseCredentialsScript({ path: String.raw`C:\b\windows-credentials.json`, },),
        ];
        for (const script of scripts)
          expect(script,).not.toContain(password,);
        expect(scripts[3],).toContain('[Console]::In.ReadLine()',);
        expect(scripts[4],).toContain('[Console]::In.ReadLine()',);
        expect(scripts[6],).toContain('[Console]::In.ReadLine()',);
        expect(scripts[6],).toContain('/inheritance:r',);
        expect(scripts[6],).toContain('SYSTEM:F',);
        expect(scripts[6],).not.toContain('Everyone',);
      },
      timeout: 60_000,
    },),
  ],
});

await describe({
  name: 'windows answer file',
  concurrency: 1,
  children: [
    it({
      name: 'partitions GPT for a generation 2 machine with the base password',
      fn: async () => {
        const xml = windowsBaseAnswerFile({
          hostname: 'mvm-win-base',
          password: 'pw-XYZ',
        },);
        expect(xml,).toContain('<Type>EFI</Type>',);
        expect(xml,).toContain('<Type>MSR</Type>',);
        expect(xml,).toContain('<Format>FAT32</Format>',);
        expect(xml,).not.toContain('virtio',);
        expect(xml,).not.toContain('PnpCustomizationsWinPE',);
        expect(xml,).toContain('<Value>pw-XYZ</Value>',);
        expect(xml,).toContain('<Value>1</Value>',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'packs the answer file into an ISO holding Autounattend.xml',
      fn: async () => {
        const iso = windowsBaseAnswerIso({
          hostname: 'mvm-win-base',
          password: 'pw-XYZ',
        },);
        const text = Buffer.from(iso.buffer,)
          .toString(
          'latin1',
          );
        expect(text,).toContain('CD001',);
        expect(text,).toContain('Autounattend.xml',);
      },
      timeout: 60_000,
    },),
  ],
});

await describe({
  name: 'windows base scripts',
  concurrency: 1,
  children: [
    it({
      name: 'reads what the install and finish scripts print',
      fn: async () => {
        expect(
          parseWindowsInstallMachineId('MACHINE_ID 11111111-2222-3333-4444-555555555555\n',),
        ).toBe('11111111-2222-3333-4444-555555555555',);
        expect(() => parseWindowsInstallMachineId('nothing\n',),).toThrow('no machine identifier',);
        expect(parseWindowsBaseReadySize('BASE_READY 4096\n',),).toBe(4_096,);
        expect(() => parseWindowsBaseReadySize('BASE_READY 0\n',),).toThrow('no byte count',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'starts a generation 2 install machine with both DVDs before the disk',
      fn: async () => {
        const script = installWindowsBaseScript({
          answerIsoPath: String.raw`C:\b\answer.iso`,
          diskPath: String.raw`C:\b\mvm-windows-install\disk.vhdx`,
          folder: String.raw`C:\b\mvm-windows-install`,
          isoPath: String.raw`C:\b\windows.iso`,
          machineName: 'mvm-windows-base-install',
          memoryGiB: 4,
          vcpus: 4,
        },);
        expect(script,).toContain('-Generation 2',);
        expect(script,).toContain('-EnableSecureBoot Off',);
        expect(script,).toContain('-AutomaticCheckpointsEnabled $false',);
        expect(script,).toContain('Add-VMDvdDrive',);
        expect(script,).toContain('-BootOrder',);
        expect(script,).toContain('MACHINE_ID',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'watches the disk, releases the discs and takes a thumbnail at a stall',
      fn: async () => {
        const script = waitWindowsDirectScript({
          diskPath: String.raw`C:\b\mvm-windows-install\disk.vhdx`,
          machineId: '11111111-2222-3333-4444-555555555555',
          picturePath: String.raw`C:\b\stall.png`,
          releaseAfterBytes: 1_073_741_824,
          stallSeconds: 90,
          waitSeconds: 240,
        },);
        expect(script,).toContain('Get-VMDvdDrive',);
        expect(script,).toContain('Set-VMDvdDrive',);
        expect(script,).toContain('-Path $null',);
        expect(script,).toContain('Set-VMFirmware',);
        expect(script,).toContain('DISCS_RELEASED',);
        expect(script,).toContain('GetVirtualSystemThumbnailImage',);
        expect(script,).toContain('Format16bppRgb565',);
        expect(script,).toContain('STALL_WAITING',);
        expect(script,).toContain('PICTURE ',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'parses looks, stalls, pictures and released discs',
      fn: async () => {
        expect(parseWindowsDirectLook('DIRECT_READY MVM-WIN-BASE\n',),)
          .toEqual({ computer: 'MVM-WIN-BASE', kind: 'ready', },);
        expect(parseWindowsDirectLook('DIRECT_WAITING 4096\n',),)
          .toEqual({ diskBytes: 4_096, kind: 'waiting', },);
        expect(parseWindowsDirectLook('VM_GONE\n',),)
          .toEqual({ kind: 'gone', },);
        expect(parseWindowsStallLines('STALL_WAITING 95 1234\nPICTURE C:\\b\\stall.png\nDISCS_RELEASED 2147483648 discs-empty-disk-first\n',),)
          .toEqual({
            discsReleased: 'discs-empty-disk-first',
            picturePath: String.raw`C:\b\stall.png`,
            stallDiskBytes: 1_234,
            stallSeconds: 95,
          },);
        expect(parseWindowsStallLines('DISCS_FAILED 2147483648\n',),)
          .toEqual({ discsFailed: true, },);
        expect(parseWindowsStallLines('PICTURE_FAILED no picture\n',),)
          .toEqual({ pictureFailed: 'no picture', },);
      },
      timeout: 60_000,
    },),
  ],
});

//endregion Pure pieces

//region The maker against the stand-in host

await describe({
  name: 'windows base maker',
  concurrency: 1,
  children: [
    it({
      name: 'makes a base once, keeps the ISO and closes the credentials file, then answers without work',
      fn: async () => {
        const source = await isoSource();
        const {
          root,
          state,
        } = await worldOf({ windowsIsoSource: source, },);
        const baseFolder = join(
          root,
          HYPERV_BASE_FOLDER_NAME,
        );
        await withEnv(
          envOf({
            root,
            state,
          },),
          async () => {
            const first = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            expect(first,).toContain('windows-server-2025-eval-',);
            expect(first.endsWith('.vhdx',),).toBe(true,);
            const entries = await readdir(baseFolder,);
            expect(entries.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },),).toEqual([fileNameOf(first,),],);
            expect(entries,).toContain('windows-server-2025-eval.iso',);
            expect(entries,).not.toContain('making.json',);
            const record = JSON.parse(await readFile(`${first}.json`, 'utf8',),) as { sha256: string; size: number; madeAt: string; };
            expect(record.sha256,).toHaveLength(64,);
            expect(record.size,).toBeGreaterThan(0,);
            /**
             Path of the credentials file in the base folder.
             */
            const credentialsPath = join(
              baseFolder,
              'windows-credentials.json',
            );
            expect(
              parseWindowsCredentials(await readFile(credentialsPath, 'utf8',),),
            )
              .toHaveLength(24,);
            /**
             File mode of the credentials file, which the stand-in mirrors
             from the script's icacls arguments.
             */
            const mode = (await stat(credentialsPath,)).mode & 0o777;
            expect(mode,).toBe(0o600,);
            /**
             What the stand-in read out of the script's access rules.
             */
            const acl = JSON.parse(await readFile(`${credentialsPath}.acl`, 'utf8',),) as { closed: boolean; grants: readonly string[]; };
            expect(acl.closed,).toBe(true,);
            expect(acl.grants,).toEqual([
              'current account',
              'SYSTEM',
            ],);
            const second = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            expect(second,).toBe(first,);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'renews a base older than 30 days and removes the old disk',
      fn: async () => {
        const source = await isoSource();
        const {
          root,
          state,
        } = await worldOf({ windowsIsoSource: source, },);
        const baseFolder = join(
          root,
          HYPERV_BASE_FOLDER_NAME,
        );
        await withEnv(
          envOf({
            root,
            state,
          },),
          async () => {
            const first = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            const record = JSON.parse(await readFile(`${first}.json`, 'utf8',),) as { madeAt: string; sha256: string; size: number; fileName: string; };
            record.madeAt = new Date(Date.now() - (31 * MS_PER_DAY),)
              .toISOString();
            await writeFile(`${first}.json`, JSON.stringify(record,),);
            const second = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            expect(second,).not.toBe(first,);
            const entries = await readdir(baseFolder,);
            const disks = entries.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },);
            expect(disks,).toEqual([fileNameOf(second,),],);
            expect(entries,).toContain('windows-server-2025-eval.iso',);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'refuses a base whose 180-day evaluation clock ran out',
      fn: async () => {
        const source = await isoSource();
        const {
          root,
          state,
        } = await worldOf({ windowsIsoSource: source, },);
        await withEnv(
          envOf({
            root,
            state,
          },),
          async () => {
            const first = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            const record = JSON.parse(await readFile(`${first}.json`, 'utf8',),) as { madeAt: string; sha256: string; size: number; fileName: string; };
            record.madeAt = new Date(Date.now() - (181 * MS_PER_DAY),)
              .toISOString();
            await writeFile(`${first}.json`, JSON.stringify(record,),);
            await expect(windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },),).rejects.toThrow('has run out',);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'clears a dead maker half-made base before making one',
      fn: async () => {
        const source = await isoSource();
        const {
          root,
          state,
        } = await worldOf({ windowsIsoSource: source, },);
        const baseFolder = join(
          root,
          HYPERV_BASE_FOLDER_NAME,
        );
        /**
         Name of the half-made base an earlier dead maker left.
         */
        const deadName = 'windows-server-2025-eval-20260101T000000Z.vhdx';
        await writeFile(
          join(
            baseFolder,
            deadName,
          ),
          'half-made windows base bytes\n',
        );
        await writeFile(
          join(
            baseFolder,
            'making.json',
          ),
          JSON.stringify({
            fileName: deadName,
            startedAt: '2026-01-01T00:00:00.000Z',
          },),
        );
        await withEnv(
          envOf({
            root,
            state,
          },),
          async () => {
            const lines: string[] = [];
            const made = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function collect(line,) {
                lines.push(line,);
              },
            },);
            expect(made,).toContain('windows-server-2025-eval-',);
            expect(made,).not.toContain('20260101T000000Z',);
            const entries = await readdir(baseFolder,);
            expect(entries.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },),).toEqual([fileNameOf(made,),],);
            expect(entries,).not.toContain('making.json',);
            expect(lines.some(function cleared(line,) {
              return line.includes('clearing the half-made Hyper-V base',);
            },),).toBe(true,);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'names a stall and keeps its thumbnail picture',
      fn: async () => {
        const source = await isoSource();
        const {
          root,
          state,
        } = await worldOf({
          directMode: 'stall-once',
          windowsIsoSource: source,
        },);
        await withEnv(
          envOf({
            root,
            state,
          },),
          async () => {
            const lines: string[] = [];
            await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function collect(line,) {
                lines.push(line,);
              },
            },);
            /**
             Line that names the stall and the kept picture.
             */
            const stallLine = lines.find(function stalled(line,) {
              return line.includes('has not grown and PowerShell Direct has not answered',);
            },);
            expect(stallLine,).toBeDefined();
            expect(stallLine,).toContain('for 95 s',);
            /**
             Part after the saved at marker.
             */
            const savedAt = (stallLine ?? '').split('thumbnail of the machine saved at ',)[1] ?? '';
            expect(savedAt.endsWith('.png',),).toBe(true,);
            expect(await readFile(savedAt, 'utf8',),)
              .toBe('stand-in stall picture bytes',);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'says when the discs were released and when that failed',
      fn: async () => {
        const source = await isoSource();
        const ready = await worldOf({
          directMode: 'discs-ready',
          windowsIsoSource: source,
        },);
        await withEnv(
          envOf(ready,),
          async () => {
            const lines: string[] = [];
            await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function collect(line,) {
                lines.push(line,);
              },
            },);
            expect(lines.some(function released(line,) {
              return line.includes('emptied the discs and set the boot order to discs-empty-disk-first',);
            },),).toBe(true,);
          },
        );
        const failed = await worldOf({
          directMode: 'discs-failed',
          windowsIsoSource: source,
        },);
        await withEnv(
          envOf(failed,),
          async () => {
            const lines: string[] = [];
            await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function collect(line,) {
                lines.push(line,);
              },
            },);
            expect(lines.some(function failedLine(line,) {
              return line.includes('could not empty the discs or change the boot order',);
            },),).toBe(true,);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'leaves no base and names the ISO when the host cannot download it',
      fn: async () => {
        const {
          root,
          state,
        } = await worldOf({},);
        const baseFolder = join(
          root,
          HYPERV_BASE_FOLDER_NAME,
        );
        await withEnv(
          envOf({
            root,
            state,
          },),
          async () => {
            await expect(windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },),).rejects.toThrow('evaluation ISO',);
            const entries = await readdir(baseFolder,);
            expect(entries.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },),).toEqual([],);
            expect(entries,).toContain('making.json',);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'ignores Linux bases in the same folder',
      fn: async () => {
        const source = await isoSource();
        const {
          root,
          state,
        } = await worldOf({ windowsIsoSource: source, },);
        const baseFolder = join(
          root,
          HYPERV_BASE_FOLDER_NAME,
        );
        const linuxDisk = 'ubuntu-24.04-amd64-20260101T000000Z.vhdx';
        await writeFile(
          join(
            baseFolder,
            linuxDisk,
          ),
          'linux base bytes\n',
        );
        await writeFile(
          join(
            baseFolder,
            `${linuxDisk}.json`,
          ),
          JSON.stringify({
            fileName: linuxDisk,
            madeAt: new Date()
              .toISOString(),
            sha256: 'ab'.repeat(32),
            size: 16,
          },),
        );
        await withEnv(
          envOf({
            root,
            state,
          },),
          async () => {
            const listed = await listWindowsBaseCandidates({
              alias: HOST_ALIAS,
              folder: join(
                root,
                HYPERV_BASE_FOLDER_NAME,
              ),
            },);
            expect(listed,).toEqual([],);
            const made = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            expect(made,).toContain('windows-server-2025-eval-',);
            const entries = await readdir(baseFolder,);
            expect(entries,).toContain(linuxDisk,);
          },
        );
      },
      timeout: 60_000,
    },),
  ],
});

await describe({
  name: 'hashing a base on the host',
  concurrency: 1,
  children: [
    it({
      name: 'answers a slow host when given its own time bound and not without',
      fn: async () => {
        const {
          root,
          state,
        } = await worldOf({ hashDelayMs: 700, },);
        /**
         Disk file standing in the host root.
         */
        const file = join(
          root,
          'base.vhdx',
        );
        await writeFile(
          file,
          'base disk bytes\n',
        );
        await withEnv(
          envOf({
            extra: { MVM_HOST_COMMAND_TIMEOUT_MS: '300', },
            root,
            state,
          },),
          async () => {
            await expect(hashBaseOnHost({
              alias: HOST_ALIAS,
              deadlineMs: 5_000,
              file,
            },),).resolves.toHaveLength(64,);
            await expect(hashBaseOnHost({
              alias: HOST_ALIAS,
              file,
            },),).rejects.toThrow('did not answer',);
          },
        );
      },
      timeout: 60_000,
    },),
  ],
});

//endregion The maker against the stand-in host
