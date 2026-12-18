/**
 Controls for the wrapper's release smoke checks: each of the three routes passes on a build that answers as the release
 did, and each fails in its own one way.

 A failing control asserts the reason a person reads, not only the count of findings: a route that refused everything
 would fail these controls as well, and the sentence is what tells a release engineer what to rebuild.

 The stand-in these controls run is `stand-in-wrapper-for-release-smoke-tests.ts`, whose passing answers are copied from
 release `0.6.1-alpha.55` and which says where.
 */
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  archiveExecutableName,
  extractReleaseArchive,
} from './native-release-smoke-archive.ts';
import {
  carriesLine,
  helpLinePrefix,
  runReleaseSmokeChecks,
  rootModeVersionLinePrefix,
  routeNames,
  type SmokeCheck,
  type SmokeFinding,
  carriesExactLine,
  smokeChecks,
  zedletStartName,
} from './native-release-smoke-checks.ts';
import { createReleaseArchive, } from './release-archive-for-tests.ts';
import {
  capturedCommandWord,
  capturedHelpLine,
  capturedReleaseVersion,
  capturedRootModeGroupWord,
  capturedWrapperVersionLine,
  createStandInWrapper,
  goodAnswers,
  type StandInSmokeAnswers,
} from './stand-in-wrapper-for-release-smoke-tests.ts';

//region The archive the release publishes, staged as the packaging step stages it

/**
 The archive name a control stages, which is the shape the release publishes for this machine.
 */
const releaseArchiveName = 'monochromatic-git-policy-cli-0.6.1-alpha.55-x86_64-unknown-linux-gnu.tar.gz';

//region Fixtures

/**
 Scratch parent of every fixture directory, never the system temporary directory (`AGENTS.md`, rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 The folder one run links the ZED history event's name into.
 */
type LinkFolder = AsyncDisposable & {
  /**
   Path of the folder.
   */
  readonly path: string;
};

/**
 Makes the folder one run links the ZED history event's name into.

 @returns the folder; declare it with `await using`

 @example
 ```ts
 await using links = await createLinkFolder();
 ```
 */
async function createLinkFolder(): Promise<LinkFolder> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The folder this control links into, which keeps two runs of one control apart.
   */
  const path = await mkdtemp(join(
    scratchParent,
    'git-policy-release-smoke-links-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Runs the three routes of one stand-in and answers what refused.

 @param answers - what the stand-in answers, which is the passing capture unless the control changes one field

 @returns every refusal, in route order

 @example
 ```ts
 await findingsOf({ answers: { ...goodAnswers, helpStatus: 1 } });
 ```
 */
async function findingsOf({ answers, expectedVersion, }: {
  readonly answers: StandInSmokeAnswers;
  readonly expectedVersion?: string;
},): Promise<readonly SmokeFinding[]> {
  await using wrapper = await createStandInWrapper({ answers, },);
  await using links = await createLinkFolder();
  /**
   What the three routes refused, read before the two fixtures are disposed of: a promise returned from a function that
   awaits nothing would let its folder go while its routes still run.
   */
  const verdict = await runReleaseSmokeChecks({
    binaryPath: wrapper.programPath,
    linkDirectory: links.path,
    runCommand: wrapper.runCommand,
    ...(expectedVersion === undefined ? {} : { expectedVersion, }),
  },);
  return verdict.refused;
}

/**
 The route names one binary's three checks carry.

 @returns the names, in the order the step runs the routes

 @example
 ```ts
 const names = routeNamesOfOneBuild();
 ```
 */
function routeNamesOfOneBuild(): readonly string[] {
  return smokeChecks({
    programPath: `/w/bin/${archiveExecutableName}`,
    linkPath: join(
      '/w/links',
      zedletStartName,
    ),
  },)
    .map(function name(check: SmokeCheck,) {
      return check.name;
    },);
}

//endregion

await describe({
  name: '',
  children: [
    //region The lines a route must carry

    describe({
      name: carriesLine.name,
      children: [
        it({
          name: 'finds the required line anywhere in either output stream',
          fn: async () => {
            expect(carriesLine({
              outcome: {
                stdout: `${capturedHelpLine}\n`,
                stderr: '',
              },
              prefix: helpLinePrefix,
            },),).toBe(true,);
            expect(carriesLine({
              outcome: {
                stdout: '',
                stderr: `a first line\n${capturedHelpLine}\n`,
              },
              prefix: helpLinePrefix,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a longer first word that only begins with the required line',
          fn: async () => {
            expect(carriesLine({
              outcome: {
                stdout: 'monochromatic-git-policy-cli zfs-root-other 0.6.1-alpha.55\n',
                stderr: '',
              },
              prefix: rootModeVersionLinePrefix,
            },),).toBe(false,);
            expect(carriesLine({
              outcome: {
                stdout: '',
                stderr: '',
              },
              prefix: rootModeVersionLinePrefix,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a line split across the two streams',
          fn: async () => {
            expect(carriesLine({
              outcome: {
                stdout: 'Usage: git ',
                stderr: 'monochromatic-git-policy-cli <command> [options]\n',
              },
              prefix: helpLinePrefix,
            },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: carriesExactLine.name,
      children: [
        it({
          name: 'finds the exact line in either output stream and refuses a split line',
          fn: async () => {
            expect(carriesExactLine({
              outcome: {
                stdout: `${capturedHelpLine}\n`,
                stderr: '',
              },
              line: capturedHelpLine,
            },),).toBe(true,);
            expect(carriesExactLine({
              outcome: {
                stdout: '',
                stderr: `${capturedHelpLine}\n`,
              },
              line: capturedHelpLine,
            },),).toBe(true,);
            expect(carriesExactLine({
              outcome: {
                stdout: 'Usage: git ',
                stderr: 'monochromatic-git-policy-cli <command> [options]\n',
              },
              line: capturedHelpLine,
            },),).toBe(false,);
          },
        },),
      ],
    },),

    describe({
      name: smokeChecks.name,
      children: [
        it({
          name: 'names the three routes: the help, the ZED history event\'s name and the root modes\' words',
          fn: async () => {
            expect(routeNamesOfOneBuild(),).toStrictEqual([
              routeNames.help,
              routeNames.zedletName,
              routeNames.rootModeWords,
            ],);
          },
        },),
        it({
          name: 'spells the ZED history event\'s name exactly as the wrapper compares it',
          fn: async () => {
            /**
             The wrapper's own module for the two selectors, which is the constant the release's start names are read
             from.
             */
            const source = await readFile(
              new URL('../src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/root_mode_names.rs', import.meta.url,),
              'utf8',
            );
            expect(source,).toContain(`pub const ZEDLET_START_NAME: &str = "${zedletStartName}";`,);
          },
        },),
        it({
          name: 'runs each selector through the words and the program the selector is spelled with',
          fn: async () => {
            /**
             The routes of one binary, which this control reads one by one.
             */
            const checks = smokeChecks({
              programPath: '/w/bin/monochromatic-git-policy-cli',
              linkPath: join(
                '/w/links',
                zedletStartName,
              ),
            },);
            expect(checks[0]?.arguments,).toStrictEqual([
              'monochromatic-git-policy-cli',
              '--help',
            ],);
            expect(checks[0]?.requiredLinePrefix,).toBe(helpLinePrefix,);
            expect(checks[1]?.program,).toBe(join(
              '/w/links',
              zedletStartName,
            ),);
            expect(checks[1]?.arguments,).toStrictEqual(['--version',],);
            expect(checks[1]?.requiredLinePrefix,).toBe(rootModeVersionLinePrefix,);
            expect(checks[2]?.program,).toBe('/w/bin/monochromatic-git-policy-cli',);
            expect(checks[2]?.arguments,).toStrictEqual([
              'monochromatic-git-policy-cli',
              'zfs-root',
              '--version',
            ],);
            expect(checks[2]?.requiredLinePrefix,).toBe(rootModeVersionLinePrefix,);
          },
        },),
      ],
    },),

    //endregion

    //region A build that answers as the release did

    describe({
      name: runReleaseSmokeChecks.name,
      children: [
        it({
          name: 'passes a build whose three routes answer the lines the release printed',
          fn: async () => {
            expect(await findingsOf({ answers: goodAnswers, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a build that writes its three answer lines on standard error',
          fn: async () => {
            expect(await findingsOf({
              answers: {
                ...goodAnswers,
                lineStream: 'stderr',
              },
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'passes a build that names the release the call expects, on both root-mode routes',
          fn: async () => {
            expect(await findingsOf({
              answers: goodAnswers,
              expectedVersion: capturedReleaseVersion,
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses a build whose root-mode routes carry another release\'s version after the mode word',
          fn: async () => {
            /**
             The line a build that kept both selectors and lost only its version answers, which the prefix alone would
             pass.
             */
            const otherRelease = `${capturedCommandWord} ${capturedRootModeGroupWord} 0.0.0-not-the-release`;
            /**
             What refused, which is both root-mode routes and never the help.
             */
            const findings = await findingsOf({
              answers: {
                ...goodAnswers,
                zedletVersionLine: otherRelease,
                rootModeVersionLine: otherRelease,
              },
              expectedVersion: capturedReleaseVersion,
            },);
            expect(findings,).toHaveLength(2,);
            expect(findings.map(function routeOf(finding,) {
              return finding.name;
            },),).toStrictEqual([
              routeNames.zedletName,
              routeNames.rootModeWords,
            ],);
            expect(findings[0]?.reason,).toContain(`printed no line equal to "${rootModeVersionLinePrefix}${capturedReleaseVersion}"`,);
            expect(findings[0]?.reason,).toContain(otherRelease,);
          },
        },),
        it({
          name: 'refuses a help line that names the program without `git`, and quotes what it printed',
          fn: async () => {
            /**
             What refused, which is one finding about the help route.
             */
            const findings = await findingsOf({
              answers: {
                ...goodAnswers,
                helpLine: 'Usage: monochromatic-git-policy-cli <command> [options]',
              },
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.name,).toBe(routeNames.help,);
            expect(findings[0]?.reason,).toContain(`printed no line starting "${helpLinePrefix}"`,);
            expect(findings[0]?.reason,).toContain('Usage: monochromatic-git-policy-cli',);
          },
        },),
        it({
          name: 'refuses a help route that printed the line and exited nonzero, naming its status',
          fn: async () => {
            /**
             What refused, which is one finding about the help route's exit status.
             */
            const findings = await findingsOf({
              answers: {
                ...goodAnswers,
                helpStatus: 1,
              },
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.name,).toBe(routeNames.help,);
            expect(findings[0]?.reason,).toContain('exited with status 1',);
          },
        },),
        it({
          name: 'refuses a start under the ZED history event\'s name that answers the wrapper\'s own version',
          fn: async () => {
            /**
             What refused, which is the name's route answering the line a real build answers with no selector at all.
             */
            const findings = await findingsOf({
              answers: {
                ...goodAnswers,
                zedletVersionLine: capturedWrapperVersionLine,
              },
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.name,).toBe(routeNames.zedletName,);
            expect(findings[0]?.reason,).toContain(capturedWrapperVersionLine,);
          },
        },),
        it({
          name: 'refuses the root modes\' words answering the mode word with no version after it',
          fn: async () => {
            /**
             What refused, which is the words route's line without the version the install compares.
             */
            const findings = await findingsOf({
              answers: {
                ...goodAnswers,
                rootModeVersionLine: 'monochromatic-git-policy-cli zfs-root',
              },
            },);
            expect(findings,).toHaveLength(1,);
            expect(findings[0]?.name,).toBe(routeNames.rootModeWords,);
            expect(findings[0]?.reason,).toContain(`printed no line starting "${rootModeVersionLinePrefix}"`,);
            expect(findings[0]?.reason,).toContain('monochromatic-git-policy-cli zfs-root',);
          },
        },),
      ],
    },),

    //endregion

    //region The gate this program is

    describe({
      name: 'the release workflow',
      children: [
        it({
          name: 'runs this program in the step that decides whether a built wrapper is published',
          fn: async () => {
            /**
             The workflow whose `gpc-build-binary` job builds and packages the release's archive.
             */
            const workflow = await readFile(
              new URL('../../../../.github/workflows/cargo-publish.yml', import.meta.url,),
              'utf8',
            );
            expect(workflow,).toContain('name: Smoke-run the binaries',);
            expect(workflow,).toContain(
              'run: node package/git-policy/cli/bin/native-release-smoke.ts --binary',
            );
            // The release the job detected in `Cargo.toml`, which the two root-mode routes must report: a step that
            // lost this word would check the mode words alone and pass a build naming another release.
            expect(workflow,).toContain('--version "$VERSION"',);
          },
        },),
      ],
    },),

    //endregion

    //region A good archive of the release build

    describe({
      name: `${runReleaseSmokeChecks.name} over a release archive`,
      children: [
        it({
          name: 'passes the executable an archive holds, when it answers the three lines the release printed',
          fn: async () => {
            await using wrapper = await createStandInWrapper({ answers: goodAnswers, },);
            await using links = await createLinkFolder();
            /**
             The archive a release publishes, staged as the packaging step stages it.
             */
            const { archivePath, } = await createReleaseArchive({
              parentFolder: links.path,
              archiveName: releaseArchiveName,
              entries: [
                {
                  kind: 'executable',
                  relativePath: archiveExecutableName,
                  wrapper,
                },
                {
                  kind: 'text',
                  relativePath: 'README.md',
                  text: '# the crate\'s README, which the packaging step copies beside the executable\n',
                },
              ],
            },);
            await using extracted = await extractReleaseArchive({
              archivePath,
              parentFolder: links.path,
            },);
            expect((await runReleaseSmokeChecks({
              binaryPath: extracted.executablePath,
              linkDirectory: links.path,
              runCommand: wrapper.runCommand,
            },)).refused,).toStrictEqual([],);
          },
        },),
      ],
    },),

    //endregion

    //region Input that is not an executable

    describe({
      name: `${runReleaseSmokeChecks.name} refuses a path where no executable is`,
      children: [
        it({
          name: 'answers one sentence about the input, and starts no route',
          fn: async () => {
            await using links = await createLinkFolder();
            /**
             What the missing binary refused with, which is thrown rather than answered as a route's failure.
             */
            let caught: unknown;
            try {
              await runReleaseSmokeChecks({
                binaryPath: join(
                  links.path,
                  'no-such-executable',
                ),
                linkDirectory: links.path,
                runCommand: async function neverRuns() {
                  throw new Error('no route is started for a path that is not a file');
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).name,).toBe('NativeReleaseSmokeError',);
            expect((caught as Error).message,).toContain('which is not a file',);
          },
        },),
      ],
    },),

    //endregion
  ],
},);
