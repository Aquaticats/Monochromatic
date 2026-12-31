import assert from 'node:assert/strict';
import { readdirSync, readFileSync, } from 'node:fs';
import { join, } from 'node:path';
import test, { afterEach, } from 'node:test';

import {
  checkInstrumentationResult,
  FULL_SUITE_CLASSES,
  instrumentationArguments,
  parseContentQueryNames,
  parseInstrumentationOutput,
  requireGrantedPermission,
  verifyPreparedFixtures,
  BENCH_FIXTURE_NAMES,
  MEDIA_PERMISSION,
  PREPARE_COMMAND,
  REQUIRED_FIXTURE_NAMES,
} from './instrumented-runner.ts';

/**
 Where this file says how many tests it ran, under the symbol the preload of the unit test runner reads
 (`package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts`), which fails a file that says nothing.
 This file uses Node's own test runner instead of the harness because its CI job installs no packages.
 */
const TESTS_RUN_OUTSIDE_THE_HARNESS: unique symbol = Symbol.for(
  'number of tests a script ran with no shared harness, read as it exits',
);

/**
 `globalThis` with the count the preload reads.
 */
const registry = globalThis as typeof globalThis & { [TESTS_RUN_OUTSIDE_THE_HARNESS]?: number; };

afterEach(function countTheTest() {
  registry[TESTS_RUN_OUTSIDE_THE_HARNESS] = (registry[TESTS_RUN_OUTSIDE_THE_HARNESS] ?? 0) + 1;
},);

/**
 Captured `am instrument` output of the complete device pass on 2026-10-16,
 read from the committed audit evidence.
 */
const CAPTURED_INSTRUMENTATION_OUTPUT = JSON.parse(
  readFileSync(
    join(import.meta.dirname, '../../../../doc/audit/depot-complete-android-2026-10-16.evidence.json',),
    'utf8',
  ),
).rawInstrumentationOutput as string;

/**
 Hand-built stand-in for one assumption-skipped case, written in the
 AndroidJUnitRunner status-line shape and used only to test code -4 handling.
 */
const SKIPPED_CASE_STAND_IN = [
  'INSTRUMENTATION_STATUS: class=dev.monochromatic.musicplayer.RustEngineTest',
  'INSTRUMENTATION_STATUS: test=playsPausesSeeksThroughRustEngine',
  'INSTRUMENTATION_STATUS: stack=org.junit.AssumptionViolatedException: no indexed MediaStore audio',
  'INSTRUMENTATION_STATUS_CODE: -4',
].join('\n',);

test('parses the captured complete device pass into selected classes and totals', () => {
  const summary = parseInstrumentationOutput({ output: CAPTURED_INSTRUMENTATION_OUTPUT, },);
  assert.equal(summary.total, 15,);
  assert.equal(summary.passed, 13,);
  assert.equal(summary.skipped.length, 0,);
  assert.equal(summary.failures.length, 2,);
  assert.deepEqual(summary.selectedClasses, [
    'dev.monochromatic.musicplayer.NativeBridgeTest',
    'dev.monochromatic.musicplayer.PeakSweepWorkerTest',
    'dev.monochromatic.musicplayer.RustEngineTest',
    'dev.monochromatic.musicplayer.SessionStoreTest',
  ],);
});

test('names the Pants target that prepares the device fixtures', () => {
  assert.equal(PREPARE_COMMAND, 'pants --no-pantsd export-codegen //package/music-player/android-app:test.instrumented',);
});

test('rejects a skipped required case instead of treating the exit as green', () => {
  assert.throws(
    () => checkInstrumentationResult({
      expectedClasses: ['dev.monochromatic.musicplayer.RustEngineTest',],
      output: SKIPPED_CASE_STAND_IN,
    },),
    (error: unknown) => {
      assert.ok(error instanceof Error,);
      assert.match(error.message, /skipped 1 required case/u,);
      assert.ok(error.message.includes(PREPARE_COMMAND,),);
      return true;
    },
  );
});

test('rejects failures even when the runner status lines hold no skips', () => {
  assert.throws(
    () => checkInstrumentationResult({
      expectedClasses: ['dev.monochromatic.musicplayer.NativeBridgeTest',],
      output: CAPTURED_INSTRUMENTATION_OUTPUT,
    },),
    /instrumented run failed 2 case\(s\)/u,
  );
});

test('rejects missing required classes', () => {
  assert.throws(
    () => checkInstrumentationResult({
      expectedClasses: ['dev.monochromatic.musicplayer.TrackFingerprintMediaStoreValueTest',],
      output: SKIPPED_CASE_STAND_IN,
    },),
    /did not select required coverage classes/u,
  );
});

test('parses MediaStore query names the way the gallery driver reads them', () => {
  const output = [
    'Row: 1 _display_name=monochromatic-test-1.flac',
    'Row: 2 _display_name=monochromatic-test-2.opus, size=512',
    'Row: 3 _display_name=monochromatic-test-3.mp3',
  ].join('\n',);
  assert.deepEqual(parseContentQueryNames({ output, },), [...REQUIRED_FIXTURE_NAMES,],);
});

test('rejects missing indexed fixtures and names the preparation command', () => {
  assert.throws(
    () => verifyPreparedFixtures({
      indexedNames: [REQUIRED_FIXTURE_NAMES[0], REQUIRED_FIXTURE_NAMES[2],],
    },),
    (error: unknown) => {
      assert.ok(error instanceof Error,);
      assert.ok(error.message.includes(REQUIRED_FIXTURE_NAMES[1],),);
      assert.ok(error.message.includes(PREPARE_COMMAND,),);
      return true;
    },
  );
  assert.equal(BENCH_FIXTURE_NAMES.length, 2,);
});

test('accepts indexed fixtures covering every required format', () => {
  verifyPreparedFixtures({ indexedNames: [...REQUIRED_FIXTURE_NAMES,], },);
});

test('rejects a package dump where the media permission is not granted', () => {
  const denied = [
    'requested permissions:',
    `  ${MEDIA_PERMISSION}`,
    `runtime permissions:`,
    `  ${MEDIA_PERMISSION}: granted=false, flags=[USER_SENSITIVE_WHEN_GRANTED|USER_SENSITIVE_WHEN_DENIED]`,
  ].join('\n',);
  assert.throws(
    () => requireGrantedPermission({ packageDump: denied, },),
    /does not hold android\.permission\.READ_MEDIA_AUDIO/u,
  );
  const granted = `  ${MEDIA_PERMISSION}: granted=true, flags=[USER_SENSITIVE_WHEN_GRANTED]`;
  requireGrantedPermission({ packageDump: granted, },);
});

test('requests raw status records for both the full suite and a named class', () => {
  const selected = FULL_SUITE_CLASSES[0];
  const full = instrumentationArguments();
  const named = instrumentationArguments(selected,);
  for (const args of [full, named,]) {
    assert.ok(args.includes('-w',),);
    assert.ok(args.includes('-r',),);
  }
  assert.ok(!full.includes('-e',),);
  assert.deepEqual(named.slice(-4, -1,), ['-e', 'class', selected,],);
  assert.equal(full.at(-1,), named.at(-1,),);
});

test('checks each installed instrumentation class against the current test sources', () => {
  const packageName = 'dev.monochromatic.musicplayer';
  const directory = join(import.meta.dirname, '../app/src/androidTest/kotlin', ...packageName.split('.',),);
  const files = readdirSync(directory,);
  const classes = files
    .filter(function isTest(file,) {
      return file.endsWith('Test.kt',);
    },)
    .map(function fullyQualified(file,) {
      return `${packageName}.${file.slice(0, -'.kt'.length,)}`;
    },);
  assert.deepEqual([...FULL_SUITE_CLASSES,].sort(), classes.sort(),);
});
