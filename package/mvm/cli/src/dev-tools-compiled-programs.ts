/**
 The programs the dev-tools recipe used to compile inside every bake (Git and
 OpenSSH), built once on a rented machine and kept under the key of their
 source release and archive digest.

 A local bake copies the cached archive into its image or seed ISO, so it never
 starts a compiler on this computer. When no archive stands, the default builder
 rents a Beam machine, then a Google Cloud machine, runs the build there, pulls
 the finished archive back and checks its sha256 before publishing it. A failed
 build leaves the cache and any standing image untouched.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import nanoSpawn from 'nano-spawn';

import { CACHE_DIR, } from './config.ts';
import { fileDigest, } from './verify-image-download.ts';

//region Constants

/**
 Environment variable naming a JSON array command that builds one compiled
 program, for tests. Its words are followed by the program name, key, release,
 source address, source sha256 and destination path.
 */
export const COMPILED_PROGRAM_BUILDER_ENV = 'MVM_DEV_TOOLS_COMPILED_BUILDER';

/**
 Version of the remote build recipe, part of each cache key so a changed build
 recipe makes a fresh archive.
 */
export const COMPILED_PROGRAM_BUILD_VERSION = 1;

/**
 Folder names and guest paths of each program the recipe compiles.
 */
export const COMPILED_PROGRAMS = {
  git: {
    archivePath: '/root/mvm-compiled-git.tar.gz',
  },
  openssh: {
    archivePath: '/root/mvm-compiled-openssh.tar.gz',
  },
} as const;

/**
 Folder inside a baked image where the recipe reads the finished archives.
 */
export const COMPILED_PROGRAM_GUEST_DIR = '/root/mvm-dev-tools-compiled';

/**
 Names of the finished archive and its checksum for one program, on this host,
 inside a Podman build context, and inside a cloud-init seed ISO.
 */
export const COMPILED_PROGRAM_DELIVERY_FILES = [
  {
    archiveName: 'git.tar.gz',
    checksumName: 'git.tar.gz.sha256',
    isoArchiveName: 'mvm_git_tar_gz',
    isoChecksumName: 'mvm_git_sha256',
    program: 'git',
  },
  {
    archiveName: 'openssh.tar.gz',
    checksumName: 'openssh.tar.gz.sha256',
    isoArchiveName: 'mvm_openssh_tar_gz',
    isoChecksumName: 'mvm_openssh_sha256',
    program: 'openssh',
  },
] as const;

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Shapes

/**
 One program the recipe compiles, with the source its archive is made from.
 */
export type CompiledProgramName = keyof typeof COMPILED_PROGRAMS;

/**
 What one compiled program is built from.
 */
export type DevToolsCompiledProgramInput = {
  /**
   Program name.
   */
  readonly name: CompiledProgramName;
  /**
   Release word the recipe pins.
   */
  readonly release: string;
  /**
   Address of the source archive.
   */
  readonly url: string;
  /**
   Sha256 of the source archive.
   */
  readonly sha256: string;
};

/**
 One finished compiled program kept in the cache.
 */
export type DevToolsCompiledProgram = {
  /**
   Program name.
   */
  readonly name: CompiledProgramName;
  /**
   Cache key the archive is kept under.
   */
  readonly key: string;
  /**
   Release word the recipe pins.
   */
  readonly release: string;
  /**
   Absolute path of the finished archive on this computer.
   */
  readonly archivePath: string;
  /**
   Sha256 of the finished archive.
   */
  readonly sha256: string;
  /**
   Guest path the recipe reads the archive from.
   */
  readonly guestPath: string;
};

/**
 Builds one program's archive at `destinationPath`, from a rented machine or a
 stand-in in tests.
 */
export type CompiledProgramBuilder = (input: {
  readonly destinationPath: string;
  readonly key: string;
  readonly program: DevToolsCompiledProgramInput;
},) => Promise<void>;

/**
 What the recipe needs to install one program from a finished archive.
 */
export type CompiledProgramRecipeEntry = {
  /**
   Sha256 of the finished archive.
   */
  readonly sha256: string;
};

//endregion Shapes

//region Keys and cache paths

/**
 Key one compiled program's archive is kept under, made from the program name,
 release, source archive address and digest and the remote build version.

 @param program - source the archive is made from

 @returns cache key

 @example
 ```ts
 compiledProgramKey({ name: 'git', release: '2.56.1', url: 'https://example/git.tar.xz', sha256: 'aa' });
 ```
 */
export function compiledProgramKey(program: DevToolsCompiledProgramInput,): string {
  /**
   Digest of every input the archive is made from.
   */
  const sourceDigest = createHash('sha256',)
    .update(JSON.stringify({
      buildVersion: COMPILED_PROGRAM_BUILD_VERSION,
      name: program.name,
      release: program.release,
      sha256: program.sha256,
      url: program.url,
    },),)
    .digest('hex',);
  return `${program.name}-${program.release}-${sourceDigest}`;
}

/**
 Overrides the cache folder for tests without taking the module's constants.

 @returns root folder compiled archives live under

 @example
 ```ts
 compiledProgramsRoot();
 ```
 */
function compiledProgramsRoot(): string {
  return process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR ?? CACHE_DIR;
}

/**
 Folder holding one compiled program's archive and its recorded sha256.

 @param key - cache key

 @param baseDir - root folder all compiled archives live under

 @returns absolute folder path

 @example
 ```ts
 compiledProgramFolderOf({ baseDir: '/cache', key: 'git-2.56.1-abc' });
 ```
 */
export function compiledProgramFolderOf({
  baseDir = compiledProgramsRoot(),
  key,
}: {
  readonly baseDir?: string;
  readonly key: string;
},): string {
  return join(
    baseDir,
    'compiled-programs',
    key,
  );
}

//endregion Keys and cache paths

//region Remote builder

/**
 Shell lines that download, compile and archive one program inside a rented
 machine.
 */
function remoteBuildScriptOf(program: DevToolsCompiledProgramInput,): string {
  /**
   Download path of the source archive.
   */
  const sourcePath = '/root/mvm-compiled-source';
  if (program.name === 'git') {
    return [
      'set -eu',
      'export DEBIAN_FRONTEND=noninteractive',
      'apt-get --option Acquire::Retries=2 update -qq',
      'apt-get --option Acquire::Retries=2 --yes --no-install-recommends install build-essential ca-certificates curl xz-utils >/dev/null',
      'mkdir --parents /root/mvm-compiled',
      `curl --fail --location --retry 2 --max-time 600 --output ${sourcePath} ${program.url}`,
      `printf '%s  %s\\n' ${program.sha256} ${sourcePath} | sha256sum --check --strict -`,
      'tar --extract --xz --file /root/mvm-compiled-source --directory /root',
      'rm --force /root/mvm-compiled-source',
      `cd /root/git-${program.release}`,
      `make --jobs="$(nproc)" prefix=/opt/mvm-dev-tools/git NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_RUST=1 all`,
      `make --jobs="$(nproc)" prefix=/opt/mvm-dev-tools/git NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_RUST=1 install`,
      `tar --create --gzip --file ${COMPILED_PROGRAMS.git.archivePath} --directory /opt/mvm-dev-tools git`,
      '',
    ].join('\n',);
  }
  /**
   Privilege separation directory inside the OpenSSH prefix.
   */
  const privsep = '/opt/mvm-dev-tools/openssh/var/empty';
  return [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    'apt-get --option Acquire::Retries=2 update -qq',
    'apt-get --option Acquire::Retries=2 --yes --no-install-recommends install build-essential ca-certificates curl libssl-dev zlib1g-dev >/dev/null',
    'mkdir --parents /root/mvm-compiled',
    `curl --fail --location --retry 2 --max-time 600 --output ${sourcePath} ${program.url}`,
    `printf '%s  %s\\n' ${program.sha256} ${sourcePath} | sha256sum --check --strict -`,
    'tar --extract --gzip --file /root/mvm-compiled-source --directory /root',
    'rm --force /root/mvm-compiled-source',
    `cd /root/openssh-${program.release}`,
    `./configure --prefix=/opt/mvm-dev-tools/openssh --with-privsep-path=${privsep} --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth`,
    'make --jobs="$(nproc)"',
    'make install-nokeys',
    `install --directory --mode=0755 ${privsep}`,
    `tar --create --gzip --file ${COMPILED_PROGRAMS.openssh.archivePath} --directory /opt/mvm-dev-tools openssh`,
    '',
  ].join('\n',);
}

/**
 Builds one program on a rented machine: Beam first, Google Cloud when Beam
 refuses, pulling the finished archive into `destinationPath`.

 @param destinationPath - path the finished archive is written to

 @param key - cache key of the program

 @param program - source the archive is made from

 @throws Error when both backends refuse or the pulled archive is missing

 @example
 ```ts
 await buildOnRentedMachine({ destinationPath: '/cache/git.tar.gz', key, program });
 ```
 */
async function buildOnRentedMachine({
  destinationPath,
  key,
  program,
}: {
  readonly destinationPath: string;
  readonly key: string;
  readonly program: DevToolsCompiledProgramInput;
},): Promise<void> {
  /**
   Logger scoped to this remote build.
   */
  const rl = tagged({
    tag: buildOnRentedMachine.name,
    l,
  },);
  /**
   Guest path of the finished archive.
   */
  const guestPath = COMPILED_PROGRAMS[program.name].archivePath;
  /**
   Failures the backends gave, in the order tried.
   */
  const failures: string[] = [];
  for (const backend of ['beam', 'gcloud',] as const) {
    /**
     Temporary folder `--pull` writes the archive into.
     */
    const pullFolder = await mkdtemp(join(compiledProgramsRoot(), 'compiled-program-pull-'),);
    try {
      // oxlint-disable-next-line no-await-in-loop -- Beam is tried first, then Google Cloud when Beam refuses
      await nanoSpawn(
        'mvm',
        [
          '--backend',
          backend,
          'run-commit',
          '--prefix',
          'im',
          '--quota-wait-seconds',
          '0',
          '--vcpus',
          '4',
          '--pull',
          guestPath,
          '--',
          'sh',
          '-c',
          `echo ${Buffer.from(remoteBuildScriptOf(program,), 'utf8',).toString('base64',)} | base64 --decode | sh`,
        ],
        {
          cwd: pullFolder,
          stdio: 'inherit',
        },
      );
      // oxlint-disable-next-line no-await-in-loop -- the archive is pulled from the backend before the next attempt
      await copyFile(
        join(
          pullFolder,
          guestPath.slice(guestPath.lastIndexOf('/',) + 1,),
        ),
        destinationPath,
      );
      // oxlint-disable-next-line no-await-in-loop -- the temporary pull folder is removed before answering
      await rm(
        pullFolder,
        {
          force: true,
          recursive: true,
        },
      );
      return;
    }
    catch (error: unknown) {
      // oxlint-disable-next-line no-await-in-loop -- one failed backend's folder is removed before the next attempt
      await rm(
        pullFolder,
        {
          force: true,
          recursive: true,
        },
      );
      /**
       This backend's failure in words.
       */
      const reason = caughtValueText(error,);
      rl.debug(`the ${backend} build of ${program.name} ${program.release} (${key}) failed: ${reason}`,);
      failures.push(`${backend}: ${reason}`,);
    }
  }
  throw new Error(
    `no rented machine built ${program.name} ${program.release} (${key}), so the renewal waits for the next night and the image from before stays in use; ${failures.join('; ',)}`,
  );
}

/**
 Builds one archive through the test stand-in named in the environment, when
 one stands, or on a rented machine otherwise.
 */
function builderOfEnvironment(): CompiledProgramBuilder {
  /**
   Stand-in command words from the environment, empty when unset.
   */
  const configured = process.env[COMPILED_PROGRAM_BUILDER_ENV] ?? '';
  if (configured !== '') {
    /**
     Parsed command words.
     */
    const words = JSON.parse(configured,) as readonly string[];
    return async function runStandIn({
      destinationPath,
      key,
      program,
    },): Promise<void> {
      await nanoSpawn(
        words[0] ?? '',
        [
          ...words.slice(1,),
          program.name,
          key,
          program.release,
          program.url,
          program.sha256,
          destinationPath,
        ],
      );
    };
  }
  return async function runRemote({
    destinationPath,
    key,
    program,
  },): Promise<void> {
    await buildOnRentedMachine({
      destinationPath,
      key,
      program,
    },);
  };
}

//endregion Remote builder

//region Ensuring archives

/**
 Ensures one compiled program's finished archive stands in the cache, verified
 against its recorded sha256, building it on a rented machine only when absent.

 @param input - program source

 @param builder - archive builder, the environment stand-in or a rented machine when absent

 @param cacheDir - root folder archives live under

 @returns the cached archive and its checksum

 @throws Error when the archive cannot be built or its checksum does not match

 @example
 ```ts
 const git = await ensureCompiledProgram({ program: { name: 'git', release, sha256, url } });
 ```
 */
export async function ensureCompiledProgram({
  builder = builderOfEnvironment(),
  cacheDir = compiledProgramsRoot(),
  program,
}: {
  readonly builder?: CompiledProgramBuilder;
  readonly cacheDir?: string;
  readonly program: DevToolsCompiledProgramInput;
},): Promise<DevToolsCompiledProgram> {
  /**
   Logger scoped to this cache step.
   */
  const rl = tagged({
    tag: ensureCompiledProgram.name,
    l,
  },);
  /**
   Cache key of this program source.
   */
  const key = compiledProgramKey(program,);
  /**
   Folder holding this key's archive and checksum.
   */
  const folder = compiledProgramFolderOf({
    baseDir: cacheDir,
    key,
  },);
  /**
   Absolute path of the finished archive.
   */
  const archivePath = join(
    folder,
    'archive.tar.gz',
  );
  /**
   Path recording the archive's sha256.
   */
  const checksumPath = join(
    folder,
    'archive.sha256',
  );
  /**
   Guest path the recipe reads the archive from.
   */
  const guestPath = COMPILED_PROGRAMS[program.name].archivePath;
  try {
    /**
     Recorded checksum, trimmed.
     */
    const recorded = (await readFile(
      checksumPath,
      'utf8',
    )).trim();
    /**
     Actual checksum of the cached bytes.
     */
    const actual = await fileDigest({
      algorithm: 'sha256',
      path: archivePath,
    },);
    if ((recorded !== '') && (recorded === actual)) {
      rl.debug(`using cached compiled ${program.name} ${program.release} under ${key}`,);
      return {
        archivePath,
        guestPath,
        key,
        name: program.name,
        release: program.release,
        sha256: actual,
      };
    }
    rl.info(`the cached compiled ${program.name} ${program.release} does not match its checksum, so it is built again`,);
  }
  catch (error: unknown) {
    rl.debug(`no cached compiled ${program.name} ${program.release} stands under ${key}: ${caughtValueText(error,)}`,);
  }
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Temporary path the builder writes the finished archive to.
   */
  const temporaryPath = `${archivePath}.build-${String(process.pid,)}`;
  try {
    await builder({
      destinationPath: temporaryPath,
      key,
      program,
    },);
    /**
     Sha256 of the finished archive.
     */
    const sha256 = await fileDigest({
      algorithm: 'sha256',
      path: temporaryPath,
    },);
    await rename(
      temporaryPath,
      archivePath,
    );
    await writeFile(
      checksumPath,
      `${sha256}\n`,
    );
    rl.info(`kept the compiled ${program.name} ${program.release} under ${key}`,);
    return {
      archivePath,
      guestPath,
      key,
      name: program.name,
      release: program.release,
      sha256,
    };
  }
  catch (error: unknown) {
    await rm(
      temporaryPath,
      { force: true, },
    );
    throw error;
  }
}

/**
 Ensures every compiled program the recipe needs stands in the cache, in the
 order the recipe installs them.

 @param programs - sources of the programs

 @param builder - archive builder, the default when absent

 @param cacheDir - root folder archives live under

 @returns each program's finished archive

 @throws Error when any archive cannot be built

 @example
 ```ts
 const compiled = await ensureDevToolsCompiledPrograms({ programs });
 ```
 */
export async function ensureDevToolsCompiledPrograms({
  builder,
  cacheDir,
  programs,
}: {
  readonly builder?: CompiledProgramBuilder;
  readonly cacheDir?: string;
  readonly programs: readonly DevToolsCompiledProgramInput[];
},): Promise<ReadonlyMap<CompiledProgramName, DevToolsCompiledProgram>> {
  /**
   Archives collected so far.
   */
  const ensured = new Map<CompiledProgramName, DevToolsCompiledProgram>();
  for (const program of programs) {
    // oxlint-disable-next-line no-await-in-loop -- one archive at a time keeps the build order and cache writes simple
    ensured.set(
      program.name,
      await ensureCompiledProgram({
        ...(builder === undefined ? {} : { builder, }),
        ...(cacheDir === undefined ? {} : { cacheDir, }),
        program,
      },),
    );
  }
  return ensured;
}

/**
 The two programs the recipe compiles, with their pinned sources.

 @param pins - recipe pins

 @returns Git and OpenSSH sources

 @example
 ```ts
 devToolsCompiledProgramInputsOf(pins);
 ```
 */
export function devToolsCompiledProgramInputsOf(pins: {
  readonly git: { readonly release: string; readonly sha256: string; readonly url: string };
  readonly openssh: { readonly release: string; readonly sha256: string; readonly url: string };
},): readonly DevToolsCompiledProgramInput[] {
  return [
    {
      name: 'git',
      release: pins.git.release,
      sha256: pins.git.sha256,
      url: pins.git.url,
    },
    {
      name: 'openssh',
      release: pins.openssh.release,
      sha256: pins.openssh.sha256,
      url: pins.openssh.url,
    },
  ];
}

/**
 Recipe entries for the compiled archives.

 @param ensured - finished archives

 @returns checksums keyed by program for the recipe

 @example
 ```ts
 compiledProgramRecipeEntriesOf(ensured);
 ```
 */
export function compiledProgramRecipeEntriesOf(
  ensured: ReadonlyMap<CompiledProgramName, DevToolsCompiledProgram>,
): Readonly<Partial<Record<CompiledProgramName, CompiledProgramRecipeEntry>>> {
  /**
   Entries collected from the ensured archives.
   */
  const entries: Partial<Record<CompiledProgramName, CompiledProgramRecipeEntry>> = {};
  for (const [name, program,] of ensured) {
    entries[name] = { sha256: program.sha256, };
  }
  return entries;
}

/**
 Overrides the cache folder for a test or bake through the environment, so a
 test's stand-in builder never sees the real cache folder.

 @param cacheDir - folder to use

 @returns nothing

 @example
 ```ts
 // in a test setup
 process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = join(home, 'compiled');
 ```
 */
export function compiledProgramsCacheDir(): string {
  return compiledProgramsRoot();
}

//endregion Ensuring archives
