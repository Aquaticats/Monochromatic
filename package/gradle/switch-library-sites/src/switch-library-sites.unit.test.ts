/**
 The script against two stand-in sites on this machine, under the Gradle of each build that applies it: whichever of the
 two sites misbehaves, and however, the build goes on with the other; what neither gives fails with a message naming both.
 Also times what the script costs a build, against the same build without it, and times the wait a silent first site
 costs.

 Needs a JDK (`JAVA_HOME`, or `java`, `javac` and `jar` on `PATH`) and each build's Gradle, which its wrapper fetches
 when it is not there. Nothing here leaves this machine but that.

 @module
 */

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  gradleProgramOf,
  run,
} from './gradle-of-a-build.ts';
import {
  BUILDS,
  SCRIPT,
  SITE_TIMEOUT_MILLISECONDS,
  siteArgumentsOf,
  writeStandInBuild,
} from './stand-in-gradle-build.ts';
import { standInLibraries, } from './stand-in-libraries.ts';
import {
  type SiteBehaviour,
  startRedirectingSite,
  startStandInSite,
} from './stand-in-library-sites.ts';

/**
 How long one build may take: a cold Gradle compiles its scripts first, and a site that hangs is waited for.
 */
const BUILD_TIMEOUT_MILLISECONDS = 300_000;

/**
 Which build's script cost the speed test times: the Android app's, whose wrapper runs Gradle 9.9.3, the version the
 README measured the compiled script under.
 */
const TIMED_BUILD = 'androidApp';

/**
 Most the build with the script may take, as a multiple of the same build without it, timed in turns in one Gradle
 daemon while both stand-in sites serve at once.

 One and a half times the highest ratio measured on unchanged code, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud machine size and spread are recorded beside this constant after the five
 runs of this test.
 */
const MOST_TIMES_WITHOUT_SCRIPT = 2;

/**
 Share of the declared read timeout the build must wait at least before asking the second site, so a build that did not
 wait for the silent site cannot pass.
 */
const LEAST_SHARE_OF_TIMEOUT_WAITED = 0.9;

/**
 Most the build may wait beyond the declared read timeout before asking the second site, so a wait that doubled cannot
 pass.
 */
const MOST_SHARE_OF_TIMEOUT_WAITED = 1.5;

/**
 The ways a site can fail to answer at all, each of which must send the question to the other site.
 */
const FAILURES = [
  'refuses 429',
  'refuses 500',
  'closes',
  'hangs',
] as const;

/**
 A dependency only the second site has.
 */
const NEWER = 'test.standin:newer:1.0';

/**
 A dependency neither site has.
 */
const NOWHERE = 'test.standin:nothing:1.0';

/**
 The words the script prints when it starts asking the second site first.
 */
const TURNS = 'first for the rest of this build';

/**
 How a folder a Gradle daemon worked in is removed: the daemon may still be writing into it for a moment after its build
 or its stop, which the removal waits out.
 */
const REMOVAL = {
  recursive: true,
  force: true,
  maxRetries: 10,
  retryDelay: 500,
} as const;

/**
 Where scratch for these builds goes.
 */
const SCRATCH = join(
  homedir(),
  'temp',
  'agent',
);
await mkdir(
  SCRATCH,
  { recursive: true, },
);

/**
 Reads one of Gradle's profile report durations as milliseconds. `formatDurationVeryTerse` writes whole days, hours,
 minutes and seconds with fractional seconds, as `1m2.345s` or `0.512s`.

 @param duration - the duration text Gradle wrote

 @returns the duration in milliseconds

 @throws {@link Error} When the text is not a duration Gradle's terse format writes

 @example
 ```ts
 parseProfileDuration('1m2.345s',); // 62345
 ```
 */
function parseProfileDuration(duration: string,): number {
  /**
   Total milliseconds read so far.
   */
  let total = 0;
  /**
   Digits of the number being read.
   */
  let number = '';
  /**
   Position in the duration text.
   */
  let index = 0;
  while (index < duration.length) {
    /**
     Character at the current position.
     */
    const character = duration[index] ?? '';
    if (character === '.' || (character >= '0' && character <= '9')) {
      number += character;
      index += 1;
      continue;
    }
    if (number === '') throw new Error(`Gradle's profile duration has no number before '${character}': ${duration}`,);
    /**
     Number just read.
     */
    const value = Number(number,);
    if (character === 'd') {
      total += value * 86_400_000;
      index += 1;
    }
    else if (character === 'h') {
      total += value * 3_600_000;
      index += 1;
    }
    else if (character === 'm' && duration[index + 1] === 's') {
      total += value;
      index += 2;
    }
    else if (character === 'm') {
      total += value * 60_000;
      index += 1;
    }
    else if (character === 's') {
      total += value * 1_000;
      index += 1;
    }
    else throw new Error(`Gradle's profile duration has an unknown unit '${character}': ${duration}`,);
    number = '';
  }
  if (number !== '') throw new Error(`Gradle's profile duration ends in a number with no unit: ${duration}`,);
  return total;
}

/**
 Reads Gradle's own total build time, in milliseconds, from the profile report of one build.

 @param report - content of the profile HTML report

 @returns total build time in milliseconds

 @throws {@link Error} When the report has no total build time

 @example
 ```ts
 totalBuildTimeMilliseconds('<tr><td>Total Build Time</td><td class="numeric">1.234s</td></tr>',); // 1234
 ```
 */
function totalBuildTimeMilliseconds(report: string,): number {
  /**
   Where the row label stands.
   */
  const label = report.indexOf('Total Build Time',);
  if (label === -1) throw new Error('Gradle\'s profile report holds no Total Build Time row',);
  /**
   Opening of the numeric cell that follows the label.
   */
  const cell = 'class="numeric">';
  /**
   Where the cell starts.
   */
  const cellStart = report.indexOf(cell, label,);
  if (cellStart === -1) throw new Error('Gradle\'s profile report holds no numeric cell after Total Build Time',);
  /**
   Where the cell's text starts.
   */
  const textStart = cellStart + cell.length;
  /**
   Where the cell's text ends.
   */
  const textEnd = report.indexOf('<', textStart,);
  if (textEnd === -1) throw new Error('Gradle\'s profile report ends inside the Total Build Time cell',);
  return parseProfileDuration(report.slice(textStart, textEnd,),);
}

/**
 What one case gets: the builds of one Gradle against two sites.

 @param build - folder of the build whose Gradle runs the cases

 @returns the sites, a build runner and the way to put everything away

 @example
 ```ts
 const stage = await stageFor(BUILDS.kotlinLinter,);
 ```
 */
async function stageFor(build: string,) {
  /**
   Everything this Gradle's cases write.
   */
  const folder = await mkdtemp(join(
    SCRATCH,
    'switch-library-sites-test-',
  ),);
  /**
   The `gradle` program of this build's wrapper.
   */
  const program = await gradleProgramOf(build,);
  /**
   A Gradle user home of its own, so that nothing is already downloaded and no other build's daemon is used.
   */
  const userHome = join(
    folder,
    'gradle-user-home',
  );
  await mkdir(userHome,);
  await writeFile(
    join(
      userHome,
      'gradle.properties',
    ),
    'org.gradle.jvmargs=-Xmx1g\n',
  );
  /**
   What the sites hold.
   */
  const libraries = await standInLibraries({
    folder,
    program,
  },);
  /**
   The site asked first.
   */
  const first = await startStandInSite({ files: libraries.first, },);
  /**
   The site asked second.
   */
  const second = await startStandInSite({ files: libraries.second, },);
  /**
   A repository that sends every request on to the site asked second, which stands for Maven Central.
   */
  const portal = await startRedirectingSite({ target: second.address, },);
  /**
   The build that downloads from them.
   */
  const project = join(
    folder,
    'build',
  );
  await writeStandInBuild({
    folder: project,
    address: first.address,
  },);
  return {
    first,
    second,
    portal,
    /**
     The line a passing build prints for its dependency.
     */
    resolved: `resolved=[lib-1.0.jar:${String(libraries.libraryBytes,)}]`,
    /**
     Runs the build with nothing downloaded yet.
     */
    async build({
      firstBehaves,
      secondBehaves,
      extra = [],
    }: {
      readonly firstBehaves: SiteBehaviour;
      readonly secondBehaves: SiteBehaviour;
      readonly extra?: readonly string[];
    },) {
      first.behave(firstBehaves,);
      second.behave(secondBehaves,);
      await Promise.all([
        join(
          userHome,
          'caches',
          'modules-2',
        ),
        join(
          project,
          '.gradle',
        ),
        join(
          project,
          'build',
        ),
      ].map(async function remove(path: string,): Promise<void> {
        await rm(
          path,
          REMOVAL,
        );
      },),);
      return await run({
        file: program,
        args: [
          'resolve',
          '--console=plain',
          ...siteArgumentsOf([
            first.address,
            second.address,
          ],),
          ...extra,
        ],
        cwd: project,
        environment: { GRADLE_USER_HOME: userHome, },
      },);
    },
    /**
     Runs the same small build with both sites serving at once, with or without the script, and answers Gradle's own
     total build time together with what it printed.

     @param withScript - whether the settings file applies the script

     @returns whether it passed, what it printed and its total build time in milliseconds
     */
    async timedBuild({ withScript, }: { readonly withScript: boolean; },): Promise<{
      readonly passed: boolean;
      readonly output: string;
      readonly totalBuildMilliseconds: number;
    }> {
      first.behave('serves',);
      second.behave('serves',);
      await Promise.all([
        join(
          userHome,
          'caches',
          'modules-2',
        ),
        join(
          project,
          '.gradle',
        ),
        join(
          project,
          'build',
        ),
      ].map(async function remove(path: string,): Promise<void> {
        await rm(
          path,
          REMOVAL,
        );
      },),);
      /**
       What the build did.
       */
      const ended = await run({
        file: program,
        args: [
          'resolve',
          '--console=plain',
          '--profile',
          ...siteArgumentsOf([
            first.address,
            second.address,
          ],),
          ...(withScript ? [] : ['-Dstandin.withoutScript=true',]),
        ],
        cwd: project,
        environment: { GRADLE_USER_HOME: userHome, },
      },);
      /**
       Folder Gradle writes its profile report into.
       */
      const profileFolder = join(
        project,
        'build',
        'reports',
        'profile',
      );
      /**
       The one profile report this build wrote.
       */
      const reportName = (await readdir(profileFolder,)).find(function isHtml(name: string,): boolean {
        return name.endsWith('.html',);
      },);
      if (reportName === undefined) throw new Error(`Gradle wrote no HTML profile report in ${profileFolder}`,);
      return {
        passed: ended.passed,
        output: ended.output,
        totalBuildMilliseconds: totalBuildTimeMilliseconds(await readFile(
          join(
            profileFolder,
            reportName,
          ),
          'utf8',
        ),),
      };
    },
    /**
     Stops the daemon and the sites and removes the folder.
     */
    async [Symbol.asyncDispose](): Promise<void> {
      await run({
        file: program,
        args: ['--stop',],
        cwd: project,
        environment: { GRADLE_USER_HOME: userHome, },
      },);
      await Promise.all([
        first.close(),
        second.close(),
        portal.close(),
      ],);
      await rm(
        folder,
        REMOVAL,
      );
    },
  };
}

/**
 The cases of one Gradle.

 @param name - what the Gradle's build is

 @param stage - its sites and runner

 @returns the suite

 @example
 ```ts
 casesOf({ name: 'kotlinLinter', stage, });
 ```
 */
function casesOf({
  name,
  stage,
}: {
  readonly name: string;
  readonly stage: Awaited<ReturnType<typeof stageFor>>;
},) {
  /**
   Both sites' addresses, which a failure must name.
   */
  const addresses = [
    stage.first
      .address,
    stage.second
      .address,
  ];
  return describe({
    name,
    concurrency: 1,
    children: [
      it({
        name: 'fails on a refusing first site without the script, which shows the stand-in can fail a build',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'serves',
            extra: ['-Dstandin.withoutScript=true',],
          },);
          expect(ended.passed,).toBe(false,);
          expect(stage.second
            .requests(),).toStrictEqual([],);
        },
      },),
      it({
        name: 'says nothing and passes when nothing refuses',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'serves',
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output,).not
            .toContain('library sites:',);
        },
      },),
      ...[
        ...FAILURES,
        'breaks off' as const,
      ].map(function firstFails(behaviour: SiteBehaviour,) {
        return it({
          name: `gets everything from the second site, and soon asks it first, when the first ${behaviour}`,
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            const ended = await stage.build({
              firstBehaves: behaviour,
              secondBehaves: 'serves',
            },);
            expect(ended.output,).toContain(stage.resolved,);
            expect(ended.output,).toContain(`asking ${stage.second
              .address} ${TURNS}`,);
            expect(new Set(stage.first
              .requests(),).size,).toBeLessThan(new Set(stage.second
                .requests(),).size,);
          },
        },);
      },),
      ...FAILURES.map(function secondFails(behaviour: SiteBehaviour,) {
        return it({
          name: `passes on the first site alone when the second ${behaviour}`,
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            const ended = await stage.build({
              firstBehaves: 'serves',
              secondBehaves: behaviour,
            },);
            expect(ended.output,).toContain(stage.resolved,);
          },
        },);
      },),
      ...FAILURES.map(function onlyOnTheFailingSecond(behaviour: SiteBehaviour,) {
        return it({
          name: `fails naming the library and both sites when only the second has it and ${behaviour}`,
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            const ended = await stage.build({
              firstBehaves: 'serves',
              secondBehaves: behaviour,
              extra: [`-Dstandin.alsoAsk=${NEWER}`,],
            },);
            expect(ended.passed,).toBe(false,);
            // Refused, and not "not found": the copy's "not there" about a release it may not have yet settles nothing.
            expect(ended.output,).not
              .toContain(`Could not find ${NEWER}`,);
            for (const named of [NEWER, 'test/standin/newer/1.0/newer-1.0.pom', ...addresses,])
              expect(ended.output,).toContain(named,);
          },
        },);
      },),
      it({
        name: 'gets from the second site what the first does not have',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'serves',
            extra: [`-Dstandin.alsoAsk=${NEWER}`,],
          },);
          expect(ended.passed,).toBe(true,);
          expect(ended.output,).toContain('newer-1.0.jar',);
        },
      },),
      it({
        name: 'fails naming the library and both sites when neither has it',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'serves',
            extra: [`-Dstandin.alsoAsk=${NOWHERE}`,],
          },);
          expect(ended.passed,).toBe(false,);
          for (const named of [NOWHERE, 'neither site has test/standin/nothing/1.0/nothing-1.0.pom', ...addresses,])
            expect(ended.output,).toContain(named,);
        },
      },),
      it({
        name: 'fails naming both sites when both refuse',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'refuses 500',
          },);
          expect(ended.passed,).toBe(false,);
          for (const named of ['library sites: not served:', ...addresses,]) expect(ended.output,).toContain(named,);
        },
      },),
      it({
        name: 'names both sites in the error of a file both refuse',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses files',
            secondBehaves: 'refuses files',
          },);
          expect(ended.passed,).toBe(false,);
          expect(ended.output,).toContain('No library site served test/standin/',);
        },
      },),
      it({
        name: 'gets files from the second site when the first refuses files alone',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses files',
            secondBehaves: 'serves',
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output,).toContain('served it',);
        },
      },),
      it({
        name: 'goes on with the second site when the first starts refusing in the middle of a build',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses after two',
            secondBehaves: 'serves',
          },);
          expect(ended.output,).toContain(stage.resolved,);
        },
      },),
      it({
        name: 'fails without the script on a plugin repository that leads to a refusing Maven Central',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'refuses 429',
            extra: [
              '-Dstandin.withoutScript=true',
              `-Dstandin.portal=${stage.portal
                .address}`,
            ],
          },);
          expect(ended.passed,).toBe(false,);
        },
      },),
      it({
        name: 'gets from the copy what a plugin repository led to a refusing Maven Central for',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'serves',
            secondBehaves: 'refuses 429',
            extra: [`-Dstandin.portal=${stage.portal
              .address}`,],
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output,).toContain('led to Maven Central',);
        },
      },),
      it({
        name: 'works from an init script alone, as a machine would hold it',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'serves',
            extra: [
              '-Dstandin.withoutScript=true',
              '--init-script',
              SCRIPT,
            ],
          },);
          expect(ended.output,).toContain(stage.resolved,);
        },
      },),
      it({
        name: 'switches in one layer when an init script and the settings file both bring it',
        timeout: BUILD_TIMEOUT_MILLISECONDS,
        fn: async () => {
          const ended = await stage.build({
            firstBehaves: 'refuses 429',
            secondBehaves: 'serves',
            extra: [
              '--init-script',
              SCRIPT,
            ],
          },);
          expect(ended.output,).toContain(stage.resolved,);
          expect(ended.output
            .split(TURNS,)
            .length - 1,).toBe(1,);
        },
      },),
      ...(name === TIMED_BUILD ? [
        it({
          name: 'waits the read timeout it declares before asking the second site when the first never answers',
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            const ended = await stage.build({
              firstBehaves: 'hangs',
              secondBehaves: 'serves',
            },);
            expect(ended.output,).toContain(stage.resolved,);
            /**
             When the silent first site received its first request.
             */
            const firstAsked = stage.first
              .requestTimes()[0];
            /**
             When the second site received the script's first request for that file.
             */
            const secondAsked = stage.second
              .requestTimes()[0];
            if ((firstAsked === undefined) || (secondAsked === undefined))
              throw new Error('a site received no request in the build whose first site hangs',);
            /**
             How long the build waited before asking the second site.
             */
            const waited = secondAsked - firstAsked;
            console.log(`silent site wait: ${waited.toFixed(1,)} ms against declared ${String(SITE_TIMEOUT_MILLISECONDS,)} ms`,);
            expect(waited,).toBeGreaterThanOrEqual(SITE_TIMEOUT_MILLISECONDS * LEAST_SHARE_OF_TIMEOUT_WAITED,);
            expect(waited,).toBeLessThanOrEqual(SITE_TIMEOUT_MILLISECONDS * MOST_SHARE_OF_TIMEOUT_WAITED,);
          },
        },),
        it({
          name: `costs a build no more than ${String(MOST_TIMES_WITHOUT_SCRIPT,)} times the same build without it`,
          timeout: BUILD_TIMEOUT_MILLISECONDS,
          fn: async () => {
            /**
             Times Gradle's own total build time with the script against the same build without it.
             */
            const measurement: TimeAgainstControl = await expectWithinTimesOfControl({
              what: 'the small Gradle build with the script',
              mostTimes: MOST_TIMES_WITHOUT_SCRIPT,
              subject: async function withScript(): Promise<number> {
                const ended = await stage.timedBuild({ withScript: true, },);
                expect(ended.passed,).toBe(true,);
                expect(ended.output,).toContain(stage.resolved,);
                return ended.totalBuildMilliseconds;
              },
              control: async function withoutScript(): Promise<number> {
                const ended = await stage.timedBuild({ withScript: false, },);
                expect(ended.passed,).toBe(true,);
                expect(ended.output,).toContain(stage.resolved,);
                return ended.totalBuildMilliseconds;
              },
            },);
            console.log(
              `gradle switch build cost: subject ${measurement.subjectMs.toFixed(1,)} ms, control ${
                measurement.controlMs.toFixed(1,)
              } ms, ratio ${measurement.ratio.toFixed(2,)}`,
            );
          },
        },),
      ] : []),
    ],
  },);
}

/**
 Puts every stage away when the file is done, however its cases ended.
 */
await using stages = new AsyncDisposableStack();

/**
 One stage for each build's Gradle.
 */
const staged = await Promise.all(
  Object.entries(BUILDS,)
    .map(async function stageOne([name, build,]: readonly [
      string,
      string
    ],) {
      return {
        name,
        stage: stages.use(await stageFor(build,),),
      };
    },),
);

await describe({
  name: '',
  concurrency: 1,
  children: staged.map(casesOf,),
},);
