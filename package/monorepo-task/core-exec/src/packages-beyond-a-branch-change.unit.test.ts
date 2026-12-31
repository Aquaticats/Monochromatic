/**
 The line that names the other packages a branch's changes reach, on the two cases of 2026-12-31, with nothing printed
 when no other package is reached and each package only under the checks that take it.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { chmod, mkdir, mkdtemp, rm, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { otherPackagesReachedLineOf, } from '../dist/final/node/land-a-branch-testing.mjs';

//region Fixtures

/**
 The chromapm verb grammar file whose change the quicker-exempt crate's test reads.
 */
const VERB_GRAMMAR = 'package/chromapm/cli/src/toolchain/verb_grammar.rs';
/**
 The Git wrapper's add-suite tests whose change the ZFS crate's test reads.
 */
const ADD_SUITE_TESTS = 'package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs';
/**
 The branch whose changes the line names.
 */
const BRANCH = 'feature';

/**
 One fixture repository.
 */
type Fixture = {
  readonly folder: string;
  readonly checkout: string;
  readonly environment: NodeJS.ProcessEnv;
};

/**
 Runs one Git command in a fixture.

 @param fixture - the fixture repository

 @param args - the Git arguments after the program name

 @returns what Git answered
 */
async function gitIn({
  fixture,
  args,
}: {
  readonly fixture: Fixture;
  readonly args: readonly string[];
}): Promise<{ readonly status: number; readonly stdout: string; readonly stderr: string }> {
  const child = spawn('/usr/bin/git', [...args,], {
    cwd: fixture.checkout,
    stdio: ['ignore', 'pipe', 'pipe',],
    windowsHide: true,
    env: fixture.environment,
  },);
  const [stdout, stderr,] = await Promise.all([text(child.stdout,), text(child.stderr,), once(child, 'close',),],);
  return { status: child.exitCode ?? 1, stdout, stderr, };
}

/**
 Writes files and commits them on one branch.

 @param fixture - the fixture repository

 @param parent - the parent commit, or an empty string for a root commit

 @param files - the files to write, by repository-relative path

 @param ref - the ref to point at the new commit

 @returns the new commit
 */
async function commitFiles({
  fixture,
  parent,
  files,
  ref,
}: {
  readonly fixture: Fixture;
  readonly parent: string;
  readonly files: Readonly<Record<string, string>>;
  readonly ref: string;
}): Promise<string> {
  await gitIn({ fixture, args: parent === '' ? ['read-tree', '--empty',] : ['read-tree', parent,], },);
  const entries = Object.entries(files,);
  await Promise.all(entries.map(async function writeEntry([path, content,],) {
    await mkdir(join(fixture.checkout, path, '..',), { recursive: true, },);
    await writeFile(join(fixture.checkout, path,), content, 'utf8',);
  },),);
  if (entries.length > 0) {
    await gitIn({ fixture, args: ['add', '--', ...entries.map(function pathOf([path,],) {
      return path;
    },),], },);
  }
  const tree = (await gitIn({ fixture, args: ['write-tree',], })).stdout.trim();
  const commit = (await gitIn({
    fixture,
    args: [
      'commit-tree',
      tree,
      ...(parent === '' ? [] : ['-p', parent,]),
      '-m',
      'fixture',
    ],
  },)).stdout.trim();
  await gitIn({ fixture, args: ['update-ref', ref, commit,], },);
  return commit;
}

/**
 Creates a fixture repository whose `origin/main` is the base commit, and a branch commit that changes one file.

 @param baseFiles - the files in the base commit

 @param branchFile - the one file the branch changes

 @returns the fixture and the branch commit
 */
async function branchFixture({
  baseFiles,
  branchFile,
}: {
  readonly baseFiles: Readonly<Record<string, string>>;
  readonly branchFile: string;
}): Promise<Fixture & { readonly branch: string } & AsyncDisposable> {
  const folder = await mkdtemp(join(scratchRoot(), 'packages-beyond-',),);
  await chmod(folder, 0o700,);
  const checkout = join(folder, 'checkout',);
  await mkdir(checkout,);
  await mkdir(join(folder, 'home',),);
  await mkdir(join(folder, 'runtime',),);
  const environment = {
    ...fixtureGitEnvironment({ runtimeDirectory: join(folder, 'runtime',), },),
    HOME: join(folder, 'home',),
    GIT_AUTHOR_NAME: 'Fixture',
    GIT_AUTHOR_EMAIL: 'fixture@example.invalid',
    GIT_COMMITTER_NAME: 'Fixture',
    GIT_COMMITTER_EMAIL: 'fixture@example.invalid',
  };
  const fixture: Fixture = { folder, checkout, environment, };
  await gitIn({ fixture, args: ['init', '--quiet', '--initial-branch=main', '.',], },);
  const base = await commitFiles({
    fixture,
    parent: '',
    files: { 'doc/base.md': '# base\n', ...baseFiles, },
    ref: 'refs/heads/main',
  },);
  await gitIn({ fixture, args: ['update-ref', 'refs/remotes/origin/main', base,], },);
  const branch = await commitFiles({
    fixture,
    parent: base,
    files: { [branchFile]: 'changed\n', },
    ref: `refs/heads/${BRANCH}`,
  },);
  await gitIn({ fixture, args: ['symbolic-ref', 'HEAD', `refs/heads/${BRANCH}`,], },);
  return {
    ...fixture,
    branch,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The declaration of the quicker-exempt crate whose test reads the chromapm verb grammar.
 */
const QUICKER_EXEMPT_FILES = {
  'package/wg/cli-quicker-exempt/Cargo.toml': '[package]\nname = "wg-crate"\n',
  'package/wg/cli-quicker-exempt/BUILD': [
    'adhoc_tool(',
    '    name="test",',
    '    runnable="//:cargo",',
    '    args=["nextest", "run"],',
    `    workspace_invalidation_sources=["../../chromapm/cli/src/toolchain/verb_grammar.rs"],`,
    ')',
    '',
  ].join('\n',),
};

/**
 The declaration of the ZFS crate whose test reads the Git wrapper's add-suite tests through a step.
 */
const ZFS_FILES = {
  'package/zfs/request-to-openzfs-kernel-device/Cargo.toml': '[package]\nname = "zfs-crate"\n',
  'package/zfs/request-to-openzfs-kernel-device/BUILD': [
    'adhoc_tool(',
    '    name="_step",',
    '    runnable="//:node",',
    '    args=["-e", ""],',
    '    workspace_invalidation_sources=["../../git-policy/cli/src/**"],',
    ')',
    'adhoc_tool(',
    '    name="test",',
    '    runnable="//:node",',
    '    args=["-e", ""],',
    '    execution_dependencies=[":_step"],',
    ')',
    '',
  ].join('\n',),
};

/**
 The TypeScript package whose tests read the chromapm verb grammar.
 */
const TS_PACKAGE_FILES = {
  'package/ts/core/package.json': '{}\n',
  'package/ts/core/BUILD': [
    'adhoc_tool(',
    '    name="test.unit",',
    '    runnable="//:node",',
    '    args=["-e", ""],',
    `    workspace_invalidation_sources=["../../chromapm/cli/src/toolchain/verb_grammar.rs"],`,
    ')',
    '',
  ].join('\n',),
};

/**
 The crate that reads nothing outside its own folder.
 */
const ONLY_FILES = {
  'package/only/core/Cargo.toml': '[package]\nname = "only-crate"\n',
  'package/only/core/BUILD': [
    'adhoc_tool(',
    '    name="test",',
    '    runnable="//:cargo",',
    '    args=["nextest", "run"],',
    ')',
    '',
  ].join('\n',),
};

//endregion Fixtures

await describe({
  name: '',
  children: [
    it({
      name: 'names the quicker-exempt crate on a verb grammar change, as the first case of 2026-12-31 did',
      fn: async () => {
        await using fixture = await branchFixture({
          baseFiles: QUICKER_EXEMPT_FILES,
          branchFile: VERB_GRAMMAR,
        },);
        expect(await otherPackagesReachedLineOf({
          worktree: fixture.checkout,
          branch: BRANCH,
          environment: fixture.environment,
        },),).toBe(
          'other packages reached: package/wg/cli-quicker-exempt (rust-tests); '
            + `gh workflow run push-checks.yml --ref ${BRANCH} --field checks='rust-tests' --field packages='package/wg/cli-quicker-exempt'`,
        );
      },
    },),
    it({
      name: 'names the ZFS crate on an add-suite test change, as the second case of 2026-12-31 did',
      fn: async () => {
        await using fixture = await branchFixture({
          baseFiles: ZFS_FILES,
          branchFile: ADD_SUITE_TESTS,
        },);
        expect(await otherPackagesReachedLineOf({
          worktree: fixture.checkout,
          branch: BRANCH,
          environment: fixture.environment,
        },),).toBe(
          'other packages reached: package/zfs/request-to-openzfs-kernel-device (rust-tests); '
            + `gh workflow run push-checks.yml --ref ${BRANCH} --field checks='rust-tests' --field packages='package/zfs/request-to-openzfs-kernel-device'`,
        );
      },
    },),
    it({
      name: 'prints nothing when no package beyond the changed ones is reached',
      fn: async () => {
        await using fixture = await branchFixture({
          baseFiles: ONLY_FILES,
          branchFile: 'package/only/core/src/lib.rs',
        },);
        expect(await otherPackagesReachedLineOf({
          worktree: fixture.checkout,
          branch: BRANCH,
          environment: fixture.environment,
        },),).toBe('',);
      },
    },),
    it({
      name: 'prints nothing when a shared configuration change selects every package the check can test',
      fn: async () => {
        await using fixture = await branchFixture({
          baseFiles: { ...QUICKER_EXEMPT_FILES, ...TS_PACKAGE_FILES, 'pants.toml': '[GLOBAL]\npants_version = "0"\n', },
          branchFile: 'pants.toml',
        },);
        expect(await otherPackagesReachedLineOf({
          worktree: fixture.checkout,
          branch: BRANCH,
          environment: fixture.environment,
        },),).toBe('',);
      },
    },),
    it({
      name: 'groups each package under only the checks that take it',
      fn: async () => {
        await using fixture = await branchFixture({
          baseFiles: { ...QUICKER_EXEMPT_FILES, ...TS_PACKAGE_FILES, },
          branchFile: VERB_GRAMMAR,
        },);
        expect(await otherPackagesReachedLineOf({
          worktree: fixture.checkout,
          branch: BRANCH,
          environment: fixture.environment,
        },),).toBe(
          'other packages reached: package/ts/core (package-tests), package/wg/cli-quicker-exempt (rust-tests); '
            + `gh workflow run push-checks.yml --ref ${BRANCH} --field checks='package-tests' --field packages='package/ts/core'; `
            + `gh workflow run push-checks.yml --ref ${BRANCH} --field checks='rust-tests' --field packages='package/wg/cli-quicker-exempt'`,
        );
      },
    },),
  ],
},);
