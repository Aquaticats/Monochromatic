#!/usr/bin/env node

/**
 The step of the package tests check that gives the runner what this leg's packages need before their tests start: it
 installs their Ubuntu packages, lifts the restriction on user namespaces, fetches the history, links the job's Node
 into `/usr/bin`, enables linger and publishes the user manager's environment, and writes what the next steps install as
 its `tools`, `toolchain` and `rust` outputs: the tools, whether the locked Rust toolchain is needed, and its
 components.

 Reads the plan's `PACKAGES` list and the leg's `SHARD` as environment variables. Imports only `node:` modules and
 sibling files that do, because the job runs it with the runner's Node. Every program it starts changes the runner, so it
 is for a hosted runner, which is thrown away after the job.

 @example
 ```bash
 PACKAGES='package/pi-shared/subagent-driver' node package/monorepo-task/core-exec/src/ci-push-checks-package-tests-prepare-runner.ts
 ```
 */

import { readdir, readFile, } from 'node:fs/promises';
import { userInfo, } from 'node:os';

import { legNeedsOf, } from './ci-push-checks-package-tests-runner-needs.ts';
import { packageTestsShardFoldersOf, } from './ci-push-checks-package-tests-shards.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import { PACKAGE_TEST_RUNNER_NEEDS, } from './ci-push-checks-tested-package-runner-needs.data.ts';
import { publishUserManagerEnvironment, } from './ci-push-checks-user-manager.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 Runs one program as root, which a hosted runner's account may do without a password.

 @param args - the program and its arguments

 @example
 ```ts
 await asRoot(['apt-get', 'update']);
 ```
 */
async function asRoot(args: readonly string[],): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args,
    cwd: process.cwd(),
  },);
}

/**
 Fetches the whole history and makes a local `main` branch when the checkout has neither.

 @example
 ```ts
 await fetchHistory();
 ```
 */
async function fetchHistory(): Promise<void> {
  /**
   Whether the checkout holds only its newest commit.
   */
  const shallow = await runProgram({
    file: 'git',
    args: [
      'rev-parse',
      '--is-shallow-repository',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (shallow.stdout
    .trim()
    === 'true') await runProgramOrEnd({
      file: 'git',
      args: [
        'fetch',
        '--unshallow',
        '--no-tags',
        'origin',
      ],
      cwd: process.cwd(),
    },);
  /**
   Whether a local `main` branch exists, which a pull request's or a branch's checkout has not.
   */
  const main = await runProgram({
    file: 'git',
    args: [
      'rev-parse',
      '--verify',
      '--quiet',
      'refs/heads/main',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (main.status !== 0) await runProgramOrEnd({
    file: 'git',
    args: [
      'fetch',
      '--no-tags',
      'origin',
      'main:main',
    ],
    cwd: process.cwd(),
  },);
}

/**
 Gives the runner what this leg's packages need.

 @example
 ```ts
 await prepareRunner();
 ```
 */
async function prepareRunner(): Promise<void> {
  try {
    const entries = await readdir('/etc/apt/sources.list.d',);
    say(`DEBUG sources.list.d entries: ${entries.join(', ',)}`,);
    for (const entry of entries) {
      try {
        say(`DEBUG ${entry}:\n${await readFile(`/etc/apt/sources.list.d/${entry}`, 'utf8',)}`,);
      }
      catch (error) {
        say(`DEBUG ${entry} unreadable: ${String(error,)}`,);
      }
    }
    try {
      say(`DEBUG sources.list:\n${await readFile('/etc/apt/sources.list', 'utf8',)}`,);
    }
    catch (error) {
      say(`DEBUG sources.list unreadable: ${String(error,)}`,);
    }
  }
  catch (error) {
    say(`DEBUG listing failed: ${String(error,)}`,);
  }
  /**
   What this leg's packages need.
   */
  const needs = legNeedsOf({
    folders: packageTestsShardFoldersOf({
      packages: requiredEnvironment('PACKAGES',),
      shard: parsePackageShard({ text: process.env
        .SHARD
        ?? '', },),
    },),
    needs: PACKAGE_TEST_RUNNER_NEEDS,
  },);
  say(`This leg needs: ${JSON.stringify(needs,)}`,);
  if (needs.aptPackages
    .length
    > 0) {
    await asRoot([
      'apt-get',
      'update',
    ],);
    await asRoot([
      'apt-get',
      'install',
      '--yes',
      '--no-install-recommends',
      ...needs.aptPackages,
    ],);
  }
  if (needs.userNamespaces) await asRoot([
    'sysctl',
    '--write',
    'kernel.apparmor_restrict_unprivileged_userns=0',
  ],);
  if (needs.history) await fetchHistory();
  // The job's Node sits in the runner's tool cache, which a program started with a short `PATH` does not search.
  if (needs.systemNode) await asRoot([
    'ln',
    '--symbolic',
    '--force',
    process.execPath,
    '/usr/bin/node',
  ],);
  if (needs.userManager) {
    await asRoot([
      'loginctl',
      'enable-linger',
      userInfo()
        .username,
    ],);
    await publishUserManagerEnvironment();
  }
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `tools=${needs.tools
      .join(' ',)}\ntoolchain=${needs.rustToolchain ? 'yes' : ''}\nrust=${needs.rustComponents
        .join(' ',)}\n`,
  },);
}

await runStep(prepareRunner,);
