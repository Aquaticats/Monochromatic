/**
 What the step of the Kotlin linter's tests makes of the task's output: it passes only when a test ran for each test source
 file and none failed, and it names each failed test.

 The test lines are the ones `pants --no-pantsd export-codegen //package/linter/kotlin:test` printed on 2026-12-24 (Gradle
 9.8.1), with every test passing, and with `.idea/kotlinc.xml` changed and a Kotlin source added outside every detekt
 input on purpose. The refusal lines are the ones Gradle printed in run 51676724288 on 2026-12-24, when Maven Central
 answered 429. No run here has skipped a test, so the `SKIPPED` line is a stand-in in the shape of the others.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  gradleTestsOf,
  linterKotlinReportOf,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

/**
 Gradle's lines of a run with every test passing, with the lines around them that end like one.
 */
const PASSING_LINES: readonly string[] = [
  '> Task :checkKotlinGradlePluginConfigurationErrors SKIPPED',
  '> Task :test',
  '',
  'IdeKotlinCompilerVersionTest > ideCompilerMatchesGradleKotlinPlugin() PASSED',
  '',
  'KotlinSourceCoverageTest > buildTargetsCoverEveryNonTestKotlinSource() PASSED',
  '',
  'RequireKDocTest > skipsExcludedKinds() PASSED',
  '',
  'RequireKDocTest > acceptsFullyDocumentedCode() PASSED',
  'BUILD SUCCESSFUL in 9s',
];

/**
 The test source files of those lines' classes.
 */
const TEST_FILES: readonly string[] = [
  'kotlin/dev/monochromatic/detekt/IdeKotlinCompilerVersionTest.kt',
  'kotlin/dev/monochromatic/detekt/KotlinSourceCoverageTest.kt',
  'kotlin/dev/monochromatic/detekt/RequireKDocTest.kt',
];

/**
 A run with two failing tests, whose output Pants printed twice: once as it logged it, its own time and level before the
 first line, and once in its exception.
 */
const FAILING_LINES: readonly string[] = [
  '18:45:25.25 [INFO] > Task :checkKotlinGradlePluginConfigurationErrors SKIPPED',
  'IdeKotlinCompilerVersionTest > ideCompilerMatchesGradleKotlinPlugin() FAILED',
  '    org.opentest4j.AssertionFailedError at IdeKotlinCompilerVersionTest.kt:34',
  'KotlinSourceCoverageTest > buildTargetsCoverEveryNonTestKotlinSource() FAILED',
  '    org.opentest4j.AssertionFailedError at KotlinSourceCoverageTest.kt:54',
  'RequireKDocTest > skipsExcludedKinds() PASSED',
  '> Task :test FAILED',
  '12 tests completed, 2 failed',
  'IdeKotlinCompilerVersionTest > ideCompilerMatchesGradleKotlinPlugin() FAILED',
  'KotlinSourceCoverageTest > buildTargetsCoverEveryNonTestKotlinSource() FAILED',
];

/**
 What Gradle printed when Maven Central refused a download.
 */
const REFUSED_LINES: readonly string[] = [
  '* What went wrong:',
  "                        > Could not GET 'https://repo.maven.apache.org/maven2/org/jetbrains/kotlin/kotlin-gradle-plugins-bom/2.4.21/kotlin-gradle-plugins-bom-2.4.21.pom'.",
  '                           > Received status code 429 from server: Too Many Requests',
  'BUILD FAILED in 19s',
];

await describe({
  name: '',
  children: [
    describe({
      name: gradleTestsOf.name,
      children: [
        it({
          name: 'reads each test with its class and outcome, and no Gradle task line',
          fn: async () => {
            expect(gradleTestsOf(PASSING_LINES,)
              .map(function wordsOf({ className, testName, outcome, },): string {
                return `${className}|${testName}|${outcome}`;
              },),).toStrictEqual([
                'IdeKotlinCompilerVersionTest|ideCompilerMatchesGradleKotlinPlugin()|PASSED',
                'KotlinSourceCoverageTest|buildTargetsCoverEveryNonTestKotlinSource()|PASSED',
                'RequireKDocTest|skipsExcludedKinds()|PASSED',
                'RequireKDocTest|acceptsFullyDocumentedCode()|PASSED',
              ],);
          },
        },),
        it({
          name: 'counts a test printed twice once, and keeps a failed one failed',
          fn: async () => {
            expect(gradleTestsOf(FAILING_LINES,).length,).toBe(3,);
            expect(gradleTestsOf(['ATest > a() FAILED', 'ATest > a() PASSED',],)
              .map(function outcomeOf({ outcome, },): string {
                return outcome;
              },),).toStrictEqual(['FAILED',],);
          },
        },),
        it({
          name: 'reads no test from a task line Pants put its time and level before',
          fn: async () => {
            expect(gradleTestsOf(['18:45:25.25 [INFO] > Task :test FAILED',],),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: linterKotlinReportOf.name,
      children: [
        it({
          name: 'passes a green task with a test of every test file',
          fn: async () => {
            /**
             The report of the passing run.
             */
            const report = linterKotlinReportOf({
              status: 0,
              lines: PASSING_LINES,
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(true,);
            expect(report.errors,).toStrictEqual([],);
            expect(report.lines,).toStrictEqual([
              'PASSED: //package/linter/kotlin:test: 4 tests ran, 0 failed, 0 skipped, in 3 test files',
            ],);
          },
        },),
        it({
          name: 'fails green tests while the switch between the two library sites was off, saying so',
          fn: async () => {
            /**
             What the script printed under Gradle 9.9.3 while it looked for Gradle's types with the wrong class loader,
             captured on 2026-12-24.
             */
            const switchedOff = 'library sites: switching is off: Gradle 9.9.3 is not built the way this file expects (java.lang.ClassNotFoundException: org.gradle.api.internal.artifacts.repositories.transport.RepositoryTransportFactory). Downloads go to the repositories the build declares.';
            /**
             The report of a run that passed its tests and printed that.
             */
            const report = linterKotlinReportOf({
              status: 0,
              lines: [switchedOff, ...PASSING_LINES,],
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(false,);
            expect(report.errors,).toStrictEqual([`::error::${switchedOff}`,],);
          },
        },),
        it({
          name: 'says how to write the checksum file when Gradle refused a library that does not match it',
          fn: async () => {
            /**
             What Gradle 9.8.1 printed on 2026-12-25 for a checksum file that recorded other content.
             */
            const printed = [
              'Execution failed for task \':resolve\' (registered in build file \'build.gradle.kts\').',
              '> Dependency verification failed for configuration \':standin\'',
              '  2 artifacts failed verification:',
              '    - lib-1.0.jar (test.standin:lib:1.0) from repository maven',
            ];
            /**
             The report of the run that ended with it.
             */
            const report = linterKotlinReportOf({
              status: 1,
              lines: printed,
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(false,);
            expect(report.errors,).toHaveLength(1,);
            expect(report.errors[0],).toContain('pants --no-pantsd export-codegen //package/gradle/write-library-checksums:write',);
          },
        },),
        it({
          name: 'passes green tests with a notice when a library site did not serve a download another one served',
          fn: async () => {
            /**
             The report of a passing run that switched, the line captured from the script's own test against stand-in sites.
             */
            const report = linterKotlinReportOf({
              status: 0,
              lines: ['library sites: http://127.0.0.1:34217/ did not serve test/standin/settings-impl/1.0/settings-impl-1.0.pom (429 from server: Too Many Requests); http://127.0.0.1:46763/ served it', ...PASSING_LINES,],
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(true,);
            expect(report.notices,).toHaveLength(1,);
          },
        },),
        it({
          name: 'names each failed test in an annotation of its own',
          fn: async () => {
            /**
             The report of the failing run.
             */
            const report = linterKotlinReportOf({
              status: 1,
              lines: FAILING_LINES,
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(false,);
            expect(report.errors,).toStrictEqual([
              '::error::Kotlin linter test failed: IdeKotlinCompilerVersionTest > ideCompilerMatchesGradleKotlinPlugin()',
              '::error::Kotlin linter test failed: KotlinSourceCoverageTest > buildTargetsCoverEveryNonTestKotlinSource()',
            ],);
          },
        },),
        it({
          name: 'escapes what a workflow command reads in a test name',
          fn: async () => {
            expect(linterKotlinReportOf({
              status: 1,
              lines: ['ATest > keeps 100% of it() FAILED',],
              testFiles: ['ATest.kt',],
            },).errors,).toStrictEqual(['::error::Kotlin linter test failed: ATest > keeps 100%25 of it()',],);
          },
        },),
        it({
          name: 'fails a task that ended green with no test line, as an up to date task does',
          fn: async () => {
            /**
             The report of a task Gradle found up to date.
             */
            const report = linterKotlinReportOf({
              status: 0,
              lines: ['> Task :test UP-TO-DATE', 'BUILD SUCCESSFUL in 45s',],
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(false,);
            expect(report.errors,).toStrictEqual([
              '::error:://package/linter/kotlin:test ended with status 0 and printed no test line, so no test is known to have run.',
            ],);
          },
        },),
        it({
          name: 'fails a green task that ran no test of one test class, and names the class',
          fn: async () => {
            /**
             The report of a run that left one class out, as a test filter does.
             */
            const report = linterKotlinReportOf({
              status: 0,
              lines: ['RequireKDocTest > skipsExcludedKinds() PASSED',],
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(false,);
            expect(report.errors,).toStrictEqual([
              '::error:://package/linter/kotlin:test ran no test of IdeKotlinCompilerVersionTest, KotlinSourceCoverageTest, which package/linter/kotlin/src/test holds.',
            ],);
          },
        },),
        it({
          name: 'counts a skipped test as not run',
          fn: async () => {
            expect(linterKotlinReportOf({
              status: 0,
              lines: ['ATest > a() SKIPPED',],
              testFiles: ['ATest.kt',],
            },).passed,).toBe(false,);
          },
        },),
        it({
          name: 'fails a task that ended red although no test line says so',
          fn: async () => {
            expect(linterKotlinReportOf({
              status: 1,
              lines: PASSING_LINES,
              testFiles: TEST_FILES,
            },).errors,).toStrictEqual([
              '::error:://package/linter/kotlin:test ended with status 1 although no test line says FAILED.',
            ],);
          },
        },),
        it({
          name: 'fails when there is no test source file to hold the run against',
          fn: async () => {
            expect(linterKotlinReportOf({
              status: 0,
              lines: PASSING_LINES,
              testFiles: [],
            },).passed,).toBe(false,);
          },
        },),
        it({
          name: 'says a refused download is no failing test',
          fn: async () => {
            /**
             The report of a build that ended on the refusal.
             */
            const report = linterKotlinReportOf({
              status: 1,
              lines: REFUSED_LINES,
              testFiles: TEST_FILES,
            },);
            expect(report.passed,).toBe(false,);
            expect(report.errors.length,).toBe(1,);
            expect(report.errors[0],).toContain('did not run: a repository did not serve a download Gradle needs',);
            expect(report.errors[0],).toContain('429 from server: Too Many Requests',);
            expect(report.errors[0],).toContain('doc/troubleshooting/gradle-compose-plugin-rate-limit.md',);
          },
        },),
      ],
    },),
  ],
},);
