/**
 The quick check that asks the Cargo lock files depending on a changed crate whether they are current, driven over a
 Git fixture of three made-up path-dependent crates and a stand-in `cargo` program, so no test runs real cargo.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import {
  QUICK_CHECKS,
  selectQuickChecks,
  type Change,
} from '../dist/final/node/quick-checks-testing.mjs';

//region Constants

/**
 The new check's name in the quick-checks table.
 */
const CHECK_NAME = 'the Cargo lock files depending on a changed crate are current';

/**
 The program the table row runs.
 */
const CHECK_SCRIPT = 'package/monorepo-task/core-exec/src/quick-checks-cargo-locks-current.ts';

/**
 The exit status a program ends with when it succeeds.
 */
const SUCCESS_STATUS = 0;

/**
 The exit status of a check that found a lock file not current or not checkable.
 */
const FAILURE_STATUS = 1;

/**
 The exit status cargo gives when `--locked` refuses to update a lock file or a crate is absent.
 */
const CARGO_FAILURE_STATUS = 101;

/**
 The base commit identifier the table-selection stand-in uses, which names no real object.
 */
const BASE = '1111111111111111111111111111111111111111';

/**
 The three made-up crates: the changed library, one crate depending on it, and one crate depending on that one.
 */
const CRATE_A = 'package/a/core';
const CRATE_B = 'package/b/core';
const CRATE_C = 'package/c/app';

/**
 The manifests the check leaves out, changed beside the three crates.
 */
const EXCLUDED_MANIFESTS: readonly string[] = [
  'doc/example/Cargo.toml',
  'package-paused/example/Cargo.toml',
  'package-deprecated/example/Cargo.toml',
  `${CRATE_A}/fixtures/example/Cargo.toml`,
];

/**
 Cargo's refusal text for a stale lock file, copied from
 `package/linter/monochromatic-lint/doc/cargo-offline-failure-answers-2026-11-28/stale-lock-file.stderr`.
 */
const STALE_LOCK_STDERR = 'error: cannot update the lock file ~/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-stale/Cargo.lock because --locked was passed to prevent this\nhelp: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.\n';

/**
 Cargo's refusal text for a crate missing from the offline cache, copied from
 `package/linter/monochromatic-lint/doc/cargo-offline-failure-answers-2026-11-28/no-matching-package.stderr`.
 */
const COLD_CACHE_STDERR = 'error: no matching package named `libc` found\nlocation searched: crates.io index\nrequired by package `app-reg v0.1.0 (~/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-reg)`\n';

/**
 The line the check prints once to say how every stale lock file is mended.
 */
const REMEDY_SENTENCE = 'To bring them up to date, run `cargo metadata` without `--locked` and without `--offline` in each folder named above.';

/**
 The stand-in `cargo` program: it records each call and answers from the listed manifest paths.
 */
const STAND_IN_CARGO = `${[
  '#!/bin/sh',
  String.raw`printf "%s|%s\n" "$PWD" "$*" >> "$STAND_IN_RECORD"`,
  'manifest=""',
  'previous=""',
  'for argument in "$@"; do',
  '  if [ "$previous" = "--manifest-path" ]; then manifest="$argument"; fi',
  '  previous="$argument"',
  'done',
  `case " \${STAND_IN_STALE_MANIFESTS:-} " in`,
  String.raw`  *" $manifest "*) printf "%s" "$STAND_IN_STALE_STDERR" >&2; exit "$STAND_IN_CARGO_FAILURE_STATUS" ;;`,
  'esac',
  `case " \${STAND_IN_COLD_MANIFESTS:-} " in`,
  String.raw`  *" $manifest "*) printf "%s" "$STAND_IN_COLD_STDERR" >&2; exit "$STAND_IN_CARGO_FAILURE_STATUS" ;;`,
  'esac',
  'exit 0',
].join('\n',)}\n`;

//endregion Constants

//region Fixtures

/**
 One change whose paths are the given ones.

 @param paths - repository-relative changed paths

 @returns the change the quick-checks selection reads

 @example
 ```ts
 changeOf(['package/a/core/Cargo.toml']);
 ```
 */
function changeOf(paths: readonly string[],): Change {
  return {
    base: BASE,
    head: '2222222222222222222222222222222222222222',
    paths,
    textsAt: async function noText(asked: readonly string[],) {
      return new Map(asked.map(function entryOf(path: string,): [string, readonly string[]] {
        return [path, ['', '',],];
      },),);
    },
  };
}

/**
 Writes one file below a fixture root, creating its folders first.

 @param root - fixture root

 @param path - repository-relative path to write

 @param text - file content
 */
async function writeFixtureFile({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(join(root, path, '..',), { recursive: true, },);
  await writeFile(join(root, path,), text,);
}

/**
 Runs one Git command in the fixture repository.

 @param options - the repository, its environment and the arguments after `git`

 @returns what Git wrote to standard output, trimmed
 */
function fixtureGit({
  repo,
  environment,
  args,
}: {
  readonly repo: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly args: readonly string[];
},): string {
  const result = spawnSync(standingGitProgram, args, {
    cwd: repo,
    env: environment,
    encoding: 'utf8',
  },);
  if (result.status !== 0) throw new Error(`git ${args.join(' ',)} failed: ${result.stderr}`,);
  return result.stdout.trim();
}

/**
 A fixture repository of three made-up path-dependent crates and some excluded manifests, committed at its base.

 @param folder - the fixture's own folder

 @returns the repository, its environment, the base commit and the stand-in record path
 */
async function fixtureOf(folder: string,): Promise<{
  readonly repo: string;
  readonly programs: string;
  readonly environment: NodeJS.ProcessEnv;
  readonly base: string;
  readonly record: string;
}> {
  const home = join(folder, 'home',);
  const runtime = join(folder, 'runtime',);
  const temporary = join(folder, 'tmp',);
  const programs = join(folder, 'programs',);
  const repo = join(folder, 'repo',);
  const record = join(folder, 'cargo-calls.txt',);
  await Promise.all([
    mkdir(home, { recursive: true, },),
    mkdir(runtime, { recursive: true, },),
    mkdir(temporary, { recursive: true, },),
    mkdir(programs, { recursive: true, },),
    mkdir(repo, { recursive: true, },),
  ],);
  await writeFile(join(programs, 'cargo',), STAND_IN_CARGO,);
  await chmod(join(programs, 'cargo',), 0o755,);
  const environment: NodeJS.ProcessEnv = {
    ...environmentACheckChildIsGiven({ folder, home, runtime, temporary, },),
    ...fixtureGitEnvironment({
      runtimeDirectory: runtime,
      leadingSearchDirectories: [programs,],
    },),
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
    STAND_IN_RECORD: record,
    STAND_IN_CARGO_FAILURE_STATUS: String(CARGO_FAILURE_STATUS,),
    STAND_IN_STALE_STDERR: STALE_LOCK_STDERR,
    STAND_IN_COLD_STDERR: COLD_CACHE_STDERR,
  };
  await writeFixtureFile({
    root: repo,
    path: `${CRATE_A}/Cargo.toml`,
    text: '[package]\nname = "made-up-a"\nversion = "0.1.0"\nedition = "2024"\n\n[workspace]\n',
  },);
  await writeFixtureFile({
    root: repo,
    path: `${CRATE_A}/Cargo.lock`,
    text: 'version = 4\n',
  },);
  await writeFixtureFile({
    root: repo,
    path: `${CRATE_B}/Cargo.toml`,
    text: '[package]\nname = "made-up-b"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nmade-up-a = { path = "../../a/core" }\n\n[workspace]\n',
  },);
  await writeFixtureFile({
    root: repo,
    path: `${CRATE_B}/Cargo.lock`,
    text: 'version = 4\n',
  },);
  await writeFixtureFile({
    root: repo,
    path: `${CRATE_C}/Cargo.toml`,
    text: '[package]\nname = "made-up-c"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nmade-up-b = { path = "../../b/core" }\n\n[workspace]\n',
  },);
  await writeFixtureFile({
    root: repo,
    path: `${CRATE_C}/Cargo.lock`,
    text: 'version = 4\n',
  },);
  await Promise.all(EXCLUDED_MANIFESTS.map(async function writes(excluded,) {
    await writeFixtureFile({
      root: repo,
      path: excluded,
      text: '[package]\nname = "excluded"\nversion = "0.1.0"\nedition = "2024"\n\n[workspace]\n',
    },);
    await writeFixtureFile({
      root: repo,
      path: excluded.replace('Cargo.toml', 'Cargo.lock',),
      text: 'version = 4\n',
    },);
  },),);
  fixtureGit({ repo, environment, args: ['init', '--quiet', '--initial-branch=main', '.'], },);
  fixtureGit({ repo, environment, args: ['add', '--all',], },);
  fixtureGit({ repo, environment, args: ['commit', '--quiet', '--message', 'base',], },);
  const base = fixtureGit({ repo, environment, args: ['rev-parse', 'HEAD',], },);
  await writeFixtureFile({
    root: repo,
    path: `${CRATE_A}/Cargo.toml`,
    text: '[package]\nname = "made-up-a"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nadded = "1"\n\n[workspace]\n',
  },);
  await Promise.all(EXCLUDED_MANIFESTS.map(async function writes(excluded,) {
    await writeFixtureFile({
      root: repo,
      path: excluded,
      text: '[package]\nname = "excluded"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nadded = "1"\n\n[workspace]\n',
    },);
  },),);
  fixtureGit({ repo, environment, args: ['add', '--all',], },);
  fixtureGit({ repo, environment, args: ['commit', '--quiet', '--message', 'changed',], },);
  return {
    repo,
    programs,
    environment,
    base,
    record,
  };
}

/**
 Runs the quick-check program from source in one fixture repository.

 @param options - the fixture and the manifest paths the stand-in cargo refuses
 */
async function runCheckOf({
  fixture,
  staleManifests = [],
  coldManifests = [],
}: {
  readonly fixture: Awaited<ReturnType<typeof fixtureOf>>;
  readonly staleManifests?: readonly string[];
  readonly coldManifests?: readonly string[];
},): Promise<{
  readonly status: number;
  readonly output: string;
  readonly calls: readonly string[];
}> {
  try {
    const result = await spawn(
      process.execPath,
      [join(import.meta.dirname, 'quick-checks-cargo-locks-current.ts',),],
      {
        cwd: fixture.repo,
        env: {
          ...fixture.environment,
          PATH: `${fixture.programs}:${fixture.environment.PATH ?? ''}`,
          SINCE: fixture.base,
          STAND_IN_STALE_MANIFESTS: staleManifests.join(' ',),
          STAND_IN_COLD_MANIFESTS: coldManifests.join(' ',),
        },
      },
    );
    return {
      status: SUCCESS_STATUS,
      output: `${result.stdout}${result.stderr}`,
      calls: await readCallsOf(fixture.record,),
    };
  }
  catch (error) {
    if (!(error instanceof SubprocessError)) throw error;
    return {
      status: error.exitCode ?? (-1),
      output: `${error.stdout}${error.stderr}`,
      calls: await readCallsOf(fixture.record,),
    };
  }
}

/**
 The calls the stand-in cargo recorded, or no calls when it never started.

 @param record - the file the stand-in writes
 */
async function readCallsOf(record: string,): Promise<readonly string[]> {
  try {
    return (await readFile(record, 'utf8',))
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line !== '';
      },);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    return [];
  }
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the quick-checks table',
      children: [
        it({
          name: 'chooses the Cargo lock check for a changed Cargo.toml or Cargo.lock and no other file',
          fn: async () => {
            /**
             Whether the check runs for one changed path.
             */
            async function selected(path: string,): Promise<boolean> {
              const chosen = await selectQuickChecks({
                checks: QUICK_CHECKS,
                change: changeOf([path,],),
              },);
              return chosen.some(function isTheCheck(check,) {
                return check.name === CHECK_NAME;
              },);
            }
            expect(await selected(`${CRATE_A}/Cargo.toml`,),).toBe(true,);
            expect(await selected(`${CRATE_A}/Cargo.lock`,),).toBe(true,);
            expect(await selected(`${CRATE_A}/src/lib.rs`,),).toBe(false,);
            const check = QUICK_CHECKS.find(function isTheCheck(candidate,) {
              return candidate.name === CHECK_NAME;
            },);
            expect(check?.runs,).toContainEqual(['node', CHECK_SCRIPT,],);
          },
        },),
      ],
    },),
    describe({
      name: 'quick-checks-cargo-locks-current',
      children: [
        it({
          name: 'asks the three depending crate locks and fails naming each stale one with one remedy command',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cargo-locks-stale-',),);
            /**
             The fixture repository and stand-in environment.
             */
            const setup = await fixtureOf(fixture.path,);
            const run = await runCheckOf({
              fixture: setup,
              staleManifests: [`${CRATE_B}/Cargo.toml`, `${CRATE_C}/Cargo.toml`,],
            },);
            expect(run.status,).toBe(FAILURE_STATUS,);
            expect(run.output,).toContain(`${CRATE_B}/Cargo.lock is stale`,);
            expect(run.output,).toContain(`${CRATE_C}/Cargo.lock is stale`,);
            expect(run.output,).not.toContain(`${CRATE_A}/Cargo.lock is stale`,);
            expect(run.output,).toContain(REMEDY_SENTENCE,);
            expect(run.output.split(REMEDY_SENTENCE,),).toHaveLength(2,);
            expect(run.output,).not.toContain('doc/example/Cargo.lock',);
            expect(run.output,).not.toContain('package-paused/example/Cargo.lock',);
            expect(run.output,).not.toContain('fixtures/example/Cargo.lock',);
            const argumentLines = run.calls
              .map(function argsOfCall(line: string,): string {
                return line.slice(line.indexOf('|',) + 1,);
              },)
              .toSorted();
            expect(argumentLines,).toEqual([
              `metadata --manifest-path ${CRATE_A}/Cargo.toml --locked --offline --format-version 1`,
              `metadata --manifest-path ${CRATE_B}/Cargo.toml --locked --offline --format-version 1`,
              `metadata --manifest-path ${CRATE_C}/Cargo.toml --locked --offline --format-version 1`,
            ],);
          },
        },),
        it({
          name: 'reports a crate missing from the offline cache in other words and never as stale',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cargo-locks-cold-',),);
            /**
             The fixture repository and stand-in environment.
             */
            const setup = await fixtureOf(fixture.path,);
            const run = await runCheckOf({
              fixture: setup,
              coldManifests: [`${CRATE_A}/Cargo.toml`,],
            },);
            expect(run.status,).toBe(FAILURE_STATUS,);
            expect(run.output,).toContain(`${CRATE_A}/Cargo.lock could not be checked: a crate is missing from the offline cache`,);
            expect(run.output,).not.toContain('stale',);
            expect(run.output,).not.toContain(REMEDY_SENTENCE,);
          },
        },),
      ],
    },),
  ],
},);
