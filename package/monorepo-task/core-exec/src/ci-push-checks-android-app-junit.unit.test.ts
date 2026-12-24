/**
 Reading Gradle's JUnit reports, and holding what they say against the app's test files, which is what keeps a filtered
 or moved suite from passing with a handful of classes.

 The report below was captured on 2026-12-24 from Gradle 9.9.3 with JUnit 4.13.2, run by the Android app's own wrapper
 over a throwaway project: stack frames are cut to one and the host name is replaced.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  decodedXmlText,
  junitSuiteOf,
  junitSuitesIn,
  suiteEvidenceOf,
  testFilesIn,
  xmlTagsOf,
  type JunitSuite,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

/**
 The captured report: two failures, one ignored test, and a test that printed text shaped like tags.
 */
const CAPTURED_REPORT = `<?xml version="1.0" encoding="UTF-8"?>
<testsuite name="example.FixtureTest" tests="5" skipped="1" failures="2" errors="0" timestamp="2026-12-24T22:11:58.113Z" hostname="<host name>" time="0.027">
  <properties/>
  <testcase name="passes" classname="example.FixtureTest" time="0.002"/>
  <testcase name="printsMarkup" classname="example.FixtureTest" time="0.006"/>
  <testcase name="throwsAnError" classname="example.FixtureTest" time="0.006">
    <failure message="java.lang.IllegalStateException: boom: 1 &lt; 2 &amp;&amp; 3 &gt; 2" type="java.lang.IllegalStateException">java.lang.IllegalStateException: boom: 1 &lt; 2 &amp;&amp; 3 &gt; 2
\tat example.FixtureTest.throwsAnError(FixtureTest.java:10)
</failure>
  </testcase>
  <testcase name="failsWithQuotesAndAngles" classname="example.FixtureTest" time="0.006">
    <failure message="org.junit.ComparisonFailure: expected:&lt;[a &quot;quoted&quot; &lt;value&gt; &amp; more&#10;second line]&gt; but was:&lt;[other]&gt;" type="org.junit.ComparisonFailure">org.junit.ComparisonFailure
\tat org.junit.Assert.assertEquals(Assert.java:117)
</failure>
  </testcase>
  <testcase name="isIgnored" classname="example.FixtureTest" time="0.0">
    <skipped/>
  </testcase>
  <system-out><![CDATA[]] <testcase name='not-real'> <failure message="no">
]]></system-out>
  <system-err><![CDATA[]]></system-err>
</testsuite>
`;

/**
 One class's report with nothing failed.

 @param name - the class

 @returns the report's facts

 @example
 ```ts
 passingSuite('a.BTest').tests; // 1
 ```
 */
function passingSuite(name: string,): JunitSuite {
  return {
    name,
    tests: 1,
    skipped: 0,
    failed: [],
  };
}

/**
 The names of the test files the cases hold the reports against.
 */
const TEST_FILES: readonly string[] = [
  'a/FirstTest.kt',
  'a/SecondTest.kt',
  'a/ThirdTest.kt',
];

/**
 One class report per test file, which is the least a run of the whole suite leaves.
 */
const WHOLE_SUITE: readonly JunitSuite[] = TEST_FILES.map(function suiteOfFile(file: string,): JunitSuite {
  return passingSuite(file.replace('.kt', '',),);
},);

await describe({
  name: '',
  children: [
    describe({
      name: xmlTagsOf.name,
      children: [
        it({
          name: 'reads no tag out of a CDATA section, however much its text looks like one',
          fn: async () => {
            /**
             The names of the tags that open a test case or a failure.
             */
            const cases = xmlTagsOf(CAPTURED_REPORT,)
              .filter(function isCase(tag,): boolean {
                return (tag.name === 'testcase') && (tag.kind !== 'closing');
              },)
              .map(function nameOf(tag,): string {
                return tag.attributes
                  .get('name',) ?? '';
              },);
            expect(cases,).toStrictEqual([
              'passes',
              'printsMarkup',
              'throwsAnError',
              'failsWithQuotesAndAngles',
              'isIgnored',
            ],);
          },
        },),
        it({
          name: 'refuses a report that is cut off in the middle of a tag',
          fn: async () => {
            let caught: unknown;
            try {
              xmlTagsOf('<testsuite name="a',);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('does not end',);
          },
        },),
        it({
          name: 'reads the named and numbered entities of an attribute, and leaves an unknown one as written',
          fn: async () => {
            expect(decodedXmlText('&lt;a&gt; &amp; &quot;b&quot; &apos;c&apos; &#10;&#x41; &nbsp; &',),)
              .toBe('<a> & "b" \'c\' \nA &nbsp; &',);
          },
        },),
      ],
    },),
    describe({
      name: junitSuiteOf.name,
      children: [
        it({
          name: 'reads the class counts and each failed test with the first line of its message',
          fn: async () => {
            /**
             What the captured report says.
             */
            const suite = junitSuiteOf(CAPTURED_REPORT,);
            expect(suite.name,).toBe('example.FixtureTest',);
            expect(suite.tests,).toBe(5,);
            expect(suite.skipped,).toBe(1,);
            expect(suite.failed,).toStrictEqual([
              {
                className: 'example.FixtureTest',
                testName: 'throwsAnError',
                message: 'java.lang.IllegalStateException: boom: 1 < 2 && 3 > 2',
              },
              {
                className: 'example.FixtureTest',
                testName: 'failsWithQuotesAndAngles',
                message: 'org.junit.ComparisonFailure: expected:<[a "quoted" <value> & more',
              },
            ],);
          },
        },),
        it({
          name: 'refuses a report without the counts, rather than counting it as no tests',
          fn: async () => {
            let caught: unknown;
            try {
              junitSuiteOf('<testsuite name="a.BTest" skipped="0"></testsuite>',);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('tests',);
          },
        },),
      ],
    },),
    describe({
      name: suiteEvidenceOf.name,
      children: [
        it({
          name: 'accepts a run with at least one class per test file',
          fn: async () => {
            expect(suiteEvidenceOf({
              suites: WHOLE_SUITE,
              testFiles: TEST_FILES,
            },)
              .found,).toBe(true,);
          },
        },),
        it({
          name: 'refuses a run that reported fewer classes than there are test files, as a --tests filter leaves',
          fn: async () => {
            /**
             What a filtered run is judged by.
             */
            const evidence = suiteEvidenceOf({
              suites: WHOLE_SUITE.slice(
                0,
                TEST_FILES.length - 1,
              ),
              testFiles: TEST_FILES,
            },);
            expect(evidence.found,).toBe(false,);
            expect(evidence.testsFailed,).toBe(false,);
            expect(evidence.lines
              .join('\n',),).toContain('--tests filter',);
          },
        },),
        it({
          name: 'refuses a run with no report, and one whose test folder holds no test file',
          fn: async () => {
            expect(suiteEvidenceOf({
              suites: [],
              testFiles: TEST_FILES,
            },)
              .found,).toBe(false,);
            expect(suiteEvidenceOf({
              suites: WHOLE_SUITE,
              testFiles: [],
            },)
              .found,).toBe(false,);
          },
        },),
        it({
          name: 'says a test failed and names it',
          fn: async () => {
            /**
             What a run with the captured report's failures says.
             */
            const evidence = suiteEvidenceOf({
              suites: [junitSuiteOf(CAPTURED_REPORT,),],
              testFiles: ['example/FixtureTest.kt',],
            },);
            expect(evidence.testsFailed,).toBe(true,);
            expect(evidence.lines
              .filter(function isFailure(line: string,): boolean {
                return line.startsWith('FAILED ',);
              },).length,).toBe(2,);
          },
        },),
      ],
    },),
    describe({
      name: 'the folders',
      children: [
        it({
          name: 'reads every report of a results folder, and counts as test files those named *Test.kt that hold a test',
          fn: async () => {
            /**
             A disposable checkout, removed when the case ends.
             */
            await using directory = await usingTempDirectory({ prefix: 'android-app-junit-', },);
            /**
             Gradle's results folder, which holds binary results beside its reports.
             */
            const results = join(
              directory.path,
              'results',
            );
            /**
             The folder of test sources.
             */
            const sources = join(
              directory.path,
              'sources',
            );
            await mkdir(
              join(
                results,
                'binary',
              ),
              { recursive: true, },
            );
            await mkdir(
              join(
                sources,
                'a',
              ),
              { recursive: true, },
            );
            await Promise.all([
              writeFile(
                join(
                  results,
                  'TEST-example.FixtureTest.xml',
                ),
                CAPTURED_REPORT,
              ),
              writeFile(
                join(
                  results,
                  'binary',
                  'results.bin',
                ),
                'not a report',
              ),
              writeFile(
                join(
                  sources,
                  'a',
                  'HasTest.kt',
                ),
                'class HasTest { @Test fun a() {} }',
              ),
              writeFile(
                join(
                  sources,
                  'a',
                  'OnlyHelpersTest.kt',
                ),
                'fun helper() {}',
              ),
              writeFile(
                join(
                  sources,
                  'a',
                  'WiringFixtures.kt',
                ),
                '// @Test is mentioned here',
              ),
            ],);
            /**
             The reports read.
             */
            const suites = await junitSuitesIn(results,);
            expect(suites.map(function nameOf(suite,): string {
              return suite.name;
            },),).toStrictEqual(['example.FixtureTest',],);
            expect(await testFilesIn(sources,),).toStrictEqual([join(
              'a',
              'HasTest.kt',
            ),],);
            /**
             A folder that is not there.
             */
            const absent = join(
              directory.path,
              'no-such-folder',
            );
            expect(await junitSuitesIn(absent,),).toStrictEqual([],);
            expect(await testFilesIn(absent,),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
