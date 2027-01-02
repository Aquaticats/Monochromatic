/**
 Windows machines made from the read-only Windows base under Hyper-V: one
 differencing child per machine in its attempt folder, unique computer names,
 commands and files by PowerShell Direct with both streams and the status,
 hashed file transfers, the end by time, a cut-off create, a machine whose
 Windows never answers, destroy and destroy --all of this checkout only, all
 against the shared ssh stand-in. No claim about real Windows rests on the
 stand-in.

 @module
 */

import {
  access,
  mkdir,
  mkdtemp,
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

import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Disposable home and runtime folder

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
  'mvm-hyperv-win-machine-',
),);

const SHORT_RUNTIME = runtimeFolderOfThisTestFile();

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
  computerMark,
  HYPERV_BASE_FOLDER_NAME,
  HYPERV_WINDOWS_DIRECT_TIMEOUT_ENV,
  hostNotesPath,
  hyperVBackend,
  hyperVScreenScript,
  isWholePng,
  parseHyperVScreenAnswer,
  isWindowsMachineFolder,
  NOT_WINDOWS_EXEC_RESULT,
  parseWindowsExecResult,
  parseWindowsGuestFileFacts,
  parseWindowsMachineMarker,
  parseWindowsPictureLines,
  readHostNotes,
  runHostPowerShell,
  windowsBaseOf,
  windowsGuestHostScript,
  windowsMachineCommandBody,
  windowsMachineComputerName,
  windowsNativeArgumentText,
  windowsMachineCreateScript,
  windowsMachineDirectScript,
  windowsMachineExecScript,
  windowsMachineFolder,
  windowsMachineMarkerPath,
  windowsMachinePullScript,
  windowsMachinePushScript,
  WINDOWS_MACHINE_MARKER_FILE,
} = await import('../../../dist/final/node/index.mjs');

//endregion Disposable home and runtime folder

//region Fixtures

/**
 Milliseconds a host call may take in the test of a command that lasts longer
 than that: enough for a busy computer to start the stand-in several times over.
 */
const HOST_ANSWER_BOUND_MS = 10_000;

/**
 Milliseconds the command of that test says nothing: longer than the bound, so a
 bound that also held the command would cut it off.
 */
const SILENCE_PAST_THE_BOUND_MS: number = HOST_ANSWER_BOUND_MS + 500;

/**
 Bytes one standard output progress line carries, the read buffer size of the
 guest script `windows-machine-guest-scripts.ts`.
 */
const GUEST_STREAM_CHUNK_BYTES = 8_192;

/**
 Progress chunks the large-output case streams: four mebibytes in all, so a
 result that kept the stream would hold that many bytes.
 */
const LARGE_OUTPUT_CHUNKS = 512;

/**
 Stand-in ssh and scp program path.
 */
const SSH_STAND_IN = join(
  import.meta.dirname,
  '../hosts/fixture.ssh-stand-in.ts',
);

/**
 Stand-in base bytes, made up here.
 */
const STAND_IN_ISO_BYTES = 'stand-in windows evaluation iso bytes\n';

/**
 Host entry the base is asked for.
 */
const HOST_ENTRY = {
  alias: 'x13-win',
  backends: ['hyper-v',],
} as const;

/**
 One test world with a hosts file and world JSON.
 */
type World = {
  readonly root: string;
  readonly state: string;
  readonly setWorld: (world: Record<string, unknown>,) => Promise<void>;
};

/**
 Environment installed for every call of one case.
 */
function envOf({
  directTimeoutMs = '5000',
  root,
  state,
}: {
  readonly directTimeoutMs?: string;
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
    [HYPERV_WINDOWS_DIRECT_TIMEOUT_ENV]: directTimeoutMs,
    MVM_FAKE_HOST_ALIAS: 'x13-win',
    MVM_FAKE_SCP_LOG: join(
      state,
      'scp-calls.log',
    ),
    MVM_FAKE_SSH_DIR: state,
    MVM_HYPER_V_WINDOWS_BASE_BAKE_START: '0',
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_WINDOWS_EXEC_RETRY_DELAY_MS: '1',
    MVM_WINDOWS_EXEC_START_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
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
 Builds one fresh stand-in world with an evaluation ISO source and world JSON.

 @param world - world flags

 @returns world paths and reset
 */
async function worldOf(world: Record<string, unknown> = {},): Promise<World> {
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
  /**
   Stand-in evaluation ISO file.
   */
  const iso = join(
    SCRATCH,
    `iso-${String(Math.random(),)}`,
  );
  await writeFile(
    iso,
    STAND_IN_ISO_BYTES,
  );
  /**
   Writes the alias world JSON.

   @param next - world fields to write

   @returns nothing
   */
  async function setWorld(next: Record<string, unknown>,): Promise<void> {
    await writeFile(
      join(
        state,
        'x13-win.json',
      ),
      JSON.stringify({
        mode: 'ok',
        windowsIsoSource: iso,
        ...next,
      },),
    );
  }
  await setWorld(world,);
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
    setWorld,
  };
}

/**
 Reads the stand-in host's Hyper-V machine records.
 */
async function standInVms(state: string,): Promise<readonly {
  readonly id: string;
  readonly name: string;
  readonly folder: string;
  readonly diskPath: string;
  readonly parentPath: string;
  readonly state: string;
  readonly computerName: string;
  readonly networkAdapter: boolean;
}[]> {
  try {
    return JSON.parse(await readFile(
      join(
        state,
        'x13-win',
        'hyperv-vms.json',
      ),
      'utf8',
    ),) as readonly {
      readonly id: string;
      readonly name: string;
      readonly folder: string;
      readonly diskPath: string;
      readonly parentPath: string;
      readonly state: string;
      readonly computerName: string;
      readonly networkAdapter: boolean;
    }[];
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Whether a path stands.
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

/**
 Makes the Windows base and answers its path.
 */
async function makeBase(): Promise<string> {
  return await windowsBaseOf({
    host: HOST_ENTRY,
    onLine: function ignore() {},
  },);
}

//endregion Fixtures

//region Pure pieces

await describe({
  name: 'windows machine facts and scripts',
  concurrency: 1,
  children: [
    it({
      name: 'gives two machines of one base different computer names within 15 characters',
      fn: async () => {
        const first = windowsMachineComputerName('win-1',);
        const second = windowsMachineComputerName('win-2',);
        expect(first,).toBe('mvm-win-1',);
        expect(second,).toBe('mvm-win-2',);
        expect(first,).not.toBe(second,);
        const longOne = windowsMachineComputerName('windows-machine-with-a-very-long-name-one',);
        const longTwo = windowsMachineComputerName('windows-machine-with-a-very-long-name-two',);
        expect(longOne.length,).toBeLessThanOrEqual(15,);
        expect(longTwo.length,).toBeLessThanOrEqual(15,);
        expect(longOne,).not.toBe(longTwo,);
        expect(longOne.startsWith('mvm-',),).toBe(true,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'makes a differencing child of the read-only base, generation 2 and without checkpoints',
      fn: async () => {
        const script = windowsMachineCreateScript({
          baseDiskPath: String.raw`C:\ProgramData\mvm\base\windows.vhdx`,
          computerName: 'mvm-win-1',
          diskPath: String.raw`C:\ProgramData\mvm\windows-win-1\disk.vhdx`,
          folder: String.raw`C:\ProgramData\mvm\windows-win-1`,
          machineName: 'mvm-win-1',
          memoryGiB: 1,
          vcpus: 4,
        },);
        expect(script,).toContain(String.raw`New-VHD -Path 'C:\ProgramData\mvm\windows-win-1\disk.vhdx' -Differencing -ParentPath 'C:\ProgramData\mvm\base\windows.vhdx'`,);
        expect(script,).toContain('-Generation 2',);
        expect(script,).toContain('-EnableSecureBoot Off',);
        expect(script,).toContain('-AutomaticCheckpointsEnabled $false',);
        expect(script,).not.toContain('Copy-Item',);
        expect(script,).toContain('MACHINE_ID',);
        expect(script,).toContain('maker.json',);
        expect(script,).toContain('$mvmComputer = \'mvm-win-1\'',);
        const noNetwork = windowsMachineCreateScript({
          baseDiskPath: String.raw`C:\ProgramData\mvm\base\windows.vhdx`,
          computerName: 'mvm-win-1',
          diskPath: String.raw`C:\ProgramData\mvm\windows-win-1\disk.vhdx`,
          folder: String.raw`C:\ProgramData\mvm\windows-win-1`,
          machineName: 'mvm-win-1',
          memoryGiB: 1,
          network: 'none',
          vcpus: 4,
        },);
        expect(noNetwork,).not.toContain('-SwitchName',);
        expect(noNetwork,).toContain('Remove-VMNetworkAdapter -VMName $mvmVm.Name',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'opens PowerShell Direct sessions by VM identifier and keeps the password out of scripts and command lines',
      fn: async () => {
        const scripts = [
          windowsMachineDirectScript({
            machineId: '11111111-2222-3333-4444-555555555555',
            name: 'win-1',
            picturePath: String.raw`C:\ProgramData\mvm\windows-win-1\windows-stall.png`,
            waitSeconds: 30,
          },),
          windowsMachineExecScript({
            machineId: '11111111-2222-3333-4444-555555555555',
            words: ['Write-Output', 'hi'],
          },),
          windowsMachinePushScript({
            guestPath: String.raw`C:\Temp\in.bin`,
            hostPath: String.raw`C:\Temp\in.bin`,
            machineId: '11111111-2222-3333-4444-555555555555',
          },),
          windowsMachinePullScript({
            guestPath: String.raw`C:\Temp\out.bin`,
            hostPath: String.raw`C:\Temp\out.bin`,
            machineId: '11111111-2222-3333-4444-555555555555',
          },),
        ];
        for (const script of scripts) {
          expect(script,).toContain('New-PSSession -VMId',);
          expect(script,).not.toContain('New-PSSession -VMName',);
          expect(script,).toContain('[Console]::In.ReadLine()',);
        }
        expect(scripts[0],).toContain('Wait-Job -Job $mvmJob -Timeout 8',);
        expect(scripts[2],).toContain('Copy-Item -LiteralPath $mvmHost',);
        expect(scripts[2],).toContain('-ToSession $mvmSession',);
        expect(scripts[2],).not.toContain('24000',);
        expect(scripts[3],).toContain('-FromSession $mvmSession',);
        expect(scripts[3],).not.toContain('$mvmOffset, 18000 -ScriptBlock',);
        const host = windowsGuestHostScript({
          credentialsPath: String.raw`C:\ProgramData\mvm\base\windows-credentials.json`,
          innerScript: scripts[1] ?? '',
        },);
        expect(host,).toContain('# mvm-windows-guest-host',);
        expect(host,).toContain(String.raw`Get-Content -LiteralPath 'C:\ProgramData\mvm\base\windows-credentials.json'`,);
        expect(host,).toContain('ConvertFrom-Json',);
        expect(host,).toContain('[Console]::In.ReadLine()',);
        expect(host,).not.toContain('[Console]::Out.WriteLine($mvmPassword)',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'opens a guest script over a pipe without redirecting its input or output to files',
      fn: async () => {
        const host = windowsGuestHostScript({
          credentialsPath: String.raw`C:\ProgramData\mvm\base\windows-credentials.json`,
          innerScript: 'exit 0',
        },);
        expect(host,).not.toContain('Start-Process',);
        expect(host,).not.toContain('RedirectStandard',);
        expect(host,).not.toContain('GetTempFileName',);
        expect(host,).toContain('| & powershell.exe',);
        expect(host,).toContain('if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'asks the Hyper-V management service for a thumbnail, has Windows write the PNG with System.Drawing, and checks the PNG ends as a whole file',
      fn: async () => {
        const script = hyperVScreenScript({
          machineId: '11111111-2222-3333-4444-555555555555',
          pngPath: String.raw`C:\ProgramData\mvm\win-1\screen.png`,
        },);
        expect(script,).toContain('GetVirtualSystemThumbnailImage',);
        expect(script,).toContain('Add-Type -AssemblyName System.Drawing',);
        expect(script,).toContain('Format16bppRgb565',);
        expect(script,).toContain('$mvmBitmap.Save($mvmPng, [System.Drawing.Imaging.ImageFormat]::Png)',);
        expect(script,).toContain('SCREEN_STATE',);
        expect(script,).toContain('Get-VM -Id $mvmId',);
        expect(parseHyperVScreenAnswer('SCREEN_PNG\n'),).toEqual({ kind: 'png', },);
        expect(parseHyperVScreenAnswer('SCREEN_STATE Off\n'),).toEqual({ kind: 'off', state: 'Off', },);
        expect(parseHyperVScreenAnswer('SCREEN_ERROR no picture\n'),).toEqual({ kind: 'error', reason: 'no picture', },);
        expect(parseHyperVScreenAnswer('SCREEN_GONE\n'),).toEqual({ kind: 'gone', },);
        /**
         Signature and end chunk of a whole PNG, made-up bytes between them.
         */
        const whole = Buffer.concat([
          Buffer.from('89504e470d0a1a0a', 'hex',),
          Buffer.from('body', 'ascii',),
          Buffer.from('0000000049454e44ae426082', 'hex',),
        ],);
        expect(isWholePng(whole,),).toBe(true,);
        /**
         Signature alone, with no end chunk.
         */
        const signatureOnly = Buffer.from('89504e470d0a1a0a', 'hex',);
        /**
         Signature and body, with no end chunk.
         */
        const bodyOnly = Buffer.from('89504e470d0a1a0a62756479', 'hex',);
        expect(isWholePng(signatureOnly,),).toBe(false,);
        expect(isWholePng(bodyOnly,),).toBe(false,);
      },
      timeout: 60_000,
    },),
    it({
      name: 'refuses --network none on a Linux machine naming the missing hv_sock and file-copy paths rather than impossibility',
      fn: async () => {
        let refused: unknown;
        try {
          await hyperVBackend.create({
            host: 'x13-win',
            memoryGiB: 1,
            name: 'linux-none',
            network: 'none',
            vcpus: 2,
          },);
        }
        catch (error: unknown) {
          refused = error;
        }
        const text = String(refused,);
        expect(text,).toContain('hv_sock',);
        expect(text,).toContain('file-copy',);
        expect(text,).toContain('Default Switch',);
        expect(text,).not.toContain('cannot',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'runs one word as a whole PowerShell line, also when it starts with cmd, and several words as a program with its arguments',
      fn: async () => {
        const ps = windowsMachineCommandBody({ words: ['Write-Output', 'hi there',], },);
        expect(ps,).toContain('$mvmCommandName = \'Write-Output\'',);
        expect(ps,).toContain('$mvmArguments = @(\'hi there\')',);
        expect(ps,).toContain('CommandType -eq \'Application\'',);
        expect(ps,).toContain('exit $LASTEXITCODE',);
        /**
         A line that goes on after its cmd command.
         */
        const line = 'cmd /c exit 5; Write-Output after; exit 3';
        expect(windowsMachineCommandBody({ words: [line,], },).split('\n',),).toContain(line,);
        const cmd = windowsMachineCommandBody({ words: ['cmd', '/c', 'echo out & exit 7',], },);
        expect(cmd,).toContain('$mvmCommandName = \'cmd\'',);
        expect(cmd,).toContain('\'echo out & exit 7\'',);
        expect(() => windowsMachineCommandBody({ words: [], },),).toThrow('mvm exec needs a command',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'quotes native arguments so PowerShell 5.1 hands quotes, trailing backslashes and empty words on unchanged',
      fn: async () => {
        expect(windowsNativeArgumentText('a"b',),).toBe(String.raw`a\"b`,);
        expect(windowsNativeArgumentText('',),).toBe('""',);
        expect(windowsNativeArgumentText('two words',),).toBe('two words',);
        expect(windowsNativeArgumentText('C:\\dir with space\\',),).toBe(String.raw`C:\dir with space\\`,);
        expect(windowsNativeArgumentText('C:\\dir\\',),).toBe('C:\\dir\\',);
        const body = windowsMachineCommandBody({ words: ['node.exe', 'a"b', '', 'C:\\dir with space\\',], },);
        expect(body,).toContain('$mvmNativeArguments = @(',);
        expect(body,).toContain(`'a\\"b'`,);
        expect(body,).toContain(`'""'`,);
        expect(body,).toContain('@mvmNativeArguments',);
      },
      timeout: 60_000,
    },),
    it({
      name: 'parses exec markers, guest file facts, picture lines and markers',
      fn: async () => {
        const parsed = parseWindowsExecResult('MVM_EXIT 7\nMVM_OUT aGk=\nMVM_ERR ZXI=\n',);
        expect(parsed === NOT_WINDOWS_EXEC_RESULT,).toBe(false,);
        if ((typeof parsed) !== 'object')
          throw new Error('expected markers');
        expect(parsed.exitCode,).toBe(7,);
        expect(parsed.stdout.toString('utf8',),).toBe('hi',);
        expect(parsed.stderr.toString('utf8',),).toBe('er',);
        expect(parseWindowsExecResult('nothing\n',),).toBe(NOT_WINDOWS_EXEC_RESULT,);
        expect(parseWindowsGuestFileFacts('GUEST_SHA256 AB\nGUEST_SIZE 3\n',),).toEqual({
          sha256: 'ab',
          size: 3,
        },);
        expect(parseWindowsPictureLines('PICTURE C:\\a.png\n',),).toEqual({ picturePath: String.raw`C:\a.png`, },);
        const marker = parseWindowsMachineMarker(JSON.stringify({
          computerName: 'mvm-win-1',
          credentialsPath: String.raw`C:\b\c.json`,
        },),);
        expect(marker,).toEqual({
          computerName: 'mvm-win-1',
          credentialsPath: String.raw`C:\b\c.json`,
        },);
        expect(isWindowsMachineFolder(String.raw`C:\ProgramData\mvm\windows-win-1`,),).toBe(true,);
        expect(isWindowsMachineFolder(String.raw`C:\ProgramData\mvm\linux-1`,),).toBe(false,);
        expect(windowsMachineFolder({ name: 'win-1', },),).toContain('windows-win-1',);
        expect(windowsMachineMarkerPath('/r/windows-win-1',),).toBe(`/r/windows-win-1/${WINDOWS_MACHINE_MARKER_FILE}`,);
      },
      timeout: 60_000,
    },),
  ],
});

//endregion Pure pieces

//region Against the stand-in host

await describe({
  name: 'windows machine backend against the host stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'creates two machines as differencing children, lists them, runs commands both ways, transfers files by hash and destroys one',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            const base = await makeBase();
            const baseBytes = await readFile(base,);
            const created = await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-1',
              vcpus: 2,
            },);
            expect(created.osFamily,).toBe('windows',);
            expect(created.provider,).toBe('hyper-v',);
            expect(created.sizeLine,).toContain('Windows',);
            const createdTwo = await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-2',
              vcpus: 2,
            },);
            expect(createdTwo.osFamily,).toBe('windows',);
            const vms = await standInVms(world.state,);
            expect(vms,).toHaveLength(2,);
            const first = vms.find(function byName(vm,) {
              return vm.name === 'mvm-win-1';
            },);
            const second = vms.find(function byName(vm,) {
              return vm.name === 'mvm-win-2';
            },);
            expect(first?.parentPath,).toBe(base,);
            expect(second?.parentPath,).toBe(base,);
            expect(first?.id,).not.toBe(second?.id,);
            expect(first?.computerName,).not.toBe(second?.computerName,);
            expect(first?.networkAdapter,).toBe(true,);
            expect(second?.networkAdapter,).toBe(true,);
            expect(await readFile(base,),).toEqual(baseBytes,);
            const childBytes = await readFile(first?.diskPath ?? '',);
            expect(childBytes.equals(baseBytes,),).toBe(false,);
            expect(first?.folder,).toBe(windowsMachineFolder({ name: 'win-1', },),);
            const notes = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            expect(notes.map(function name(note,) {
              return note.name;
            },)
              .toSorted(),).toEqual(['win-1', 'win-2',],);
            const listed = await hyperVBackend.list({ host: 'x13-win', },);
            expect(listed.map(function rowOf(row,) {
              return row.name;
            },)
              .toSorted(),).toEqual(['win-1', 'win-2',],);
            expect(listed.map(function rowOf(row,) {
              return row.state;
            },),).toEqual(['running', 'running',],);
            await world.setWorld({},);
            const powershellRun = await hyperVBackend.exec({
              name: 'win-1',
              standardInput: 'end',
              words: ['Write-Output hi',],
            },);
            expect(powershellRun.exitCode,).toBe(0,);
            expect(powershellRun.stdout,).toBe('hi\n',);
            expect(powershellRun.stderr,).toBe('',);
            const cmdRun = await hyperVBackend.exec({
              name: 'win-1',
              standardInput: 'end',
              words: ['cmd', '/c', 'echo out & echo err 1>&2 & exit 7',],
            },);
            expect(cmdRun.exitCode,).toBe(7,);
            expect(cmdRun.stdout,).toBe('out\n',);
            expect(cmdRun.stderr,).toBe('err\n',);
            await world.setWorld({
              execStderr: 'err line\n',
              execStatus: 7,
              execStdout: 'out line\nlast',
            },);
            const exactRun = await hyperVBackend.exec({
              name: 'win-1',
              standardInput: 'end',
              words: ['Write-Output', 'ignored',],
            },);
            expect(exactRun.exitCode,).toBe(7,);
            expect(exactRun.stdout,).toBe('out line\nlast',);
            expect(exactRun.stderr,).toBe('err line\n',);
            await world.setWorld({},);
            const hostIn = join(world.root, 'both.bin',);
            const bytes = Buffer.from([0, 1, 2, 255, 254, 13, 10,],);
            await writeFile(hostIn, bytes,);
            const pushed = await hyperVBackend.pushFile({
              guestPath: String.raw`C:\Temp\both.bin`,
              hostPath: hostIn,
              name: 'win-1',
            },);
            expect(pushed,).toBe(String.raw`C:\Temp\both.bin`,);
            const pulled = await hyperVBackend.pullFile({
              guestPath: String.raw`C:\Temp\both.bin`,
              name: 'win-1',
            },);
            expect(pulled.equals(bytes,),).toBe(true,);
            await world.setWorld({ windowsCorruptTransfer: true, },);
            let refusedPush: unknown;
            try {
              await hyperVBackend.pushFile({
                guestPath: String.raw`C:\Temp\both.bin`,
                hostPath: hostIn,
                name: 'win-1',
              },);
            }
            catch (error: unknown) {
              refusedPush = error;
            }
            expect(String(refusedPush,),).toContain('did not match',);
            let refusedPull: unknown;
            try {
              await hyperVBackend.pullFile({
                guestPath: String.raw`C:\Temp\both.bin`,
                name: 'win-1',
              },);
            }
            catch (error: unknown) {
              refusedPull = error;
            }
            expect(String(refusedPull,),).toContain('did not match',);
            await world.setWorld({},);
            let missingPull: unknown;
            try {
              await hyperVBackend.pullFile({
                guestPath: String.raw`C:\Temp\missing.bin`,
                name: 'win-1',
              },);
            }
            catch (error: unknown) {
              missingPull = error;
            }
            expect(String(missingPull,),).toContain('GUEST_MISSING',);
            expect(String(missingPull,),).not.toContain('#< CLIXML',);
            await hyperVBackend.destroy({
              by: 'name',
              word: 'win-1',
            },);
            expect((await standInVms(world.state,)).map(function name(vm,) {
              return vm.name;
            },),).toEqual(['mvm-win-2',],);
            const oldFolder = windowsMachineFolder({ name: 'win-1', },);
            expect(await pathStands(oldFolder,),).toBe(false,);
            expect((await hyperVBackend.list({ host: 'x13-win', },)).map(function rowOf(row,) {
              return row.name;
            },),).toEqual(['win-2',],);
            await hyperVBackend.destroy({
              by: 'name',
              word: 'win-2',
            },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'makes a Windows machine without an adapter with --network none, runs a command and copies files both ways, and saves its screen while refusing an off machine, a black frame and no picture',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            const created = await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-none',
              network: 'none',
              vcpus: 2,
            },);
            expect(created.osFamily,).toBe('windows',);
            const vms = await standInVms(world.state,);
            expect(vms,).toHaveLength(1,);
            expect(vms[0]?.networkAdapter,).toBe(false,);
            const ran = await hyperVBackend.exec({
              name: 'win-none',
              standardInput: 'end',
              words: ['Write-Output hi',],
            },);
            expect(ran.exitCode,).toBe(0,);
            expect(ran.stdout,).toBe('hi\n',);
            const hostIn = join(world.root, 'no-net.bin',);
            const bytes = Buffer.from([0, 1, 2, 255, 254,],);
            await writeFile(hostIn, bytes,);
            const pushed = await hyperVBackend.pushFile({
              guestPath: String.raw`C:\Temp\no-net.bin`,
              hostPath: hostIn,
              name: 'win-none',
            },);
            expect(pushed,).toBe(String.raw`C:\Temp\no-net.bin`,);
            const pulled = await hyperVBackend.pullFile({
              guestPath: String.raw`C:\Temp\no-net.bin`,
              name: 'win-none',
            },);
            expect(pulled.equals(bytes,),).toBe(true,);
            await hyperVBackend.destroy({ word: 'win-none', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'saves a PNG of a running machine screen, saves a black frame like any other, and refuses an off machine, no picture and a file that is not a whole PNG',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-shot',
              vcpus: 2,
            },);
            const target = join(world.root, 'win-shot.png',);
            expect(await hyperVBackend.screenshot?.({ file: target, name: 'win-shot', },),).toBe(target,);
            const png = await readFile(target,);
            expect([...png.subarray(0, 8,),],).toEqual([137, 80, 78, 71, 13, 10, 26, 10,],);
            expect([...png.subarray(-12,),],).toEqual([0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,],);
            await world.setWorld({ screenMode: 'black', },);
            const blackTarget = join(world.root, 'win-shot-black.png',);
            expect(await hyperVBackend.screenshot?.({ file: blackTarget, name: 'win-shot', },),).toBe(blackTarget,);
            expect(await pathStands(blackTarget,),).toBe(true,);
            const refused = join(world.root, 'refused.png',);
            await world.setWorld({ screenMode: 'no-picture', },);
            let noPicture: unknown;
            try {
              await hyperVBackend.screenshot?.({ file: refused, name: 'win-shot', },);
            }
            catch (error: unknown) {
              noPicture = error;
            }
            expect(String(noPicture,),).toContain('no thumbnail',);
            expect(String(noPicture,),).toContain('no display',);
            expect(await pathStands(refused,),).toBe(false,);
            await world.setWorld({ screenMode: 'truncated', },);
            let truncated: unknown;
            try {
              await hyperVBackend.screenshot?.({ file: refused, name: 'win-shot', },);
            }
            catch (error: unknown) {
              truncated = error;
            }
            expect(String(truncated,),).toContain('not a whole PNG',);
            expect(await pathStands(refused,),).toBe(false,);
            await world.setWorld({},);
            const vmFile = join(world.state, 'x13-win', 'hyperv-vms.json',);
            const stored = JSON.parse(await readFile(vmFile, 'utf8',),) as Record<string, unknown>[];
            await writeFile(vmFile, JSON.stringify(stored.map(function turnedOff(entry,) {
              return { ...entry, state: 'Off', };
            },),),);
            let off: unknown;
            try {
              await hyperVBackend.screenshot?.({ file: refused, name: 'win-shot', },);
            }
            catch (error: unknown) {
              off = error;
            }
            expect(String(off,),).toContain('not running',);
            expect(String(off,),).toContain('Off',);
            expect(await pathStands(refused,),).toBe(false,);
            await hyperVBackend.destroy({ word: 'win-shot', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'cleans a cut-off create on the next create of the same name and leaves one ready note',
      fn: async () => {
        const world = await worldOf({ cutOffOnStart: true, },);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            let cutOff: unknown;
            try {
              await hyperVBackend.create({
                host: 'x13-win',
                image: 'windows',
                memoryGiB: 1,
                name: 'win-cut',
                vcpus: 2,
              },);
            }
            catch (error: unknown) {
              cutOff = error;
            }
            expect(String(cutOff,),).toContain('no machine identifier',);
            const leftNotes = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            expect(leftNotes,).toHaveLength(1,);
            expect(leftNotes[0]?.state,).toBe('making',);
            const cutVms = await standInVms(world.state,);
            expect(cutVms,).toHaveLength(1,);
            const oldId = cutVms[0]?.id ?? '';
            await world.setWorld({},);
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-cut',
              vcpus: 2,
            },);
            const notes = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            expect(notes,).toHaveLength(1,);
            expect(notes[0]?.state,).toBe('ready',);
            const freshId = notes[0]?.state === 'ready' ? notes[0].machineId : '';
            expect(freshId,).not.toBe(oldId,);
            const vms = await standInVms(world.state,);
            expect(vms,).toHaveLength(1,);
            expect(vms[0]?.id,).toBe(freshId,);
            await hyperVBackend.destroy({ word: 'win-cut', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'registers the deadline task with battery settings and its script ends the machine and folder',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            await hyperVBackend.create({
              deleteAfter: '5m',
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-time',
              vcpus: 2,
            },);
            const notes = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            const machineId = notes[0]?.state === 'ready' ? notes[0].machineId : '';
            const tasks: unknown = JSON.parse(await readFile(
              join(
                world.state,
                'x13-win',
                'tasks.json',
              ),
              'utf8',
            ),);
            expect(Object.keys(tasks as Record<string, unknown>,),).toEqual([`mvm-deadline-${machineId}`,],);
            const folder = windowsMachineFolder({ name: 'win-time', },);
            const scriptPath = join(
              folder,
              'destroy.ps1',
            );
            expect(await pathStands(scriptPath,),).toBe(true,);
            const destroyScript = await readFile(scriptPath, 'utf8',);
            expect(destroyScript,).toContain(`param([string]$MachineId = '${machineId}')`,);
            const answer = await runHostPowerShell({
              alias: 'x13-win',
              script: destroyScript,
            },);
            expect(answer.status,).toBe(0,);
            expect(await standInVms(world.state,),).toEqual([],);
            expect(await pathStands(folder,),).toBe(false,);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'says what it waited for and names the thumbnail when Windows never answers',
      fn: async () => {
        const world = await worldOf({ windowsNeverAnswers: true, },);
        await withEnv(
          envOf({
            directTimeoutMs: '350',
            root: world.root,
            state: world.state,
          },),
          async () => {
            let caught: unknown;
            try {
              await hyperVBackend.create({
                host: 'x13-win',
                image: 'windows',
                memoryGiB: 1,
                name: 'win-silent',
                vcpus: 2,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            const text = String(caught,);
            expect(text,).toContain('did not answer',);
            expect(text,).toContain('PowerShell Direct',);
            expect(text,).toContain('New-PSSession -VMId',);
            expect(text,).toContain('Thumbnail of the machine saved at'.toLowerCase(),);
            expect(text,).toContain('windows-machine-stall-',);
            const notes = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            expect(notes,).toHaveLength(1,);
            await hyperVBackend.destroy({ word: 'win-silent', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'ends with destroy --all only the machines this checkout made',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-own',
              vcpus: 2,
            },);
            const [ownNote] = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            expect(ownNote?.state,).toBe('ready',);
            const ownId = ownNote?.state === 'ready' ? ownNote.machineId : '';
            const foreignId = 'ffffffff-ffff-ffff-ffff-ffffffffffff';
            const foreignFolder = join(
              world.root,
              'windows-win-foreign',
            );
            await mkdir(foreignFolder, { recursive: true, },);
            await writeFile(join(foreignFolder, 'marker.txt',), 'kept',);
            const vms = await standInVms(world.state,);
            await writeFile(
              join(
                world.state,
                'x13-win',
                'hyperv-vms.json',
              ),
              JSON.stringify([
                ...vms,
                {
                  computerName: 'mvm-win-foreign',
                  diskPath: join(foreignFolder, 'disk.vhdx',),
                  folder: foreignFolder,
                  id: foreignId,
                  mac: '00155D000001',
                  name: 'mvm-win-foreign',
                  parentPath: '',
                  state: 'Running',
                },
              ],),
            );
            await writeFile(
              hostNotesPath('windows',),
              JSON.stringify([
                ownNote,
                {
                  attempt: 'attempt-foreign',
                  backend: 'hyper-v',
                  checkout: '/another/checkout',
                  computer: 'other-computer',
                  createdAt: '2026-12-26T00:00:00.000Z',
                  folder: foreignFolder,
                  machineId: foreignId,
                  name: 'win-foreign',
                  pid: 1,
                  state: 'ready',
                },
              ],),
            );
            await hyperVBackend.destroyAll();
            const vmsLeft = await standInVms(world.state,);
            expect(vmsLeft.map(function id(vm,) {
              return vm.id;
            },),).toEqual([foreignId,],);
            expect((await standInVms(world.state,)).some(function own(vm,) {
              return vm.id === ownId;
            },),).toBe(false,);
            const notes = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            expect(notes,).toHaveLength(1,);
            expect(notes[0]?.name,).toBe('win-foreign',);
            expect(await readFile(join(foreignFolder, 'marker.txt',), 'utf8',),).toBe('kept',);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'destroy --all ends the other two machines, fails, and names da-02 with Hyper-V\'s reason',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            const computer = await computerMark();
            const ids = [
              '11111111-1111-1111-1111-111111111101',
              '11111111-1111-1111-1111-111111111102',
              '11111111-1111-1111-1111-111111111103',
            ];
            const names = [
              'da-01',
              'da-02',
              'da-03',
            ];
            const vms = names.map(function vm(name, index) {
              /**
               Attempt folder the note and machine carry.
               */
              const folder = join(world.root, `windows-${name}`,);
              return {
                computerName: `mvm-${name}`,
                diskPath: join(folder, 'disk.vhdx',),
                folder,
                id: ids[index] ?? '',
                mac: '00155D000001',
                name: `mvm-${name}`,
                networkAdapter: true,
                parentPath: '',
                state: 'Running',
              };
            },);
            for (const vm of vms) {
              // oxlint-disable-next-line no-await-in-loop -- one short folder, each named
              await mkdir(vm.folder, { recursive: true, },);
              // oxlint-disable-next-line no-await-in-loop -- one short file beside its folder
              await writeFile(join(vm.folder, 'marker.txt',), 'kept',);
            }
            await mkdir(join(world.state, 'x13-win',), { recursive: true, },);
            await writeFile(join(world.state, 'x13-win', 'hyperv-vms.json',), JSON.stringify(vms,),);
            await writeFile(
              hostNotesPath('windows',),
              JSON.stringify(names.map(function note(name, index) {
                return {
                  attempt: `${name}-attempt`,
                  backend: 'hyper-v',
                  checkout: '/checkout',
                  computer,
                  createdAt: '2026-12-25T20:00:00.000Z',
                  folder: join(world.root, `windows-${name}`,),
                  machineId: ids[index] ?? '',
                  name,
                  pid: 1,
                  state: 'ready',
                };
              },),),
            );
            await world.setWorld({ hypervDestroyStays: [ids[1] ?? ''], },);
            let refused: unknown;
            try {
              await hyperVBackend.destroyAll();
            }
            catch (error: unknown) {
              refused = error;
            }
            expect(String(refused,),).toContain('da-02',);
            expect(String(refused,),).toContain(`left machine ${ids[1] ?? ''}`,);
            const leftVms = await standInVms(world.state,);
            expect(leftVms.map(function name(vm,) {
              return vm.name;
            },),).toStrictEqual(['mvm-da-02',],);
            const leftNotes = await readHostNotes({ alias: 'x13-win', os: 'windows', },);
            expect(leftNotes.map(function name(note,) {
              return note.name;
            },),).toStrictEqual(['da-02',],);
            expect(
              await pathStands(join(world.root, 'windows-da-01',),),
            ).toBe(false,);
            expect(
              await pathStands(join(world.root, 'windows-da-03',),),
            ).toBe(false,);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'streams both streams live with no command deadline and echoes native argument texts',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          {
            ...envOf({
              root: world.root,
              state: world.state,
            },),
            MVM_HOST_COMMAND_TIMEOUT_MS: String(HOST_ANSWER_BOUND_MS,),
          },
          async () => {
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-stream',
              vcpus: 2,
            },);
            await world.setWorld({
              execStatus: 7,
              windowsExecChunks: [
                {
                  delayMs: 0,
                  stream: 'O',
                  text: 'first\n',
                },
                {
                  delayMs: 250,
                  stream: 'O',
                  text: 'utf8: ü\n',
                },
                {
                  delayMs: 0,
                  stream: 'E',
                  text: 'err: ü\n',
                },
              ],
              windowsExecSilentMs: SILENCE_PAST_THE_BOUND_MS,
            },);
            const arrivals: {
              readonly at: number;
              readonly stream: string;
              readonly text: string;
            }[] = [];
            const startedAt = Date.now();
            const result = await hyperVBackend.exec({
              name: 'win-stream',
              onStderr: function gotErr(chunk: Buffer,): void {
                arrivals.push({
                  at: Date.now() - startedAt,
                  stream: 'err',
                  text: chunk.toString('utf8',),
                },);
              },
              onStdout: function gotOut(chunk: Buffer,): void {
                arrivals.push({
                  at: Date.now() - startedAt,
                  stream: 'out',
                  text: chunk.toString('utf8',),
                },);
              },
              standardInput: 'end',
              words: ['Write-Output', 'hi',],
            },);
            expect(result.exitCode,).toBe(7,);
            expect(result.stdout,).toBe('',);
            expect(result.stderr,).toBe('',);
            expect(result.stdoutBytes?.byteLength ?? 0,).toBe(0,);
            expect(result.stderrBytes?.byteLength ?? 0,).toBe(0,);
            expect(result.streamed,).toBe(true,);
            const outChunks = arrivals.filter(function isOut(entry,) {
              return entry.stream === 'out';
            },);
            expect(outChunks,).toHaveLength(2,);
            expect(arrivals.at(-1)?.at,).toBeGreaterThanOrEqual((outChunks[0]?.at ?? 0) + 200,);
            await world.setWorld({ execEchoArgs: true, },);
            const words = ['node.exe', 'two words', '50%', "it's", 'a"b', 'C:\\dir\\', '',];
            const echoed = await hyperVBackend.exec({
              name: 'win-stream',
              standardInput: 'end',
              words,
            },);
            expect(JSON.parse(echoed.stdout,),).toEqual([
              'two words',
              '50%',
              "it's",
              String.raw`a\"b`,
              'C:\\dir\\',
              '""',
            ],);
            await hyperVBackend.destroy({ word: 'win-stream', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'streams a large output to its sinks without keeping it in the result',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-large',
              vcpus: 2,
            },);
            /**
             One chunk of the long output, the guest script's own read size.
             */
            const chunkBase64 = Buffer.alloc(
              GUEST_STREAM_CHUNK_BYTES,
              'x',
            )
              .toString('base64',);
            await world.setWorld({
              execStatus: 0,
              windowsExecChunks: Array.from(
                { length: LARGE_OUTPUT_CHUNKS, },
                function oneChunk() {
                  return { stream: 'O', textBase64: chunkBase64, };
                },
              ),
            },);
            let receivedChunks = 0;
            let receivedBytes = 0;
            const result = await hyperVBackend.exec({
              name: 'win-large',
              onStderr: function gotErr() {},
              onStdout: function gotOut(chunk: Buffer,) {
                receivedChunks += 1;
                receivedBytes += chunk.length;
              },
              standardInput: 'end',
              words: ['Write-Output', 'hi',],
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.streamed,).toBe(true,);
            expect(receivedChunks,).toBe(LARGE_OUTPUT_CHUNKS,);
            expect(receivedBytes,).toBe(LARGE_OUTPUT_CHUNKS * GUEST_STREAM_CHUNK_BYTES,);
            expect(result.stdout.length,).toBe(0,);
            expect(result.stderr.length,).toBe(0,);
            expect(result.stdoutBytes?.byteLength ?? 0,).toBe(0,);
            expect(result.stderrBytes?.byteLength ?? 0,).toBe(0,);
            await hyperVBackend.destroy({ word: 'win-large', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'joins a long output line that arrives in many pieces',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-pieces',
              vcpus: 2,
            },);
            /**
             Long text the command writes, ending without a newline.
             */
            const longText = `${'long line '.repeat(500)}
second ü\nno final newline`;
            await world.setWorld({
              execStatus: 3,
              execStdout: longText,
            },);
            await withEnv(
              { MVM_FAKE_SSH_STDOUT_PIECE_CHARS: '7', },
              async () => {
                const result = await hyperVBackend.exec({
                  name: 'win-pieces',
                  standardInput: 'end',
                  words: ['Write-Output', 'hi',],
                },);
                expect(result.exitCode,).toBe(3,);
                expect(result.stdout,).toBe(longText,);
                expect(result.stderr,).toBe('',);
              },
            );
            await hyperVBackend.destroy({ word: 'win-pieces', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'retries one session-open failure only before the command started and reports unknown after it started',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-retry',
              vcpus: 2,
            },);
            await world.setWorld({ windowsExecSessionFailures: 1, },);
            const retried = await hyperVBackend.exec({
              name: 'win-retry',
              standardInput: 'end',
              words: ['Write-Output', 'hi',],
            },);
            expect(retried.exitCode,).toBe(0,);
            expect(retried.stdout,).toBe('hi\n',);
            const runsFile = join(
              world.state,
              'x13-win',
              'exec-runs.jsonl',
            );
            expect((await readFile(runsFile, 'utf8',)).trim().split('\n',),).toHaveLength(1,);
            await world.setWorld({
              execStatus: 3,
              windowsExecChunks: [
                {
                  delayMs: 0,
                  stream: 'O',
                  text: 'part\n',
                },
              ],
              windowsExecFailAfterChunks: true,
            },);
            let lost: unknown;
            let partial = '';
            try {
              await hyperVBackend.exec({
                name: 'win-retry',
                onStdout: function gotPart(chunk: Buffer,): void {
                  partial += chunk.toString('utf8',);
                },
                standardInput: 'end',
                words: ['Write-Output', 'hi',],
              },);
            }
            catch (error: unknown) {
              lost = error;
            }
            expect(partial,).toBe('part\n',);
            expect(String(lost,),).toContain('result is unknown',);
            expect((await readFile(runsFile, 'utf8',)).trim().split('\n',),).toHaveLength(2,);
            await hyperVBackend.destroy({ word: 'win-retry', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'ends the guest command on interrupt and bounds the wait for the command to start',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            await hyperVBackend.create({
              host: 'x13-win',
              image: 'windows',
              memoryGiB: 1,
              name: 'win-cancel',
              vcpus: 2,
            },);
            await world.setWorld({
              windowsExecChunks: [
                {
                  delayMs: 0,
                  stream: 'O',
                  text: 'before\n',
                },
                {
                  delayMs: 60_000,
                  stream: 'O',
                  text: 'after\n',
                },
              ],
            },);
            const abort = new AbortController();
            let before = '';
            const interrupted = await hyperVBackend.exec({
              name: 'win-cancel',
              onStdout: function stopIt(chunk: Buffer,): void {
                before += chunk.toString('utf8',);
                abort.abort();
              },
              signal: abort.signal,
              standardInput: 'end',
              words: ['Write-Output', 'hi',],
            },);
            expect(before,).toBe('before\n',);
            expect(interrupted.exitCode,).toBe(130,);
            const stopped = (await readFile(
              join(
                world.state,
                'x13-win',
                'stopped-pids.jsonl',
              ),
              'utf8',
            ))
              .trim()
              .split('\n',)
              .map(function pidOf(line,) {
                return (JSON.parse(line,) as { readonly pid: number; }).pid;
              },);
            expect(stopped,).toEqual([4_242,],);
            await withEnv(
              { MVM_WINDOWS_EXEC_START_TIMEOUT_MS: '300', },
              async () => {
                await world.setWorld({
                  windowsExecChunks: [],
                  windowsExecSilentMs: 2_000,
                },);
                let unstarted: unknown;
                try {
                  await hyperVBackend.exec({
                    name: 'win-cancel',
                    standardInput: 'end',
                    words: ['Write-Output', 'hi',],
                  },);
                }
                catch (error: unknown) {
                  unstarted = error;
                }
                expect(String(unstarted,),).toContain('result is unknown',);
              },
            );
            await hyperVBackend.destroy({ word: 'win-cancel', },);
          },
        );
      },
      timeout: 180_000,
    },),
    it({
      name: 'runs a script longer than the Windows command line over standard input and keeps its exit status',
      fn: async () => {
        /**
         A comment long enough that the UTF-16LE base64 command line exceeds the
         8,191 characters cmd.exe holds: 3,500 characters encode to 9,336.
         */
        const LONG_SCRIPT_COMMENT_CHARACTERS = 3_500;
        const world = await worldOf({},);
        await withEnv(
          envOf({
            root: world.root,
            state: world.state,
          },),
          async () => {
            /**
             Long script whose own status is 7.
             */
            const longScript = [
              '# mvm-stand-in-exit 7',
              `# ${'x'.repeat(LONG_SCRIPT_COMMENT_CHARACTERS,)}`,
            ].join('\n',);
            const answer = await runHostPowerShell({
              alias: 'x13-win',
              deadlineMs: 5_000,
              script: longScript,
            },);
            expect(answer.status,).toBe(7,);
          },
        );
      },
      timeout: 60_000,
    },),
  ],
});

//endregion Against the stand-in host
