/**
 The wait for a Linux template bake ends on what its guest says or stops doing:
 the marker, a finished cloud-init run, a machine that is off, or disks that are
 no longer written. No total time ends a plain bake.

 The host tools are stand-ins: `fixture.fake-virsh.ts` answers as libvirt and
 the guest agent, and runs the guest's commands on this host, where a
 `cloud-init` this file writes answers. Its answers are built the way
 cloud-init's `cloudinit/cmd/status.py` builds them (keys, status words and exit
 statuses); they are stand-ins, not captures of a failed guest. The waits are
 counted in looks at the guest, not in time: a stall window of 1 ms has passed
 by every second look, and one of an hour never has. No libvirt domain, guest or
 real image exists. HOME points at a disposable directory.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process, set before the package loads.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-bake-wait-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);
process.env.MVM_DEV_TOOLS_LOCK_ROOT = home;

/**
 Folder of this file's stand-in executables, first on the path, so the guest
 commands the stand-in `virsh` runs find the stand-in `cloud-init`.
 */
const bin = join(
  home,
  'bin',
);
await mkdir(
  bin,
  { recursive: true, },
);
process.env.PATH = [
  bin,
  String(process.env.PATH,),
].join(delimiter,);

/**
 Writes one executable of {@link bin}.

 @param name - program name

 @param text - whole program

 @returns path of the executable
 */
async function writeProgram({
  name,
  text,
}: {
  readonly name: string;
  readonly text: string;
},): Promise<string> {
  /**
   Where the program goes.
   */
  const path = join(
    bin,
    name,
  );
  await writeFile(
    path,
    text,
  );
  await chmod(
    path,
    0o700,
  );
  return path;
}

await writeProgram({
  name: 'cloud-init',
  text: '#!/bin/sh\ncat "$HOME/cloud-init-answer"\nexit "$(cat "$HOME/cloud-init-exit")"\n',
},);

// The CLI harness also imports the built package, which reads the home on first load.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The private session socket and user unit used when a bake starts a guest.
 */
await using _session = await templateSession(home,);

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  process.execPath,
  join(
    import.meta.dirname,
    'fixture.fake-virsh.ts',
  ),
],);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const {
  DEFAULT_LINUX_BAKE_WAIT_LIMITS,
  ensureLinuxTemplate,
  LINUX_BAKE_HANGING,
  linuxBakeProgressAfter,
  waitForLinuxTemplateBake,
} = mvm;

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 Machine name the direct cases wait on.
 */
const NAME = 'bake';

/**
 Bytes that count as progress in these cases.
 */
const PROGRESS_BYTES = 100;

/**
 A stall window every second look is past.
 */
const PASSED_WINDOW_MS = 1;

/**
 A stall window no case reaches.
 */
const OPEN_WINDOW_MS = 3_600_000;

/**
 Opens of the marker answered as missing where a case's wait must end for
 another reason; if it did not, the marker would end it as a success.
 */
const LATE_MARKER_OPENS = 8;

/**
 Milliseconds one case may take; each look runs several stand-in processes.
 */
const CASE_DEADLINE_MS = 120_000;

/**
 What the failed cases' cloud-init recorded, in the form `cc_scripts_user`
 failures take; a stand-in.
 */
const RECORDED_ERROR = "('scripts_user', RuntimeError('Runparts: 1 failures (runcmd) in 1 attempted commands'))";

/**
 One `cloud-init status --format=json` answer and the exit status it goes with.
 */
type CloudInitAnswer = {
  readonly exit: number;
  readonly text: string;
};

/**
 An answer built as `print_status` builds it.

 @param errors - errors cloud-init recorded

 @param exit - exit status of the command

 @param extendedStatus - `extended_status` word

 @param status - `status` word

 @returns the answer
 */
function answer({
  errors = [],
  exit = 0,
  extendedStatus,
  status,
}: {
  readonly errors?: readonly string[];
  readonly exit?: number;
  readonly extendedStatus: string;
  readonly status: string;
},): CloudInitAnswer {
  return {
    exit,
    text: JSON.stringify(
      {
        errors,
        extended_status: extendedStatus,
        recoverable_errors: {},
        status,
      },
      undefined,
      2,
    ),
  };
}

/**
 A run that is still going.
 */
const RUNNING = answer({
  extendedStatus: 'running',
  status: 'running',
},);

/**
 Writes what the next case's `virsh` and `cloud-init` answer.

 @param cloudInit - answer of the status command

 @param domain - prefixed domain name the machine stands under

 @param label - folder name of this case's state

 @param launchFailure - text every guest command launch fails with

 @param markerAfterOpens - opens of the marker answered as missing

 @param state - machine state libvirt names

 @param writtenBytes - disk totals, one per look
 */
async function scenario({
  cloudInit = RUNNING,
  domain = `mvm-${NAME}`,
  label,
  launchFailure,
  markerAfterOpens = LATE_MARKER_OPENS,
  state = 'running',
  writtenBytes = [0,],
}: {
  readonly cloudInit?: CloudInitAnswer;
  readonly domain?: string;
  readonly label: string;
  readonly launchFailure?: string;
  readonly markerAfterOpens?: number;
  readonly state?: string;
  readonly writtenBytes?: readonly number[];
},): Promise<void> {
  /**
   This case's state folder.
   */
  const folder = join(
    home,
    label,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'scenario.json',
    ),
    JSON.stringify({
      bakeReadyMarkerAfterOpens: markerAfterOpens,
      domains: domain === '' ? [] : [
        {
          name: domain,
          state,
        },
      ],
      writtenBytes,
      ...((launchFailure === undefined) ? {} : { launchFailure, }),
    },),
  );
  process.env.MVM_FAKE_VIRSH_DIR = folder;
  await writeFile(
    join(
      home,
      'cloud-init-answer',
    ),
    cloudInit.text,
  );
  await writeFile(
    join(
      home,
      'cloud-init-exit',
    ),
    String(cloudInit.exit,),
  );
}

/**
 Waits on the case's bake and hands back how it ended.

 @param deadlineMs - outer bound, when the case has one

 @param stallMs - stall window

 @returns the failure's message, or empty text when the bake finished
 */
async function ending({
  deadlineMs,
  stallMs,
}: {
  readonly deadlineMs?: number;
  readonly stallMs: number;
},): Promise<string> {
  try {
    await waitForLinuxTemplateBake({
      ...((deadlineMs === undefined) ? {} : { deadlineMs, }),
      limits: {
        pollIntervalMs: 1,
        progressBytes: PROGRESS_BYTES,
        stallMs,
      },
      name: NAME,
    },);
    return '';
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
    return error.message;
  }
}

//endregion Fixtures

await describe({
  name: linuxBakeProgressAfter.name,
  children: [
    it({
      name: 'starts the stall window again at each sign of work',
      fn: async () => {
        /**
         Limits with a window of ten and progress of a hundred bytes.
         */
        const limits = {
          ...DEFAULT_LINUX_BAKE_WAIT_LIMITS,
          progressBytes: PROGRESS_BYTES,
          stallMs: 10,
        };
        /**
         The sign of work a look at time 9 finds.
         */
        const later = linuxBakeProgressAfter({
          bytes: 100,
          limits,
          now: 9,
          progress: { at: 0, bytes: 0, },
        },);
        expect(later,).toEqual({ at: 9, bytes: 100, },);
        /**
         A quiet look inside the window that began at 9, long after time 0.
         */
        const quiet = linuxBakeProgressAfter({
          bytes: 199,
          limits,
          now: 18,
          progress: { at: 9, bytes: 100, },
        },);
        expect(quiet,).toEqual({ at: 9, bytes: 100, },);
        expect(linuxBakeProgressAfter({
          bytes: 199,
          limits,
          now: 19,
          progress: { at: 9, bytes: 100, },
        },),).toBe(LINUX_BAKE_HANGING,);
      },
    },),
  ],
},);

await describe({
  name: waitForLinuxTemplateBake.name,
  concurrency: 1,
  timeout: CASE_DEADLINE_MS * 12,
  children: [
    it({
      name: 'waits past any number of stall windows while the guest keeps writing',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          label: 'writing',
          markerAfterOpens: 4,
          writtenBytes: [100, 200, 300, 400,],
        },);
        expect(await ending({ stallMs: PASSED_WINDOW_MS, },),).toBe('',);
      },
    },),
    it({
      name: 'waits for a guest that writes nothing while the stall window is open',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          label: 'quiet',
          markerAfterOpens: 3,
        },);
        expect(await ending({ stallMs: OPEN_WINDOW_MS, },),).toBe('',);
      },
    },),
    it({
      name: 'ends a guest that stopped writing',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          label: 'hung',
          writtenBytes: [500,],
        },);
        expect(await ending({ stallMs: PASSED_WINDOW_MS, },),).toContain('stopped working: its guest wrote 0 bytes',);
      },
    },),
    it({
      name: 'ends a guest that writes only what an idle one does',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          label: 'idle',
          writtenBytes: [500, 510, 520, 530, 540, 550, 560, 570, 580,],
        },);
        expect(await ending({ stallMs: PASSED_WINDOW_MS, },),).toContain('stopped working: its guest wrote 10 bytes',);
      },
    },),
    it({
      name: 'ends at once, with what cloud-init recorded, when its run failed',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          cloudInit: answer({
            errors: [RECORDED_ERROR,],
            exit: 1,
            extendedStatus: 'error - done',
            status: 'error',
          },),
          label: 'failed',
        },);
        /**
         How the wait ended.
         */
        const message = await ending({ stallMs: OPEN_WINDOW_MS, },);
        expect(message,).toContain('cloud-init is over (error - done)',);
        expect(message,).toContain(RECORDED_ERROR,);
      },
    },),
    it({
      name: 'ends a run that is done, with recoverable errors, without finishing the setup',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          cloudInit: answer({
            exit: 2,
            extendedStatus: 'degraded done',
            status: 'done',
          },),
          label: 'degraded',
        },);
        expect(await ending({ stallMs: OPEN_WINDOW_MS, },),).toContain('cloud-init is over (degraded done)',);
      },
    },),
    it({
      name: 'goes on waiting when an earlier stage failed and the run goes on',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          cloudInit: answer({
            errors: [RECORDED_ERROR,],
            exit: 1,
            extendedStatus: 'error - running',
            status: 'error',
          },),
          label: 'error-running',
          markerAfterOpens: 2,
        },);
        expect(await ending({ stallMs: OPEN_WINDOW_MS, },),).toBe('',);
      },
    },),
    it({
      name: 'goes on waiting when the agent may not run cloud-init, as a confined one may not',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          cloudInit: {
            exit: 127,
            text: '',
          },
          label: 'confined',
          markerAfterOpens: 2,
        },);
        expect(await ending({ stallMs: OPEN_WINDOW_MS, },),).toBe('',);
      },
    },),
    it({
      name: 'goes on waiting while the agent does not answer',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          label: 'silent',
          // Printed by virsh for a guest whose agent was not up, on this computer on 2026-12-23.
          launchFailure: 'error: Guest agent is not responding: QEMU guest agent is not connected',
          markerAfterOpens: 2,
        },);
        expect(await ending({ stallMs: OPEN_WINDOW_MS, },),).toBe('',);
      },
    },),
    it({
      name: 'looks for the marker once more when the run ended between the two questions',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          cloudInit: answer({
            extendedStatus: 'done',
            status: 'done',
          },),
          label: 'race',
          markerAfterOpens: 1,
        },);
        expect(await ending({ stallMs: OPEN_WINDOW_MS, },),).toBe('',);
      },
    },),
    it({
      name: 'ends at once when the machine is off',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          label: 'off',
          markerAfterOpens: 0,
          state: 'shut off',
        },);
        expect(await ending({ stallMs: OPEN_WINDOW_MS, },),).toContain('its machine is shut off before the setup finished',);
      },
    },),
    it({
      name: 'keeps the outer bound of a caller that has one, however busy the guest is',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        await scenario({
          label: 'deadline',
          writtenBytes: [100, 200, 300, 400, 500, 600, 700, 800, 900,],
        },);
        expect(await ending({
          deadlineMs: 1,
          stallMs: OPEN_WINDOW_MS,
        },),).toContain('did not finish within 0.001s',);
      },
    },),
    it({
      name: 'is what a plain bake waits with, so a failed guest ends the bake with its record',
      timeout: CASE_DEADLINE_MS,
      fn: async () => {
        // The bake names its own machine, so no domain is declared: a define adds it.
        await scenario({
          cloudInit: answer({
            errors: [RECORDED_ERROR,],
            exit: 1,
            extendedStatus: 'error - done',
            status: 'error',
          },),
          domain: '',
          label: 'bake',
          markerAfterOpens: 1_000,
        },);
        /**
         Folder mvm caches images and templates in.
         */
        const images = join(
          home,
          'cache',
          'mvm',
          'images',
        );
        await mkdir(
          images,
          { recursive: true, },
        );
        await writeFile(
          join(
            images,
            'bake-base.qcow2',
          ),
          '',
        );
        process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([
          await writeProgram({
            name: 'qemu-img',
            text: `#!${process.execPath}
const { writeFileSync } = require('node:fs');
if (process.argv[2] === 'create') writeFileSync(process.argv.at(-2), '');
`,
          },),
        ],);
        /**
         What the bake threw.
         */
        let message = '';
        try {
          await ensureLinuxTemplate({
            defaultUser: 'ubuntu',
            fileName: 'bake-base.qcow2',
            integrity: { algorithm: 'sha256', hex: createHash('sha256',).digest('hex',), },
            initSystem: 'systemd',
            osFamily: 'linux',
            shell: '/bin/bash',
            templateFileName: 'template-bake-case.qcow2',
            url: 'https://example.invalid/bake-base.qcow2',
          },);
        }
        catch (error) {
          if (!(Error.isError(error,)))
            throw error;
          ({ message, } = error);
        }
        expect(message,).toContain(RECORDED_ERROR,);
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
