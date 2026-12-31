/**
 One shared start function answers for every image bake of mvm: the Ubuntu
 template, the Podman image, the Windows layers, the Google Cloud image and the
 Beam template all spawn the stand-in `systemd-run` with the words recorded
 before the five starts became one function, except that the Beam and Google
 Cloud units also carry the lowest priority of a bake unit.

 The stand-ins are `fixture.fake-systemd-run.ts` and `fixture.fake-podman.ts`.
 No real unit starts and no image bakes.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  declareThatThisProgramRunsItsOwnWorkers,
  startBeamDevToolsImageBake,
  startDevToolsTemplateBake,
  startGcloudDevToolsImageBake,
  startImageBakeInItsOwnUnit,
  startPodmanDevToolsImageBake,
  startWindowsDevToolsBakeUnit,
  WINDOWS_BAKE_UNIT_RUNTIME_MAX_SEC,
} from '../dist/final/node/index.mjs';
import {
  CLI_PATH,
  createSandbox,
  installFakeSystemdRun,
  type Sandbox,
  writeExecutable,
} from './fixture.cli-harness.ts';
import { CLAIM_DELAY_ENV, } from './fixture.fake-systemd-run.ts';
import {
  WAIT_LAST_RESORT_MS,
  waitForSystemdRunCalls,
} from './fixture.wait-for-systemd-run-calls.ts';
import { it, } from './fixture.test-limits.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Fixtures

/**
 Script path the started unit would run, fixed so the recorded words compare.
 */
const ENTRY = '/stand-in/mvm-cli.ts';

/**
 Environment values the five starts hand on, fixed so the recorded words compare.
 */
const FIXED_ENVIRONMENT = {
  DBUS_SESSION_BUS_ADDRESS: 'unix:path=/stand-in/bus',
  HOME: '/stand-in/home',
  MVM_BEAM_COMMAND: '["beam"]',
  MVM_BEAM_DATA_DIR: '/stand-in/beam-data',
  MVM_BEAM_DESTROY_POLL_MS: '11',
  MVM_BEAM_QUOTA_RETRY_MS: '12',
  MVM_BEAM_TTL_SECONDS: '13',
  MVM_FAKE_VM_SESSION_ROOT: '/stand-in/sessions',
  MVM_GCLOUD_COMMAND: '["gcloud"]',
  MVM_GCLOUD_DATA_DIR: '/stand-in/gcloud-data',
  MVM_GCLOUD_NETWORK: 'stand-in-network',
  MVM_GCLOUD_PROJECT: 'stand-in-project',
  MVM_GCLOUD_ZONES: 'z1,z2',
  MVM_PRICE_LISTS_DIR: '/stand-in/prices',
  MVM_QEMU_IMG_COMMAND: '["qemu-img"]',
  MVM_VIRSH_COMMAND: '["virsh"]',
  XDG_CACHE_HOME: '/stand-in/cache',
  XDG_RUNTIME_DIR: '/stand-in/runtime',
} as const;

/**
 Lock root the Ubuntu template, Podman image and Windows layer bakes read.
 */
const LOCK_ROOT = '/stand-in/lock-root';

/**
 Repository root the Beam template bake reads its recipe from.
 */
const BEAM_RECIPE_ROOT = '/stand-in/beam-recipe-root';

/**
 Sets the process variables the five starts hand on and the stand-in needs, and
 returns a disposable restoring every variable it touched.

 @param sandbox - sandbox whose stand-in directories the variables name

 @returns disposable restoring the variables
 */
function useStandInEnvironment(sandbox: Sandbox,): Disposable {
  /**
   Variables to set for this case.
   */
  const values: Record<string, string> = {
    ...FIXED_ENVIRONMENT,
    MVM_FAKE_PODMAN_DIR: join(sandbox.home, 'fake-podman-state',),
    MVM_FAKE_VIRSH_DIR: sandbox.state,
    MVM_PODMAN_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      join(import.meta.dirname, 'fixture.fake-podman.ts',),
    ],),
    PATH: sandbox.bin,
    [CLAIM_DELAY_ENV]: '10',
  };
  /**
   Previous values of variables this scope sets that already held one.
   */
  const previous = new Map<string, string>();
  /**
   Variables this scope sets that held nothing before it.
   */
  const absent = new Set<string>();
  for (const [name, value,] of Object.entries(values,)) {
    /**
     Value the variable held before this scope.
     */
    const prior = process.env[name];
    if (prior === undefined)
      absent.add(name,);
    else
      previous.set(name, prior,);
    process.env[name] = value;
  }
  /**
   Script path the process had before this case.
   */
  const [, previousEntry,] = process.argv;
  process.argv[1] = ENTRY;
  return {
    [Symbol.dispose](): void {
      if (previousEntry === undefined)
        process.argv.splice(
          1,
          1,
        );
      else
        process.argv.splice(
          1,
          1,
          previousEntry,
        );
      for (const name of absent)
        Reflect.deleteProperty(process.env, name,);
      for (const [name, value,] of previous)
        process.env[name] = value;
    },
  };
}

//endregion Fixtures

await describe({
  name: 'an image bake starts in a unit of its own',
  concurrency: 1,
  children: [
    it({
      name: 'runs the mvm command beside its own code when a program that is not the mvm command starts a bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRun({ sandbox, },);
        using _environment = useStandInEnvironment(sandbox,);
        /**
         Script of a program that uses mvm's code, such as the server agents start.
         */
        const otherProgram = '/stand-in/mcp-mvm/src/index.ts';
        process.argv[1] = otherProgram;
        const quiet = {
          debug() {},
          info() {},
        };
        /**
         Unit name the stand-in records this start under.
         */
        const unitName = 'mvm-stand-in-bake-from-another-program';
        expect(await startImageBakeInItsOwnUnit({
          answerWaitMs: WAIT_LAST_RESORT_MS,
          entryArgs: [
            '--backend',
            'beam',
            'bake-stored-image',
          ],
          environment: {},
          rl: quiet,
          subject: 'the stand-in bake',
          unitName,
        },),).toEqual({ started: true, },);
        /**
         Arguments the stand-in `systemd-run` recorded for the unit.
         */
        const args = await waitForSystemdRunCalls({
          sandbox,
          unitName,
        },);
        /**
         Place in the recorded arguments where the command to run starts.
         */
        const programAt = args.indexOf(process.execPath,);
        expect(programAt,).toBeGreaterThan(-1,);
        expect(args.slice(programAt,),).toEqual([
          process.execPath,
          CLI_PATH,
          '--backend',
          'beam',
          'bake-stored-image',
        ],);
        expect(args,).not.toContain(otherProgram,);
      },
    },),
    it({
      name: 'starts all five bakes with the words recorded before the shared start function, with Beam and Google Cloud gaining the lowest priority of a bake unit',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRun({ sandbox, },);
        using _environment = useStandInEnvironment(sandbox,);
        // This case stands for the mvm command itself, which declares that it answers its workers' hidden words.
        declareThatThisProgramRunsItsOwnWorkers();
        /**
         Recipe folder Google Cloud searches upward from.
         */
        const gcloudRecipeRoot = join(sandbox.home, 'gcloud-recipe-root',);
        await mkdir(gcloudRecipeRoot, { recursive: true, },);
        await writeFile(join(gcloudRecipeRoot, 'chromapm.lock.json',), '{}',);
        /**
         Working folder this case restores after Google Cloud's upward search.
         */
        const originalCwd = process.cwd();
        const quiet = {
          debug() {},
          info() {},
        };

        //region Ubuntu template

        expect(await startDevToolsTemplateBake({
          rl: quiet,
          root: LOCK_ROOT,
        },),).toBe(true,);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-libvirt-dev-tools-template-bake',
        },),).toEqual([
          '--user',
          '--unit=mvm-libvirt-dev-tools-template-bake',
          '--collect',
          '--property=CPUWeight=idle',
          '--property=IOWeight=1',
          '--expand-environment=no',
          `--setenv=HOME=${FIXED_ENVIRONMENT.HOME}`,
          `--setenv=PATH=${sandbox.bin}`,
          `--setenv=XDG_CACHE_HOME=${FIXED_ENVIRONMENT.XDG_CACHE_HOME}`,
          `--setenv=XDG_RUNTIME_DIR=${FIXED_ENVIRONMENT.XDG_RUNTIME_DIR}`,
          `--setenv=DBUS_SESSION_BUS_ADDRESS=${FIXED_ENVIRONMENT.DBUS_SESSION_BUS_ADDRESS}`,
          `--setenv=MVM_VIRSH_COMMAND=${FIXED_ENVIRONMENT.MVM_VIRSH_COMMAND}`,
          `--setenv=MVM_QEMU_IMG_COMMAND=${FIXED_ENVIRONMENT.MVM_QEMU_IMG_COMMAND}`,
          `--setenv=MVM_FAKE_VIRSH_DIR=${sandbox.state}`,
          `--setenv=MVM_FAKE_VM_SESSION_ROOT=${FIXED_ENVIRONMENT.MVM_FAKE_VM_SESSION_ROOT}`,
          `--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${LOCK_ROOT}`,
          process.execPath,
          ENTRY,
          '--backend',
          'libvirt',
          'bake-dev-tools-template',
        ],);

        //endregion Ubuntu template

        //region Podman image

        expect(await startPodmanDevToolsImageBake({
          rl: quiet,
          root: LOCK_ROOT,
        },),).toBe(true,);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-podman-dev-tools-image-bake',
        },),).toEqual([
          '--user',
          '--unit=mvm-podman-dev-tools-image-bake',
          '--collect',
          '--property=CPUWeight=idle',
          '--property=IOWeight=1',
          '--expand-environment=no',
          `--setenv=HOME=${FIXED_ENVIRONMENT.HOME}`,
          `--setenv=PATH=${sandbox.bin}`,
          `--setenv=XDG_CACHE_HOME=${FIXED_ENVIRONMENT.XDG_CACHE_HOME}`,
          `--setenv=XDG_RUNTIME_DIR=${FIXED_ENVIRONMENT.XDG_RUNTIME_DIR}`,
          `--setenv=DBUS_SESSION_BUS_ADDRESS=${FIXED_ENVIRONMENT.DBUS_SESSION_BUS_ADDRESS}`,
          `--setenv=MVM_PODMAN_COMMAND=${JSON.stringify([
            STAND_IN_RUNTIME,
            join(import.meta.dirname, 'fixture.fake-podman.ts',),
          ],)}`,
          `--setenv=MVM_FAKE_PODMAN_DIR=${join(sandbox.home, 'fake-podman-state',)}`,
          `--setenv=MVM_DEV_TOOLS_LOCK_ROOT=${LOCK_ROOT}`,
          process.execPath,
          ENTRY,
          '--backend',
          'podman',
          'bake-dev-tools-image',
          '--system',
          'ubuntu',
        ],);

        //endregion Podman image

        //region Windows layers

        expect(await startWindowsDevToolsBakeUnit({
          entryArgs: [
            '--backend',
            'libvirt',
            'bake-windows-dev-tools',
          ],
          environment: {
            MVM_WINDOWS_DEV_TOOLS_BAKE_IMAGE: 'windows',
            MVM_WINDOWS_DEV_TOOLS_BAKE_ROOT: LOCK_ROOT,
            HOME: FIXED_ENVIRONMENT.HOME,
            MVM_QEMU_IMG_COMMAND: FIXED_ENVIRONMENT.MVM_QEMU_IMG_COMMAND,
            MVM_VIRSH_COMMAND: FIXED_ENVIRONMENT.MVM_VIRSH_COMMAND,
            PATH: sandbox.bin,
            XDG_CACHE_HOME: FIXED_ENVIRONMENT.XDG_CACHE_HOME,
            XDG_RUNTIME_DIR: FIXED_ENVIRONMENT.XDG_RUNTIME_DIR,
          },
          rl: quiet,
          unitName: 'mvm-windows-dev-tools-bake-windows',
        },),).toEqual({ started: true, },);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-windows-dev-tools-bake-windows',
        },),).toEqual([
          '--user',
          '--slice=agent.slice',
          '--unit=mvm-windows-dev-tools-bake-windows',
          '--collect',
          '--property=CPUWeight=idle',
          '--property=IOWeight=1',
          '--expand-environment=no',
          '--property=CPUQuota=400%',
          '--property=MemoryMax=4G',
          '--property=TasksMax=1024',
          `--property=RuntimeMaxSec=${String(WINDOWS_BAKE_UNIT_RUNTIME_MAX_SEC,)}`,
          '--setenv=MVM_WINDOWS_DEV_TOOLS_BAKE_IMAGE=windows',
          `--setenv=MVM_WINDOWS_DEV_TOOLS_BAKE_ROOT=${LOCK_ROOT}`,
          `--setenv=HOME=${FIXED_ENVIRONMENT.HOME}`,
          `--setenv=MVM_QEMU_IMG_COMMAND=${FIXED_ENVIRONMENT.MVM_QEMU_IMG_COMMAND}`,
          `--setenv=MVM_VIRSH_COMMAND=${FIXED_ENVIRONMENT.MVM_VIRSH_COMMAND}`,
          `--setenv=PATH=${sandbox.bin}`,
          `--setenv=XDG_CACHE_HOME=${FIXED_ENVIRONMENT.XDG_CACHE_HOME}`,
          `--setenv=XDG_RUNTIME_DIR=${FIXED_ENVIRONMENT.XDG_RUNTIME_DIR}`,
          process.execPath,
          ENTRY,
          '--backend',
          'libvirt',
          'bake-windows-dev-tools',
        ],);

        //endregion Windows layers

        //region Beam template

        expect(await startBeamDevToolsImageBake({
          rl: quiet,
          root: BEAM_RECIPE_ROOT,
        },),).toBe(true,);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-beam-stored-image-bake',
        },),).toEqual([
          '--user',
          '--unit=mvm-beam-stored-image-bake',
          '--collect',
          '--property=CPUWeight=idle',
          '--property=IOWeight=1',
          '--expand-environment=no',
          `--setenv=HOME=${FIXED_ENVIRONMENT.HOME}`,
          `--setenv=PATH=${sandbox.bin}`,
          `--setenv=MVM_BEAM_COMMAND=${FIXED_ENVIRONMENT.MVM_BEAM_COMMAND}`,
          `--setenv=MVM_BEAM_DATA_DIR=${FIXED_ENVIRONMENT.MVM_BEAM_DATA_DIR}`,
          `--setenv=MVM_BEAM_DESTROY_POLL_MS=${FIXED_ENVIRONMENT.MVM_BEAM_DESTROY_POLL_MS}`,
          `--setenv=MVM_BEAM_QUOTA_RETRY_MS=${FIXED_ENVIRONMENT.MVM_BEAM_QUOTA_RETRY_MS}`,
          `--setenv=MVM_BEAM_TTL_SECONDS=${FIXED_ENVIRONMENT.MVM_BEAM_TTL_SECONDS}`,
          `--setenv=MVM_PRICE_LISTS_DIR=${FIXED_ENVIRONMENT.MVM_PRICE_LISTS_DIR}`,
          `--setenv=XDG_CACHE_HOME=${FIXED_ENVIRONMENT.XDG_CACHE_HOME}`,
          `--setenv=MVM_BEAM_BAKE_ROOT=${BEAM_RECIPE_ROOT}`,
          process.execPath,
          ENTRY,
          '--backend',
          'beam',
          'bake-stored-image',
        ],);

        //endregion Beam template

        //region Google Cloud image

        /**
         Disposable restoring the working folder after Google Cloud's upward search.
         */
        using _workingFolder = {
          [Symbol.dispose](): void {
            process.chdir(originalCwd,);
          },
        };
        process.chdir(gcloudRecipeRoot,);
        expect(await startGcloudDevToolsImageBake({
          rl: quiet,
          zone: 'us-central1-a',
        },),).toBe(true,);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-gcloud-stored-image-bake',
        },),).toEqual([
          '--user',
          '--unit=mvm-gcloud-stored-image-bake',
          '--collect',
          '--property=CPUWeight=idle',
          '--property=IOWeight=1',
          '--expand-environment=no',
          `--setenv=HOME=${FIXED_ENVIRONMENT.HOME}`,
          `--setenv=PATH=${sandbox.bin}`,
          `--setenv=MVM_GCLOUD_COMMAND=${FIXED_ENVIRONMENT.MVM_GCLOUD_COMMAND}`,
          `--setenv=MVM_GCLOUD_DATA_DIR=${FIXED_ENVIRONMENT.MVM_GCLOUD_DATA_DIR}`,
          `--setenv=MVM_GCLOUD_NETWORK=${FIXED_ENVIRONMENT.MVM_GCLOUD_NETWORK}`,
          `--setenv=MVM_GCLOUD_PROJECT=${FIXED_ENVIRONMENT.MVM_GCLOUD_PROJECT}`,
          `--setenv=MVM_GCLOUD_ZONES=${FIXED_ENVIRONMENT.MVM_GCLOUD_ZONES}`,
          `--setenv=MVM_GCLOUD_BAKE_ROOT=${gcloudRecipeRoot}`,
          '--setenv=MVM_GCLOUD_BAKE_ZONE=us-central1-a',
          process.execPath,
          ENTRY,
          '--backend',
          'gcloud',
          'bake-stored-image',
        ],);

        //endregion Google Cloud image
      },
    },),
    it({
      name: 'says that no bake started when the service manager refuses its unit',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        using _environment = useStandInEnvironment(sandbox,);
        /**
         Every message the starts log, in order.
         */
        const debugLines: string[] = [];
        /**
         One start of the same unit, waiting for its answer however long the stand-in takes to come up.
         */
        const start = {
          answerWaitMs: WAIT_LAST_RESORT_MS,
          entryArgs: ['bake',],
          environment: {},
          rl: {
            debug(message: string,) {
              debugLines.push(message,);
            },
          },
          subject: 'the stand-in bake',
          unitName: 'mvm-stand-in-bake',
        };
        await installFakeSystemdRun({ sandbox, },);
        expect(await startImageBakeInItsOwnUnit(start,),).toEqual({ started: true, },);
        expect(debugLines,).toEqual([],);

        // The stand-in refuses a second start of one unit in systemd's own words.
        expect(await startImageBakeInItsOwnUnit(start,),).toEqual({
          refusal: 'unit-already-loaded',
          started: false,
        },);
        expect(debugLines.at(-1,),).toContain('mvm-stand-in-bake.service was already loaded',);

        // Recorded on 2026-12-23 in a container without a user service manager.
        const noManager = 'Failed to connect to user scope bus via local transport: $DBUS_SESSION_BUS_ADDRESS and $XDG_RUNTIME_DIR not defined';
        await writeExecutable({
          body: `process.stderr.write(${JSON.stringify(`${noManager}\n`,)}); process.exitCode = 1;`,
          name: 'systemd-run',
          sandbox,
        },);
        expect(await startImageBakeInItsOwnUnit(start,),).toEqual({
          refusal: 'unit-not-started',
          started: false,
        },);
        expect(debugLines.at(-1,),).toBe(`the stand-in bake unit start was refused: ${noManager}`,);
      },
    },),
    it({
      name: 'answers every bake with the same refusal when the script path is missing or PATH holds no systemd-run',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        using _environment = useStandInEnvironment(sandbox,);
        /**
         Every message each start logs, in order.
         */
        const debugLines: string[] = [];
        const infoLines: string[] = [];
        const rl = {
          debug(message: string,) {
            debugLines.push(message,);
          },
          info(message: string,) {
            infoLines.push(message,);
          },
        };
        /**
         Folder on `PATH` that holds no executable.
         */
        const emptyBin = join(sandbox.home, 'empty-bin',);
        await mkdir(emptyBin, { recursive: true, },);
        process.env.PATH = emptyBin;

        //region No script path

        process.argv[1] = '';
        expect(await startDevToolsTemplateBake({
          rl,
          root: LOCK_ROOT,
        },),).toBe(false,);
        expect(debugLines.at(-1,),).toBe(
          'the dev-tools template bake could not start: no mvm command script path is available here to run in a unit',
        );
        expect(await startPodmanDevToolsImageBake({
          rl,
          root: LOCK_ROOT,
        },),).toBe(false,);
        expect(debugLines.at(-1,),).toBe(
          'the Podman dev-tools image build could not start: no mvm command script path is available here to run in a unit',
        );
        expect(await startWindowsDevToolsBakeUnit({
          entryArgs: ['bake-windows-dev-tools',],
          environment: {},
          rl,
          unitName: 'mvm-windows-dev-tools-bake-windows',
        },),).toEqual({
          reason: 'no mvm command script path is available here to run in a unit',
          started: false,
        },);
        expect(await startBeamDevToolsImageBake({
          rl,
          root: BEAM_RECIPE_ROOT,
        },),).toBe(false,);
        expect(infoLines.at(-1,),).toBe(
          'the Beam dev-tools template bake could not start: no mvm command script path is available here to run in a unit',
        );
        expect(await startGcloudDevToolsImageBake({
          rl,
          zone: 'us-central1-a',
        },),).toBe(false,);
        expect(infoLines.at(-1,),).toBe(
          'the Google Cloud dev-tools image bake could not start: no mvm command script path is available here to run in a unit',
        );

        //endregion No script path

        //region No systemd-run

        process.argv[1] = ENTRY;
        expect(await startDevToolsTemplateBake({
          rl,
          root: LOCK_ROOT,
        },),).toBe(false,);
        expect(debugLines.at(-1,),).toBe(
          'the dev-tools template bake could not start: systemd-run is not on PATH, so no unit can outlive this command',
        );
        expect(await startPodmanDevToolsImageBake({
          rl,
          root: LOCK_ROOT,
        },),).toBe(false,);
        expect(debugLines.at(-1,),).toBe(
          'the Podman dev-tools image build could not start: systemd-run is not on PATH, so no unit can outlive this command',
        );
        expect(await startWindowsDevToolsBakeUnit({
          entryArgs: ['bake-windows-dev-tools',],
          environment: {},
          rl,
          unitName: 'mvm-windows-dev-tools-bake-windows',
        },),).toEqual({
          reason: 'systemd-run is not on PATH',
          started: false,
        },);
        expect(await startBeamDevToolsImageBake({
          rl,
          root: BEAM_RECIPE_ROOT,
        },),).toBe(false,);
        expect(infoLines.at(-1,),).toBe(
          'the Beam dev-tools template bake could not start: systemd-run is not on PATH, so no unit can outlive this command',
        );
        expect(await startGcloudDevToolsImageBake({
          rl,
          zone: 'us-central1-a',
        },),).toBe(false,);
        expect(infoLines.at(-1,),).toBe(
          'the Google Cloud dev-tools image bake could not start: systemd-run is not on PATH, so no unit can outlive this command',
        );

        //endregion No systemd-run
      },
    },),
  ],
},);
