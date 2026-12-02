/**
 The work of the step that builds this crate's one executable and leaves, at the path the task names, the program
 compiled from these sources.

 A bare `cargo build` does not make that true here. Cargo calls a build unit fresh when none of its sources is newer
 than the state a build recorded for it, and then uplifts that state's program over the path without compiling
 anything. A worktree of this repository arrives as a snapshot of the checkout it was added from, `target/` and all, so
 the path a task names can hold another checkout's program while the state behind it is newer than these sources, which
 the repository measured with the real Cargo
 (`doc/troubleshooting/cargo-fresh-build-leaves-another-checkouts-program.md`).

 So this step removes the program at the path, cleans this crate's own build units, builds, and refuses when no program
 stands at the path afterwards. Cargo's `clean --package` removes only this crate's units, so the dependency builds stay
 and only this crate is compiled again.
 */
import {
  realpath,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { runCommand, } from './native-verification-process.ts';
import {
  type CargoWorkspace,
  memberOf,
  workspaceOf,
} from './native-build-fresh-workspace.ts';

//region Bounds

/**
 Milliseconds one `cargo metadata` may take. A locked resolution of this package took 2.4 seconds on 2026-11-10
 (`bin/native-lock-check.ts`), so this is a bound and not a measurement: a stopped file system must not hold the step.
 */
export const metadataDeadlineMilliseconds = 60_000;

/**
 Milliseconds the clean and the build together may take. This crate alone, with every dependency build already there,
 took 22.06 s on 2026-11-16, and a build from an empty build directory took 1 m 51 s, so half an hour covers a loaded
 host.
 */
export const buildDeadlineMilliseconds = 1_800_000;

//endregion Bounds

//region The program this builds and the profile it builds it in

/**
 The executable this package publishes, which is the program every task here starts by path.
 */
export const defaultBinName = 'monochromatic-git-policy-cli';

/**
 The two profiles a task of this package names, each with the directory Cargo puts that profile's final artifacts in.
 */
export const profileDirectories = {
  dev: 'debug',
  release: 'release',
} as const;

/**
 One of those two profiles.
 */
export type Profile = keyof typeof profileDirectories;

/**
 Reads the profile the words after the program's name ask for.

 The one word this step takes is `--release`: a task names the profile, and no other word of a command line could
 change what this step promises.

 @param words - the arguments after the program's own name

 @returns the profile to build

 @throws Error when a word is one this step does not know

 @example
 ```ts
 profileOfWords({ words: [] }); // 'dev'
 ```
 */
export function profileOfWords({ words, }: { readonly words: readonly string[]; }): Profile {
  /**
   The profile the words ask for, which is the unoptimised one until `--release` says otherwise.
   */
  let profile: Profile = 'dev';
  for (const word of words) {
    if (word !== '--release')
      throw new Error(`this step knows no word ${word}; it takes --release and nothing else`);
    profile = 'release';
  }
  return profile;
}

//endregion The program this builds and the profile it builds it in

/**
 A build step that could not leave this crate's own program at the path it names, in the words a person reads.
 */
export class NativeBuildFreshError extends Error {
  /**
   The name a reader of the failure sees, which every refusal of this step shares.
   */
  override readonly name = 'NativeBuildFreshError';
}

/**
 What one build is asked for.
 */
export type NativeBuildRequest = {
  /**
   The package directory to build in, which is its workspace root here.
   */
  readonly packageDirectory: string;
  /**
   The `cargo` to run, from the search path.
   */
  readonly cargoProgram: string;
  /**
   The executable to build.
   */
  readonly binName: string;
  /**
   The profile to build.
   */
  readonly profile: Profile;
  /**
   The environment the build runs with, which is the process's own unless a control hands another over.
   */
  readonly environment?: NodeJS.ProcessEnv;
};

/**
 What one build came to.
 */
export type NativeBuildResult = {
  /**
   The program this build left at the path it names.
   */
  readonly artifactPath: string;
  /**
   The directory Cargo resolved for final artifacts.
   */
  readonly targetDirectory: string;
  /**
   The directory Cargo resolves for intermediate build state, when this Cargo names one.
   */
  readonly buildDirectory?: string;
  /**
   The package name this crate has in its own workspace, which the clean removed.
   */
  readonly member: string;
  /**
   Cargo's own standard output of the build, which the caller prints so a person reads it as before.
   */
  readonly buildStdout: string;
  /**
   Cargo's own standard error of the build, printed the same way.
   */
  readonly buildStderr: string;
};

/**
 What one look at the path this build promises found: whether a program stands there, and what reading the path answered
 when it did not, which a refusal passes on so a person reads why.

 @param path - the path to look at

 @returns whether a regular file is there, and what the look answered

 @example
 ```ts
 const look = await lookForTheProgram({ path: '/repo/package/git-policy/cli/target/debug/monochromatic-git-policy-cli' });
 ```
 */
async function lookForTheProgram({ path, }: { readonly path: string; }): Promise<{
  readonly there: boolean;
  readonly answer: string;
}> {
  try {
    /**
     What the path holds, which is a regular file or something else.
     */
    const seen = await stat(path,);
    return {
      there: seen.isFile(),
      answer: (seen.isFile() ? 'it holds a regular file' : 'it holds something that is not a regular file'),
    };
  }
  catch (caught) {
    // A path that is absent, or cannot be read, holds no program: this is the answer the caller refuses on, and the
    //  text it passes on says which of the two the operating system reported.
    return {
      there: false,
      answer: caughtValueText(caught,),
    };
  }
}

/**
 Runs one Cargo command with no shell, captures what it printed, and refuses with Cargo's own words when it failed.

 @param run - the program, its arguments, the directory, the bound and the environment

 @returns what the command wrote on standard output and on standard error

 @throws Error naming the command, its status and its own words, when it ended nonzero or ran past its bound

 @example
 ```ts
 const printed = await cargoOrRefuse({ run: { program: 'cargo', args: ['clean'], workingDirectory: '/repo/package/git-policy/cli', deadlineMilliseconds: buildDeadlineMilliseconds } });
 ```
 */
async function cargoOrRefuse({ run, }: {
  readonly run: {
    readonly program: string;
    readonly args: readonly string[];
    readonly workingDirectory: string;
    readonly deadlineMilliseconds: number;
    readonly environment: NodeJS.ProcessEnv;
  };
}): Promise<{
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   What the command answered: its exit state, or the failure its own runner reports.
   */
  const done = await runCommand({
    command: run.program,
    args: run.args,
    capture: true,
    cwd: run.workingDirectory,
    env: run.environment,
    deadlineMilliseconds: run.deadlineMilliseconds,
  },);
  return {
    stdout: done.stdout,
    stderr: done.stderr,
  };
}

/**
 Refuses a target directory that is not this package's own, because the program would land outside the path a task
 names, and the program standing at that path would then be an earlier build's.

 @param packageDirectory - the package a task builds

 @param targetDirectory - the directory Cargo resolves for final artifacts

 @throws NativeBuildFreshError when that directory is not `<packageDirectory>/target`

 @example
 ```ts
 refuseAForeignTargetDirectory({ packageDirectory: '/repo/package/git-policy/cli', targetDirectory: '/elsewhere/target' });
 ```
 */
export function refuseAForeignTargetDirectory({
  packageDirectory,
  targetDirectory,
}: {
  readonly packageDirectory: string;
  readonly targetDirectory: string;
}): void {
  /**
   The directory a person reads a task's path under.
   */
  const own = join(
    packageDirectory,
    'target',
  );
  if (targetDirectory === own) return;
  throw new NativeBuildFreshError(
    `Cargo puts final artifacts in ${targetDirectory}, which is not this package's own ${own}, so a build here would leave a program at the path this package's tasks name untouched; unset CARGO_TARGET_DIR, and any build target directory a Cargo configuration sets, and build again`,
  );
}

/**
 Builds this crate in this package directory, and leaves at the path it names the program compiled from these sources.

 @param request - what to build and where

 @returns the path of the program, where Cargo put it, and what the build printed

 @throws Error when Cargo cannot be asked where its directories are, when the clean or the build failed, or when no
   program stands at the path afterwards

 @example
 ```ts
 const built = await buildFresh({ packageDirectory: '/repo/package/git-policy/cli', cargoProgram: 'cargo', binName: defaultBinName, profile: 'dev' });
 ```
 */
export async function buildFresh(request: NativeBuildRequest): Promise<NativeBuildResult> {
  /**
   The package directory as Cargo names paths, so the manifest it reports is the one this step looks for.
   */
  const packageDirectory = await realpath(request.packageDirectory,);
  /**
   The environment every Cargo run of this step carries.
   */
  const environment = request.environment ?? process.env;
  /**
   What Cargo says about this workspace, asked rather than read from a configuration file this step would have to parse.
   */
  const described = await cargoOrRefuse({
    run: {
      program: request.cargoProgram,
      args: [
        'metadata',
        '--locked',
        '--offline',
        '--no-deps',
        '--format-version',
        '1',
      ],
      workingDirectory: packageDirectory,
      deadlineMilliseconds: metadataDeadlineMilliseconds,
      environment,
    },
  },);
  /**
   The facts this step reads out of that answer.
   */
  const workspace: CargoWorkspace = workspaceOf(described.stdout,);
  refuseAForeignTargetDirectory({
    packageDirectory,
    targetDirectory: workspace.targetDirectory,
  },);
  /**
   The one path this build promises: the program of this profile, under the directory Cargo resolved.
   */
  const artifactPath = join(
    workspace.targetDirectory,
    profileDirectories[request.profile],
    request.binName,
  );
  /**
   The member this crate is, which is what the clean removes.
   */
  const member = memberOf({
    workspace,
    packageDirectory,
  },);
  // A program standing here belongs to an earlier build, or to the checkout a worktree was copied from, and this step
  //  never leaves one of those where a person reads this build's own.
  await rm(
    artifactPath,
    { force: true, },
  );
  /**
   The arguments every Cargo run of this step carries besides its own.
   */
  const common = {
    program: request.cargoProgram,
    workingDirectory: packageDirectory,
    environment,
  };
  await cargoOrRefuse({
    run: {
      ...common,
      args: [
        'clean',
        ...(request.profile === 'release' ? ['--release',] : []),
        '--offline',
        '--package',
        member,
      ],
      deadlineMilliseconds: buildDeadlineMilliseconds,
    },
  },);
  /**
   What the build printed, which the caller prints as Cargo printed it.
   */
  const built = await cargoOrRefuse({
    run: {
      ...common,
      args: [
        'build',
        '--locked',
        '--offline',
        ...(request.profile === 'release' ? ['--release',] : []),
        '--bin',
        request.binName,
      ],
      deadlineMilliseconds: buildDeadlineMilliseconds,
    },
  },);
  /**
   What the path this build promises holds now that the build ended.
   */
  const look = await lookForTheProgram({ path: artifactPath, });
  if (!look.there) {
    /**
     Where Cargo keeps intermediate state, which a person reads to say why no program appeared.
     */
    const buildDirectory = (workspace.buildDirectory === undefined)
      ? 'Cargo named no build directory'
      : `Cargo's build directory is ${workspace.buildDirectory}`;
    throw new NativeBuildFreshError(
      `the build ended successfully and ${artifactPath} holds no program (reading it answered: ${look.answer}); Cargo puts this profile in the target directory ${workspace.targetDirectory}, ${buildDirectory}, so \`CARGO_TARGET_DIR\` or a Cargo configuration may have moved the program a task names. Run \`cargo clean --package ${member}\` in ${packageDirectory} and build again, and report this if the program is still absent`,
    );
  }
  return {
    artifactPath,
    targetDirectory: workspace.targetDirectory,
    ...(workspace.buildDirectory === undefined ? {} : { buildDirectory: workspace.buildDirectory, }),
    member,
    buildStdout: built.stdout,
    buildStderr: built.stderr,
  };
}
