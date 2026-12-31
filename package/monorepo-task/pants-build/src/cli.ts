/**
 Command-line parsing and reporting for the sandbox dependency manifest tool.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable stylistic/argument-per-line -- single-pass manifest helper: the rule and its justification are in README.md, section Lint suppressions. */
/* oxlint-disable tsdoc/require-example -- single-pass manifest helper: the rule and its justification are in README.md, section Lint suppressions. */

import {
  existsSync,
} from 'node:fs';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  checkSandboxDeps,
  writeSandboxDeps,
} from './commands.ts';

//region Command line

/**
 Locate the repository root from a starting directory.

 @param start - absolute directory inside the repository

 @returns absolute repository root
 */
function findRepositoryRoot(start: string,): string {
  /**
   Value used by this step.
   */
  let current = resolve(start,);
  while (!existsSync(join(current, 'pants.toml',),)) {
    /**
     Value used by this step.
     */
    const parent = dirname(current,);
    if (parent === current) {
      return resolve(start,);
    }
    current = parent;
  }
  return current;
}

/**
 Parse command-line arguments.

 @param args - arguments after the executable

 @returns options or a usage error
 */
export function parseCli(args: readonly string[],): {
  readonly rootDir: string;
  readonly write: boolean;
  readonly sandboxDepsOnly: boolean;
  readonly check: boolean;
} | { readonly error: string } {
  /**
   Value used by this step.
   */
  const rootIndex = args.indexOf('--root',);
  /**
   Value used by this step.
   */
  const write = args.includes('--write',) || (args[0] === 'write');
  /**
   Value used by this step.
   */
  const check = args.includes('--check',) || (args[0] === 'check');
  /**
   Value used by this step.
   */
  const sandboxDepsOnly = args.includes('--sandbox-deps-only',);
  if (write && check) {
    return { error: '--write and --check cannot be used together', };
  }
  if (sandboxDepsOnly && (!write)) {
    return { error: '--sandbox-deps-only can only be used with --write', };
  }
  if ((!write) && (!check)) {
    return { error: 'choose --write, --check, or a write or check subcommand', };
  }
  /**
   Value used by this step.
   */
  const rootArgument = rootIndex === (-1) ? undefined : args[rootIndex + 1];
  return {
    rootDir: rootArgument === undefined
      ? findRepositoryRoot(import.meta.dirname,)
      : resolve(rootArgument,),
    write,
    sandboxDepsOnly,
    check,
  };
}

/**
 Run the command line.

 @param args - arguments after the executable

 @returns process exit status
 */
export function runCli(args: readonly string[] = process.argv
  .slice(2,),): number {
  /**
   Value used by this step.
   */
  const parsed = parseCli(args,);
  if ('error' in parsed) {
    console.error(parsed.error,);
    return 2;
  }
  if (parsed.write) {
    /**
     Value used by this step.
     */
    const wrote = writeSandboxDeps(parsed.rootDir,);
    console.log(wrote
      ? 'wrote sandbox-deps.json'
      : 'no pnpm-lock.yaml: sandbox-deps.json was not written',);
    return 0;
  }
  /**
   Value used by this step.
   */
  const result = checkSandboxDeps({ rootDir: parsed.rootDir, },);
  if (result.checked === 0) {
    console.log('no pnpm-lock.yaml: nothing to check',);
    return 0;
  }
  if (result.differences
    .length
    > 0) {
    console.error('sandbox-deps.json differs from the manifest built from pnpm-lock.yaml:',);
    for (const difference of result.differences) {
      console.error(difference,);
    }
    console.error('run `pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps` to write it',);
    return 1;
  }
  console.log('sandbox-deps.json matches the manifest built from pnpm-lock.yaml',);
  return 0;
}

//endregion Command line

if (import.meta.main) {
  process.exitCode = runCli();
}
