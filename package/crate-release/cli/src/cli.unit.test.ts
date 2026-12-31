import { spawnSync } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  cargoProgram,
  commitType,
  failureExitCode,
  gitProgram,
  releaseCommitOutput,
  releaseGenerationFile,
  releaseWorkflow,
  staleHeadMessage,
  systemdRunProgram,
  usageExitCode,
} from './constants.ts';
import {
  loadCrateRegistry,
  registryCrateNames,
} from './crate-registry.ts';
import { readGeneration } from './release-guard.ts';
import ghAnswers from './fixture/gh-answers-about-release-branches.json' with { type: 'json' };
import {
  recordedCargoPublishRunPassed,
  recordedReleaseRunFailed,
  recordedReleaseRunPassed,
  restJobsOf,
  restRunOf,
} from './fixture/recorded-run-answers.ts';
import { indexLine } from './fixture/crates-io-index-stand-in.ts';
import { requestFileName } from './push-run.ts';
import { readRepositoryReleaseFiles } from './repository-release-files.ts';
import {
  createStubFixture,
  type StubFixture,
} from './stub-tools-fixture.ts';
import { buildYankArguments } from './yank-one-version.ts';

/**
 Path of the release executable.
 */
const releaseBin = resolve(import.meta.dirname, '..', 'bin', 'release.ts');

/**
 Path of the wait executable.
 */
const waitBin = resolve(import.meta.dirname, '..', 'bin', 'wait-publish.ts');

/**
 Path of the dispatch executable.
 */
const dispatchBin = resolve(import.meta.dirname, '..', 'bin', 'dispatch-release.ts');

/**
 Path of the await executable.
 */
const awaitBin = resolve(import.meta.dirname, '..', 'bin', 'await-release.ts');

/**
 Path of the push executable.
 */
const pushBin = resolve(import.meta.dirname, '..', 'bin', 'push-release.ts');

/**
 Path of the program that starts the publish workflow for a release branch.
 */
const startCargoPublishBin = resolve(import.meta.dirname, '..', 'bin', 'start-cargo-publish.ts');

/**
 The package's own registry, which the executables read whatever `--root` names.
 */
const packageRegistry = await loadCrateRegistry({
  packageDirectory: resolve(import.meta.dirname, '..'),
  readText: async function readText(path) {
    return readFile(path, 'utf8');
  },
});

/**
 Crate names as the unknown-crate message lists them, so adding a crate to the registry changes no test.
 */
const listedCrateNames = registryCrateNames(packageRegistry)
  .join(', ');

/**
 The `forbidden-strings` entry of the registry, whose computed files the registry-based tests derive their calls from.
 */
const scannerEntry = packageRegistry.get('forbidden-strings');
if (scannerEntry === undefined)
  throw new Error('the registry has no forbidden-strings entry');

/**
 The repository snapshot of the package's checkout.
 */
const packageFiles = await readRepositoryReleaseFiles({
  root: resolve(import.meta.dirname, '..', '..', '..', '..'),
});

/**
 Lock directories of the `forbidden-strings` crate, as a constant that stays typed inside functions.
 */
const scannerLockDirectories: readonly string[] = packageFiles.filesOf({
  crateName: 'forbidden-strings',
  crateDirectory: scannerEntry.crateDirectory,
}).lockDirectories;

/**
 Note that holds every character a shell treats as syntax.
 */
const hostileNote = `it's "done"; $HOME \`id\` $(id) && touch pwned`;

/**
 Write the fixture repository of a crate at 0.4.9 with a fuzz crate that pins it exactly.

 @param fixture - fixture to fill
 */
async function writeRepository(fixture: StubFixture): Promise<void> {
  await fixture.write({
    path: 'package/demo/cli/Cargo.toml',
    text: '[package]\nname = "demo-cli"\nversion = "0.4.9"\n',
  });
  await fixture.write({
    path: 'package/demo/cli.fuzz/Cargo.toml',
    text: '[package]\nname = "fuzz"\nversion = "0.0.0"\n\n[dependencies]\n'
      + 'demo-cli = { path = "../cli", version = "=0.4.9" }\n',
  });
}

/**
 Write the fixture repository of the `forbidden-strings` registry entry at 0.6.0: the scanner, the wrapper that pins it,
 and the fuzz and benchmark crates that pin it too.

 @param fixture - fixture to fill
 */
async function writeRegistryRepository(fixture: StubFixture): Promise<void> {
  // A checkout of this repository holds the generation of its release steps, which a dispatch reads.
  await fixture.write({
    path: releaseGenerationFile,
    text: await readFile(resolve(import.meta.dirname, '..', 'release-machinery-generation.json'), 'utf8'),
  });
  await fixture.write({
    path: 'package/forbidden-strings/cli/Cargo.toml',
    text: '[package]\nname = "forbidden-strings"\nversion = "0.6.0"\n',
  });
  // Each lock directory must exist, because the lock step starts cargo inside it, and its lockfile must reach the crate
  // as a path dependency, because the release finds lock directories by scanning them.
  await Promise.all(scannerLockDirectories.map(async function writeLockDirectory(directory) {
    await fixture.write({
      path: `${directory}/Cargo.toml`,
      text: '[package]\nname = "fuzz"\nversion = "0.0.0"\n',
    });
    await fixture.write({
      path: `${directory}/Cargo.lock`,
      text: '[[package]]\nname = "forbidden-strings"\nversion = "0.6.0"\n',
    });
  }));
  await Promise.all([
    'package/git-policy/cli/Cargo.toml',
    'package/forbidden-strings/cli.fuzz/Cargo.toml',
    'package/forbidden-strings/core.bench/Cargo.toml',
  ].map(async function writePin(path) {
    await fixture.write({
      path,
      text: '[package]\nname = "pinning"\nversion = "0.0.0"\n\n[dependencies]\n'
        + 'forbidden-strings = { path = "../cli", version = "=0.6.0" }\n',
    });
  }));
}

/**
 The commit the push fixture checked out, which its release branch points to.
 */
const pushBase = 'a'.repeat(40);

/**
 The release branch of the push fixture.
 */
const pushBranch = 'release/forbidden-strings-0.4.10';

/**
 The subject of the push fixture's release commit.
 */
const pushHeadline = `chore(forbidden-strings/cli): release 0.4.10: ${hostileNote}`;

/**
 The files the push fixture's release commit changes.
 */
const pushPaths: readonly string[] = [
  'package/forbidden-strings/cli/Cargo.toml',
  'package/forbidden-strings/cli/Cargo.lock',
];

/**
 The answer of the commit mutation when the commit was created.
 */
const pushCreatedAnswer = '{"data":{"createCommitOnBranch":{"commit":{"oid":"cccc","url":"https://github.com/o/r/commit/cccc"}}}}';

/**
 The answer of the commit mutation when the branch is no longer where the commit expected it, in the words of
 `fixture/gh-answers-about-release-branches.json`'s `staleHead`.
 */
const pushStaleAnswer = JSON.stringify({ errors: [{ message: `${staleHeadMessage} "${pushBase}" but it did not.` }] });

/**
 Fill the fixture of a push: the files of the release commit and what git says about it.

 @param fixture - fixture to fill
 */
async function writePushFixture(fixture: StubFixture): Promise<void> {
  await Promise.all(pushPaths.map(async function writePath(path) {
    await fixture.write({ path, text: `contents of ${path}\n` });
  }));
  await fixture.script({ key: 'git.rev-list', stdout: `${'b'.repeat(40)} ${pushBase}\n` });
  await fixture.script({ key: 'git.log', stdout: `${pushHeadline}\n` });
  await fixture.script({ key: 'git.diff-tree', stdout: `${pushPaths.join('\0')}\0` });
}

/**
 Run the push executable against the fixture with the stubs first on the search path.

 @param fixture - fixture to run in
 @param extra - arguments after the fixed options
 @param branch - branch pushed to
 @returns the finished child
 */
function runPush({
  fixture,
  extra,
  branch = pushBranch,
}: {
  readonly fixture: StubFixture;
  readonly extra: readonly string[];
  readonly branch?: string;
}) {
  return spawnSync('node', [
    pushBin,
    '--root',
    fixture.directory,
    '--repo',
    'o/r',
    '--branch',
    branch,
    '--scratch-dir',
    `${fixture.directory}/scratch`,
    ...extra,
  ], { env: fixture.environment(), encoding: 'utf8' });
}

/**
 Run the release executable against the fixture with the stubs first on the search path.

 @param fixture - fixture to run in
 @param extra - arguments after the fixed options
 @returns the finished child
 */
function runRelease({
  fixture,
  extra,
}: {
  readonly fixture: StubFixture;
  readonly extra: readonly string[];
}) {
  return spawnSync('node', [
    releaseBin,
    '--root',
    fixture.directory,
    '--crate-name',
    'demo-cli',
    '--crate-dir',
    'package/demo/cli',
    '--scope',
    'demo/cli',
    '--pin-file',
    'package/demo/cli.fuzz/Cargo.toml',
    '--check-bin',
    'demo-bin',
    '--lock-dir',
    'package/demo/cli.fuzz',
    '--unit-name',
    'demo-publish-dry',
    ...extra,
  ], { env: fixture.environment(), encoding: 'utf8' });
}

/**
 Run the wait executable against the fixture with the stubs first on the search path.

 @param fixture - fixture to run in
 @param extra - arguments after the fixed options
 @returns the finished child
 */
function runWait({
  fixture,
  extra,
}: {
  readonly fixture: StubFixture;
  readonly extra: readonly string[];
}) {
  return spawnSync('node', [
    waitBin,
    '--root',
    fixture.directory,
    '--crate-name',
    'demo-cli',
    '--attempts',
    '2',
    '--poll-interval',
    '1',
    ...extra,
  ], { env: fixture.environment(), encoding: 'utf8' });
}

/**
 A body as `gh api --include` prints it for a success.

 @param body - the body
 @returns the status line, the empty line that ends the headers, and the body
 */
function printedByGh(body: string): string {
  return `HTTP/2.0 200 OK\n\n${body}`;
}

/**
 Start of the key of a stubbed request about the workflow runs of the repository of the working directory.
 */
const actionsStubKey = 'gh.api-repos_{owner}_{repo}_actions_';

/**
 Make the stubbed `gh` answer the requests about one run with a recorded answer.

 @param fixture - the stub fixture
 @param runId - run the answers are about
 @param recorded - a recorded answer of `gh run view`
 */
async function scriptRun({
  fixture,
  runId,
  recorded,
}: {
  readonly fixture: StubFixture;
  readonly runId: string;
  readonly recorded: unknown;
}): Promise<void> {
  /**
   The jobs of the recorded run.
   */
  const jobs = restJobsOf(recorded);
  await fixture.script({
    key: `${actionsStubKey}runs_${runId}`,
    stdout: printedByGh(restRunOf(recorded)),
  });
  await fixture.script({
    key: `${actionsStubKey}runs_${runId}_jobs?per_page=100&page=1`,
    stdout: printedByGh(JSON.stringify({
      total_count: jobs.length,
      jobs,
    })),
  });
}

/**
 Make the stubbed `gh` answer a listing of the publish workflow's runs.

 @param fixture - the stub fixture
 @param query - the query of the listing
 @param runs - the listed runs, each with the fields the program reads
 */
async function scriptListing({
  fixture,
  query,
  runs,
}: {
  readonly fixture: StubFixture;
  readonly query: string;
  readonly runs: readonly Readonly<Record<string, unknown>>[];
}): Promise<void> {
  await fixture.script({
    key: `${actionsStubKey}workflows_cargo-publish.yml_runs?${query}`,
    stdout: printedByGh(JSON.stringify({ workflow_runs: runs })),
  });
}

/**
 Endpoint that the await command reads the manifest of the fixture crate at one commit from.

 @param sha - commit hash
 @returns the endpoint, as the command passes it to `gh api`
 */
function manifestEndpoint(sha: string): string {
  return `repos/{owner}/{repo}/contents/package/forbidden-strings/cli/Cargo.toml?ref=${sha}`;
}

/**
 Key under which the stubbed `gh` answers the manifest read of one commit: its command, then the endpoint with each
 slash written as an underscore.

 @param sha - commit hash
 @returns the stub key
 */
function manifestStubKey(sha: string): string {
  return `gh.api-${manifestEndpoint(sha).replaceAll('/', '_')}`;
}

/**
 Key under which the stubbed `gh` answers the release assets read of one tag.

 @param tag - release tag
 @returns the stub key
 */
function releaseStubKey(tag: string): string {
  return `gh.api-repos_{owner}_{repo}_releases_tags_${tag}`;
}

/**
 Default branch the stubbed origin names in the dispatch executable tests.
 */
const stubbedDefaultBranch = 'trunk';

/**
 Make the stubbed `git` answer as a checkout whose default branch origin holds completely.

 @param fixture - the stub fixture
 */
async function scriptOriginHoldsDefaultBranch(fixture: StubFixture): Promise<void> {
  await fixture.script({
    key: 'git.ls-remote',
    stdout: `ref: refs/heads/${stubbedDefaultBranch}\tHEAD\n0123456789abcdef0123456789abcdef01234567\tHEAD\n`,
  });
}

/**
 A made-up commit the stub git answers for every revision, which is then both the head of the branch and the commit
 released.
 */
const releasedCommit = 'd'.repeat(40);

/**
 The generation file of this checkout, as the executables' fixtures hold it.
 */
const packageGeneration = await readFile(resolve(import.meta.dirname, '..', 'release-machinery-generation.json'), 'utf8');

/**
 Script what GitHub and crates.io answer about a release that can go ahead: the commit is the head of the branch and
 carries the release steps, the version is nowhere yet, and no branch of the crate exists.

 @param fixture - fixture to script

 @param version - version being released
 */
async function scriptReleasable({
  fixture,
  version,
}: {
  readonly fixture: StubFixture;
  readonly version: string;
}): Promise<void> {
  await scriptOriginHoldsDefaultBranch(fixture);
  await fixture.script({ key: 'git.rev-parse', stdout: `${releasedCommit}\n` });
  await fixture.script({ key: 'gh.repo-view', stdout: 'o/r\n' });
  await fixture.script({
    key: `gh.api-repos_o_r_compare_${releasedCommit}...${releasedCommit}`,
    stdout: JSON.stringify({ status: 'identical' }),
  });
  await fixture.script({
    key: `gh.api-repos_o_r_contents_package_crate-release_cli_release-machinery-generation.json?ref=${releasedCommit}`,
    stdout: packageGeneration,
  });
  await fixture.script({
    key: 'curl',
    stdout: JSON.stringify({ errors: [{ detail: 'no such version' }] }),
  });
  await fixture.script({
    key: 'gh.api-repos_o_r_git_matching-refs_heads_release_forbidden-strings-',
    stdout: '[]',
  });
  await Promise.all([
    `gh.api-repos_o_r_git_ref_tags_forbidden-strings-v${version}`,
    `gh.api-repos_o_r_git_ref_heads_release_forbidden-strings-${version}`,
  ].map(async function scriptAbsent(key) {
    await fixture.script({
      key,
      stdout: JSON.stringify(ghAnswers.refNotFound),
      stderr: ghAnswers.refNotFoundErrorText,
      status: 1,
    });
  }));
}

/**
 The registry entry of a crate that other crates of the repository depend on, which the dependency tests write as an
 alpha.
 */
const dependencyEntry = packageRegistry.get('forbidden-regex');
if (dependencyEntry === undefined)
  throw new Error('the registry has no forbidden-regex entry');

/**
 Directory of the dependency crate, as a constant that stays typed inside functions.
 */
const dependencyDirectory: string = dependencyEntry.crateDirectory;

/**
 Make the fixture crate `package/demo/cli` depend on `forbidden-regex`, which sits at an alpha version.

 @param fixture - fixture to fill
 */
async function writeAlphaDependency(fixture: StubFixture): Promise<void> {
  await fixture.write({
    path: 'package/demo/cli/Cargo.toml',
    text: '[package]\nname = "demo-cli"\nversion = "0.4.9"\n\n[dependencies]\n'
      + 'forbidden-regex = { path = "../../forbidden-strings/core", version = "=0.1.0-alpha.1" }\n',
  });
  await fixture.write({
    path: `${dependencyDirectory}/Cargo.toml`,
    text: '[package]\nname = "forbidden-regex"\nversion = "0.1.0-alpha.1"\n',
  });
}

await describe({
  name: '',
  children: [
    describe({
      name: 'release executable',
      children: [
        it({
          name: 'refuses a plain-number release whose dependency is at alpha, names the dependency, and changes and starts nothing',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRepository(fixture);
            await writeAlphaDependency(fixture);
            const child = runRelease({ fixture, extra: ['0.4.9', '0.5.0', 'n'] });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('forbidden-regex');
            expect(child.stderr).toContain('0.1.0-alpha.1');
            expect(await fixture.read('package/demo/cli/Cargo.toml')).toContain('version = "0.4.9"');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'releases an alpha whose dependency is at alpha, with no check and no publish dry run, and says what it left out',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRepository(fixture);
            await writeAlphaDependency(fixture);
            const child = runRelease({ fixture, extra: ['0.4.9', '0.5.0-alpha.1', 'n'] });
            expect(child.status).toBe(0);
            expect(child.stdout).toContain('RELEASE COMMITTED');
            // An alpha is committed without compiling: the crate's own lockfile refresh, the lock directory's, and the
            // commit are what it runs, and no check and no dry run.
            expect((await fixture.calls()).map(function programOf(call) {
              return call.program;
            })).toEqual([cargoProgram, cargoProgram, gitProgram]);
            expect(child.stdout).toContain('== lock the crate');
            expect(child.stdout).toContain('no cargo check:');
            expect(child.stdout).toContain('no publish dry run:');
          },
        }),
        it({
          name: 'bumps the manifests and starts the four programs in order with the hostile note as one argument',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRepository(fixture);
            const child = runRelease({ fixture, extra: ['0.4.9', '0.4.10', hostileNote] });
            expect(child.status).toBe(0);
            expect(child.stdout).toContain('RELEASE COMMITTED');
            expect(await fixture.read('package/demo/cli/Cargo.toml')).toContain('version = "0.4.10"');
            expect(await fixture.read('package/demo/cli.fuzz/Cargo.toml')).toContain('version = "=0.4.10"');
            const calls = await fixture.calls();
            expect(calls.map(function programOf(call) {
              return call.program;
            })).toEqual([cargoProgram, cargoProgram, systemdRunProgram, gitProgram]);
            expect(calls[0]?.args).toEqual(['check', '--offline', '--bin', 'demo-bin']);
            expect(calls[0]?.cwd).toBe(`${fixture.directory}/package/demo/cli`);
            expect(calls[1]?.args).toEqual(['update', '--offline', '--workspace']);
            expect(calls[1]?.cwd).toBe(`${fixture.directory}/package/demo/cli.fuzz`);
            expect(calls[3]?.args).toEqual([
              'commit',
              '--message',
              `${commitType}(demo/cli): release 0.4.10: ${hostileNote}`,
              '--',
              'package/demo/cli/Cargo.toml',
              'package/demo/cli/Cargo.lock',
              'package/demo/cli.fuzz/Cargo.toml',
              'package/demo/cli.fuzz/Cargo.lock',
            ]);
            expect(calls[3]?.cwd).toBe(fixture.directory);
          },
        }),
        it({
          name: 'releases a crate of the registry on a runner with cargo only, the network open and no unit',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            const child = spawnSync('node', [
              releaseBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '--host',
              'runner',
              '0.6.0',
              '0.6.1',
              hostileNote,
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.stderr).toBe('');
            expect(child.status).toBe(0);
            expect(child.stdout).toContain('RELEASE COMMITTED');
            expect(await fixture.read('package/forbidden-strings/cli/Cargo.toml')).toContain('version = "0.6.1"');
            expect(await fixture.read('package/git-policy/cli/Cargo.toml')).toContain('version = "=0.6.1"');
            const calls = await fixture.calls();
            const lockCount = scannerLockDirectories.length;
            expect(calls.map(function programOf(call) {
              return call.program;
            })).toEqual(['cargo', ...scannerLockDirectories.map(function cargoOf() {
              return 'cargo';
            }), 'cargo', 'git']);
            expect(calls[0]?.args).toEqual(['check', '--bin', 'forbidden-strings']);
            expect(calls.slice(1, 1 + lockCount).map(function argsOf(call) {
              return call.args;
            })).toEqual(scannerLockDirectories.map(function updateOf() {
              return ['update', '--workspace'];
            }));
            expect(calls.slice(1, 1 + lockCount).map(function cwdOf(call) {
              return call.cwd;
            })).toEqual(scannerLockDirectories.map(function directoryOf(directory) {
              return `${fixture.directory}/${directory}`;
            }));
            expect(calls[1 + lockCount]?.args).toEqual(['publish', '--dry-run', '--locked', '--allow-dirty']);
            expect(calls[2 + lockCount]?.args.slice(0, 3)).toEqual([
              'commit',
              '--message',
              `chore(forbidden-strings/cli): release 0.6.1: ${hostileNote}`,
            ]);
          },
        }),
        it({
          name: 'refuses on a runner a crate that already holds the target and starts no program',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            const child = spawnSync('node', [
              releaseBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '--host',
              'runner',
              '0.5.9',
              '0.6.0',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('package/forbidden-strings/cli/Cargo.toml already holds 0.6.0');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'refuses a crate the registry does not list, naming the crates it lists',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [
              releaseBin,
              '--root',
              fixture.directory,
              '--crate',
              'nope',
              '0.1.0',
              '0.1.1',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain(listedCrateNames);
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'stops at a failing step, exits 1 and names the step',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRepository(fixture);
            await fixture.script({ key: 'cargo', status: 101 });
            const child = runRelease({ fixture, extra: ['0.4.9', '0.4.10', 'n'] });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain('FAILED cargo check (101)');
            expect((await fixture.calls()).length).toBe(1);
          },
        }),
        it({
          name: 'refuses a pin that is not the current version before running anything',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRepository(fixture);
            const child = runRelease({ fixture, extra: ['0.4.7', '0.4.8', 'n'] });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('"0.4.9"');
            expect(await fixture.read('package/demo/cli/Cargo.toml')).toContain('version = "0.4.9"');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'reports a missing crate manifest as a refusal naming it and exits 2',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = runRelease({ fixture, extra: ['0.4.9-alpha.1', '0.4.9-alpha.2', 'n'] });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('package/demo/cli/Cargo.toml');
            expect(child.stderr).not.toContain('    at ');
          },
        }),
        it({
          name: 'reports a missing pin manifest as a refusal naming it and exits 2',
          fn: async () => {
            await using fixture = await createStubFixture();
            await fixture.write({
              path: 'package/demo/cli/Cargo.toml',
              text: '[package]\nname = "demo-cli"\nversion = "0.4.9"\n',
            });
            const child = runRelease({ fixture, extra: ['0.4.9', '0.4.10', 'n'] });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('package/demo/cli.fuzz/Cargo.toml');
            expect(child.stderr).not.toContain('    at ');
          },
        }),
        it({
          name: 'prints the usage and exits 2 when run without arguments',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [releaseBin], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('Usage');
            expect(child.stderr).toContain('--crate-name');
          },
        }),
        it({
          name: 'prints the usage on standard output and exits 0 for --help',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [releaseBin, '--help'], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(0);
            expect(child.stdout).toContain('Usage');
          },
        }),
        it({
          name: 'reports bad input as a message without a stack trace and exits 2',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = runRelease({ fixture, extra: ['0.4.9', 'v0.4.10', 'n'] });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('<to>');
            expect(child.stderr).not.toContain('    at ');
          },
        }),
      ],
    }),
    describe({
      name: 'dispatch executable',
      children: [
        it({
          name: 'refuses a plain-number release whose dependency is at alpha in the released commit, before a branch is made or a run started',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            await fixture.write({
              path: 'package/forbidden-strings/cli/Cargo.toml',
              text: '[package]\nname = "forbidden-strings"\nversion = "0.6.0"\n\n[dependencies]\n'
                + 'forbidden-regex = { path = "../core", version = "=0.1.0-alpha.1" }\n',
            });
            await fixture.write({
              path: `${dependencyDirectory}/Cargo.toml`,
              text: '[package]\nname = "forbidden-regex"\nversion = "0.1.0-alpha.1"\n',
            });
            await scriptReleasable({ fixture, version: '0.7.0' });
            const child = spawnSync('node', [
              dispatchBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '0.6.0',
              '0.7.0',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('forbidden-regex');
            expect(child.stderr).toContain('0.1.0-alpha.1');
            expect((await fixture.calls()).filter(function writesOrStarts(call) {
              return (call.args[0] === 'workflow') || call.args.some(function writes(argument) {
                return argument.startsWith('--method=');
              });
            })).toEqual([]);
          },
        }),
        it({
          name: 'dispatches an alpha release whose dependency is at alpha',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            await fixture.write({
              path: 'package/forbidden-strings/cli/Cargo.toml',
              text: '[package]\nname = "forbidden-strings"\nversion = "0.6.0"\n\n[dependencies]\n'
                + 'forbidden-regex = { path = "../core", version = "=0.1.0-alpha.1" }\n',
            });
            await fixture.write({
              path: `${dependencyDirectory}/Cargo.toml`,
              text: '[package]\nname = "forbidden-regex"\nversion = "0.1.0-alpha.1"\n',
            });
            await scriptReleasable({ fixture, version: '0.7.0-alpha.1' });
            await fixture.script({
              key: 'gh.workflow-run',
              stdout: 'https://github.com/o/r/actions/runs/43\n',
            });
            const child = spawnSync('node', [
              dispatchBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '0.6.0',
              '0.7.0-alpha.1',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(0);
            expect(child.stdout).toContain('RELEASE STARTED https://github.com/o/r/actions/runs/43');
          },
        }),
        it({
          name: 'makes the release branch and starts the workflow for the released commit with gh and git alone, and prints the run address',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            await scriptReleasable({ fixture, version: '0.6.1' });
            await fixture.script({
              key: 'gh.workflow-run',
              stdout: '✓ Created workflow_dispatch event for crate-release.yml at main\nhttps://github.com/o/r/actions/runs/42\n',
            });
            const child = spawnSync('node', [
              dispatchBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '0.6.0',
              '0.6.1',
              hostileNote,
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.stderr).toBe('');
            expect(child.status).toBe(0);
            expect(child.stdout).toContain('RELEASE STARTED https://github.com/o/r/actions/runs/42');
            const calls = await fixture.calls();
            expect([...new Set(calls.map(function programOf(call) {
              return call.program;
            }))].toSorted()).toEqual(['curl', 'gh', 'git']);
            expect(calls.filter(function writes(call) {
              return call.args.includes('--method=POST');
            }).map(function refOf(call) {
              return call.args.filter(function isField(argument) {
                return argument.startsWith('--raw-field=');
              });
            })).toEqual([[
              '--raw-field=ref=refs/heads/release/forbidden-strings-0.6.1',
              `--raw-field=sha=${releasedCommit}`,
            ]]);
            expect(calls.at(-1)).toEqual({
              program: 'gh',
              args: [
                'workflow',
                'run',
                'crate-release.yml',
                '--raw-field=crate=forbidden-strings',
                '--raw-field=from=0.6.0',
                '--raw-field=to=0.6.1',
                `--raw-field=commit=${releasedCommit}`,
                `--raw-field=note=${hostileNote}`,
              ],
              cwd: fixture.directory,
            });
          },
        }),
        it({
          name: 'refuses a crate the registry does not list before it starts gh',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [
              dispatchBin,
              '--root',
              fixture.directory,
              '--crate',
              'nope',
              '0.6.0',
              '0.6.1',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain(listedCrateNames);
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'holds a commit to the release steps of the checkout --root names, not of the folder the tool runs from',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            await scriptReleasable({ fixture, version: '0.6.1' });
            const later = readGeneration(packageGeneration) + 1;
            await fixture.write({
              path: releaseGenerationFile,
              text: JSON.stringify({ generation: later }),
            });
            const child = spawnSync('node', [
              dispatchBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '0.6.0',
              '0.6.1',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain(`generation ${String(later)} is needed`);
          },
        }),
        it({
          name: 'exits 1 and shows what gh said when gh refuses to start the workflow',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            await scriptReleasable({ fixture, version: '0.6.1' });
            await fixture.script({ key: 'gh.workflow-run', status: 1 });
            const child = spawnSync('node', [
              dispatchBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '0.6.0',
              '0.6.1',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain(`FAILED ${releaseWorkflow} was not started (gh exited 1)`);
          },
        }),
        it({
          name: 'exits 1 without starting gh when origin lacks a commit of the local default branch',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writeRegistryRepository(fixture);
            await scriptOriginHoldsDefaultBranch(fixture);
            await fixture.script({ key: 'git.merge-base', status: 1 });
            await fixture.script({ key: 'git.rev-list', stdout: '2\n' });
            await fixture.script({ key: 'git.log', stdout: 'abc1234\tNewest unpushed commit\n' });
            const child = spawnSync('node', [
              dispatchBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '0.6.0',
              '0.6.1',
              'n',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain(`2 commits of local ${stubbedDefaultBranch}`);
            expect(child.stdout).toContain('abc1234 Newest unpushed commit');
            expect(child.stdout).toContain(`git push origin ${stubbedDefaultBranch}`);
            expect((await fixture.calls()).some(function isGh(call) {
              return call.program === 'gh';
            })).toBe(false);
          },
        }),
        it({
          name: 'prints the usage and exits 2 when run without arguments',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [dispatchBin], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('Usage: crate-release-dispatch');
          },
        }),
      ],
    }),
    describe({
      name: 'await executable',
      children: [
        it({
          name: 'follows the release run and the publish run it started, then checks crates.io and the release',
          fn: async () => {
            await using fixture = await createStubFixture();
            const unrelated = { id: 901, head_sha: 'a'.repeat(40), created_at: '2026-11-11T01:04:00Z' };
            const own = { id: 902, head_sha: 'b'.repeat(40), created_at: '2026-11-11T01:05:00Z' };
            await scriptRun({
              fixture,
              runId: '500',
              recorded: recordedReleaseRunPassed,
            });
            await scriptRun({
              fixture,
              runId: '902',
              recorded: recordedReleaseRunPassed,
            });
            await scriptListing({
              fixture,
              query: 'branch=release%2Fforbidden-strings-0.6.1&event=workflow_dispatch&per_page=10',
              runs: [own, unrelated],
            });
            await fixture.script({
              key: manifestStubKey(unrelated.head_sha),
              stdout: '[package]\nname = "forbidden-strings"\nversion = "0.6.0"\n',
            });
            await fixture.script({
              key: manifestStubKey(own.head_sha),
              stdout: '[package]\nname = "forbidden-strings"\nversion = "0.6.1"\n',
            });
            await fixture.script({ key: 'curl', stdout: '{"version":{"created_at":"2026-11-01T10:30:00+00:00"}}' });
            await fixture.script({
              key: releaseStubKey('forbidden-strings-v0.6.1'),
              stdout: JSON.stringify({
                assets: [
                  { name: 'forbidden-strings-0.6.1-x86_64-unknown-linux-gnu.tar.gz' },
                  { name: 'forbidden-strings-0.6.1-aarch64-unknown-linux-gnu.tar.gz' },
                ],
              }),
            });
            const child = spawnSync('node', [
              awaitBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              'https://github.com/o/r/actions/runs/500',
              '0.6.1',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.stderr).toBe('');
            expect(child.stdout).toContain('PUBLISHED forbidden-strings-v0.6.1');
            expect(child.status).toBe(0);
            const calls = await fixture.calls();
            const summaries = calls.map(function argsOf(call) {
              return call.args.slice(0, call.args[0] === 'api' ? 2 : 3).join(' ');
            });
            const manifestReads = [`api ${manifestEndpoint(unrelated.head_sha)}`, `api ${manifestEndpoint(own.head_sha)}`];
            /**
             The requests made before the manifests are read.
             */
            const before = [
              'api repos/{owner}/{repo}/actions/runs/500',
              'api repos/{owner}/{repo}/actions/runs/500/jobs?per_page=100&page=1',
              'api repos/{owner}/{repo}/actions/workflows/cargo-publish.yml/runs?branch=release%2Fforbidden-strings-0.6.1&event=workflow_dispatch&per_page=10',
            ];
            expect(summaries.slice(0, before.length)).toEqual(before);
            // The manifests are read at once, so the order in which the two stubs started is not defined.
            expect(summaries.slice(before.length, before.length + manifestReads.length).toSorted()).toEqual(manifestReads.toSorted());
            expect(summaries.slice(before.length + manifestReads.length)).toEqual([
              'api repos/{owner}/{repo}/actions/runs/902',
              'api repos/{owner}/{repo}/actions/runs/902/jobs?per_page=100&page=1',
              '--silent --show-error --max-time',
              'api repos/{owner}/{repo}/releases/tags/forbidden-strings-v0.6.1',
            ]);
          },
        }),
        it({
          name: 'exits 1 without looking for a publish run when the release run failed, naming the job and the step',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptRun({
              fixture,
              runId: '500',
              recorded: recordedReleaseRunFailed,
            });
            const child = spawnSync('node', [
              awaitBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '500',
              '0.6.1',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain('RELEASE RUN FAILED');
            expect(child.stdout).toContain(
              'job release concluded failure at step "Install Node, pnpm and the workspace dependencies"',
            );
            // The run and its jobs.
            expect(await fixture.calls()).toHaveLength(2);
          },
        }),
        it({
          name: 'refuses a cargo-publish run before following anything and says where the release run comes from',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptRun({
              fixture,
              runId: '50855231753',
              recorded: recordedCargoPublishRunPassed,
            });
            const child = spawnSync('node', [
              awaitBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              '50855231753',
              '0.6.1',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.stderr).toBe('');
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain('workflow "cargo-publish"');
            expect(child.stdout).toContain('release.wait takes the run the release command printed after RELEASE STARTED');
            expect(child.stdout).toContain(`gh run list --workflow=${releaseWorkflow}`);
            // The run and its jobs.
            expect(await fixture.calls()).toHaveLength(2);
          },
        }),
        it({
          name: 'refuses a run that is not a run address before starting any program',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [
              awaitBin,
              '--root',
              fixture.directory,
              '--crate',
              'forbidden-strings',
              'https://github.com/o/r/pull/3',
              '0.6.1',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('<run>');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'prints the usage and exits 2 when run without arguments',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [awaitBin], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('Usage: crate-release-await');
          },
        }),
      ],
    }),
    describe({
      name: 'start cargo-publish executable',
      children: [
        it({
          name: 'passes build-and-test-only to cargo-publish without asking for the two Git wrapper checks',
          fn: async () => {
            await using fixture = await createStubFixture();
            await fixture.script({
              key: 'gh.api-repos_o_r_actions_workflows_cargo-publish.yml_runs?per_page=20',
              stdout: JSON.stringify({ workflow_runs: [] }),
            });
            await fixture.script({
              key: 'gh.workflow-run',
              stdout: 'https://github.com/o/r/actions/runs/9\n',
            });
            const child = spawnSync('node', [startCargoPublishBin], {
              cwd: fixture.directory,
              env: {
                ...fixture.environment(),
                CRATE: 'c',
                DRY_RUN: 'true',
                BUILD_AND_TEST_ONLY: 'true',
                BRANCH: 'release/dry-run-c-1.0.0',
                RELEASE_COMMIT: 'a'.repeat(40),
                GITHUB_REPOSITORY: 'o/r',
              },
              encoding: 'utf8',
            });
            expect(child.status).toBe(0);
            /**
             The call that starts cargo-publish.
             */
            const dispatch = (await fixture.calls())
              .find(function isDispatch(call) {
                return (call.program === 'gh') && (call.args[0] === 'workflow');
              });
            expect(dispatch?.args).toContain('--raw-field=build-and-test-only=true');
            expect(dispatch?.args.join(' ')).not.toContain('run-git-wrapper-release-checks');
          },
        }),
      ],
    }),
    describe({
      name: 'push executable',
      children: [
        it({
          name: 'sends the head commit to the release branch as one signed-by-GitHub commit on its parent, with the whole contents of its files',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writePushFixture(fixture);
            await fixture.script({ key: 'gh.api-graphql', stdout: pushCreatedAnswer });
            const child = runPush({ fixture, extra: [] });
            expect(child.stderr).toBe('');
            expect(child.stdout).toContain('PUSHED cccc https://github.com/o/r/commit/cccc');
            expect(child.status).toBe(0);
            const request = JSON.parse(await fixture.read(`scratch/${requestFileName}`)) as {
              variables: { input: { branch: { branchName: string }; expectedHeadOid: string; message: { headline: string }; fileChanges: { additions: { path: string; contents: string }[] } } };
            };
            expect(request.variables.input.branch.branchName).toBe(pushBranch);
            expect(request.variables.input.expectedHeadOid).toBe(pushBase);
            expect(request.variables.input.message.headline).toBe(pushHeadline);
            expect(request.variables.input.fileChanges.additions).toEqual(pushPaths.map(function additionOf(path) {
              return { path, contents: Buffer.from(`contents of ${path}\n`).toString('base64') };
            }));
            const calls = await fixture.calls();
            expect(calls.at(-1)?.args).toEqual(['api', 'graphql', `--input=${fixture.directory}/scratch/${requestFileName}`]);
            expect(calls.filter(function isNeither(call) {
              return (call.program !== 'git') && (call.program !== 'gh');
            })).toEqual([]);
          },
        }),
        it({
          name: 'writes the created commit as the release_commit output when --commit-output names the workflow output file',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writePushFixture(fixture);
            await fixture.write({ path: 'github-output', text: '' });
            await fixture.script({ key: 'gh.api-graphql', stdout: pushCreatedAnswer });
            const outputPath = `${fixture.directory}/github-output`;
            const child = runPush({ fixture, extra: ['--commit-output', outputPath] });
            expect(child.status).toBe(0);
            expect(await fixture.read('github-output')).toBe(`${releaseCommitOutput}=cccc\n`);
          },
        }),
        it({
          name: 'exits 1 and sends nothing again when something else wrote to the release branch',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writePushFixture(fixture);
            await fixture.script({ key: 'gh.api-graphql', stdout: pushStaleAnswer, status: 1 });
            const child = runPush({ fixture, extra: [] });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain(`${pushBranch} is no longer at ${pushBase}`);
            expect((await fixture.calls()).filter(function isGraphql(call) {
              return call.args[1] === 'graphql';
            })).toHaveLength(1);
          },
        }),
        it({
          name: 'exits 1 and says nothing was pushed when GitHub refuses the commit for another reason',
          fn: async () => {
            await using fixture = await createStubFixture();
            await writePushFixture(fixture);
            await fixture.script({
              key: 'gh.api-graphql',
              stdout: '{"errors":[{"message":"Resource not accessible by integration"}]}',
              status: 1,
            });
            const child = runPush({ fixture, extra: [] });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain('PUSH REFUSED: Resource not accessible by integration');
            expect(child.stdout).toContain('Nothing was pushed');
          },
        }),
        it({
          name: 'refuses to push to the default branch before starting any program',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = runPush({ fixture, extra: [], branch: 'main' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('release/');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'refuses a relative scratch directory before starting any program',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [
              pushBin,
              '--root',
              fixture.directory,
              '--repo',
              'o/r',
              '--branch',
              pushBranch,
              '--scratch-dir',
              'scratch',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('--scratch-dir');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'prints the usage and exits 2 when run without arguments',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [pushBin], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('Usage: crate-release-push');
          },
        }),
      ],
    }),
    describe({
      name: 'wait executable',
      children: [
        it({
          name: 'finds the run, reads what it says about itself, checks crates.io and the release, and prints PUBLISHED',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptRun({
              fixture,
              runId: '77',
              recorded: recordedReleaseRunPassed,
            });
            await scriptListing({
              fixture,
              query: 'per_page=10',
              runs: [{ id: 77, head_sha: 'abcdef0123456789abcdef0123456789abcdef01' }],
            });
            await fixture.script({ key: 'curl', stdout: '{"version":{"created_at":"2026-10-29T12:00:00+00:00"}}' });
            await fixture.script({
              key: releaseStubKey('demo-cli-v0.4.10'),
              stdout: JSON.stringify({
                assets: [
                  { name: 'demo-cli-0.4.10-x86_64-unknown-linux-gnu.tar.gz' },
                  { name: 'demo-cli-0.4.10-aarch64-unknown-linux-gnu.tar.gz' },
                ],
              }),
            });
            const child = runWait({ fixture, extra: ['abcdef0', '0.4.10'] });
            expect(child.stdout).toContain('cargo-publish.yml run 77: completed with success');
            expect(child.stdout).toContain('PUBLISHED demo-cli-v0.4.10');
            expect(child.status).toBe(0);
            const calls = await fixture.calls();
            expect(calls.map(function argsOf(call) {
              return call.args.slice(0, 2).join(' ');
            })).toEqual([
              'api repos/{owner}/{repo}/actions/workflows/cargo-publish.yml/runs?per_page=10',
              'api repos/{owner}/{repo}/actions/runs/77',
              'api repos/{owner}/{repo}/actions/runs/77/jobs?per_page=100&page=1',
              '--silent --show-error',
              'api repos/{owner}/{repo}/releases/tags/demo-cli-v0.4.10',
            ]);
          },
        }),
        it({
          name: 'yanks the older versions of a registered crate with cargo, after everything else is in place',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptListing({
              fixture,
              query: 'per_page=10',
              runs: [{ id: 77, head_sha: 'abcdef0123456789abcdef0123456789abcdef01' }],
            });
            await scriptRun({
              fixture,
              runId: '77',
              recorded: recordedReleaseRunPassed,
            });
            await fixture.script({ key: 'curl', stdout: '{"version":{"created_at":"2026-10-29T12:00:00+00:00"}}' });
            await fixture.script({
              key: 'curl-index',
              stdout: [indexLine({ version: '0.2.2' }), indexLine({ version: '0.2.3' })].join('\n'),
            });
            await fixture.script({
              key: releaseStubKey('monochromatic-search-shadow-v0.2.3'),
              stdout: JSON.stringify({
                assets: [
                  { name: 'monochromatic-search-shadow-0.2.3-x86_64-unknown-linux-gnu.tar.gz' },
                  { name: 'monochromatic-search-shadow-0.2.3-aarch64-unknown-linux-gnu.tar.gz' },
                ],
              }),
            });
            const child = spawnSync('node', [
              waitBin,
              '--root',
              fixture.directory,
              '--crate-name',
              'monochromatic-search-shadow',
              'abcdef0',
              '0.2.3',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.stderr).toBe('');
            expect(child.status).toBe(0);
            expect(child.stdout.trimEnd().split('\n').slice(-2)).toEqual([
              'yanked monochromatic-search-shadow 0.2.2',
              'PUBLISHED monochromatic-search-shadow-v0.2.3',
            ]);
            expect((await fixture.calls()).at(-1)).toEqual({
              program: cargoProgram,
              args: buildYankArguments({ crateName: 'monochromatic-search-shadow', version: '0.2.2' }),
              cwd: fixture.directory,
            });
          },
        }),
        it({
          name: 'checks no release assets for a registered library crate and succeeds on the publish run alone',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptListing({
              fixture,
              query: 'per_page=10',
              runs: [{ id: 77, head_sha: 'abcdef0123456789abcdef0123456789abcdef01' }],
            });
            await scriptRun({
              fixture,
              runId: '77',
              recorded: recordedReleaseRunPassed,
            });
            const child = spawnSync('node', [
              waitBin,
              '--root',
              fixture.directory,
              '--crate-name',
              'monochromatic-file-enforcer',
              '--attempts',
              '2',
              '--poll-interval',
              '1',
              'abcdef0',
              '0.1.3-alpha.1',
            ], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(0);
            expect(child.stdout).toContain('PUBLISHED monochromatic-file-enforcer-v0.1.3-alpha.1');
            const calls = await fixture.calls();
            expect(calls.some(function isRelease(call) {
              return call.args[1]?.includes('/releases/tags/') === true;
            })).toBe(false);
            expect(calls.some(function isCurl(call) {
              return call.program === 'curl';
            })).toBe(false);
          },
        }),
        it({
          name: 'exits 1 and names the bound when no run appears',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptListing({
              fixture,
              query: 'per_page=10',
              runs: [],
            });
            const child = runWait({ fixture, extra: ['abcdef0', '0.4.10'] });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain('no cargo-publish.yml run for abcdef0 within 2 seconds');
          },
        }),
        it({
          name: 'exits 1 when crates.io does not know the version',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptListing({
              fixture,
              query: 'per_page=10',
              runs: [{ id: 77, head_sha: 'abcdef0123456789abcdef0123456789abcdef01' }],
            });
            // The release must have succeeded before the absent crate can be the reason for failure.
            // An unanswered workflow read otherwise spends the full follow budget in this fixture.
            await scriptRun({
              fixture,
              runId: '77',
              recorded: recordedReleaseRunPassed,
            });
            await fixture.script({ key: 'curl', stdout: '{"errors":[]}' });
            const child = runWait({ fixture, extra: ['abcdef0', '0.4.10'] });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain('cargo-publish.yml run 77: completed with success');
            expect(child.stdout).toContain('crates.io 0.4.10: not found');
          },
        }),
        it({
          name: 'exits 1 and says crates.io could not be checked when curl fails',
          fn: async () => {
            await using fixture = await createStubFixture();
            await scriptListing({
              fixture,
              query: 'per_page=10',
              runs: [{ id: 77, head_sha: 'abcdef0123456789abcdef0123456789abcdef01' }],
            });
            await scriptRun({
              fixture,
              runId: '77',
              recorded: recordedReleaseRunPassed,
            });
            await fixture.script({ key: 'curl', status: 7 });
            const child = runWait({ fixture, extra: ['abcdef0', '0.4.10'] });
            expect(child.status).toBe(failureExitCode);
            expect(child.stdout).toContain('crates.io 0.4.10: could not be checked: curl exited with status 7');
            expect(child.stdout).not.toContain('not on crates.io');
          },
        }),
        it({
          name: 'refuses a hash that is a query fragment before starting any program',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = runWait({ fixture, extra: ['") | .x', '0.4.10'] });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('<sha>');
            expect(await fixture.calls()).toEqual([]);
          },
        }),
        it({
          name: 'prints the usage and exits 2 when run without arguments',
          fn: async () => {
            await using fixture = await createStubFixture();
            const child = spawnSync('node', [waitBin], { env: fixture.environment(), encoding: 'utf8' });
            expect(child.status).toBe(usageExitCode);
            expect(child.stderr).toContain('Usage');
          },
        }),
      ],
    }),
  ],
});
