import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { runGateCommand } from './native-gate-run.ts';
import { NativeGateError } from './native-gate-error.ts';
import {
  NO_GLOBAL_LOCK_ROW,
  globalLockPath,
  globalLockVersion,
} from './native-install-global-lock.ts';
import {
  compareReleases,
  installSteps,
  journalIdentifiers,
  journalSince,
  lockFileName,
  newestTimingLine,
  releaseAnswersTheRootModes,
  rootModesFirstRelease,
  rootModesReleases,
  stepNameOf,
  summaryLinesOf,
  rootModesVersionLine,
  timingReportLine,
  wrapperToolName,
  wrapperVersionLine,
} from './native-install-steps.ts';
import {
  commitSubjects,
  committedFileText,
  fileTextOf,
  fixtureGit,
  stagedPathNames,
} from './install-fixture-checkout-reads-for-tests.ts';
import {
  type InstallFixture,
  createInstallFixture,
} from './stand-in-install-programs-for-tests.ts';
import { recordedCalls } from './stand-in-scope-programs-for-tests.ts';

/**
 Path of the command under test, which runs as TypeScript.
 */
const installPath = join(
  import.meta.dirname,
  'native-install.ts',
);

/**
 Milliseconds one run of the command under test is given, which is far more than its fixtures need.
 */
const testDeadlineMilliseconds = 120_000;

/**
 The release the fixtures install, which is one whose build answers the root modes' words.
 */
const releaseVersion = '0.6.1-alpha.46';

/**
 The release the fixtures start from, which is the one their lockfile names.
 */
const earlierVersion = '0.6.1-alpha.9';

/**
 A release another process writes into the lockfile while an install of {@link releaseVersion} runs.
 */
const concurrentlyWrittenVersion = '0.6.1-alpha.11';

/**
 A release older than the first one that answers the root modes, which is what a rollback asks for.
 */
const releaseBeforeTheRootModes = '0.6.1-alpha.45';

/**
 Releases with the answer each one's install has to get about the root modes' words: every release from the first one
 that answers them asks the words, and none before it does.
 */
const rootModesAnswers: readonly (readonly [string, boolean])[] = [
  ['0.6.1-alpha.9', false],
  ['0.6.1-alpha.10', false],
  [releaseBeforeTheRootModes, false],
  ['0.6.1-alpha.46', true],
  ['0.6.1-alpha.47', true],
  ['0.6.1', true],
  ['0.7.0-alpha.1', true],
];

/**
 One line of the wrapper's own commit timing record, which a fixture writes beside the common Git directory.
 */
const recordedTimingLine = '{"schema":1,"step":"commit","durationMs":37}';

/**
 Milliseconds the moment a journal read starts from may sit away from the test's own clock.

 The install reads the journal from two seconds before the sample commit began, and that commit is the one this test just
 made, so the two moments are the same minute; a minute of tolerance is far more than a slow fixture adds and still fails
 a fixed date, which is what this test used to hold and what stopped passing the day after it was written.
 */
const journalSinceToleranceMilliseconds = 60_000;

/**
 The versions that are no release this wrapper ever has, each of which an install refuses before its first step.

 Every one of them would otherwise be handed to `pants --no-pantsd run //:chromapm.update` as a release name.
 */
const notReleaseVersions = [
  'latest',
  '0.6',
  '0.6.1-alpha..2',
  '0.6.x.1',
  '',
] as const;

/**
 The refusal one version that is no release gets.

 @param version - the text an install was asked to order

 @returns the refusal's sentence

 @throws Error when the version was ordered, so a control that expected a refusal fails loudly

 @example
 ```ts
 refusalOfVersion({ version: 'latest' });
 ```
 */
function refusalOfVersion({ version }: { readonly version: string; }): string {
  try {
    releaseAnswersTheRootModes({ version, });
  } catch (error) {
    return (error instanceof NativeGateError) ? error.message : 'a failure that is not a NativeGateError';
  }
  throw new Error(`${JSON.stringify(version,)} was ordered, and no release of this wrapper has that shape`);
}

/**
 Runs the command under test against one fixture.

 @param fixture - the throwaway checkout to install into

 @param args - the arguments after the `--repository` pair

 @returns how the command ended, with its output
 */
async function install({
  fixture,
  args,
  repository = fixture.repository,
}: {
  readonly fixture: InstallFixture;
  readonly args: readonly string[];
  readonly repository?: string;
}) {
  return await runGateCommand({
    program: process.execPath,
    args: [
      installPath,
      '--repository',
      repository,
      ...args,
    ],
    deadlineMilliseconds: testDeadlineMilliseconds,
    environment: fixture.environment,
  });
}

await describe({
  name: 'native:install, which installs a release and samples one commit with it',
  children: [
    it({
      name: 'names the release text an installed wrapper prints',
      fn: async () => {
        expect(wrapperVersionLine({ version: '0.6.1-alpha.10', }),).toBe('monochromatic-git-policy-cli 0.6.1-alpha.10,',);
      },
    }),
    it({
      name: 'names the release text the installed handler prints',
      fn: async () => {
        expect(rootModesVersionLine({ version: '0.6.1-alpha.10', }),).toBe('monochromatic-git-policy-cli zfs-root 0.6.1-alpha.10',);
      },
    }),
    it({
      name: 'asks the root modes of every release from the first one that answers them, and of none before it',
      fn: async () => {
        for (const [version, answers] of rootModesAnswers)
          expect([version, releaseAnswersTheRootModes({ version, }),],).toEqual([version, answers,],);
      },
    }),
    it({
      name: 'keeps the first release that answers the root modes in step with the release list',
      fn: async () => {
        expect(rootModesReleases.length,).toBeGreaterThan(0,);
        expect(rootModesReleases[0],).toBe(rootModesFirstRelease,);
        for (const release of rootModesReleases) {
          expect([release, releaseAnswersTheRootModes({ version: release, }),],).toEqual([release, true,],);
          expect([release, releaseBeforeTheRootModes, compareReleases({
            left: release,
            right: releaseBeforeTheRootModes,
          },) > 0,],).toEqual([release, releaseBeforeTheRootModes, true,],);
        }
      },
    }),
    it({
      name: 'says the floor decides and the list never does, so a release no round adds is answered by its place',
      fn: async () => {
        /**
         The file the list's own sentence lives in, which is the statement this control reads.
         */
        const steps = await readFile(join(import.meta.dirname, 'native-install-steps-the-release-version.ts'), 'utf8',);
        expect(steps,).toContain('The floor alone decides the skip',);
        expect(steps,).not.toContain('is added here when it is released',);
        /**
         A release newer than every entry, which no round has added and no list can name yet.
         */
        const aboveTheList = '0.6.1-alpha.99';
        expect([aboveTheList, releaseAnswersTheRootModes({ version: aboveTheList, }),],).toEqual([aboveTheList, true,],);
        expect(rootModesReleases,).not.toContain(aboveTheList,);
      },
    }),
    it({
      name: 'orders releases the way a rollback moves: prereleases by their identifiers, and a release above its prereleases',
      fn: async () => {
        /**
         Releases whose order a rollback depends on, oldest first.
         */
        const ascending = [
          '0.6.1-alpha.9',
          '0.6.1-alpha.10',
          '0.6.1-alpha.46',
          '0.6.1-alpha.46.beta',
          '0.6.1-beta.1',
          '0.6.1',
          '0.6.2-alpha.1',
          '0.7.0',
        ];
        for (let index = 0; index < (ascending.length - 1); index += 1) {
          /**
           Each step's two releases, the older then the newer.
           */
          const older = ascending[index] ?? '';
          const newer = ascending[index + 1] ?? '';
          expect([older, newer, Math.sign(compareReleases({
            left: older,
            right: newer,
          },)),],).toEqual([older, newer, -1,],);
          expect([older, newer, Math.sign(compareReleases({
            left: newer,
            right: older,
          },)),],).toEqual([older, newer, 1,],);
          expect([older, Math.sign(compareReleases({
            left: older,
            right: older,
          },)),],).toEqual([older, 0,],);
        }
      },
    }),
    it({
      name: 'refuses a version that is not a release it can order, naming what was typed',
      fn: async () => {
        for (const version of notReleaseVersions) {
          /**
           The refusal this version gets, which the helper throws when it gets none.
           */
          const refusal = refusalOfVersion({ version, });
          expect([version, refusal.includes(JSON.stringify(version,)),],).toEqual([version, true,],);
        }
      },
    }),
    it({
      name: 'keeps only the lines of a step that carry its summary, and never more than a screenful',
      fn: async () => {
        /**
         Output with one line the report keeps and many it does not.
         */
        const output = [
          'resolving cargo:monochromatic-git-policy-cli',
          'moved cargo:monochromatic-git-policy-cli 0.6.1-alpha.9 -> 0.6.1-alpha.10',
          'wrote chromapm.lock.json',
          ...Array.from(
            { length: 60, },
            function noisy(_unused, index) {
              return `fetching layer ${String(index)}`;
            }
          ),
        ].join('\n',);
        expect(summaryLinesOf({
          output,
          markers: [
            'moved',
            'wrote',
          ],
        }),).toEqual([
          'moved cargo:monochromatic-git-policy-cli 0.6.1-alpha.9 -> 0.6.1-alpha.10',
          'wrote chromapm.lock.json',
        ],);
        /**
         A step whose every line is a summary, which the report cuts to one screenful.
         */
        const everyLine = Array.from(
          { length: 60, },
          function moved(_unused, index) {
            return `moved tool ${String(index)}`;
          }
        ).join('\n',);
        expect(summaryLinesOf({
          output: everyLine,
          markers: ['moved',],
        }),).toHaveLength(40,);
      },
    }),
    it({
      name: 'reads the newest line of a timing record, and says so when it holds none',
      fn: async () => {
        expect(newestTimingLine({ text: '', }),).toEqual({
          line: '',
          count: 0,
        },);
        expect(newestTimingLine({ text: '{"a":1}\n{"b":2}\n', }),).toEqual({
          line: '{"b":2}',
          count: 2,
        },);
        expect(timingReportLine({
          timing: {
            line: '',
            count: 0,
          },
        }),).toContain('holds no line yet',);
        expect(timingReportLine({
          timing: {
            line: '{"b":2}',
            count: 2,
          },
        }),).toContain('== newest timing line (2 lines in all)\n{"b":2}',);
      },
    }),
    it({
      name: 'writes the moment the journal is read from as journalctl reads it',
      fn: async () => {
        expect(journalSince({ moment: new Date('2026-11-11T18:37:02.123Z'), }),).toBe('2026-11-11 18:37:02 UTC',);
      },
    }),
    it({
      name: 'names the machine-global lock from the config home or the home folder, and reads its row for a tool',
      fn: async () => {
        expect(globalLockPath({ environment: { XDG_CONFIG_HOME: '/x/config', HOME: '/x/home', }, }),).toBe(
          join('/x/config', 'monochromatic-dev', 'toolchain', 'chromapm.lock.json'),
        );
        expect(globalLockPath({ environment: { HOME: '/x/home', }, }),).toBe(
          join('/x/home', '.config', 'monochromatic-dev', 'toolchain', 'chromapm.lock.json'),
        );
        expect(globalLockPath({ environment: { XDG_CONFIG_HOME: '', HOME: '/x/home', }, }),).toBe(
          join('/x/home', '.config', 'monochromatic-dev', 'toolchain', 'chromapm.lock.json'),
        );
        let noFolder = '';
        try {
          globalLockPath({ environment: {}, });
        }
        catch (error) {
          noFolder = (error instanceof NativeGateError) ? error.message : '';
        }
        expect(noFolder,).toContain('neither XDG_CONFIG_HOME nor HOME',);
        expect(globalLockVersion({
          lockPath: '/global/chromapm.lock.json',
          lockText: '',
          toolName: 'cargo:monochromatic-git-policy-cli',
        },),).toBe(NO_GLOBAL_LOCK_ROW,);
        expect(globalLockVersion({
          lockPath: '/global/chromapm.lock.json',
          lockText: `{"tools":{"cargo:monochromatic-git-policy-cli":{"version":"${earlierVersion}"}}}\n`,
          toolName: 'cargo:monochromatic-git-policy-cli',
        },),).toBe(earlierVersion,);
        expect(globalLockVersion({
          lockPath: '/global/chromapm.lock.json',
          lockText: '{"tools":{}}\n',
          toolName: 'cargo:monochromatic-git-policy-cli',
        },),).toBe(NO_GLOBAL_LOCK_ROW,);
        let malformed = '';
        try {
          globalLockVersion({
            lockPath: '/global/chromapm.lock.json',
            lockText: '{',
            toolName: 'cargo:monochromatic-git-policy-cli',
          },);
        }
        catch (error) {
          malformed = (error instanceof NativeGateError) ? error.message : '';
        }
        expect(malformed,).toContain('not JSON this install can read',);
      },
    }),
    it({
      name: 'plans the release resolution, the install and then the lock commit, and names each step',
      fn: async () => {
        /**
         The three steps of one install.
         */
        const steps = installSteps({
          repository: '/repo',
          version: releaseVersion,
        });
        expect(steps.map(function words(step) {
          return stepNameOf({ step, });
        }),).toEqual([
          'pants --no-pantsd run //:chromapm.update -- cargo:monochromatic-git-policy-cli',
          'pants --no-pantsd run //:chromapm.install',
          `git commit --message=chore(toolchain): monochromatic-git-policy-cli ${releaseVersion} -- ${lockFileName}`,
        ],);
        expect(steps.every(function checkout(step) {
          return step.repository === '/repo';
        }),).toBe(true,);
      },
    }),
    it({
      name: 'installs the release, commits the lock it moved, and prints the timing line and the journal of the sample',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { timingLine: recordedTimingLine, },
        });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain('moved cargo:monochromatic-git-policy-cli',);
        expect(printed.stdout,).toContain(`+{"tools":{"cargo:monochromatic-git-policy-cli":"${releaseVersion}"}}`,);
        expect(printed.stdout,).toContain(`installed cargo:monochromatic-git-policy-cli ${releaseVersion}`,);
        expect(printed.stdout,).toContain(wrapperVersionLine({ version: releaseVersion, }),);
        expect(printed.stdout,).toContain(rootModesVersionLine({ version: releaseVersion, }),);
        expect(printed.stdout,).toContain('== the sample commit took ',);
        expect(printed.stdout,).toContain('== newest timing line (',);
        expect(printed.stdout,).toContain('== service journal since the sample commit began',);
        expect(printed.stdout,).toContain('the sample commit was answered',);
        expect(printed.stdout,).toContain(`installed ${releaseVersion} and committed the lock`,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual([
          `chore(toolchain): monochromatic-git-policy-cli ${releaseVersion}`,
          'first',
        ],);
        expect(await fileTextOf({
          repository: fixture.repository,
          name: lockFileName,
        }),).toContain(releaseVersion,);
        /**
         What the fixture recorded of the journal read.
         */
        const journalCalls = await recordedCalls({
          directory: fixture.directory,
          fileName: 'journalctl.jsonl',
        });
        expect(journalCalls,).toHaveLength(1,);
        /**
         The moment the journal is read from, which the install puts in the argument `journalctl` reads.
         */
        const sinceArgument = journalCalls[0]?.find(function isSince(argument) {
          return argument.startsWith('--since=',);
        });
        expect(sinceArgument,).toBeDefined();
        /**
         That moment as a number, parsed from `journalctl`'s own text: `2026-11-12 00:20:23 UTC`.
         */
        const sinceMoment = Date.parse((sinceArgument ?? '')
          .slice('--since='.length)
          .replace(' UTC', 'Z')
          .replace(' ', 'T'));
        expect(Number.isSafeInteger(sinceMoment),).toBe(true,);
        expect(Math.abs(Date.now() - sinceMoment),).toBeLessThan(journalSinceToleranceMilliseconds,);
        for (const identifier of journalIdentifiers)
          expect(journalCalls[0],).toContain(identifier,);
      },
    }),
    it({
      name: 'accepts an older release whose wrapper version line came on standard output',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { versionNoticeStream: 'stdout', },
        });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(wrapperVersionLine({ version: releaseVersion, }),);
        expect(printed.stdout,).toContain(`installed ${releaseVersion} and committed the lock`,);
      },
    }),
    it({
      name: 'moves an older machine-global lock row with chromapm, so the installed release leaves no older-lock warning',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { globalLockVersion: earlierVersion, },
        });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(`moved cargo:monochromatic-git-policy-cli ${earlierVersion} -> ${releaseVersion}`,);
        expect(printed.stdout,).toContain(`== moved ${wrapperToolName} in the machine-global lock from ${earlierVersion} to ${releaseVersion}`,);
        expect(await recordedCalls({
          directory: fixture.directory,
          fileName: 'chromapm.jsonl',
        }),).toEqual([['update', '--global', 'cargo:monochromatic-git-policy-cli',],],);
        const globalLock = await readFile(fixture.globalLockPath, 'utf8',);
        expect(globalLock,).toContain(releaseVersion,);
        expect(globalLock,).not.toContain(earlierVersion,);
      },
    }),
    it({
      name: 'leaves the machine-global lock alone when its row is not older than the release',
      fn: async () => {
        await Promise.all([releaseVersion, '0.6.1-alpha.47',].map(async function check(globalLocked) {
          await using fixture = await createInstallFixture({
            version: releaseVersion,
            options: { globalLockVersion: globalLocked, },
          });
          /**
           The lock text before the install.
           */
          const before = await readFile(fixture.globalLockPath, 'utf8',);
          /**
           How the install ended.
           */
          const printed = await install({
            fixture,
            args: [releaseVersion,],
          });
          expect([globalLocked, printed.status,],).toEqual([globalLocked, 0,],);
          expect(await recordedCalls({
            directory: fixture.directory,
            fileName: 'chromapm.jsonl',
          }),).toHaveLength(0,);
          expect(await readFile(fixture.globalLockPath, 'utf8',),).toBe(before,);
        },),);
      },
    }),
    it({
      name: 'leaves a machine with no machine-global lock alone',
      fn: async () => {
        await using fixture = await createInstallFixture({ version: releaseVersion, });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(await recordedCalls({
          directory: fixture.directory,
          fileName: 'chromapm.jsonl',
        }),).toHaveLength(0,);
      },
    }),
    it({
      name: 'moves an older machine-global lock row even when the repository lock already named the release',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: {
            lockUnchanged: true,
            globalLockVersion: earlierVersion,
          },
        });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(`installed ${releaseVersion}; ${lockFileName} already named it, so nothing was committed`,);
        expect(await recordedCalls({
          directory: fixture.directory,
          fileName: 'chromapm.jsonl',
        }),).toHaveLength(1,);
        expect(await readFile(fixture.globalLockPath, 'utf8',),).toContain(releaseVersion,);
      },
    }),
    it({
      name: 'says nothing was committed when the lock already names the release, and reads no journal',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: earlierVersion,
          options: { lockUnchanged: true, },
        });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [earlierVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(`${lockFileName} did not change`,);
        expect(printed.stdout,).not.toContain('== newest timing line (',);
        expect(printed.stdout,).toContain(`installed ${earlierVersion}; ${lockFileName} already named it, so nothing was committed`,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual(['first',],);
        expect(await recordedCalls({
          directory: fixture.directory,
          fileName: 'journalctl.jsonl',
        }),).toHaveLength(0,);
      },
    }),
    it({
      name: 'commits a lock the update step resolved and an earlier step had already staged',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: {
            lockUnchanged: true,
            stagedLockVersion: releaseVersion,
          },
        });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(`+{"tools":{"cargo:monochromatic-git-policy-cli":"${releaseVersion}"}}`,);
        expect(printed.stdout,).not.toContain(`${lockFileName} did not change`,);
        expect(printed.stdout,).toContain(`installed ${releaseVersion} and committed the lock`,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual([
          `chore(toolchain): monochromatic-git-policy-cli ${releaseVersion}`,
          'first',
        ],);
        expect(await committedFileText({
          repository: fixture.repository,
          name: lockFileName,
        }),).toContain(releaseVersion,);
        // The release's own lock is committed, and nothing of it is left staged.
        expect(await stagedPathNames({ repository: fixture.repository, }),).toEqual([],);
      },
    }),
    it({
      name: 'refuses to commit a lock another process wrote while the release was installed',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { concurrentLockVersion: concurrentlyWrittenVersion, },
        });
        /**
         How the refused install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(1,);
        expect(printed.stderr,).toContain('written by something else',);
        expect(printed.stderr,).toContain('nothing was committed',);
        // The refusal prints what holds the lock now, so a person reads the change that was not committed.
        expect(printed.stdout,).toContain(concurrentlyWrittenVersion,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual(['first',],);
        // The other process's write is left exactly where it is.
        expect(await fileTextOf({
          repository: fixture.repository,
          name: lockFileName,
        }),).toContain(concurrentlyWrittenVersion,);
        expect(await committedFileText({
          repository: fixture.repository,
          name: lockFileName,
        }),).toContain(earlierVersion,);
      },
    }),
    it({
      name: 'says nothing was committed when another install of the release committed the lock first',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { concurrentCommit: true, },
        });
        /**
         How the install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(`installed ${releaseVersion}; ${lockFileName} already named it, so nothing was committed`,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual([
          `chore(toolchain): monochromatic-git-policy-cli ${releaseVersion}`,
          'first',
        ],);
        expect(await committedFileText({
          repository: fixture.repository,
          name: lockFileName,
        }),).toContain(releaseVersion,);
        // No sample commit was made here, so no journal is read for one.
        expect(await recordedCalls({
          directory: fixture.directory,
          fileName: 'journalctl.jsonl',
        }),).toHaveLength(0,);
      },
    }),
    it({
      name: 'refuses when the installed wrapper is not the release asked for, and commits nothing',
      fn: async () => {
        await using fixture = await createInstallFixture({ version: earlierVersion, });
        /**
         How the refused install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(1,);
        expect(printed.stderr,).toContain(`does not name ${releaseVersion}`,);
        expect(printed.stderr,).toContain('pants --no-pantsd run //:chromapm.install',);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual(['first',],);
      },
    }),
    it({
      name: 'refuses when the installed build answers no root modes, and commits nothing',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { withoutRootModes: true, },
        });
        /**
         How the refused install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(1,);
        expect(printed.stderr,).toContain('zfs-root');
        expect(printed.stderr,).toContain('does not answer the root modes');
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual(['first',],);
      },
    }),
    it({
      name: 'installs a release older than the root modes, commits its lock, and prints that release\'s line',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseBeforeTheRootModes,
          options: { withoutRootModes: true, },
        });
        /**
         How the rollback ended.
         */
        const printed = await install({
          fixture,
          args: [releaseBeforeTheRootModes,],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain(wrapperVersionLine({ version: releaseBeforeTheRootModes, }),);
        expect(printed.stdout,).toContain(`${releaseBeforeTheRootModes} is before ${rootModesFirstRelease}`,);
        expect(printed.stdout,).toContain(`installed ${releaseBeforeTheRootModes} and committed the lock`,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual([
          `chore(toolchain): monochromatic-git-policy-cli ${releaseBeforeTheRootModes}`,
          'first',
        ],);
        expect(await committedFileText({
          repository: fixture.repository,
          name: lockFileName,
        }),).toContain(releaseBeforeTheRootModes,);
      },
    }),
    it({
      name: 'refuses a release at or after the root modes whose build answers none of them',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: rootModesFirstRelease,
          options: { withoutRootModes: true, },
        });
        /**
         How the refused install ended.
         */
        const printed = await install({
          fixture,
          args: [rootModesFirstRelease,],
        });
        expect(printed.status,).toBe(1,);
        expect(printed.stderr,).toContain('does not answer the root modes',);
        expect(printed.stderr,).toContain(rootModesFirstRelease,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual(['first',],);
      },
    }),
    it({
      name: 'names the step and its own last lines when a step fails, before the installed version is read',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { failStep: 'update', },
        });
        /**
         How the refused install ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
        });
        expect(printed.status,).toBe(1,);
        expect(printed.stderr,).toContain('the step pants --no-pantsd run //:chromapm.update -- cargo:monochromatic-git-policy-cli did not succeed',);
        expect(printed.stderr,).toContain('pants --no-pantsd failed with status 1',);
        expect(printed.stderr,).toContain('the registry refused the resolution',);
        expect(printed.stdout,).not.toContain('git version',);
      },
    }),
    it({
      name: 'prints what it would do and changes nothing when it is a dry run',
      fn: async () => {
        await using fixture = await createInstallFixture({ version: releaseVersion, });
        /**
         How the dry run ended.
         */
        const printed = await install({
          fixture,
          args: [
            '--dry-run',
            releaseVersion,
          ],
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain('would, in',);
        expect(printed.stdout,).toContain('pants --no-pantsd run //:chromapm.update',);
        expect(printed.stdout,).toContain('pants --no-pantsd run //:chromapm.install',);
        expect(printed.stdout,).toContain('git commit',);
        expect(await recordedCalls({
          directory: fixture.directory,
          fileName: 'pants.jsonl',
        }),).toHaveLength(0,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual(['first',],);
        expect(await fileTextOf({
          repository: fixture.repository,
          name: lockFileName,
        }),).toContain(earlierVersion,);
      },
    }),
    it({
      name: 'refuses a command line that names no release, or two',
      fn: async () => {
        await using fixture = await createInstallFixture({ version: releaseVersion, });
        /**
         A run with no release at all.
         */
        const none = await install({
          fixture,
          args: [],
        });
        expect(none.status,).toBe(1,);
        expect(none.stderr,).toContain('needs the release to install',);
        /**
         A run that names two releases.
         */
        const two = await install({
          fixture,
          args: [releaseVersion, earlierVersion,],
        });
        expect(two.status,).toBe(1,);
        expect(two.stderr,).toContain('is a second',);
      },
    }),
    it({
      name: 'refuses an option it does not take, instead of reading it as a release',
      fn: async () => {
        await using fixture = await createInstallFixture({ version: releaseVersion, });
        /**
         How the refused run ended.
         */
        const printed = await install({
          fixture,
          args: [
            '--releaze',
            releaseVersion,
          ],
        });
        expect(printed.status,).toBe(1,);
        expect(printed.stderr,).toContain('--releaze',);
        expect(printed.stderr,).toContain('This command takes --repository, --deadline-seconds, --dry-run',);
      },
    }),
    it({
      name: 'refuses a deadline that would not bound a step, before any step runs',
      fn: async () => {
        await using fixture = await createInstallFixture({ version: releaseVersion, });
        /**
         The refusal a zero deadline gets.
         */
        const zero = await install({
          fixture,
          args: [
            '--deadline-seconds',
            '0',
            releaseVersion,
          ],
        });
        expect(zero.status,).toBe(1,);
        expect(zero.stderr,).toContain('--deadline-seconds 0',);
        expect(zero.stderr,).toContain('leaves a command with no deadline at all',);
        /**
         The refusal a deadline longer than Node's timers honour gets.
         */
        const oversized = await install({
          fixture,
          args: [
            '--deadline-seconds',
            '2147484',
            releaseVersion,
          ],
        });
        expect(oversized.status,).toBe(1,);
        expect(oversized.stderr,).toContain('2147483 seconds',);
        // Neither refusal may start a step: a bound that does not bound is found before the first one.
        expect(await recordedCalls({
          directory: fixture.directory,
          fileName: 'pants.jsonl',
        }),).toHaveLength(0,);
        expect(await commitSubjects({ repository: fixture.repository, }),).toEqual(['first',],);
      },
    }),
    it({
      name: 'reads the timing record beside the common Git directory, which a linked worktree does not hold itself',
      fn: async () => {
        await using fixture = await createInstallFixture({
          version: releaseVersion,
          options: { timingLine: recordedTimingLine, },
        });
        /**
         A worktree of the fixture, whose own `.git` is a file naming the common directory the record sits in.
         */
        const worktree = join(
          fixture.directory,
          'worktree',
        );
        await fixtureGit({
          directory: fixture.repository,
          args: [
            'worktree',
            'add',
            '--quiet',
            '--detach',
            worktree,
          ],
        });
        /**
         How the install in that worktree ended.
         */
        const printed = await install({
          fixture,
          args: [releaseVersion,],
          repository: worktree,
        });
        expect(printed.status,).toBe(0,);
        expect(printed.stdout,).toContain('== newest timing line (',);
        expect(printed.stdout,).not.toContain('holds no line yet',);
      },
    }),
  ],
});
