/**
 The Windows Hyper-V base: the answer file, the password made for each base,
 the host scripts that never carry it on a command line, the evaluation clock,
 the offline build and cleanup paths, the stall picture, and the maker against the shared ssh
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
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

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
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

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
  buildWindowsBaseScript,
  cleanWindowsBaseAttemptScript,
  downloadWindowsIsoScript,
  finishWindowsBaseScript,
  hashBaseOnHost,
  listWindowsBaseCandidates,
  makeWindowsBasePassword,
  parseWindowsBaseReadySize,
  parseWindowsBuildReport,
  parseWindowsCredentials,
  parseWindowsDirectLook,
  parseWindowsInstallMachineId,
  parseWindowsStallLines,
  probeWindowsBaseRightsScript,
  shutdownWindowsGuestScript,
  startWindowsBaseMachineScript,
  storeWindowsBaseCredentialsScript,
  waitWindowsDirectScript,
  windowsBaseAnswerFile,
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
    MVM_FAKE_HOST_ALIAS: HOST_ALIAS,
    MVM_FAKE_SCP_LOG: join(
      state,
      'scp-calls.log',
    ),
    MVM_FAKE_SSH_DIR: state,
    MVM_HYPER_V_WINDOWS_BASE_BAKE_START: '0',
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      SSH_STAND_IN,
    ],),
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
 Builds one fresh stand-in world for a case.

 @param options - world flags

 @returns host root and ssh state folder
 */
async function worldOf(options: {
  readonly buildFailAt?: string;
  readonly directMode?: string;
  readonly hashDelayMs?: number;
  readonly windowsNativeStderr?: string;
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
        const madeAt = new Date('2026-01-02T03:04:05.000Z',);
        expect(baseFileNameAtWindows({ madeAt, },),)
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
        expect(password.split('',).some(function upper(character,) {
          return (character >= 'A') && (character <= 'Z');
        },),).toBe(true,);
        expect(password.split('',).some(function lower(character,) {
          return (character >= 'a') && (character <= 'z');
        },),).toBe(true,);
        expect(password.split('',).some(function digit(character,) {
          return (character >= '0') && (character <= '9');
        },),).toBe(true,);
        expect(password.split('',).some(function symbol(character,) {
          return (character === '-') || (character === '_');
        },),).toBe(true,);
        expect(password,).not.toBe(makeWindowsBasePassword(),);
      },
      timeout: 60_000,
    },),
    it({
      name: 'holds every class in every one of many passwords',
      fn: async () => {
        /**
         Passwords drawn: planting a missing class over the only character of
         another left 321 of 200,000 without it, so this many without a miss
         is no luck.
         */
        const draws = 20_000;
        for (let draw = 0; draw < draws; draw += 1) {
          /**
           Password of this draw.
           */
          const password = makeWindowsBasePassword();
          for (const group of ['ABCDEFGHIJKLMNOPQRSTUVWXYZ', 'abcdefghijklmnopqrstuvwxyz', '0123456789', '-_',]) {
            expect(password.split('',).some(function inGroup(character,) {
              return group.includes(character,);
            },),).toBe(true,);
          }
        }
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
        const download = downloadWindowsIsoScript({
          isoPath: String.raw`C:\b\windows.iso`,
          sha256: 'ab'.repeat(32),
          url: 'https://example.invalid/eval.iso',
        },);
        const rights = probeWindowsBaseRightsScript({ isoPath: String.raw`C:\b\windows.iso`, },);
        const build = buildWindowsBaseScript({
          answerPath: String.raw`C:\b\mvm-windows-work-1\unattend-staged.xml`,
          diskPath: String.raw`C:\b\mvm-windows-work-1\disk.vhdx`,
          efiFolder: String.raw`C:\b\mvm-windows-work-1\efi`,
          isoPath: String.raw`C:\b\windows.iso`,
          windowsFolder: String.raw`C:\b\mvm-windows-work-1\windows`,
          workFolder: String.raw`C:\b\mvm-windows-work-1`,
        },);
        const wait = waitWindowsDirectScript({
          machineId: '11111111-2222-3333-4444-555555555555',
          picturePath: String.raw`C:\b\stall.png`,
          stallSeconds: 90,
          waitSeconds: 30,
        },);
        const shutdown = shutdownWindowsGuestScript({
          machineId: '11111111-2222-3333-4444-555555555555',
          waitSeconds: 30,
        },);
        const finish = finishWindowsBaseScript({
          diskPath: String.raw`C:\b\mvm-windows-work-1\disk.vhdx`,
          finalPath: String.raw`C:\b\windows.vhdx`,
          machineFolder: String.raw`C:\b\mvm-windows-work-1\machine`,
          workFolder: String.raw`C:\b\mvm-windows-work-1`,
        },);
        const clean = cleanWindowsBaseAttemptScript({
          paths: {
            diskPath: String.raw`C:\b\mvm-windows-work-1\disk.vhdx`,
            isoPath: String.raw`C:\b\windows.iso`,
            workFolder: String.raw`C:\b\mvm-windows-work-1`,
          },
          root: String.raw`C:\b`,
        },);
        const credentials = storeWindowsBaseCredentialsScript({ path: String.raw`C:\b\windows-credentials.json`, },);
        const scripts = [
          download,
          rights,
          build,
          wait,
          shutdown,
          finish,
          clean,
          credentials,
        ];
        for (const script of scripts)
          expect(script,).not.toContain(password,);
        expect(wait,).toContain('[Console]::In.ReadLine()',);
        expect(shutdown,).toContain('[Console]::In.ReadLine()',);
        expect(credentials,).toContain('[Console]::In.ReadLine()',);
        expect(credentials,).toContain('/inheritance:r',);
        expect(credentials,).toContain('SYSTEM:F',);
        expect(credentials,).not.toContain('Everyone',);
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
      name: 'keeps only the specialize and oobeSystem passes with the base password',
      fn: async () => {
        const xml = windowsBaseAnswerFile({
          hostname: 'mvm-win-base',
          password: 'pw-XYZ',
        },);
        expect(xml,).toContain('<settings pass="specialize">',);
        expect(xml,).toContain('<settings pass="oobeSystem">',);
        expect(xml,).not.toContain('windowsPE',);
        expect(xml,).not.toContain('DiskConfiguration',);
        expect(xml,).not.toContain('EFI',);
        expect(xml,).not.toContain('virtio',);
        expect(xml,).toContain('<ComputerName>mvm-win-base</ComputerName>',);
        expect(xml,).toContain('<Value>pw-XYZ</Value>',);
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
      name: 'reads what the machine and finish scripts print',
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
      name: 'checks the rights to mount and run DISM before any build',
      fn: async () => {
        const script = probeWindowsBaseRightsScript({ isoPath: String.raw`C:\b\windows.iso`, },);
        expect(script,).toContain('Administrator',);
        expect(script,).toContain('Mount-DiskImage',);
        expect(script,).toContain('dism.exe',);
        expect(script,).toContain('/Get-ImageInfo',);
        expect(script,).toContain('Dismount-DiskImage',);
        expect(script,).toContain('RIGHTS_OK',);
        expect(script,).toContain('MVM_ABOUT: mount ISO read-only',);
        expect(script,).toContain('finally',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'builds the disk offline with DISM, bcdboot and access paths, and gives mounts back in a finally',
      fn: async () => {
        const script = buildWindowsBaseScript({
          answerPath: String.raw`C:\b\mvm-windows-work-1\unattend-staged.xml`,
          diskPath: String.raw`C:\b\mvm-windows-work-1\disk.vhdx`,
          efiFolder: String.raw`C:\b\mvm-windows-work-1\efi`,
          isoPath: String.raw`C:\b\windows.iso`,
          windowsFolder: String.raw`C:\b\mvm-windows-work-1\windows`,
          workFolder: String.raw`C:\b\mvm-windows-work-1`,
        },);
        expect(script,).toContain('Mount-DiskImage -ImagePath $mvmIso -Access ReadOnly -NoDriveLetter',);
        expect(script,).toContain('New-VHD',);
        expect(script,).toContain('Mount-VHD',);
        expect(script,).toContain('Initialize-Disk -Number $mvmDiskNumber -PartitionStyle GPT',);
        expect(script,).toContain('c12a7328-f81f-11d2-ba4b-00a0c93ec93b',);
        expect(script,).toContain('e3c9e316-0b5c-4db8-817d-f92df00215ae',);
        expect(script,).toContain('ebd0a0a2-b9e5-4433-87c0-68b6b72699c7',);
        expect(script,).toContain('Add-PartitionAccessPath',);
        expect(script,).not.toContain('-AssignDriveLetter',);
        expect(script,).toContain('Expand-WindowsImage',);
        expect(script,).toContain(String.raw`sources\install.wim`,);
        expect(script,).toContain('bcdboot.exe',);
        expect(script,).toContain('/f UEFI',);
        expect(script,).toContain(String.raw`\Windows\Panther`,);
        expect(script,).toContain('unattend.xml',);
        expect(script,).toContain('finally',);
        expect(script,).toContain('Dismount-VHD',);
        expect(script,).toContain('Dismount-DiskImage',);
        expect(script,).toContain('40GB',);
        expect(script,).not.toContain('Add-VMDvdDrive',);
        expect(script,).not.toContain('PressKey',);
        expect(script,).not.toContain('-BootOrder',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'starts a generation 2 machine on the disk alone',
      fn: async () => {
        const script = startWindowsBaseMachineScript({
          diskPath: String.raw`C:\b\mvm-windows-work-1\disk.vhdx`,
          folder: String.raw`C:\b\mvm-windows-work-1\machine`,
          machineName: 'mvm-windows-base-machine',
          memoryGiB: 4,
          vcpus: 4,
        },);
        expect(script,).toContain('-Generation 2',);
        expect(script,).toContain('-EnableSecureBoot Off',);
        expect(script,).toContain('-AutomaticCheckpointsEnabled $false',);
        expect(script,).toContain('MACHINE_ID',);
        expect(script,).not.toContain('Add-VMDvdDrive',);
        expect(script,).not.toContain('-BootOrder',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'takes a thumbnail at a stall and keeps the PowerShell Direct look bounded',
      fn: async () => {
        const script = waitWindowsDirectScript({
          machineId: '11111111-2222-3333-4444-555555555555',
          picturePath: String.raw`C:\b\stall.png`,
          stallSeconds: 90,
          waitSeconds: 240,
        },);
        expect(script,).toContain('Wait-Job -Job $mvmJob -Timeout 8',);
        expect(script,).toContain('GetVirtualSystemThumbnailImage',);
        expect(script,).toContain('Format16bppRgb565',);
        expect(script,).toContain('$mvmThumb.ImageData',);
        expect(script,).toContain('STALL_WAITING',);
        expect(script,).toContain('PICTURE ',);
        expect(script,).not.toContain('Get-VMDvdDrive',);
        expect(script,).not.toContain('Set-VMDvdDrive',);
        expect(script,).not.toContain('Restart-VM',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'parses looks, stalls, pictures and build step timings',
      fn: async () => {
        expect(parseWindowsDirectLook('DIRECT_READY MVM-WIN-BASE\n',),)
          .toEqual({ computer: 'MVM-WIN-BASE', kind: 'ready', },);
        expect(parseWindowsDirectLook('DIRECT_WAITING 4\n',),)
          .toEqual({ kind: 'waiting', seconds: 4, },);
        expect(parseWindowsDirectLook('VM_GONE\n',),)
          .toEqual({ kind: 'gone', },);
        expect(
          parseWindowsStallLines(
            String.raw`STALL_WAITING 95
PICTURE C:\b\stall.png
`,
          ),
        )
          .toEqual({
            picturePath: String.raw`C:\b\stall.png`,
            stallSeconds: 95,
          },);
        expect(parseWindowsStallLines('PICTURE_FAILED no picture\n',),)
          .toEqual({ pictureFailed: 'no picture', },);
        expect(parseWindowsBuildReport('MVM_FREE_GB 3000.5\nMVM_STEP mount-iso 1.2\nMVM_STEP apply-image 185.4\n',),)
          .toEqual({
            freeGib: 3_000.5,
            steps: [
              { name: 'mount-iso', seconds: 1.2, },
              { name: 'apply-image', seconds: 185.4, },
            ],
          },);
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
    ...['iso', 'rights', 'credentials',].map(function nativeStderrCase(nativeStderr,) {
      return it({
        name: `mends native standard error in the ${nativeStderr} script and still makes the base`,
        fn: async () => {
          const source = await isoSource();
          const { root, state, } = await worldOf({
            windowsIsoSource: source,
            windowsNativeStderr: nativeStderr,
          },);
          await withEnv(envOf({ root, state, },), async () => {
            const made = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            expect(made,).toContain('windows-server-2025-eval-',);
          },);
        },
        timeout: 60_000,
      },);
    },),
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
            expect(entries.filter(function workFolder(name,) {
              return name.startsWith('mvm-windows-work-',);
            },),).toEqual([],);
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
            const credentialsText = await readFile(credentialsPath, 'utf8',);
            expect(parseWindowsCredentials(credentialsText,),)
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
      name: 'uses a base older than 30 days meanwhile and says a renewal starts beside it',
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
            const lines: string[] = [];
            const second = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function collect(line,) {
                lines.push(line,);
              },
            },);
            expect(second,).toBe(first,);
            expect(lines.some(function note(line,) {
              return line.startsWith('no fresh Hyper-V Windows dev-tools base',);
            },),).toBe(true,);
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
              return line.includes('clearing the half-made Windows base',);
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
              return line.includes('PowerShell Direct has not answered for',);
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
      name: 'gives back mounts, disk and folders when the build ends in the middle',
      fn: async () => {
        const source = await isoSource();
        const {
          root,
          state,
        } = await worldOf({
          buildFailAt: 'apply-image',
          windowsIsoSource: source,
        },);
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
            const lines: string[] = [];
            let caught: unknown;
            try {
              await windowsBaseOf({
                host: HOST_ENTRY,
                onLine: function collect(line,) {
                  lines.push(line,);
                },
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('failed at apply-image',);
            const entries = await readdir(baseFolder,);
            expect(entries.filter(function workFolder(name,) {
              return name.startsWith('mvm-windows-work-',);
            },),).toEqual([],);
            expect(entries.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },),).toEqual([],);
            let mountedFileExists = true;
            try {
              await stat(join(state, 'windows-mounted.json',),);
            }
            catch (error: unknown) {
              if (Error.isError(error,))
                mountedFileExists = false;
            }
            expect(mountedFileExists,).toBe(false,);
            expect(lines.some(function cleaned(line,) {
              return line.includes('cleaning the Windows base attempt',);
            },),).toBe(true,);
            expect(entries,).toContain('windows-server-2025-eval.iso',);
          },
        );
      },
      timeout: 60_000,
    },),
    it({
      name: 'clears what a killed maker left by its marker and nothing else',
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
        const deadName = 'windows-server-2025-eval-20260101T000000Z.vhdx';
        const workFolder = join(
          baseFolder,
          'mvm-windows-work-dead',
        );
        const diskPath = join(
          workFolder,
          'disk.vhdx',
        );
        const answerPath = join(
          workFolder,
          'unattend-staged.xml',
        );
        const isoPath = join(
          baseFolder,
          'windows-server-2025-eval.iso',
        );
        await mkdir(
          join(
            workFolder,
            'machine',
          ),
          { recursive: true, },
        );
        await writeFile(
          diskPath,
          'half-built disk bytes\n',
        );
        await writeFile(
          answerPath,
          'staged answer bytes\n',
        );
        await writeFile(
          isoPath,
          STAND_IN_ISO_BYTES,
        );
        await writeFile(
          join(
            baseFolder,
            'owner-file.txt',
          ),
          'not mvm\'s file\n',
        );
        await writeFile(
          join(
            baseFolder,
            deadName,
          ),
          'unfinished base bytes\n',
        );
        await writeFile(
          join(
            state,
            'windows-mounted.json',
          ),
          JSON.stringify({ iso: isoPath, vhd: diskPath, },),
        );
        await writeFile(
          join(
            baseFolder,
            'making.json',
          ),
          JSON.stringify({
            answerPath,
            diskPath,
            efiFolder: join(
              workFolder,
              'efi',
            ),
            fileName: deadName,
            isoPath,
            machineFolder: join(
              workFolder,
              'machine',
            ),
            startedAt: '2026-01-01T00:00:00.000Z',
            windowsFolder: join(
              workFolder,
              'windows',
            ),
            workFolder,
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
            expect(entries,).not.toContain('mvm-windows-work-dead',);
            expect(entries,).not.toContain(deadName,);
            expect(entries,).toContain('owner-file.txt',);
            expect(entries,).toContain('windows-server-2025-eval.iso',);
            expect(entries,).not.toContain('making.json',);
            let mountedFileExists = true;
            try {
              await stat(join(state, 'windows-mounted.json',),);
            }
            catch (error: unknown) {
              if (Error.isError(error,))
                mountedFileExists = false;
            }
            expect(mountedFileExists,).toBe(false,);
            expect(lines.some(function cleared(line,) {
              return line.includes('clearing the half-made Windows base',);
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
