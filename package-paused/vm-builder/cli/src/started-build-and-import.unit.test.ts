/**
 Starts the `build-and-import` command as its Pants task does, with stand-ins for `sudo`, `virsh` and `flatpak` as
 the only programs on its `PATH`, so no image is built, no file is copied or handed over as root and no domain or
 Flatpak override of this machine is read or changed. The stand-ins record what they were asked, and `sudo` writes a
 stand-in image where the converter would.

 The cache folder is a disposable one, and the command is started in a disposable repository, where it stages the
 build context.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

import {
  DEV_VM_IMAGE_TAG,
  DEV_VM_NAME,
  LIBVIRT_IMAGES_DIRECTORY,
  LIBVIRT_SESSION_URI,
} from '../dist/final/node/dev-vm.mjs';

//region Constants

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('build-and-import.ts', import.meta.url,),);

/**
 This package's folder, whose `output` folder older versions granted to the virt-manager Flatpak.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Files of the fixture repository the build context is made of, and one it has to leave out.
 */
const REPOSITORY_FILES: Readonly<Record<string, string>> = {
  'pnpm-workspace.yaml': 'packages: []\n',
  'package/config/dotfiles/odytty/config.toml': 'stand-in\n',
  'package/config/dotfiles/kdeglobals': 'stand-in\n',
  'package/config/dotfiles/xdg-terminals.list': 'stand-in\n',
  'package/config/dotfiles/left-out': 'stand-in\n',
};

/**
 Every file the build context may hold.
 */
const CONTEXT_FILES = [
  'package/config/dotfiles/kdeglobals',
  'package/config/dotfiles/odytty/config.toml',
  'package/config/dotfiles/xdg-terminals.list',
] as const;

/**
 Account the files are handed back to.
 */
const ACCOUNT = 'fixture-account';

/**
 Bytes the stand-in converter writes as the image.
 */
const IMAGE_BYTES = 'stand-in image';

/**
 Flatpak the grant is made for.
 */
const VIRT_MANAGER = 'org.virt_manager.virt-manager';

/**
 Bound of one command run.
 */
const COMMAND_DEADLINE_MS = 60_000;

//endregion Constants

//region Stand-ins

/**
 How the stand-ins answer in one run.
 */
type Scenario = {
  /** Whether a domain of the name is defined, and then running. */
  readonly domainDefined: boolean;
  /** Whether virt-manager is installed as a Flatpak, with the old grant. */
  readonly virtManagerFlatpak: boolean;
  /** Exit status of the converter. */
  readonly converterStatus: number;
};

/**
 One recorded start: the program, its arguments, and for some starts what the stand-in saw then.
 */
type Start = {
  readonly args: readonly string[];
  readonly saw?: readonly string[] | string;
};

/**
 Body every stand-in begins with: its arguments and the way to record them.

 @param askedPath - file receiving one JSON line per start

 @returns the first lines of a program

 @example
 ```ts
 recording('/a/asked.jsonl');
 ```
 */
function recording(askedPath: string,): string {
  return `const fs = require('node:fs')
const args = process.argv.slice(2)
const record = (name, saw) => fs.appendFileSync(${JSON.stringify(askedPath,)}, JSON.stringify({ args: [name, ...args], saw }) + '\\n')
`;
}

/**
 The three stand-ins of one run.

 @param askedPath - file receiving the starts

 @param scenario - how they answer

 @returns program bodies by name

 @example
 ```ts
 standIns({ askedPath, scenario });
 ```
 */
function standIns({
  askedPath,
  scenario,
}: {
  readonly askedPath: string;
  readonly scenario: Scenario;
},): Readonly<Record<string, string>> {
  return {
    // The build sees the context, which is gone once the command ends; the converter writes into its output mount.
    sudo: `${recording(askedPath,)}if (args.includes('build')) {
  record('sudo', fs.readdirSync(args.at(-1), { recursive: true, withFileTypes: true }).filter((entry) => entry.isFile())
    .map((entry) => require('node:path').relative(args.at(-1), require('node:path').join(entry.parentPath, entry.name))).sort())
} else if (args.includes('run')) {
  record('sudo')
  const output = args.find((arg) => arg.endsWith(':/output')).slice(0, -':/output'.length)
  fs.mkdirSync(output + '/qcow2', { recursive: true })
  fs.writeFileSync(output + '/qcow2/disk.qcow2', ${JSON.stringify(IMAGE_BYTES,)})
  process.exitCode = ${String(scenario.converterStatus,)}
} else record('sudo')`,
    virsh: `${recording(askedPath,)}record('virsh', args[2] === 'define' ? fs.readFileSync(args[3], 'utf8') : undefined)
if (args[2] === 'dominfo' && !${String(scenario.domainDefined,)}) process.exitCode = 1
if (args[2] === 'domstate') process.stdout.write('running\\n')`,
    flatpak: `${recording(askedPath,)}record('flatpak')
if (args[0] === 'info' && !${String(scenario.virtManagerFlatpak,)}) process.exitCode = 1
if (args.includes('--show')) process.stdout.write('[Context]\\nfilesystems=${join(PACKAGE_FOLDER, 'output',)};\\n')`,
  };
}

//endregion Stand-ins

//region Running

/**
 Start the command on a fresh fixture and read what it left.

 @param folder - disposable folder, the command's home

 @param scenario - how the stand-ins answer

 @returns exit status, both streams, the recorded starts and the package's cache folder

 @example
 ```ts
 await startCommand({ folder, scenario });
 ```
 */
async function startCommand({
  folder,
  scenario,
}: {
  readonly folder: string;
  readonly scenario: Scenario;
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
  readonly starts: readonly Start[];
  readonly cache: string;
}> {
  /**
   Repository the command is started in.
   */
  const repository = join(folder, 'repository',);
  /**
   The command's whole `PATH`.
   */
  const programs = join(folder, 'programs',);
  /**
   Record of the stand-ins' starts.
   */
  const askedPath = join(folder, 'asked.jsonl',);
  /**
   Cache home of the run.
   */
  const cacheHome = join(folder, 'cache',);
  await Promise.all(Object.entries(REPOSITORY_FILES,).map(async function writeOne([path, content,],) {
    await mkdir(dirname(join(repository, path,),), { recursive: true, },);
    await writeFile(join(repository, path,), content, 'utf8',);
  },),);
  await writeFile(askedPath, '', 'utf8',);
  await writeStandInNodePrograms({ folder: programs, programs: standIns({ askedPath, scenario, },), },);
  /**
   The started command.
   */
  const child = spawn(process.execPath, [COMMAND_PATH,], {
    cwd: repository,
    env: {
      HOME: folder,
      PATH: programs,
      TMPDIR: folder,
      USER: ACCOUNT,
      XDG_CACHE_HOME: cacheHome,
    },
    stdio: ['ignore', 'pipe', 'pipe',],
    timeout: COMMAND_DEADLINE_MS,
  },);
  /**
   Arguments of the close event, of which the first is the exit status.
   */
  const closed: Promise<readonly unknown[]> = once(child, 'close',);
  /**
   What it printed and how it ended, read together so a full pipe never holds it.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
    starts: (await readFile(askedPath, 'utf8',)).split('\n',)
      .filter(function holdsAStart(line,): boolean {
        return line !== '';
      },)
      .map(function parsed(line,): Start {
        return JSON.parse(line,) as Start;
      },),
    cache: join(cacheHome, 'monochromatic-dev', 'vm-builder',),
  };
}

/**
 Each start as the words a person would have typed, without the two long `podman` calls' options.

 @param starts - recorded starts

 @returns one line per start

 @example
 ```ts
 spoken([{ args: ['virsh', 'list'] }]);
 ```
 */
function spoken(starts: readonly Start[],): readonly string[] {
  return starts.map(function words({ args, },): string {
    if (args.includes('podman',)) {
      /**
       Where the `podman` subcommand stands.
       */
      const at = args.indexOf('podman',) + 1;
      return [...args.slice(0, at,), args[at], '...', args.at(-1,),].join(' ',);
    }
    return args.join(' ',);
  },);
}

/**
 The `virsh` start of one verb on the development domain.

 @param verb - words after the connection

 @returns the line

 @example
 ```ts
 virsh('dominfo monochromatic-dev');
 ```
 */
function virsh(verb: string,): string {
  return `virsh --connect ${LIBVIRT_SESSION_URI} ${verb}`;
}

//endregion Running

await describe({
  name: 'the started build-and-import command',
  children: [
    it({
      name: 'builds, converts, promotes the image, replaces a running domain and moves the Flatpak grant',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'build-and-import-started-', },);
        const { status, stdout, stderr, starts, cache, } = await startCommand({
          folder: folder.path,
          scenario: { domainDefined: true, virtManagerFlatpak: true, converterStatus: 0, },
        },);
        expect(status,).toBe(0,);
        expect(stderr,).not.toContain('Error',);
        /**
         Image where `:import` reads it, and the copy libvirt boots.
         */
        const built = join(cache, 'output', 'qcow2', 'disk.qcow2',);
        const booted = join(LIBVIRT_IMAGES_DIRECTORY, `${DEV_VM_NAME}.qcow2`,);
        expect(spoken(starts,),).toEqual([
          `sudo --non-interactive podman build ... ${String(starts[0]?.args.at(-1,),)}`,
          `sudo podman run ... ${DEV_VM_IMAGE_TAG}`,
          `sudo chown --recursive ${ACCOUNT}:${ACCOUNT} ${cache}`,
          virsh(`dominfo ${DEV_VM_NAME}`,),
          virsh(`domstate ${DEV_VM_NAME}`,),
          virsh(`destroy ${DEV_VM_NAME}`,),
          virsh(`undefine ${DEV_VM_NAME} --nvram`,),
          `sudo cp ${built} ${booted}`,
          `sudo chown ${ACCOUNT}:${ACCOUNT} ${booted}`,
          virsh(`define ${join(cache, 'output', 'domain.xml',)}`,),
          `flatpak info ${VIRT_MANAGER}`,
          `flatpak override --user --show ${VIRT_MANAGER}`,
          `flatpak override --user --nofilesystem=${join(PACKAGE_FOLDER, 'output',)} ${VIRT_MANAGER}`,
          `flatpak override --user --filesystem=${join(cache, 'output',)} ${VIRT_MANAGER}`,
        ],);
        expect(starts[0]?.saw,).toEqual(CONTEXT_FILES,);
        expect(starts[9]?.saw,).toContain(`<name>${DEV_VM_NAME}</name>`,);
        expect(starts[9]?.saw,).toContain(booted,);
        expect(await readFile(built, 'utf8',),).toBe(IMAGE_BYTES,);
        /**
         What is left of this run's staging folders.
         */
        const staged = await readdir(join(cache, 'building',),);
        expect(staged,).toEqual([],);
        expect(stdout,).toContain(
          `[vm-builder] done. Start the VM with: ${virsh(`start ${DEV_VM_NAME}`,)}\n`,
        );
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'hands the cache folder back, leaves no partial image and touches no domain when the converter fails',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'build-and-import-started-', },);
        const { status, stderr, starts, cache, } = await startCommand({
          folder: folder.path,
          scenario: { domainDefined: true, virtManagerFlatpak: true, converterStatus: 1, },
        },);
        expect(status,).toBe(1,);
        expect(stderr,).toContain('Command failed with exit code 1: sudo podman run ',);
        expect(spoken(starts,),).toEqual([
          `sudo --non-interactive podman build ... ${String(starts[0]?.args.at(-1,),)}`,
          `sudo podman run ... ${DEV_VM_IMAGE_TAG}`,
          `sudo chown --recursive ${ACCOUNT}:${ACCOUNT} ${cache}`,
        ],);
        /**
         What is left of this run's staging folders.
         */
        const staged = await readdir(join(cache, 'building',),);
        expect(staged,).toEqual([],);
        expect(await readdir(cache,),).toEqual(['building',],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'defines a domain where none was, and grants nothing when virt-manager is no Flatpak',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'build-and-import-started-', },);
        const { status, starts, cache, } = await startCommand({
          folder: folder.path,
          scenario: { domainDefined: false, virtManagerFlatpak: false, converterStatus: 0, },
        },);
        expect(status,).toBe(0,);
        expect(spoken(starts,).filter(function isAboutTheDomainOrTheFlatpak(line,): boolean {
          return !line.startsWith('sudo ',);
        },),).toEqual([
          virsh(`dominfo ${DEV_VM_NAME}`,),
          virsh(`define ${join(cache, 'output', 'domain.xml',)}`,),
          `flatpak info ${VIRT_MANAGER}`,
        ],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
