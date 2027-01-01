/**
 Two template bakes that overlap each keep their own machine and folder, so both
 publish their template, and a bake removes what a killed bake left behind and
 nothing a running one uses.

 The host tools are stand-ins: `fixture.fake-virsh.ts` answers as libvirt and the
 guest agent, and a `qemu-img` this file writes holds the first conversion it
 sees until the case releases it, which is what makes the two bakes overlap at a
 known point. A disk's content names what it was made from, so a template shows
 whose disk it was converted from. No libvirt domain, guest or real image exists.
 HOME and XDG_CACHE_HOME point at a disposable directory, because the vms and
 images folders are derived from them when the package loads.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { createHash, } from 'node:crypto';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type TestContext,
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import {
  it,
  LAST_RESORT_MS,
} from './fixture.test-limits.ts';
import { installCompiledProgramBuilder, } from './fixture.compiled-program-builder.ts';
import { STAND_IN_RUNTIME, } from './fixture.stand-in-runtime.ts';

//region Disposable home and stand-in host tools

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its vms and cache folders live inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-two-bakes-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);
await installCompiledProgramBuilder({ home, },);
process.env.MVM_DEV_TOOLS_LOCK_ROOT = home;

// The CLI harness also imports the built package, which reads the home on first load.
const { templateSession, } = await import('./fixture.cli-harness.ts');

/**
 The private session socket and user unit used when a bake starts a guest.
 */
await using _session = await templateSession(home,);

process.env.MVM_VIRSH_COMMAND = JSON.stringify([
  STAND_IN_RUNTIME,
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
  ensureLinuxTemplate,
  ensureTemplate,
  SESSION_DAEMON_ANSWER_DEADLINE_ENV,
  VIRSH_DEADLINE_MS,
  VIRTIO_WIN_DIGEST,
  VIRTIO_WIN_FILENAME,
  VMS_DIR,
  WINDOWS_PLAIN_IMAGES,
  WINFSP_FILENAME,
} = mvm;

// One late answer from a stand-in `virsh` is given the time every other call gets.
process.env[SESSION_DAEMON_ANSWER_DEADLINE_ENV] = String(VIRSH_DEADLINE_MS,);

/**
 Folder mvm caches images, installers and baked templates in.
 */
const IMAGES_DIR = join(
  home,
  'cache',
  'mvm',
  'images',
);

/**
 Milliseconds between two looks for the held conversion.
 */
const GATE_POLL_MS = 20;

/**
 A Linux image spec of one stand-in system.

 @param system - word that names the system's image and template files

 @param initSystem - init system its cloud-init text is written for

 @returns the spec the bake is handed
 */
function linuxSpec({
  initSystem,
  system,
}: {
  readonly initSystem: 'openrc' | 'systemd';
  readonly system: string;
},) {
  return {
    defaultUser: system,
    fileName: `${system}-base.qcow2`,
    integrity: { algorithm: 'sha256', hex: createHash('sha256',).digest('hex',), },
    initSystem,
    osFamily: 'linux',
    shell: '/bin/sh',
    templateFileName: `template-${system}.qcow2`,
    url: `https://example.invalid/${system}-base.qcow2`,
  } as const;
}

/**
 The two Linux systems of the cases.
 */
const FIRST_LINUX = linuxSpec({
  initSystem: 'systemd',
  system: 'first',
},);
const SECOND_LINUX = linuxSpec({
  initSystem: 'openrc',
  system: 'second',
},);

//endregion Disposable home and stand-in host tools

//region Fixtures

/**
 One case's stand-ins.
 */
type Case = {
  /**
   State directory of the stand-in `virsh`.
   */
  readonly state: string;
  /**
   File the held conversion makes once it is held.
   */
  readonly held: string;
  /**
   File whose appearance lets the held conversion go on.
   */
  readonly release: string;
};

/**
 Writes one case's `virsh` scenario and `qemu-img`, and seeds the Linux base images.

 @param caseName - folder name for this case

 @param domains - machines libvirt already holds when the case starts

 @returns where the case's stand-ins keep their files
 */
async function prepareCase({
  caseName,
  domains = [],
}: {
  readonly caseName: string;
  readonly domains?: readonly string[];
},): Promise<Case> {
  /**
   Folder of this case.
   */
  const folder = join(
    home,
    caseName,
  );
  /**
   State directory of the stand-in `virsh`.
   */
  const state = join(
    folder,
    'virsh-state',
  );
  await mkdir(
    join(
      state,
      'guest',
      'C',
    ),
    { recursive: true, },
  );
  await mkdir(
    IMAGES_DIR,
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        state,
        'scenario.json',
      ),
      JSON.stringify({
        domains: domains.map(function running(name,) {
          return {
            name,
            state: 'running',
          };
        },),
        execExitCodes: [
          0,
          0,
          0,
          0,
        ],
      },),
    ),
    writeFile(
      join(
        IMAGES_DIR,
        FIRST_LINUX.fileName,
      ),
      '',
    ),
    writeFile(
      join(
        IMAGES_DIR,
        SECOND_LINUX.fileName,
      ),
      '',
    ),
  ],);
  process.env.MVM_FAKE_VIRSH_DIR = state;
  /**
   Files the stand-in `qemu-img` and the case talk through.
   */
  const held = join(
    folder,
    'held',
  );
  const release = join(
    folder,
    'release',
  );
  /**
   Stand-in `qemu-img`: a disk holds what it was made from, and a conversion
   copies the disk it is given, holding the first one until it is released.
   */
  const qemuImg = join(
    folder,
    'qemu-img',
  );
  await writeFile(
    qemuImg,
    `#!${process.execPath}
const { copyFileSync, existsSync, writeFileSync } = require('node:fs');
const { basename } = require('node:path');
const args = process.argv.slice(2);
if (args[0] === 'create') {
  const backing = args.indexOf('-b');
  writeFileSync(args.at(-2), backing < 0 ? 'installed from nothing' : 'overlay of ' + basename(args[backing + 1]));
} else if (args[0] === 'convert') {
  const copy = () => copyFileSync(args.at(-2), args.at(-1));
  if (existsSync(${JSON.stringify(held,)})) copy();
  else {
    writeFileSync(${JSON.stringify(held,)}, '', { flag: 'wx' });
    const deadline = Date.now() + ${String(LAST_RESORT_MS,)};
    const look = () => {
      if (existsSync(${JSON.stringify(release,)})) copy();
      else if (Date.now() > deadline) process.exitCode = 1;
      else setTimeout(look, ${String(GATE_POLL_MS,)});
    };
    look();
  }
}
`,
  );
  await chmod(
    qemuImg,
    0o700,
  );
  process.env.MVM_QEMU_IMG_COMMAND = JSON.stringify([qemuImg,],);
  return {
    held,
    release,
    state,
  };
}

/**
 Seeds what the Windows install reads and pins the digests to the stand-in bytes.

 @param ctx - stubs the registry's integrity values and the WinFsp release request

 @returns the plain Windows spec
 */
async function seedWindows(ctx: TestContext,) {
  /**
   The plain Server Core registry entry.
   */
  const spec = WINDOWS_PLAIN_IMAGES['windows-plain'];
  if ((spec === undefined) || (spec.osFamily !== 'windows'))
    throw new Error('the registry holds no windows-plain entry any more',);
  /**
   Digest of the one text every stand-in download holds.
   */
  const bytes = 'stand-in installer bytes\n';
  const hex = createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
  ctx.sinon
    .stub(spec, 'integrity',)
    .value({
      algorithm: 'sha256',
      hex,
    },);
  ctx.sinon
    .stub(VIRTIO_WIN_DIGEST, 'hex',)
    .value(hex,);
  await mkdir(
    IMAGES_DIR,
    { recursive: true, },
  );
  await Promise.all([
    spec.fileName,
    VIRTIO_WIN_FILENAME,
    WINFSP_FILENAME,
  ].map(async function seed(name,) {
    await writeFile(
      join(
        IMAGES_DIR,
        name,
      ),
      bytes,
    );
  },),);
  ctx.sinon
    .stub(globalThis, 'fetch',)
    .callsFake(async function answer() {
      return Response.json({
        assets: [{
          name: 'winfsp-stand-in.msi',
          browser_download_url: 'https://github.com/winfsp/winfsp/releases/download/test/winfsp-stand-in.msi',
          digest: `sha256:${hex}`,
        },],
      },);
    },);
  return spec;
}

/**
 Every `virsh` call of a case so far, each as one line of text.

 @param state - state directory of the stand-in

 @returns the calls, oldest first
 */
async function virshCalls(state: string,): Promise<readonly string[]> {
  return (await readFile(
    join(
      state,
      'calls.jsonl',
    ),
    'utf8',
  )).split('\n',)
    .filter(function isCall(line,) {
      return line !== '';
    },);
}

/**
 Names of the domains a case defined, each once, in the order first defined.

 @param state - state directory of the stand-in

 @returns the domain names with their mvm- prefix
 */
async function definedDomains(state: string,): Promise<readonly string[]> {
  /**
   One recorded definition for each line.
   */
  const lines = (await readFile(
    join(
      state,
      'defined',
      'definitions.jsonl',
    ),
    'utf8',
  )).split('\n',)
    .filter(function isDefinition(line,) {
      return line !== '';
    },);
  return [...new Set(lines.map(function nameOf(line,) {
    /**
     Recorded definition, checked before use.
     */
    const parsed: unknown = JSON.parse(line,);
    if (((typeof parsed) !== 'object') || (parsed === null) || (!('name' in parsed)))
      throw new Error('expected a definition record',);
    return String(parsed.name,);
  },),),];
}

/**
 Marks a bake as ended, however it ends; its own failure reaches the case where
 the case awaits it.

 @param bake - the bake watched

 @param settled - marked once the bake ended
 */
async function markWhenEnded({
  bake,
  settled,
}: {
  readonly bake: Promise<string>;
  readonly settled: { done: boolean; };
},): Promise<void> {
  await Promise.allSettled([bake,],);
  settled.done = true;
}

/**
 Waits until a bake's conversion is held, and fails at once when the bake ended first.

 @param held - file the held conversion makes

 @param bake - the bake that must reach its conversion
 */
async function untilHeld({
  bake,
  held,
}: {
  readonly bake: Promise<string>;
  readonly held: string;
},): Promise<void> {
  /**
   Whether the bake ended, which it must not before its conversion is released.
   */
  const settled = { done: false, };
  /**
   Ends with the bake.
   */
  const watching = markWhenEnded({
    bake,
    settled,
  },);
  /**
   Latest moment the conversion may be reached.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  // oxlint-disable-next-line no-await-in-loop -- one look after the other
  while (!(await readdir(join(held, '..',),)).includes('held',)) {
    if (settled.done || (Date.now() > deadline)) {
      // oxlint-disable-next-line no-await-in-loop -- reports the bake's own failure
      await bake;
      throw new Error('the first bake never reached its conversion',);
    }
    // oxlint-disable-next-line no-await-in-loop -- one look after the other
    await wait(GATE_POLL_MS,);
  }
  if (settled.done)
    await watching;
}

/**
 Runs a second bake while the first is held before its conversion, then releases
 the first.

 @param first - starts the bake that is held

 @param second - starts the bake that runs from start to end meanwhile

 @param prepared - the case's stand-ins

 @returns both templates' content, the machines both bakes defined, and the calls
 made while the second bake ran
 */
async function overlap({
  first,
  prepared,
  second,
}: {
  readonly first: () => Promise<string>;
  readonly prepared: Case;
  readonly second: () => Promise<string>;
},) {
  /**
   The bake that is held.
   */
  const firstBake = first();
  await untilHeld({
    bake: firstBake,
    held: prepared.held,
  },);
  /**
   Machine of the first bake, and how many calls it had made by now.
   */
  const firstDomains = await definedDomains(prepared.state,);
  const callsBefore = (await virshCalls(prepared.state,)).length;
  /**
   Template the second bake published while the first stood.
   */
  const secondTemplate = await second();
  /**
   Calls made while the second bake ran.
   */
  const callsOfSecond = (await virshCalls(prepared.state,)).slice(callsBefore,);
  await writeFile(
    prepared.release,
    '',
  );
  /**
   Template the first bake published after the second ended.
   */
  const firstTemplate = await firstBake;
  return {
    callsOfSecond,
    domains: await definedDomains(prepared.state,),
    firstContent: await readFile(firstTemplate, 'utf8',),
    firstDomains,
    secondContent: await readFile(secondTemplate, 'utf8',),
  };
}

/**
 Process number of a process that has ended.

 @returns the number
 */
async function endedProcessId(): Promise<number> {
  /**
   A process that does nothing.
   */
  const child = spawn(
    process.execPath,
    [
      '--eval',
      '',
    ],
    { stdio: 'ignore', },
  );
  await once(
    child,
    'exit',
  );
  if (child.pid === undefined)
    throw new Error('the process that was to end never started',);
  return child.pid;
}

/**
 A process that runs until its scope ends, standing for a bake that is running.

 @returns its number, and its end when disposed
 */
function runningProcess(): AsyncDisposable & { readonly pid: number; } {
  /**
   A process that waits for its input to close.
   */
  const child = spawn(
    process.execPath,
    [
      '--eval',
      'process.stdin.resume()',
    ],
    {
      stdio: [
        'pipe',
        'ignore',
        'ignore',
      ],
    },
  );
  if (child.pid === undefined)
    throw new Error('the process that was to keep running never started',);
  return {
    pid: child.pid,
    async [Symbol.asyncDispose](): Promise<void> {
      /**
       Settles when the process ended.
       */
      const exited = once(
        child,
        'exit',
      );
      child.stdin
        .end();
      await exited;
    },
  };
}

/**
 Makes the folder a bake or a guest keeps, holding the given files.

 @param name - machine name without the mvm- prefix

 @param files - file names to leave in it
 */
async function leaveFolder({
  files = ['disk.qcow2',],
  name,
}: {
  readonly files?: readonly string[];
  readonly name: string;
},): Promise<void> {
  await mkdir(
    join(
      VMS_DIR,
      name,
    ),
    { recursive: true, },
  );
  await Promise.all(files.map(async function leave(file,) {
    await writeFile(
      join(
        VMS_DIR,
        name,
        file,
      ),
      '',
    );
  },),);
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'two template bakes that overlap',
      concurrency: 1,
      children: [
        it({
          name: 'both publish their own template when both bake a Linux system',
          fn: async () => {
            /**
             This case's stand-ins.
             */
            const prepared = await prepareCase({ caseName: 'linux-and-linux', },);
            const outcome = await overlap({
              first: async function bakeFirst() {
                return await ensureLinuxTemplate(FIRST_LINUX,);
              },
              prepared,
              second: async function bakeSecond() {
                return await ensureLinuxTemplate(SECOND_LINUX,);
              },
            },);
            expect(outcome.firstContent,).toBe(`overlay of ${FIRST_LINUX.fileName}`,);
            expect(outcome.secondContent,).toBe(`overlay of ${SECOND_LINUX.fileName}`,);
            expect(outcome.domains,).toHaveLength(2,);
            expect(outcome.domains[0],).toContain('mvm-template-bake-first-',);
            expect(outcome.domains[1],).toContain('mvm-template-bake-second-',);
            expect(outcome.callsOfSecond.filter(function namesTheFirst(call,) {
              return call.includes(String(outcome.firstDomains[0],),);
            },),).toStrictEqual([],);
            expect(await readdir(VMS_DIR,),).toStrictEqual([],);
          },
        },),

        it({
          name: 'both publish their own template when a Linux system bakes during a Windows installation',
          fn: async ctx => {
            /**
             This case's stand-ins.
             */
            const prepared = await prepareCase({ caseName: 'windows-and-linux', },);
            /**
             The Windows image the first bake installs.
             */
            const spec = await seedWindows(ctx,);
            const outcome = await overlap({
              first: async function bakeWindows() {
                return await ensureTemplate(spec,);
              },
              prepared,
              second: async function bakeLinux() {
                return await ensureLinuxTemplate(SECOND_LINUX,);
              },
            },);
            expect(outcome.firstContent,).toBe('installed from nothing',);
            expect(outcome.secondContent,).toBe(`overlay of ${SECOND_LINUX.fileName}`,);
            expect(outcome.domains,).toHaveLength(2,);
            expect(outcome.domains[0],).toContain('mvm-template-bake-windows-',);
            expect(outcome.callsOfSecond.filter(function namesTheFirst(call,) {
              return call.includes(String(outcome.firstDomains[0],),);
            },),).toStrictEqual([],);
            expect(await readdir(VMS_DIR,),).toStrictEqual([],);
          },
        },),
      ],
    },),

    describe({
      name: 'what a killed bake left behind',
      concurrency: 1,
      children: [
        it({
          name: 'is removed by the next bake, and nothing else is',
          fn: async () => {
            /**
             Number of a bake process that is gone.
             */
            const gone = await endedProcessId();
            /**
             Stands for a bake that is running.
             */
            await using running = runningProcess();
            /**
             A killed bake's machine, one that died before defining its machine,
             a running bake's machine, and guests a person made.
             */
            const defined = `template-bake-windows-pid${String(gone,)}-0000aaaa`;
            const folderOnly = `template-bake-ubuntu-dev-tools-pid${String(gone,)}-0000bbbb`;
            const inUse = `template-bake-fedora-pid${String(running.pid,)}-0000cccc`;
            const guest = `template-bake-mine-pid${String(gone,)}-0000dddd`;
            const others = [
              'dev',
              'template-setup',
              `template-bake-notes-pid${String(gone,)}`,
            ];
            /**
             This case's stand-ins, libvirt holding the machines that were defined.
             */
            const prepared = await prepareCase({
              caseName: 'left-behind',
              domains: [
                defined,
                inUse,
                ...others,
              ].map(function prefixed(name,) {
                return `mvm-${name}`;
              },),
            },);
            await Promise.all([
              leaveFolder({ name: defined, },),
              leaveFolder({ name: folderOnly, },),
              leaveFolder({ name: inUse, },),
              leaveFolder({
                files: ['meta.json',],
                name: guest,
              },),
              ...others.map(async function leaveOther(name,) {
                await leaveFolder({ name, },);
              },),
            ],);
            // No conversion of this case is held.
            await writeFile(
              prepared.held,
              '',
            );
            await ensureLinuxTemplate(SECOND_LINUX,);
            expect((await readdir(VMS_DIR,)).toSorted(),).toStrictEqual([
              inUse,
              guest,
              ...others,
            ].toSorted(),);
            /**
             Calls that stop or remove a machine.
             */
            const removals = (await virshCalls(prepared.state,)).filter(function removes(call,) {
              return call.includes('"destroy"',) || call.includes('"undefine"',);
            },);
            expect(removals.some(function removesKilled(call,) {
              return call.includes('"undefine"',) && call.includes(defined,);
            },),).toBe(true,);
            expect(removals.filter(function removesKept(call,) {
              return [
                inUse,
                guest,
                ...others,
              ].some(function named(name,) {
                return call.includes(`"mvm-${name}"`,);
              },);
            },),).toStrictEqual([],);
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
