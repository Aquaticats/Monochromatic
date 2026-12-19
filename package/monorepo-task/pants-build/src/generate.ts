#!/usr/bin/env node

/**
 Writes and checks the repository's Pants BUILD files from its mise task files.

 The `mise.toml` corpus stays the source of truth. Every package target is an
 `adhoc_tool` with a timeout, the root `.gitignore` as an execution dependency,
 and a Pants dependency edge for every `depends`. Tasks that write into the
 checkout run in the workspace environment with session scope; other tasks run
 in the local sandbox. A task that cannot be expressed is named with a sentence
 saying why, in its BUILD file and whenever the generator runs.

 Usage:
   node package/monorepo-task/pants-build/src/generate.ts --write --all
   node package/monorepo-task/pants-build/src/generate.ts --write --root-only
   node package/monorepo-task/pants-build/src/generate.ts --write --root-build-only
   node package/monorepo-task/pants-build/src/generate.ts --check --all
   node package/monorepo-task/pants-build/src/generate.ts --report
   node package/monorepo-task/pants-build/src/generate.ts compare --package package/logger/core
   node package/monorepo-task/pants-build/src/generate.ts compare --root-tasks
 */


import {
  runCli,
} from './cli.ts';
import {
  runCompareCli,
} from './compare.ts';

if (import.meta.main) {
  /**
   Command-line words after the executable.
   */
  const args = process.argv
    .slice(2,);
  process.exitCode = args[0] === 'compare'
    ? await runCompareCli(args.slice(1,),)
    : runCli();
}
