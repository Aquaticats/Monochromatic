/**
 Building one compiled dev-tools program on a rented machine: Beam first,
 Google Cloud when Beam refuses, pulling the finished archive back.

 The rented machine's base is Ubuntu 24.04 for an Ubuntu image. A CachyOS key is
 built on the same rented Ubuntu base and its own key keeps it apart from the
 Ubuntu archive; the recipe only delivers a key whose base names its image.

 @module
 */

import {
  copyFile,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import nanoSpawn from 'nano-spawn';

import {
  COMPILED_PROGRAM_BUILDER_ENV,
  COMPILED_PROGRAMS,
  compiledProgramsRoot,
  type CompiledProgramBuilder,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-program-key.ts';

//region Constants

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Remote build script

/**
 Shell lines that download, compile and archive one program inside a rented
 machine.

 @param program - source the archive is made from

 @returns a POSIX shell script

 @example
 ```ts
 remoteBuildScriptOf(program);
 ```
 */
export function remoteBuildScriptOf(program: DevToolsCompiledProgramInput,): string {
  /**
   Download path of the source archive.
   */
  const sourcePath = '/root/mvm-compiled-source';
  if (program.name === 'git')
    return gitRemoteBuildLinesOf({
      program,
      sourcePath,
    },).join('\n',);
  return opensshRemoteBuildLinesOf({
    program,
    sourcePath,
  },).join('\n',);
}

/**
 Shell lines that build and archive Git on a rented machine.

 @param program - Git source

 @param sourcePath - path the source archive downloads to

 @returns shell lines

 @example
 ```ts
 gitRemoteBuildLinesOf(program, '/root/src');
 ```
 */
function gitRemoteBuildLinesOf({
  program,
  sourcePath,
}: {
  readonly program: DevToolsCompiledProgramInput;
  readonly sourcePath: string;
},): readonly string[] {
  /**
   Make arguments shared by build and install.
   */
  const makeWords = 'make --jobs="$(nproc)" prefix=/opt/mvm-dev-tools/git NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_RUST=1';
  return [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    'apt-get --option Acquire::Retries=2 update -qq',
    'apt-get --option Acquire::Retries=2 --yes --no-install-recommends install build-essential ca-certificates curl xz-utils >/dev/null',
    'mkdir --parents /root/mvm-compiled',
    `curl --fail --location --retry 2 --max-time 600 --output ${sourcePath} ${program.url}`,
    `printf '%s  %s\\\\n' ${program.sha256} ${sourcePath} | sha256sum --check --strict -`,
    `tar --extract --xz --file ${sourcePath} --directory /root`,
    `rm --force ${sourcePath}`,
    `cd /root/git-${program.release}`,
    `${makeWords} all`,
    `${makeWords} install`,
    `tar --create --gzip --file ${COMPILED_PROGRAMS.git.archivePath} --directory /opt/mvm-dev-tools git`,
    '',
  ];
}

/**
 Shell lines that build and archive OpenSSH on a rented machine.

 @param program - OpenSSH source

 @param sourcePath - path the source archive downloads to

 @returns shell lines

 @example
 ```ts
 opensshRemoteBuildLinesOf(program, '/root/src');
 ```
 */
function opensshRemoteBuildLinesOf({
  program,
  sourcePath,
}: {
  readonly program: DevToolsCompiledProgramInput;
  readonly sourcePath: string;
},): readonly string[] {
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
    `printf '%s  %s\\\\n' ${program.sha256} ${sourcePath} | sha256sum --check --strict -`,
    `tar --extract --gzip --file ${sourcePath} --directory /root`,
    `rm --force ${sourcePath}`,
    `cd /root/openssh-${program.release}`,
    `./configure --prefix=/opt/mvm-dev-tools/openssh --with-privsep-path=${privsep} --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth`,
    'make --jobs="$(nproc)"',
    'make install-nokeys',
    `install --directory --mode=0755 ${privsep}`,
    `tar --create --gzip --file ${COMPILED_PROGRAMS.openssh.archivePath} --directory /opt/mvm-dev-tools openssh`,
    '',
  ];
}

//endregion Remote build script

//region Rented machine

/**
 Runs one backend's `run-commit` build and copies the pulled archive to
 `destinationPath`.

 @param backend - rented backend to try

 @param destinationPath - path the finished archive is written to

 @param key - cache key of the program

 @param program - source the archive is made from

 @throws Error when the backend refuses, times out or leaves no archive

 @example
 ```ts
 await buildWithBackend({ backend: 'beam', destinationPath: '/cache/git.tar.gz', key, program });
 ```
 */
async function buildWithBackend({
  backend,
  destinationPath,
  key,
  program,
}: {
  readonly backend: 'beam' | 'gcloud';
  readonly destinationPath: string;
  readonly key: string;
  readonly program: DevToolsCompiledProgramInput;
},): Promise<void> {
  /**
   Guest path of the finished archive.
   */
  /**
   Guest paths of both compiled programs.
   */
  const programPaths = COMPILED_PROGRAMS[program.name];
  /**
   Guest path of the finished archive.
   */
  const guestPath = programPaths.archivePath;
  /**
   Root folder temporary pull folders live under.
   */
  const pullRoot = compiledProgramsRoot();
  /**
   Prefix of one temporary pull folder.
   */
  const pullPrefix = 'compiled-program-pull-';
  /**
   Temporary folder `--pull` writes the archive into.
   */
  const pullFolder = await mkdtemp(
    join(
      pullRoot,
      pullPrefix,
    ),
  );
  /**
   Guard that removes the temporary pull folder when this scope ends.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        pullFolder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Remote build script encoded so the command line names no compiler word.
   */
  const encodedScript = Buffer.from(
    remoteBuildScriptOf({ program, }),
    'utf8',
  )
    .toString('base64',);
  try {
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
        `echo ${encodedScript} | base64 --decode | sh`,
      ],
      {
        cwd: pullFolder,
        stdio: 'inherit',
      },
    );
    await copyFile(
      join(
        pullFolder,
        guestPath.slice(guestPath.lastIndexOf('/',) + 1,),
      ),
      destinationPath,
    );
  }
  catch (error: unknown) {
    throw new Error(
      `${backend} did not build ${program.name} ${program.release} (${key}): ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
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
export async function buildOnRentedMachine({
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
   Failures the backends gave, in the order tried.
   */
  const failures: string[] = [];
  for (const backend of [
    'beam',
    'gcloud',
  ] as const) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- Beam is tried first, then Google Cloud when Beam refuses
      await buildWithBackend({
        backend,
        destinationPath,
        key,
        program,
      },);
      return;
    }
    catch (error: unknown) {
      /**
       This backend's failure in words.
       */
      const reason = caughtValueText(error,);
      rl.debug(reason,);
      failures.push(reason,);
    }
  }
  throw new Error(
    `no rented machine built ${program.name} ${program.release} (${key}), so the renewal waits for the next night and the image from before stays in use; ${failures.join('; ',)}`,
  );
}

/**
 Builds one archive through the test stand-in named in the environment, when
 one stands, or on a rented machine otherwise.

 @returns builder function for the cache check

 @example
 ```ts
 const builder = builderOfEnvironment();
 ```
 */
export function builderOfEnvironment(): CompiledProgramBuilder {
  /**
   Stand-in command words from the environment, empty when unset.
   */
  const configured = process.env[COMPILED_PROGRAM_BUILDER_ENV] ?? '';
  if (configured !== '') {
    /**
     Parsed command words, checked to be a non-empty string array.
     */
    const parsed: unknown = JSON.parse(configured,);
    if ((!Array.isArray(parsed,)) || (parsed.length === 0)
      || (!parsed.every(function isText(word,) {
        return (typeof word) === 'string';
      },))) {
      throw new Error(`${COMPILED_PROGRAM_BUILDER_ENV} must name a JSON array of non-empty command strings`,);
    }
    /**
     Checked command words.
     */
    const words: readonly string[] = parsed;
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

//endregion Rented machine
