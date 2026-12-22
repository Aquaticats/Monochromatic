/**
 Compare each sidecar's lock with the packages its subject uses as a path dependency.
 Cargo activates the subject's test features when producing its own metadata.
 Those features can add packages even through a normal dependency.
 Ask Cargo for its normal and build graph across all targets before comparing that graph
 with the sidecar's locked metadata.
 */

import {
  basename,
  resolve,
} from 'node:path';

import { NativeVerificationError, } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import {
  type SidecarLockProblem,
  staleDependencies,
  sidecarDirectories,
  readResolution,
} from './native-sidecar-lock-check-the-lock-reading.ts';

export {
  type LockedPackage,
  type StaleDependency,
  type SidecarLockProblem,
  lockedPackages,
  staleDependencies,
  sidecarDirectories,
  refusalLine,
  readResolution,
} from './native-sidecar-lock-check-the-lock-reading.ts';

/**
 Every way the sidecars beside one package disagree with its lock.

 @param packageDirectory - the subject package's directory

 @returns the problems, empty when every sidecar locks what the package locks

 @throws NativeVerificationError when cargo refuses this package's own lock, which no sidecar can then be compared with

 @example
 ```ts
 const problems = await sidecarLockProblems({ packageDirectory: '/repo/package/git-policy/cli' });
 ```
 */
export async function sidecarLockProblems({ packageDirectory, }: {
  readonly packageDirectory: string;
},): Promise<readonly SidecarLockProblem[]> {
  /**
   The crates beside this package that link it.
   */
  const sidecars = await sidecarDirectories({ packageDirectory, });
  if (sidecars.length === 0)
    return [];
  /**
   This package's own resolution, which every sidecar's is compared with.
   */
  const subject = await readResolution({
    directory: resolve(packageDirectory),
    asDependency: true,
  });
  if (subject.refusal !== '')
    throw new NativeVerificationError(`cargo refused this package's own lock, so no sidecar can be compared with it: ${subject.refusal}`);
  /**
   One answer per sidecar, in sidecar order.
   */
  const problems = await Promise.all(sidecars.map(async function problemOf(directory): Promise<SidecarLockProblem> {
    /**
     The sidecar's resolution, which is a refusal when cargo would not read its lock.
     */
    const sidecar = await readResolution({ directory, });
    return {
      sidecar: basename(directory),
      directory,
      refusal: sidecar.refusal,
      stale: sidecar.refusal === ''
        ? staleDependencies({
          subject: subject.packages,
          sidecar: sidecar.packages,
        })
        : [],
    };
  }));
  return problems.filter(function isProblem(problem) {
    return (problem.refusal !== '') || (problem.stale
      .length
      > 0);
  });
}

/**
 The Pants command that runs one target of a package directory, named from the repository-relative path every address
 holds.

 @param directory - absolute package directory inside the repository's `package` folder

 @param task - the package target's name, such as `lint.types`

 @returns the Pants command, such as `pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:lint.types`

 @example
 ```ts
 const command = pantsTaskCommandOf({ directory: '/repo/package/git-policy/cli.fuzz', task: 'lint.types' });
 ```
 */
export function pantsTaskCommandOf({
  directory,
  task,
}: {
  readonly directory: string;
  readonly task: string;
},): string {
  /**
   What every task name of the repository separates its `package` folder with.
   */
  const marker = '/package/';
  /**
   Where the directory's own package folder starts, absent when it is not inside one.
   */
  const index = directory.lastIndexOf(marker);
  /**
   The package folder and everything below it.
   */
  const relative = index === (-1)
    ? basename(directory)
    : directory.slice(index + marker.length);
  return `pants --no-pantsd export-codegen //package/${relative}:${task}`;
}

/**
 The lines that tell a person what one sidecar's lock no longer agrees with, and what writes it again.

 @param problem - one sidecar's disagreement

 @param packageDirectory - the subject package's directory, named in the line

 @returns one line per stale package, cargo's refusal when it gave one, and the command that repairs the lock

 @example
 ```ts
 console.error(describeProblem({ problem, packageDirectory: '/repo/package/git-policy/cli' }));
 ```
 */
export function describeProblem({
  problem,
  packageDirectory,
}: {
  readonly problem: SidecarLockProblem;
  readonly packageDirectory: string;
},): string {
  /**
   The subject's directory name, which the lines compare the sidecar with.
   */
  const subject = basename(resolve(packageDirectory));
  /**
   What the person is told, which starts with the sidecar the lock belongs to.
   */
  const lines: string[] = [`${problem.sidecar}: its Cargo.lock no longer agrees with ${subject}/Cargo.lock`];
  for (const dependency of problem.stale) {
    /**
     What the sidecar locks under this package's name.
     */
    const found = dependency.found === undefined
      ? 'which it does not lock'
      : `where it locks ${dependency.found
        .join(', ')}`;
    lines.push(`  ${dependency.name}: ${subject} locks ${dependency.expected}, ${found}`);
  }
  if (problem.refusal !== '')
    lines.push(`  cargo refused the lock: ${problem.refusal}`);
  /**
   The command that records the sidecar's versions again.
   */
  const command = pantsTaskCommandOf({
    directory: problem.directory,
    task: 'lock.members',
  },);
  lines.push(`Run \`${command}\` to record these versions, then commit its Cargo.lock.`);
  return lines.join('\n');
}
