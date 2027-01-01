/**
 The Windows template bake binds the viostor storage driver to a real VirtIO disk
 during one SATA boot before it moves the boot disk to the VirtIO bus, so the
 verification boot cannot meet a driver that no device ever attached.

 The machine is the stand-in in `fixture.fake-virsh.ts` and the disk creator is a
 script this file writes. No libvirt domain, guest or disk image exists in any
 case.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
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

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its data folder lives inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-windows-virtio-bind-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);

// Set HOME before the harness loads mvm and its process-wide paths.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The template definitions and boots must use the same private session as other bake tests.
 */
await using _session = await templateSession(home,);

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
]);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  verifyVirtioBoot,
  WINDOWS_VIRTIO_BIND_DISK_SIZE,
  windowsVirtioBindTemplateDefinition,
  windowsVirtioVerifyTemplateDefinition,
} = mvm;

/**
 A logger that records nothing: the cases read the recorded calls, not progress lines.
 */
const QUIET = { info: function info(): void {}, };

/**
 Name of the bake machine the verification phase is handed; made up for this test.
 */
const BAKE_NAME = 'bake-under-test';

/**
 Name that machine's domain carries in the stand-in.
 */
const TEMPLATE_DOMAIN = `mvm-${BAKE_NAME}`;

/**
 Text the verifier's throwaway disk is created under the VM directory with.
 */
const BIND_DISK_FILE_NAME = 'virtio-bind.qcow2';

/**
 Log a stand-in `qemu-img` writes its argument lists to, beside the disk it creates.
 */
const QEMU_IMG_CALLS_FILE = 'qemu-img-calls.jsonl';

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Writes a stand-in `qemu-img` that logs its arguments and creates the file it is
 asked to create, so the cases can read which disk was requested and see that the
 throwaway disk is gone after the bake's verification phase.

 @returns path of the executable
 */
async function writeQemuImg(): Promise<string> {
  /**
   Folder for the stand-in executable.
   */
  const bin = join(
    home,
    'bin',
  );
  await mkdir(
    bin,
    { recursive: true, },
  );
  /**
   Path of the stand-in.
   */
  const path = join(
    bin,
    'qemu-img',
  );
  await writeFile(
    path,
    `#!${process.execPath}
const { appendFileSync, mkdirSync, writeFileSync } = require('node:fs');
const { dirname, join } = require('node:path');
const args = process.argv.slice(2);
if (args[0] === 'create') {
  const target = args.at(-2);
  mkdirSync(dirname(target), { recursive: true });
  appendFileSync(join(dirname(target), ${JSON.stringify(QEMU_IMG_CALLS_FILE,)}), JSON.stringify(args) + '\\n');
  writeFileSync(target, '');
}
`,
  );
  await chmod(
    path,
    0o700,
  );
  return path;
}

/**
 Writes the scenario the stand-in `virsh` answers with for one case: the template
 machine is shut off when the bake waits on it and carries no virtiofs share. Each
 case gets its own state directory so recorded calls do not reach another case.

 @param scenario - scenario entries this case adds, such as a scripted guest command status

 @param state - state directory this case's stand-in reads and writes
 */
async function writeScenario({
  scenario = {},
  state,
}: {
  readonly scenario?: Readonly<Record<string, unknown>>;
  readonly state: string;
},): Promise<void> {
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'scenario.json',
    ),
    JSON.stringify({
      ...scenario,
      domains: [
        {
          name: TEMPLATE_DOMAIN,
          state: 'running',
        },
      ],
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = state;
}

/**
 Checks that a parsed JSON value is a list of strings.

 @param value - parsed JSON value

 @returns whether `value` is a list of strings
 */
function isStringList(value: unknown,): value is readonly string[] {
  return Array.isArray(value,)
    && value.every(function isText(item: unknown,) {
      return (typeof item) === 'string';
    },);
}

/**
 Reads one JSON-lines file whose lines are lists of strings.

 @param path - file to read

 @returns parsed lines in file order
 */
async function readStringListLines(path: string,): Promise<readonly (readonly string[])[]> {
  /**
   File text, split into non-empty lines.
   */
  const lines = (await readFile(
    path,
    'utf8',
  )).split('\n',)
    .filter(function notEmpty(line,) {
      return line !== '';
    },);
  return lines.map(function parseLine(line,) {
    /**
     Parsed line, checked before use.
     */
    const parsed: unknown = JSON.parse(line,);
    if (!isStringList(parsed,))
      throw new Error('expected a JSON list of strings',);
    return parsed;
  },);
}

/**
 One definition the stand-in recorded, as `definitions.jsonl` writes it.

 @example
 ```ts
 const record: DefinitionRecord = { name: 'mvm-bake-under-test', xml: '<domain>' };
 ```
 */
type DefinitionRecord = {
  readonly name: string;
  readonly xml: string;
};

/**
 Reads a recorded definition list entry.

 @param value - parsed JSON value

 @returns whether `value` is a {@link DefinitionRecord}
 */
function isDefinitionRecord(value: unknown,): value is DefinitionRecord {
  return ((typeof value) === 'object') && (value !== null)
    && ('name' in value) && ((typeof value.name) === 'string')
    && ('xml' in value) && ((typeof value.xml) === 'string');
}

/**
 Reads every definition the stand-in recorded, in order.

 @param state - state directory of the case's stand-in

 @returns the definitions in the order they were written
 */
async function readDefinitions(state: string,): Promise<readonly DefinitionRecord[]> {
  /**
   File the stand-in appends each definition to.
   */
  const text = await readFile(
    join(
      state,
      'defined',
      'definitions.jsonl',
    ),
    'utf8',
  );
  return text.split('\n',)
    .filter(function notEmpty(line,) {
      return line !== '';
    },)
    .map(function parseDefinition(line,) {
      /**
       Parsed definition, checked before use.
       */
      const parsed: unknown = JSON.parse(line,);
      if (!isDefinitionRecord(parsed,))
        throw new Error('expected a definition record',);
      return parsed;
    },);
}

/**
 Checks whether one recorded call defines a domain.

 @param call - arguments of one `virsh` call

 @returns whether the call is `define`
 */
function isDefineCall(call: readonly string[],): boolean {
  return call.includes('define',);
}

/**
 Checks whether one recorded call asks the guest agent for a ping.

 @param call - arguments of one `virsh` call

 @returns whether the call is a `guest-ping` agent command
 */
function isGuestPingCall(call: readonly string[],): boolean {
  return call.includes('qemu-agent-command',)
    && (call.at(-1,) ?? '').includes('"execute":"guest-ping"',);
}

//endregion Fixtures

/**
 Limits of a shutdown wait counted in looks at the guest: a guest that does not
 go off at once counts as hanging by the next look.
 */
const HANGS_AT_ONCE = {
  askAgainMs: 1,
  leastMs: 0,
  pollIntervalMs: 1,
  progressBytes: 100,
  stallMs: 1,
};

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: verifyVirtioBoot.name,
      children: [
        it({
          name: 'switches a hanging guest off at each of its shutdowns and boots once more before the capture',
          fn: async () => {
            /**
             State directory of this case's stand-in `virsh`.
             */
            const state = join(
              home,
              'virsh-state-hanging-shutdowns',
            );
            // The guest hangs until the third start: after SATA, after the binding boot and after the verification boot.
            await writeScenario({
              scenario: {
                execExitCode: 0,
                shutdownHangsUntilStart: 3,
              },
              state,
            },);
            process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([await writeQemuImg(),],);
            /**
             VM directory the bake owns.
             */
            const vmDir = join(
              home,
              'vms-hanging-shutdowns',
            );
            await mkdir(
              vmDir,
              { recursive: true, },
            );
            await verifyVirtioBoot({
              diskPath: join(
                vmDir,
                'disk.qcow2',
              ),
              name: BAKE_NAME,
              rl: QUIET,
              shutdownLimits: HANGS_AT_ONCE,
              vmDir,
            },);
            /**
             Every `virsh` call the phase made, in order.
             */
            const calls = await readStringListLines(join(
              state,
              'calls.jsonl',
            ),);
            expect(calls.filter(function switchesOff(call,) {
              return call.includes('destroy',);
            },).length,).toBe(3,);
            expect(calls.filter(function starts(call,) {
              return call.includes('start',);
            },).length,).toBe(3,);
          },
        },),
        it({
          name: 'boots the installed disk on SATA with a throwaway VirtIO disk before the VirtIO verification boot',
          fn: async () => {
            /**
             State directory of this case's stand-in `virsh`.
             */
            const state = join(
              home,
              'virsh-state-bind-before-verify',
            );
            await writeScenario({
              scenario: { execExitCode: 0, },
              state,
            },);
            process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([await writeQemuImg(),],);
            /**
             VM directory the bake owns.
             */
            const vmDir = join(
              home,
              'vms-bind-before-verify',
            );
            await mkdir(
              vmDir,
              { recursive: true, },
            );
            /**
             Installed disk the verification pass boots from.
             */
            const diskPath = join(
              vmDir,
              'disk.qcow2',
            );
            await writeFile(
              diskPath,
              '',
            );
            /**
             Throwaway disk the binding boot attaches on VirtIO.
             */
            const bindDiskPath = join(
              vmDir,
              BIND_DISK_FILE_NAME,
            );

            await verifyVirtioBoot({
              diskPath,
              name: BAKE_NAME,
              rl: QUIET,
              vmDir,
            },);

            /**
             Definitions the stand-in recorded, in order.
             */
            const definitions = await readDefinitions(state,);
            expect(definitions.length,).toBe(2,);
            /**
             The SATA boot with the throwaway VirtIO disk, then the VirtIO verification boot with the boot disk alone.
             */
            const [bindDefinition, verifyDefinition,] = definitions;
            if ((bindDefinition === undefined) || (verifyDefinition === undefined))
              throw new Error('expected two domain definitions',);
            expect(bindDefinition.name,).toBe(TEMPLATE_DOMAIN,);
            expect(bindDefinition.xml,).toContain(`<source file="${diskPath}" />`,);
            expect(bindDefinition.xml,).toContain(`<source file="${bindDiskPath}" />`,);
            expect(bindDefinition.xml,).toContain('<target dev="sda" bus="sata" />',);
            expect(bindDefinition.xml,).toContain('<target dev="vda" bus="virtio" />',);
            expect(verifyDefinition.name,).toBe(TEMPLATE_DOMAIN,);
            expect(verifyDefinition.xml,).toContain(`<source file="${diskPath}" />`,);
            expect(verifyDefinition.xml,).toContain('<target dev="vda" bus="virtio" />',);
            expect(verifyDefinition.xml,).not.toContain('<target dev="sda" bus="sata" />',);
            expect(verifyDefinition.xml,).not.toContain(bindDiskPath,);

            /**
             Every `virsh` call the phase made, in order.
             */
            const calls = await readStringListLines(join(
              state,
              'calls.jsonl',
            ),);
            /**
             Positions of the two `define` calls.
             */
            const defineIndexes = calls.flatMap(function definePosition(call, index,) {
              return isDefineCall(call,) ? [index,] : [];
            },);
            /**
             First and second definition positions.
             */
            const [firstDefine, secondDefine,] = defineIndexes;
            if ((firstDefine === undefined) || (secondDefine === undefined))
              throw new Error('expected two define calls',);
            /**
             Whether the guest agent answered between the bind definition and the verify definition.
             */
            const pingBetweenDefinitions = calls.some(function pingsBetween(
              call,
              index,
            ) {
              return (index > firstDefine) && (index < secondDefine) && isGuestPingCall(call,);
            },);
            expect(pingBetweenDefinitions,).toBe(true,);
            /**
             Whether the guest was asked for the viostor boot-start service between the two definitions.
             */
            const checkRanBetweenDefinitions = calls.some(function checksViostor(
              call,
              index,
            ) {
              return (index > firstDefine) && (index < secondDefine)
                && call.includes('qemu-agent-command',)
                && (call.at(-1,) ?? '').includes('viostor',);
            },);
            expect(checkRanBetweenDefinitions,).toBe(true,);

            /**
             Calls the stand-in `qemu-img` recorded.
             */
            const qemuImgCalls = await readStringListLines(join(
              vmDir,
              QEMU_IMG_CALLS_FILE,
            ),);
            expect(qemuImgCalls,).toStrictEqual([[
              'create',
              '-f',
              'qcow2',
              bindDiskPath,
              WINDOWS_VIRTIO_BIND_DISK_SIZE,
            ],],);
            expect(await readdir(vmDir,),).not.toContain(BIND_DISK_FILE_NAME,);
          },
        },),
        it({
          name: 'stops before the VirtIO verification boot when the guest has no boot-start viostor service',
          fn: async () => {
            /**
             State directory of this case's stand-in `virsh`.
             */
            const state = join(
              home,
              'virsh-state-missing-viostor',
            );
            await writeScenario({
              scenario: { execExitCode: 1, },
              state,
            },);
            process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([await writeQemuImg(),],);
            /**
             VM directory the bake owns.
             */
            const vmDir = join(
              home,
              'vms-missing-viostor',
            );
            await mkdir(
              vmDir,
              { recursive: true, },
            );
            /**
             Installed disk whose VirtIO boot the check is meant to protect.
             */
            const diskPath = join(
              vmDir,
              'disk.qcow2',
            );
            await writeFile(
              diskPath,
              '',
            );
            /**
             What the phase threw when the guest reported no boot-start viostor service.
             */
            let caught: unknown;
            try {
              await verifyVirtioBoot({
                diskPath,
                name: BAKE_NAME,
                rl: QUIET,
                vmDir,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(Error.isError(caught,),).toBe(true,);
            if (Error.isError(caught,)) {
              expect(caught.message,).toContain('viostor',);
              expect(caught.message,).toContain('boot-start',);
              expect(caught.message,).toContain('setupapi.dev.log',);
            }
            /**
             Definitions the stand-in recorded: the bind boot only, no VirtIO verification boot.
             */
            const definitions = await readDefinitions(state,);
            expect(definitions.length,).toBe(1,);
            /**
             Every `virsh` call the phase made, in order.
             */
            const calls = await readStringListLines(join(
              state,
              'calls.jsonl',
            ),);
            /**
             Positions of the `define` calls.
             */
            const defineIndexes = calls.flatMap(function definePosition(call, index,) {
              return isDefineCall(call,) ? [index,] : [];
            },);
            expect(defineIndexes.length,).toBe(1,);
            const [firstDefine,] = defineIndexes;
            if (firstDefine === undefined)
              throw new Error('expected the bind definition',);
            /**
             Whether the guest agent was pinged after the bind definition, which shows the phase
             reached the check before giving up.
             */
            const pingAfterDefine = calls.some(function pingsAfterDefine(call, index,) {
              return (index > firstDefine) && isGuestPingCall(call,);
            },);
            expect(pingAfterDefine,).toBe(true,);
          },
        },),
      ],
    },),

    describe({
      name: windowsVirtioBindTemplateDefinition.name,
      children: [
        it({
          name: 'keeps the installed disk on SATA and attaches the throwaway disk on VirtIO',
          fn: async () => {
            /**
             Definition under test with the two disks a binding boot carries.
             */
            const xml = windowsVirtioBindTemplateDefinition({
              bindDiskPath: '/vms/template-setup/virtio-bind.qcow2',
              diskPath: '/vms/template-setup/disk.qcow2',
              name: BAKE_NAME,
            },);

            expect(xml,).toContain('<source file="/vms/template-setup/disk.qcow2" />',);
            expect(xml,).toContain('<source file="/vms/template-setup/virtio-bind.qcow2" />',);
            expect(xml,).toContain('<target dev="sda" bus="sata" />',);
            expect(xml,).toContain('<target dev="vda" bus="virtio" />',);
          },
        },),
        it({
          name: 'differs from the verification definition, which carries only the VirtIO boot disk',
          fn: async () => {
            /**
             Verification definition under test, the control the binding definition is read against.
             */
            const xml = windowsVirtioVerifyTemplateDefinition({ diskPath: '/vms/template-setup/disk.qcow2', name: BAKE_NAME, },);

            expect(xml,).toContain('<target dev="vda" bus="virtio" />',);
            expect(xml,).not.toContain('bus="sata"',);
            expect(xml,).not.toContain('virtio-bind.qcow2',);
          },
        },),
      ],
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
