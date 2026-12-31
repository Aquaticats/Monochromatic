/**
 What the Gradle script costs a build, against the same small build without it, and the wait a silent first site costs.

 The build with the script and the build without it take turns in one Gradle daemon, both stand-in sites serving at once,
 with the Gradle user home and the build folder emptied of downloads before every turn. The script's compiled cache stays
 in that user home: the timer helper discards one turn of each side first, so the first compilation of the script is not
 counted.

 Gradle's own total build time from its profile report is compared. It starts inside the daemon, so the Gradle client's
 start and connection are not counted, and it covers both the script's work while the settings file is evaluated and its
 check around each download. The daemon's processor time would need reading another process's scheduler counters between
 turns and would include its idle and cleanup work; the client's wall clock would add the same fixed start to both arms.

 A first site that never answers makes the script wait Gradle's read timeout before it asks the second site. The test
 makes the stand-in build's first site hang, times the gap between its first request and the second site's first request,
 and checks that gap against the read timeout the build declares.

 @module
 */

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
  type TimeAgainstControl,
  realHomePath,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BUILDS,
  SITE_TIMEOUT_MILLISECONDS,
} from './stand-in-gradle-build.ts';
import { stageFor, } from './stand-in-build-stage.ts';

// The wrapper of a build downloads its Gradle into the Gradle folder of the real home, which holds tools of the machine.
process.env.GRADLE_USER_HOME ??= realHomePath('.gradle',);

/**
 How long one build may take: a cold Gradle compiles its scripts first, and a site that hangs is waited for.
 */
const BUILD_TIMEOUT_MILLISECONDS = 300_000;

/**
 Most the build with the script may take, as a multiple of the same build without it, timed in turns in one Gradle
 daemon while both stand-in sites serve at once.

 One and a half times the highest ratio measured on unchanged code, rounded up to a tenth.
 Measured 2026-12-25 on a rented Google Cloud n2-standard-2 (2 vCPUs, 8 GiB, Node 26.15.1): five runs of this test
 alone measured 0.97 to 1.03, the highest 1.03, so one and a half times it is 1.545, rounded up to 1.6.
 The fastest turn was 1038 to 1098 ms with the script against 1022 to 1080 ms without it.
 */
const MOST_TIMES_WITHOUT_SCRIPT = 1.6;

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
 One stage of the Android app's Gradle, the version the README measured the compiled script under.
 */
await using stage = await stageFor(BUILDS.androidApp,);

await describe({
  name: 'how long a build with the library site switch takes',
  concurrency: 1,
  children: [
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
    it({
      name: 'waits the read timeout it declares before asking the second site when the first never answers',
      timeout: BUILD_TIMEOUT_MILLISECONDS,
      fn: async () => {
        const ended = await stage.build({
          firstBehaves: 'hangs',
          secondBehaves: 'serves',
        },);
        expect(ended.passed,).toBe(true,);
        expect(ended.output,).toContain(stage.resolved,);
        /**
         When the silent first site received its first request.
         */
        const [firstAsked,] = stage.first
          .requestTimes();
        /**
         When the second site received the script's first request for that file.
         */
        const [secondAsked,] = stage.second
          .requestTimes();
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
  ],
},);
