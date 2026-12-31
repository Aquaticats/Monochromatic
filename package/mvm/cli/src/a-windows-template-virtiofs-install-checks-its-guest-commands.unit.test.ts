/**
 The VirtioFS installer a Windows template bake runs in its guest fails the bake
 when a guest command it sends finishes with a nonzero status, so a failed MSI
 install cannot bake a template whose guest has no VirtioFsSvc.

 The guest is the stand-in in `fixture.fake-virsh.ts`, which records the guest
 agent commands and reports a scripted exit status for each launch. No domain, no
 guest and no Windows installation exists in this file.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';


import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-in virsh

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its data folder lives inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-virtiofs-install-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(home, 'cache',);

/**
 Stand-in `virsh` this package ships for its tests.
 */
const FAKE_VIRSH_PATH = join(
  import.meta.dirname,
  'fixture.fake-virsh.ts',
);

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
  FAKE_VIRSH_PATH,
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const { installVirtioFs, } = mvm;

/**
 A logger that records nothing: the cases read what the installer throws, not its
 progress lines.
 */
const QUIET = { info: function info(): void {}, };

/**
 Name of the bake machine the install is handed; made up for this test.
 */
const BAKE_NAME = 'bake-under-test';

//endregion Disposable home and stand-in virsh

//region Fixtures

/**
 Writes the stand-in `virsh` scenario for one case.

 The stand-in guest has a `C:` directory, which a real Windows guest has and the
 stand-in creates only when a case makes it, so the WinFsp push has a folder to
 land in.

 @param scenario - what the guest agent reports for the launches

 @param state - state directory this case's stand-in reads and writes, which is
 its own so launch order and removed definitions from another case do not reach it
 */
async function writeScenario({
  scenario,
  state,
}: {
  readonly scenario: Readonly<Record<string, unknown>>;
  readonly state: string;
},): Promise<void> {
  await mkdir(
    join(
      state,
      'guest',
      'C',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'scenario.json',
    ),
    JSON.stringify(scenario,),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
}

/**
 Writes a cached WinFsp installer the installer pushes to the guest.

 @returns path of the file pushed
 */
async function writeWinfspMsi(): Promise<string> {
  /**
   Folder the cached installer stands in.
   */
  const cache = join(
    home,
    'cache',
  );
  await mkdir(
    cache,
    { recursive: true, },
  );
  /**
   Path of the stand-in installer file.
   */
  const path = join(
    cache,
    'winfsp.msi',
  );
  await writeFile(
    path,
    'stand-in WinFsp installer bytes, read by no program\n',
  );
  return path;
}

/**
 Runs the installer and returns what it threw, or undefined when it returned.

 @param winfspMsiPath - path of the installer pushed to the guest

 @returns the thrown error, when the installer threw
 */
async function installError(winfspMsiPath: string,): Promise<unknown> {
  try {
    await installVirtioFs({
      name: BAKE_NAME,
      rl: QUIET,
      winfspMsiPath,
    },);
    return undefined;
  }
  catch (error) {
    return error;
  }
}

//endregion Fixtures

await describe({
  name: 'a Windows template VirtioFS install checks its guest commands',
  concurrency: 1,
  children: [
    it({
      name: 'fails when the WinFsp installer command reports a nonzero exit status',
      fn: async () => {
        await writeScenario({
          scenario: { execExitCode: 1, },
          state: join(
            home,
            'virsh-state-winfsp',
          ),
        },);
        /**
         Installer file pushed to the guest.
         */
        const msi = await writeWinfspMsi();
        /**
         What the install threw.
         */
        const caught = await installError(msi,);
        expect(Error.isError(caught,),).toBe(true,);
        if (Error.isError(caught,)) {
          expect(caught.message,).toContain('WinFsp',);
          expect(caught.message,).toContain('status 1',);
          expect(caught.message,).toContain(String.raw`C:\winfsp-install.log`,);
        }
      },
    },),

    it({
      name: 'fails when the VirtIO guest tools installer command reports a nonzero exit status',
      fn: async () => {
        await writeScenario({
          scenario: { execExitCodes: [0, 1,], },
          state: join(
            home,
            'virsh-state-guest-tools',
          ),
        },);
        /**
         Installer file pushed to the guest.
         */
        const msi = await writeWinfspMsi();
        /**
         What the install threw.
         */
        const caught = await installError(msi,);
        expect(Error.isError(caught,),).toBe(true,);
        if (Error.isError(caught,)) {
          expect(caught.message,).toContain('VirtIO guest tools',);
          expect(caught.message,).toContain('status 1',);
          expect(caught.message,).toContain(String.raw`C:\gt-install.log`,);
        }
      },
    },),

    it({
      name: 'fails when the VirtioFsSvc startup command reports a nonzero exit status',
      fn: async () => {
        await writeScenario({
          scenario: { execExitCodes: [0, 0, 1,], },
          state: join(
            home,
            'virsh-state-service',
          ),
        },);
        /**
         Installer file pushed to the guest.
         */
        const msi = await writeWinfspMsi();
        /**
         What the install threw.
         */
        const caught = await installError(msi,);
        expect(Error.isError(caught,),).toBe(true,);
        if (Error.isError(caught,)) {
          expect(caught.message,).toContain('VirtioFsSvc',);
          expect(caught.message,).toContain('status 1',);
        }
      },
    },),

    it({
      name: 'sends PowerShell commands that report msiexec exit status and fail when the service change is refused',
      fn: async () => {
        /**
         State directory this case's stand-in records its calls in.
         */
        const state = join(
          home,
          'virsh-state-commands',
        );
        await writeScenario({
          scenario: { execExitCodes: [0, 0, 0,], },
          state,
        },);
        /**
         Installer file pushed to the guest.
         */
        const msi = await writeWinfspMsi();
        await installVirtioFs({
          name: BAKE_NAME,
          rl: QUIET,
          winfspMsiPath: msi,
        },);
        /**
         Every PowerShell command sent through the guest agent, as the stand-in
         logged it.
         */
        const commands: string[] = [];
        /**
         The stand-in's call log, one JSON array of arguments per line.
         */
        const log = await readFile(
          join(
            state,
            'calls.jsonl',
          ),
          'utf8',
        );
        for (const line of log.split('\n',)) {
          if (line === '')
            continue;
          /**
           One logged argument list, typed as unknown until checked.
           */
          const parsed: unknown = JSON.parse(line,);
          if (!Array.isArray(parsed,))
            continue;
          /**
           The logged arguments, filtered to text.
           */
          const argv = parsed.filter(function isText(element: unknown,): element is string {
            return (typeof element) === 'string';
          },);
          /**
           Position of the agent command argument, or -1 for a call that was not one.
           */
          const at = argv.indexOf('qemu-agent-command',);
          if (at === (-1))
            continue;
          /**
           The guest agent request, which is the last argument of the call.
           */
          const message: unknown = JSON.parse(argv.at(-1,) ?? '{}',);
          if (((typeof message) !== 'object') || (message === null)
            || (!('execute' in message)) || (message.execute !== 'guest-exec')
            || (!('arguments' in message)))
            continue;
          /**
           The launch arguments of the agent request, when it is a guest-exec.
           */
          const launch = message.arguments;
          if (((typeof launch) !== 'object') || (launch === null) || (!('arg' in launch)))
            continue;
          /**
           The words the guest was launched with.
           */
          if (!Array.isArray(launch.arg,))
            continue;
          /**
           The same words typed as unknown elements, so reading the last one is
           an unknown value to narrow rather than an unchecked any.
           */
          const words = launch.arg as readonly unknown[];
          /**
           The PowerShell text, after the marker statement.
           */
          const textAtEnd: unknown = words.at(-1,);
          if ((typeof textAtEnd) === 'string')
            commands.push(textAtEnd,);
        }
        /**
         The command that installs WinFsp.
         */
        const winfsp = commands.find(function installsWinfsp(command,) {
          return command.includes('winfsp.msi',);
        },);
        expect(winfsp,).toContain('-PassThru',);
        expect(winfsp,).toContain('$null = $p.Handle',);
        expect(winfsp,).toContain('exit $p.ExitCode',);
        /**
         The command that installs the VirtIO guest tools.
         */
        const guestTools = commands.find(function installsGuestTools(command,) {
          return command.includes('virtio-win-gt-x64.msi',);
        },);
        expect(guestTools,).toContain('-PassThru',);
        expect(guestTools,).toContain('$null = $p.Handle',);
        expect(guestTools,).toContain('exit $p.ExitCode',);
        expect(guestTools,).toContain('else { exit 1 }',);
        /**
         The command that configures the VirtioFsSvc startup type.
         */
        const service = commands.find(function configuresService(command,) {
          return command.includes('Set-Service',);
        },);
        expect(service,).toContain('-ErrorAction Stop',);
        expect(service,).not.toContain('-ErrorAction SilentlyContinue',);
        expect(service,).toContain('catch { exit 1 }',);
      },
    },),

    it({
      name: 'returns when every guest command reports success, including a successful install that asks for a restart',
      fn: async () => {
        await writeScenario({
          scenario: { execExitCodes: [0, 3_010, 0,], },
          state: join(
            home,
            'virsh-state-success',
          ),
        },);
        /**
         Installer file pushed to the guest.
         */
        const msi = await writeWinfspMsi();
        /**
         What the install threw, which is nothing.
         */
        const caught = await installError(msi,);
        expect(caught,).toBeUndefined();
      },
    },),
  ],
},);

await rm(
  home,
  {
    force: true,
    recursive: true,
  },
);
