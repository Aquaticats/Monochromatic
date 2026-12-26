/**
 The Windows Hyper-V base: the answer file, the password made for each base,
 the host scripts that never carry it on a command line, the evaluation clock,
 and the maker against the shared ssh stand-in: made once, asked for without
 work, renewed after 30 days and refused after 180.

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
  installWindowsBaseScript,
  listWindowsBaseCandidates,
  makeWindowsBasePassword,
  parseWindowsBaseReadySize,
  parseWindowsCredentials,
  parseWindowsInstallMachineId,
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
 Host entry the maker is asked for.
 */
const HOST_ENTRY = {
  alias: 'x13-win',
  backends: ['hyper-v',],
} as const;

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
      process.execPath,
      SSH_STAND_IN,
      '--scp',
    ],),
    [HOSTS_FILE_ENV]: join(
      state,
      'hosts.jsonc',
    ),
    MVM_FAKE_HOST_ALIAS: 'x13-win',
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
      'x13-win.json',
    ),
    JSON.stringify(options,),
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
        ).toBe('windows-server-2025-eval-20260102T030405Z.vhdx',);
      },
      timeout: 60_000,
    }),

    it({
      name: 'joins the ISO and credentials paths under either separator',
      fn: async () => {
        expect(windowsIsoPathOf('C:\\ProgramData\\mvm\\base',),)
          .toBe('C:\\ProgramData\\mvm\\base\\windows-server-2025-eval.iso',);
        expect(windowsCredentialsPathOf('C:/mvm/base',),)
          .toBe('C:/mvm/base/windows-credentials.json',);
      },
      timeout: 60_000,
    }),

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
    }),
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
        expect(password,).toMatch(/[A-Z]/,);
        expect(password,).toMatch(/[a-z]/,);
        expect(password,).toMatch(/[0-9]/,);
        expect(password,).toMatch(/[-_]/,);
        expect(password,).not.toBe(makeWindowsBasePassword(),);
      },
      timeout: 60_000,
    }),

    it({
      name: 'parses the stored credentials and refuses damaged text',
      fn: async () => {
        expect(parseWindowsCredentials('{"password":"abc"}',),).toBe('abc',);
        expect(parseWindowsCredentials('[]',),).toBe('',);
        expect(parseWindowsCredentials('{"password":3}',),).toBe('',);
      },
      timeout: 60_000,
    }),

    it({
      name: 'never puts the password into a host command line',
      fn: async () => {
        const password = 'Secret-Password-11aaBB';
        const scripts = [
          downloadWindowsIsoScript({
            isoPath: 'C:\\b\\windows.iso',
            sha256: 'ab'.repeat(32),
            url: 'https://example.invalid/eval.iso',
          },),
          installWindowsBaseScript({
            answerIsoPath: 'C:\\b\\answer.iso',
            diskPath: 'C:\\b\\mvm-windows-install\\disk.vhdx',
            folder: 'C:\\b\\mvm-windows-install',
            isoPath: 'C:\\b\\windows.iso',
            machineName: 'mvm-windows-base-install',
            memoryGiB: 4,
            vcpus: 4,
          },),
          pressWindowsBootKeyScript({
            machineId: '11111111-2222-3333-4444-555555555555',
            seconds: 20,
          },),
          waitWindowsDirectScript({
            machineId: '11111111-2222-3333-4444-555555555555',
            waitSeconds: 30,
          },),
          shutdownWindowsGuestScript({
            machineId: '11111111-2222-3333-4444-555555555555',
            waitSeconds: 30,
          },),
          finishWindowsBaseScript({
            answerIsoPath: 'C:\\b\\answer.iso',
            diskPath: 'C:\\b\\mvm-windows-install\\disk.vhdx',
            finalPath: 'C:\\b\\windows.vhdx',
            folder: 'C:\\b\\mvm-windows-install',
          },),
          storeWindowsBaseCredentialsScript({ path: 'C:\\b\\windows-credentials.json', },),
        ];
        for (const script of scripts)
          expect(script,).not.toContain(password,);
        expect(scripts[3],).toContain('[Console]::In.ReadLine()',);
        expect(scripts[4],).toContain('[Console]::In.ReadLine()',);
        expect(scripts[6],).toContain('[Console]::In.ReadLine()',);
        expect(scripts[6],).toContain('/inheritance:r',);
      },
      timeout: 60_000,
    }),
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
    }),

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
    }),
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
        expect(parseWindowsBaseReadySize('BASE_READY 4096\n',),).toBe(4096,);
        expect(() => parseWindowsBaseReadySize('BASE_READY 0\n',),).toThrow('no byte count',);
      },
      timeout: 60_000,
    }),

    it({
      name: 'starts a generation 2 install machine with both DVDs before the disk',
      fn: async () => {
        const script = installWindowsBaseScript({
          answerIsoPath: 'C:\\b\\answer.iso',
          diskPath: 'C:\\b\\mvm-windows-install\\disk.vhdx',
          folder: 'C:\\b\\mvm-windows-install',
          isoPath: 'C:\\b\\windows.iso',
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
    }),
  ],
});

//endregion Pure pieces

//region The maker against the stand-in host

await describe({
  name: 'windows base maker',
  concurrency: 1,
  children: [
    it({
      name: 'makes a base once, keeps the ISO, then answers without work',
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
            expect(first,).toMatch(/\.vhdx$/,);
            const entries = await readdir(baseFolder,);
            expect(entries.filter(function disk(name,) {
              return name.endsWith('.vhdx',);
            },),).toEqual([fileNameOf(first,),],);
            expect(entries,).toContain('windows-server-2025-eval.iso',);
            expect(entries,).not.toContain('making.json',);
            const record = JSON.parse(await readFile(`${first}.json`, 'utf8',),) as { sha256: string; size: number; madeAt: string; };
            expect(record.sha256,).toHaveLength(64,);
            expect(record.size,).toBeGreaterThan(0,);
            const password = parseWindowsCredentials(await readFile(
              join(
                baseFolder,
                'windows-credentials.json',
              ),
              'utf8',
            ),);
            expect(password,).toHaveLength(24,);
            const second = await windowsBaseOf({
              host: HOST_ENTRY,
              onLine: function ignore() {},
            },);
            expect(second,).toBe(first,);
      },
    );
      },
      timeout: 60_000,
    }),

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
    }),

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
    }),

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
    }),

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
              alias: 'x13-win',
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
    }),
  ],
});

//endregion The maker against the stand-in host
