/**
 Stand-in `pants`, `git` and `journalctl` for the install command's tests, with a throwaway checkout to install into.

 The install is a command that writes a real lockfile, makes a real commit and reads a real Git directory, so its fixture is
 a real checkout under the scratch parent: the stand-in `git` answers `--version` with Git's line on standard output and
 the wrapper's own line on standard error, which is the one thing a throwaway checkout's real Git cannot say, and passes
 every other command to the first `git` after its own directory, so the commit, the diff and the Git directory queries are
 real.

 The questions a test asks of the checkout afterwards are in `install-fixture-checkout-reads-for-tests.ts`, which this file
 uses and which uses nothing of this one.
 */
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import { environmentAFixtureChildMayInherit } from './fixture-git-environment-for-tests.ts';
import { fixtureGit } from './install-fixture-checkout-reads-for-tests.ts';
import {
  prepareTheFixtureMachineGlobalLock,
  standInChromapmProgram,
} from './stand-in-install-global-lock-for-tests.ts';
import { writeStandInNodePrograms } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 Scratch parent of every fixture directory; never the system temporary directory (rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Environment variable that names the fixture directory the stand-ins write their calls to.
 */
export const installStandInDirectoryVariable = 'INSTALL_STAND_IN_DIR';

/**
 Environment variable that names the release the installed wrapper reports.
 */
export const installStandInVersionVariable = 'INSTALL_STAND_IN_VERSION';

/**
 Environment variable that names the stream the stand-in `git` writes the wrapper's version line on: `stdout` for an older
 release, and `stderr` (the default) for this branch.
 */
export const installStandInVersionNoticeStreamVariable = 'INSTALL_STAND_IN_VERSION_NOTICE_STREAM';

/**
 Environment variable that names the step whose stand-in fails: `update` or `install`.
 */
export const installStandInFailStepVariable = 'INSTALL_STAND_IN_FAIL_STEP';

/**
 Environment variable that, when it is `1`, makes the stand-in `pants` leave the lockfile as it was.
 */
export const installStandInLockUnchangedVariable = 'INSTALL_STAND_IN_LOCK_UNCHANGED';

/**
 Environment variable that names a release another process writes into the lockfile while the install runs.

 The stand-in `git` writes it when it is asked for `--version`, which is the moment between the install of the tools and
 the commit of the lock: a concurrent `chromapm:update` of another tool reaches the lock there.
 */
export const installStandInConcurrentLockVersionVariable = 'INSTALL_STAND_IN_CONCURRENT_LOCK_VERSION';

/**
 Environment variable that, when it is `1`, makes the stand-in `git` commit this release's lock itself at `--version`.

 That is another install of the same release finishing its commit first, which leaves this install with nothing to
 record and must not be an error.
 */
export const installStandInConcurrentCommitVariable = 'INSTALL_STAND_IN_CONCURRENT_COMMIT';

/**
 The variable that makes the stand-in `git` answer no root modes, which is a build whose dispatch is gone.

 A fixture that leaves this out proves what an install does when the root modes are missing; one that set it and read
 nothing would prove the check never ran.
 */
export const installStandInWithoutRootModesVariable = 'INSTALL_STAND_IN_WITHOUT_ROOT_MODES';

/**
 The commit identity every fixture commit is made with, so a fixture never depends on this machine's Git configuration.
 */
const fixtureIdentity: readonly string[] = [
  '-c',
  'user.email=install-test@example.invalid',
  '-c',
  'user.name=Install Test',
];

/**
 The stand-in `pants`: records the call, moves the lockfile the way the repository's toolchain tasks do, and answers with
 the summary lines the install prints.
 */
const standInPants = `const fs = require('node:fs');
const path = require('node:path');
const directory = process.env.${installStandInDirectoryVariable};
const version = process.env.${installStandInVersionVariable} ?? '';
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'pants.jsonl'), JSON.stringify({ args, cwd: process.cwd() }) + '\\n');
const failing = process.env.${installStandInFailStepVariable} ?? '';
const lock = path.join(process.cwd(), 'chromapm.lock.json');
const record = '{"tools":{"cargo:monochromatic-git-policy-cli":"' + version + '"}}\\n';
if (args.includes('//:chromapm.update')) {
  if (failing === 'update') {
    process.stderr.write('error: the registry refused the resolution\\n');
    process.exit(1);
  }
  if (process.env.${installStandInLockUnchangedVariable} !== '1') {
    fs.writeFileSync(lock, record);
    process.stdout.write('moved cargo:monochromatic-git-policy-cli 0.6.1-alpha.9 -> ' + version + '\\n');
  }
  process.exit(0);
}
if (args.includes('//:chromapm.install')) {
  if (failing === 'install') {
    process.stderr.write('error: the archive could not be fetched\\n');
    process.exit(1);
  }
  process.stdout.write('installed cargo:monochromatic-git-policy-cli ' + version + ', 3 tools converged\\n');
  process.exit(0);
}
process.stderr.write('the stand-in pants was asked something it does not answer: ' + args.join(' ') + '\\n');
process.exit(2);
`;

/**
 The stand-in `git`: answers `--version` with the wrapper's own line, records every call, and passes everything else to
 the first `git` found after its own directory, so no absolute path to a Git binary is written anywhere here.

 Two things another process does to the lockfile are modelled here, at the moment between installing the tools and
 committing the lock: writing another release into it, and committing this release's lock itself.
 */
const standInGit = `const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const directory = process.env.${installStandInDirectoryVariable};
const version = process.env.${installStandInVersionVariable} ?? '';
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'git.jsonl'), JSON.stringify({ args, cwd: process.cwd() }) + '\\n');
const own = path.resolve(path.dirname(process.argv[1]));
const real = (process.env.PATH ?? '').split(':').filter((entry) => entry !== '').filter((entry) => path.resolve(entry) !== own).map((entry) => path.join(entry, 'git')).find((candidate) => {
  try {
    fs.accessSync(candidate, fs.constants.X_OK);
    return fs.statSync(candidate).isFile();
  } catch {
    return false;
  }
});
if (real === undefined) {
  process.stderr.write('the stand-in git found no git after its own directory\\n');
  process.exit(127);
}
const runReal = (realArgs) => spawnSync(real, realArgs, { stdio: 'inherit' });
if (args.includes('--version')) {
  if (args.includes('zfs-root')) {
    if (process.env.${installStandInWithoutRootModesVariable} === '1') {
      process.stdout.write('git version 2.56.0\\n');
      process.exit(0);
    }
    process.stdout.write('monochromatic-git-policy-cli zfs-root ' + version + '\\n');
    process.exit(0);
  }
  const noticeStream = process.env.${installStandInVersionNoticeStreamVariable} ?? 'stderr';
  const noticeOutput = noticeStream === 'stdout' ? process.stdout : process.stderr;
  const concurrentLockVersion = process.env.${installStandInConcurrentLockVersionVariable} ?? '';
  if (concurrentLockVersion !== '') {
    fs.writeFileSync(path.join(process.cwd(), 'chromapm.lock.json'), '{"tools":{"cargo:monochromatic-git-policy-cli":"' + concurrentLockVersion + '"}}\\n');
  }
  if (process.env.${installStandInConcurrentCommitVariable} === '1') {
    const done = runReal(['commit', '--message=chore(toolchain): monochromatic-git-policy-cli ' + version, '--', 'chromapm.lock.json']);
    if (done.status !== 0) process.exit(done.status === null ? 1 : done.status);
  }
  process.stdout.write('git version 2.56.0\\n');
  noticeOutput.write('monochromatic-git-policy-cli ' + version + ', shadowing git at /usr/bin/git\\n');
  process.exit(0);
}
const done = runReal(args);
process.exit(done.status === null ? 1 : done.status);
`;

/**
 The stand-in `journalctl`: records the call and prints one entry, so a test reads the bounds and the identifiers it was
 asked for without reading this machine's journal.
 */
const standInJournalctl = `const fs = require('node:fs');
const path = require('node:path');
const directory = process.env.${installStandInDirectoryVariable};
fs.appendFileSync(path.join(directory, 'journalctl.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
process.stdout.write('2026-11-11T18:37:02.100000-05:00 host monochromatic-git-policy-cli[1]: the sample commit was answered\\n');
`;

/**
 A throwaway checkout an install writes in, with the stand-in programs first on `PATH`.
 */
export type InstallFixture = AsyncDisposable & {
  /**
   The checkout, whose lockfile is committed and whose common Git directory is real.
   */
  readonly repository: string;
  /**
   The fixture's own directory, which the stand-ins write their calls into.
   */
  readonly directory: string;
  /**
   The fixture's machine-global lock path, inside the fixture's own config home.
   */
  readonly globalLockPath: string;
  /**
   The environment an install runs with when it should use the stand-ins.
   */
  readonly environment: Readonly<Record<string, string>>;
};

/**
 The lockfile text that records one release.

 @param version - the release the lockfile names

 @returns the whole lockfile, one line

 @example
 ```ts
 lockRecordText({ version: '0.6.1-alpha.10' });
 ```
 */
export function lockRecordText({ version }: { readonly version: string; }): string {
  return `{"tools":{"cargo:monochromatic-git-policy-cli":"${version}"}}\n`;
}

/**
 Creates a throwaway checkout holding a committed lockfile that names the release before the one installed.

 @param version - the release the stand-in tool reports and writes into the lockfile

 @param options - what the fixture's stand-ins are told: `lockUnchanged` leaves the lockfile as it is, which is an
   install of a release already recorded, `stagedLockVersion` writes that release into the lockfile and stages it before
   the install begins, `concurrentLockVersion` is a release another process writes into the lockfile while the install
   runs, `concurrentCommit` makes another process commit this release's lock first, `failStep` names the step whose
   stand-in fails, `timingLine` is one recorded timing line to write beside the common Git directory, `versionNoticeStream`
   selects the stream the wrapper version line is written on (the branch's `stderr` by default, or an older release's
   `stdout`), `withoutRootModes` makes the stand-in `git` answer no root modes, which is a build whose dispatch is gone,
   and `globalLockVersion` writes a machine-global lock naming that release for the wrapper's row

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using fixture = await createInstallFixture({ version: '0.6.1-alpha.10' });
 ```
 */
export async function createInstallFixture({
  version,
  options = {},
}: {
  readonly version: string;
  readonly options?: {
    readonly lockUnchanged?: boolean;
    readonly stagedLockVersion?: string;
    readonly concurrentLockVersion?: string;
    readonly concurrentCommit?: boolean;
    readonly failStep?: string;
    readonly timingLine?: string;
    readonly versionNoticeStream?: 'stdout' | 'stderr';
    readonly withoutRootModes?: boolean;
    readonly globalLockVersion?: string;
  };
}): Promise<InstallFixture> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   Fresh directory for this fixture.
   */
  const directory = await mkdtemp(join(
    scratchParent,
    'git-policy-install-',
  ));
  /**
   The checkout the install writes in.
   */
  const repository = join(
    directory,
    'repo',
  );
  /**
   Directory that goes first on `PATH` and holds the stand-in programs.
   */
  const programs = join(
    directory,
    'path',
  );
  await mkdir(
    repository,
    { recursive: true, },
  );
  /**
   The fixture's own home and config folders and its machine-global lock.
   */
  const machineGlobalLock = await prepareTheFixtureMachineGlobalLock({
    directory,
    folderMode: ownerOnlyMode,
    ...(options.globalLockVersion === undefined ? {} : { globalLockVersion: options.globalLockVersion, }),
  },);
  await writeStandInNodePrograms({
    folder: programs,
    programs: {
      pants: standInPants,
      git: standInGit,
      journalctl: standInJournalctl,
      chromapm: standInChromapmProgram({
        directoryVariable: installStandInDirectoryVariable,
        versionVariable: installStandInVersionVariable,
      },),
    },
  });
  await writeFile(
    join(
      repository,
      'chromapm.lock.json',
    ),
    '{"tools":{"cargo:monochromatic-git-policy-cli":"0.6.1-alpha.9"}}\n',
  );
  await fixtureGit({
    directory: repository,
    args: [
      'init',
      '--quiet',
      '--initial-branch=main',
      '.',
    ],
  });
  await fixtureGit({
    directory: repository,
    args: [
      'add',
      'chromapm.lock.json',
    ],
  });
  await fixtureGit({
    directory: repository,
    args: [
      ...fixtureIdentity,
      'commit',
      '--quiet',
      '-m',
      'first',
      'chromapm.lock.json',
    ],
  });
  if (options.stagedLockVersion !== undefined) {
    await writeFile(
      join(
        repository,
        'chromapm.lock.json'
      ),
      lockRecordText({ version: options.stagedLockVersion, })
    );
    await fixtureGit({
      directory: repository,
      args: [
        'add',
        'chromapm.lock.json',
      ],
    });
  }
  if (options.timingLine !== undefined)
    await writeFile(
      join(
        repository,
        '.git',
        'monochromatic-git-policy-cli-commit-timing.jsonl'
      ),
      `${options.timingLine}\n`
    );
  return {
    repository,
    directory,
    globalLockPath: machineGlobalLock.globalLockPath,
    environment: {
      ...environmentAFixtureChildMayInherit(),
      // The stand-ins, the running Node, and the system tools: never this repository's PATH, whose `git` is the wrapper.
      PATH: `${programs}:${dirname(process.execPath)}:/usr/bin:/bin`,
      HOME: machineGlobalLock.home,
      XDG_CACHE_HOME: join(
        directory,
        'cache',
      ),
      XDG_CONFIG_HOME: machineGlobalLock.configHome,
      XDG_DATA_HOME: join(
        directory,
        'data',
      ),
      XDG_STATE_HOME: join(
        directory,
        'state',
      ),
      GIT_CONFIG_NOSYSTEM: '1',
      GIT_CONFIG_GLOBAL: '/dev/null',
      // The identity a stand-in commit is made with, so a fixture never depends on this machine's Git configuration.
      GIT_AUTHOR_NAME: 'Install Test',
      GIT_AUTHOR_EMAIL: 'install-test@example.invalid',
      GIT_COMMITTER_NAME: 'Install Test',
      GIT_COMMITTER_EMAIL: 'install-test@example.invalid',
      [installStandInDirectoryVariable]: directory,
      [installStandInVersionVariable]: version,
      ...(options.failStep === undefined ? {} : { [installStandInFailStepVariable]: options.failStep }),
      ...(options.lockUnchanged === true ? { [installStandInLockUnchangedVariable]: '1' } : {}),
      ...(options.concurrentLockVersion === undefined ? {} : { [installStandInConcurrentLockVersionVariable]: options.concurrentLockVersion }),
      ...(options.concurrentCommit === true ? { [installStandInConcurrentCommitVariable]: '1' } : {}),
      ...(options.versionNoticeStream === undefined ? {} : { [installStandInVersionNoticeStreamVariable]: options.versionNoticeStream }),
      ...(options.withoutRootModes === true ? { [installStandInWithoutRootModesVariable]: '1' } : {}),
    } as Readonly<Record<string, string>>,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        directory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
