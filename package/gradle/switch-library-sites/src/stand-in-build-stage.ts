/**
 What the script's tests get from one Gradle version: two stand-in library sites on this machine, a small build that
 downloads from them, and the build runners with and without the script.

 @module
 */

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
  type ProgramRun,
  run,
} from './gradle-of-a-build.ts';
import {
  siteArgumentsOf,
  writeStandInBuild,
} from './stand-in-gradle-build.ts';
import { standInLibraries, } from './stand-in-libraries.ts';
import {
  type SiteBehaviour,
  type StandInSite,
  startRedirectingSite,
  startStandInSite,
} from './stand-in-library-sites.ts';

/**
 How many retries removing a folder a Gradle daemon worked in gets: the daemon may still be writing into it for a moment
 after its build or its stop.
 */
const REMOVAL_RETRIES = 10;

/**
 How long each removal retry waits after a failed attempt, in milliseconds.
 */
const REMOVAL_RETRY_DELAY_MILLISECONDS = 500;

/**
 Milliseconds in one second, for reading Gradle's profile durations.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds in one minute, for reading Gradle's profile durations.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in one minute, for reading Gradle's profile durations.
 */
const MILLISECONDS_PER_MINUTE = SECONDS_PER_MINUTE * MILLISECONDS_PER_SECOND;

/**
 Minutes in one hour, for reading Gradle's profile durations.
 */
const MINUTES_PER_HOUR = 60;

/**
 Milliseconds in one hour, for reading Gradle's profile durations.
 */
const MILLISECONDS_PER_HOUR = MINUTES_PER_HOUR * MILLISECONDS_PER_MINUTE;

/**
 Hours in one day, for reading Gradle's profile durations.
 */
const HOURS_PER_DAY = 24;

/**
 Milliseconds in one day, for reading Gradle's profile durations.
 */
const MILLISECONDS_PER_DAY = HOURS_PER_DAY * MILLISECONDS_PER_HOUR;

/**
 How a folder a Gradle daemon worked in is removed.
 */
const REMOVAL = {
  recursive: true,
  force: true,
  maxRetries: REMOVAL_RETRIES,
  retryDelay: REMOVAL_RETRY_DELAY_MILLISECONDS,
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
    if ((character === '.') || ((character >= '0') && (character <= '9'))) {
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
      total += value * MILLISECONDS_PER_DAY;
      index += 1;
    }
    else if (character === 'h') {
      total += value * MILLISECONDS_PER_HOUR;
      index += 1;
    }
    else if ((character === 'm') && (duration[index + 1] === 's')) {
      total += value;
      index += 2;
    }
    else if (character === 'm') {
      total += value * MILLISECONDS_PER_MINUTE;
      index += 1;
    }
    else if (character === 's') {
      total += value * MILLISECONDS_PER_SECOND;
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
  if (label === (-1)) throw new Error('Gradle\'s profile report holds no Total Build Time row',);
  /**
   Opening of the numeric cell that follows the label.
   */
  const cell = 'class="numeric">';
  /**
   Where the cell starts.
   */
  const cellStart = report.indexOf(
    cell,
    label,
  );
  if (cellStart === (-1)) throw new Error('Gradle\'s profile report holds no numeric cell after Total Build Time',);
  /**
   Where the cell's text starts.
   */
  const textStart = cellStart + cell.length;
  /**
   Where the cell's text ends.
   */
  const textEnd = report.indexOf(
    '<',
    textStart,
  );
  if (textEnd === (-1)) throw new Error('Gradle\'s profile report ends inside the Total Build Time cell',);
  return parseProfileDuration(
    report.slice(
      textStart,
      textEnd,
    ),
  );
}

/**
 What one case gets: the builds of one Gradle against two sites.
 */
export type BuildStage = {
  /**
   The site asked first.
   */
  readonly first: StandInSite;
  /**
   The site asked second.
   */
  readonly second: StandInSite;
  /**
   A repository that sends every request on to the second site.
   */
  readonly portal: Pick<StandInSite, 'address' | 'close'>;
  /**
   The line a passing build prints for its dependency.
   */
  readonly resolved: string;
  /**
   Runs the build with nothing downloaded yet.
   */
  readonly build: (request: {
    readonly firstBehaves: SiteBehaviour;
    readonly secondBehaves: SiteBehaviour;
    readonly extra?: readonly string[];
  },) => Promise<ProgramRun>;
  /**
   Runs the same small build with both sites serving at once, with or without the script, and answers Gradle's own
   total build time together with what it printed.
   */
  readonly timedBuild: (request: { readonly withScript: boolean; },) => Promise<{
    readonly passed: boolean;
    readonly output: string;
    readonly totalBuildMilliseconds: number;
  }>;
  /**
   Stops the daemon and the sites and removes the folder.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Prepares the builds of one Gradle against two stand-in sites.

 @param build - folder of the build whose Gradle runs the cases

 @returns the sites, a build runner and the way to put everything away

 @example
 ```ts
 const stage = await stageFor(BUILDS.kotlinLinter,);
 ```
 */
export async function stageFor(build: string,): Promise<BuildStage> {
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
  /**
   Removes what a previous build downloaded and wrote, so the next build downloads again.
   */
  async function removePreviousBuild(): Promise<void> {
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
  }
  return {
    first,
    second,
    portal,
    resolved: `resolved=[lib-1.0.jar:${String(libraries.libraryBytes,)}]`,
    async build({
      firstBehaves,
      secondBehaves,
      extra = [],
    }: {
      readonly firstBehaves: SiteBehaviour;
      readonly secondBehaves: SiteBehaviour;
      readonly extra?: readonly string[];
    },): Promise<ProgramRun> {
      first.behave(firstBehaves,);
      second.behave(secondBehaves,);
      await removePreviousBuild();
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
    async timedBuild({ withScript, }: { readonly withScript: boolean; },): Promise<{
      readonly passed: boolean;
      readonly output: string;
      readonly totalBuildMilliseconds: number;
    }> {
      first.behave('serves',);
      second.behave('serves',);
      await removePreviousBuild();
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
