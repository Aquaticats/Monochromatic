/**
 Command-line parsing and reporting for the Pants BUILD-file generator.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */

import {
  resolve,
} from 'node:path';

import {
  checkBuilds,
  printNotices,
  writeBuilds,
  writeSandboxDeps,
} from './commands.ts';
import {
  findRepositoryRoot,
  generateRepository,
} from './repository.ts';

//region Command line

/**
 Parse command-line arguments.

 @param args - arguments after the executable

 @returns options or a usage error

 @example
 ```ts
 parseCli(['--check', '--all']);
 ```
 */
export function parseCli(args: readonly string[],): {
  readonly rootDir: string;
  readonly all: boolean;
  readonly packagePath: string | null;
  readonly write: boolean;
  readonly sandboxDepsOnly: boolean;
  readonly rootOnly: boolean;
  readonly rootBuildOnly: boolean;
  readonly check: boolean;
  readonly report: boolean;
} | { readonly error: string } {
  /**
   RootIndex value computed for this task.
   */
  const rootIndex = args.indexOf('--root',);
  /**
   PackageIndex value computed for this task.
   */
  const packageIndex = args.indexOf('--package',);
  /**
   Write value computed for this task.
   */
  const write = args.includes('--write',) || (args[0] === 'write');
  /**
   Check value computed for this task.
   */
  const check = args.includes('--check',) || (args[0] === 'check');
  /**
   Report value computed for this task.
   */
  const report = args.includes('--report',);
  /**
   SandboxDepsOnly value computed for this task.
   */
  const sandboxDepsOnly = args.includes('--sandbox-deps-only',);
  /**
   RootOnly value computed for this task.
   */
  const rootOnly = args.includes('--root-only',);
  /**
   RootBuildOnly value computed for this task.
   */
  const rootBuildOnly = args.includes('--root-build-only',);
  if (write && check) {
    return { error: '--write and --check cannot be used together', };
  }
  if (sandboxDepsOnly && (!write)) {
    return { error: '--sandbox-deps-only can only be used with --write', };
  }
  if (rootOnly && rootBuildOnly) {
    return { error: '--root-only and --root-build-only cannot be used together', };
  }
  if ((rootOnly || rootBuildOnly) && (!write)) {
    return { error: '--root-only and --root-build-only can only be used with --write', };
  }
  if ((rootOnly || rootBuildOnly) && sandboxDepsOnly) {
    return { error: '--sandbox-deps-only cannot be used with --root-only or --root-build-only', };
  }
  if ((!write) && (!check)
    && (!report)) {
    return { error: 'choose --write, --check, --report, or a write or check subcommand', };
  }
  /**
   RootArgument value computed for this task.
   */
  const rootArgument = rootIndex === (-1) ? undefined : args[rootIndex + 1];
  /**
   PackageArgument value computed for this task.
   */
  const packageArgument = packageIndex === (-1) ? undefined : args[packageIndex + 1];
  return {
    rootDir: rootArgument === undefined
      ? findRepositoryRoot(import.meta.dirname,)
      : resolve(rootArgument,),
    all: args.includes('--all',) || write
      || check,
    packagePath: packageArgument ?? null,
    write,
    sandboxDepsOnly,
    rootOnly,
    rootBuildOnly,
    check,
    report,
  };
}

/**
 Run the command line.

 @param args - arguments after the executable

 @returns process exit status

 @example
 ```ts
 process.exitCode = runCli(['--report']);
 ```
 */
export function runCli(args: readonly string[] = process.argv
  .slice(2,),): number {
  /**
   Parsed value computed for this task.
   */
  const parsed = parseCli(args,);
  if ('error' in parsed) {
    console.error(parsed.error,);
    return 2;
  }
  if (parsed.report) {
    /**
     Generation value computed for this task.
     */
    const generation = generateRepository(parsed.rootDir,);
    console.log(`package tasks emitted: ${String(generation.counts
      .emitted,)}/${String(generation.counts
        .tasks,)}`,);
    console.log(`package tasks unsupported: ${String(generation.counts
      .unsupported,)}`,);
    console.log(`root tasks emitted: ${String(generation.counts
      .rootEmitted,)}/${String(generation.counts
        .rootTasks,)}`,);
    printNotices(generation.notices,);
    return 0;
  }
  if (parsed.write && parsed.sandboxDepsOnly) {
    /**
     Whether a manifest was written.
     */
    const wrote = writeSandboxDeps(parsed.rootDir,);
    console.log(wrote
      ? 'wrote sandbox-deps.json'
      : 'no pnpm-lock.yaml or node_modules: sandbox-deps.json was not written',);
    return 0;
  }
  if (parsed.check) {
    /**
     Result value computed for this task.
     */
    const result = checkBuilds({
      rootDir: parsed.rootDir,
      packagePath: parsed.packagePath,
    },);
    printNotices(result.generation
      .notices,);
    if (result.differences
      .length
      > 0) {
      console.error(`Pants BUILD files differ from the generator (${String(result.differences
        .length,)} of ${String(result.checked,)}):`,);
      for (const difference of result.differences) {
        console.error(difference,);
      }
      return 1;
    }
    console.log(`Pants BUILD files match the generator (${String(result.checked,)} files)`,);
    return 0;
  }
  /**
   Generation value computed for this task.
   */
  const generation = writeBuilds({
    rootDir: parsed.rootDir,
    packagePath: parsed.packagePath,
    rootOnly: parsed.rootOnly,
    rootBuildOnly: parsed.rootBuildOnly,
  },);
  printNotices(generation.notices,);
  console.log(`wrote ${String(generation.files
    .size,)} Pants BUILD files (${String(generation.counts
      .emitted,)}/${String(generation.counts
        .tasks,)} package tasks, ${String(generation.counts
          .rootEmitted,)}/${String(generation.counts
            .rootTasks,)} root tasks)`,);
  return 0;
}

if (import.meta.main) {
  process.exitCode = runCli();
}

//endregion Command line
