/**
 What the package test kinds check says about each thing it refuses: the package, the kind, a test to copy from, and both
 ways out.

 @module
 */

import { EXCUSE_LIST, } from './package-test-kinds-excuses.ts';
import type { Finding, } from './package-test-kinds-check.ts';
import type { TestKind, } from './package-test-kinds-needs.ts';
import { RUST_FORMAT_EXCUSE_KIND, } from './package-test-kinds-rust-format.ts';
import {
  RUST_TESTS_FOR_RELEASE_EXCUSE_KIND,
  SPEED_WORDS,
} from './package-test-kinds-rust-test-profile.ts';
import { RUST_TESTS_NOT_RUN_EXCUSE_KIND, } from './package-test-kinds-rust-tests-run.ts';
import { SPEED_TEST_ENTRIES, } from './package-test-kinds-speed-entries.ts';

/**
 What each kind of test is, and the rule that asks for it.
 */
const KIND_WORDS: Readonly<Record<TestKind, string>> = {
  'own-tests': 'holds code and no test of its own runs (PKG)',
  'starts-the-command': 'no test starts the command (VB1)',
  'uses-the-built-file': 'is a plugin or a server, and no test uses the built file its users get (VB1, VUB)',
  'runs-in-a-browser': 'is a web page, and no test runs it in a browser (VB5)',
  'large-or-hostile-input': 'reads text, and no test gives it large or hostile input (RG2, STB)',
  'speed-test': 'has no speed test and no entry that says whose test covers it (HFM)',
};

/**
 What the test that closes a gap looks like to the check, for the kinds a reader could not guess from their names.
 */
const HOW_TO_SUPPLY: Readonly<Record<TestKind, string>> = {
  'own-tests': 'a test file that a Pants target runs',
  'starts-the-command': 'a test that starts a process and names the built entry, or CARGO_BIN_EXE_<name> in Rust',
  'uses-the-built-file': 'a test that imports or starts what is under dist/ or bundle/, or the source file the manifest ships',
  'runs-in-a-browser': 'a *.browser.test.ts, a test that drives Playwright or agent-browser, or a Wayland window test',
  'large-or-hostile-input':
    'a test file named for it (large, huge, hostile, adversarial, growth, broken, malformed, deep or fuzz), a test using '
      + 'fast-check or proptest, a .fuzz sidecar, or its path under "largeOrHostileInputTests" in the package\'s package-kind.json',
  'speed-test': 'a test through one of the speed-test helpers named in the message',
};

/**
 How many unrun files one finding lists before it counts the rest.
 */
const MOST_FILES_LISTED = 10;

/**
 The words of one finding.

 @param finding - the finding

 @returns its lines

 @example
 ```ts
 messageOf({ problem: 'unclear', folder: 'package/a/b' });
 ```
 */
export function messageOf(finding: Finding,): string {
  if (finding.problem === 'unreadable') return finding.detail;
  if (finding.problem === 'covering-without-speed-test') return [
    `${finding.folder}: its speed-test entry in ${SPEED_TEST_ENTRIES} names ${finding.covering} as the package whose speed test runs through it, but ${finding.covering} ${finding.gone ? 'is no package of this repository' : 'has no speed test'}.`,
    '  Name a package that has a speed test, write one in that package, or change the entry.',
  ].join('\n',);
  if (finding.problem === 'speed-test-stale') return [
    `${finding.folder}: its ${finding.entryKind} speed-test entry in ${SPEED_TEST_ENTRIES} no longer holds (${finding.why}).`,
    '  The package has a speed test now, is gone, or the entry no longer names a gap. Remove the entry.',
  ].join('\n',);
  if (finding.problem === 'unclear') return [
    `${finding.folder}: the check cannot tell what this package is, because it holds code and no manifest.`,
    '  Add the package.json or Cargo.toml its code needs, or state its kind in package-kind.json.',
  ].join('\n',);
  if (finding.problem === 'stale') {
    /**
     The excuse that excuses nothing.
     */
    const { excuse, } = finding;
    return [
      `${finding.folder}: the entry for ${excuse.kind}${excuse.name === '' ? '' : ` ${excuse.name}`} in ${EXCUSE_LIST} no longer holds (${excuse.why}).`,
      '  What it excuses is there now, or is no longer asked of the package. Remove the entry.',
    ].join('\n',);
  }
  if (finding.problem === 'no-format-check') return [
    `${finding.folder}: the crate has no format.rust.check target, so nothing notices when its Rust is not formatted.`,
    '  Format it and add the target to its BUILD.',
    ...(finding.example === '' ? [] : [`  One to copy from: ${finding.example}`,]),
    `  Or, while somebody is changing the crate, add to ${EXCUSE_LIST}:`,
    `    "${finding.folder}": { "${RUST_FORMAT_EXCUSE_KIND}": "<who has it>" }`,
  ].join('\n',);
  if (finding.problem === 'no-run-rust-tests') return [
    `${finding.folder}: the crate holds Rust tests and no push check runs a task that tests them.`,
    '  Make a push check run the crate\'s test task, or add to',
    `  ${EXCUSE_LIST}: "${finding.folder}": { "${RUST_TESTS_NOT_RUN_EXCUSE_KIND}": "<why no push check runs them yet>" }`,
  ].join('\n',);
  if (finding.problem === 'rust-tests-for-release') return [
    `${finding.folder}: ${finding.place} compiles Rust tests with --release, which can take twenty times the processor time of Cargo's quick profile after each change.`,
    '  Remove --release there, and look for paths under target/release that name the built program.',
    '  When the tests are too slow then, give them the optimisation they need in the crate\'s Cargo.toml:',
    '    [profile.test]',
    '    opt-level = 1',
    `  A task that measures speed may keep it when a word of its name says so: ${[...SPEED_WORDS,].join(', ',)}.`,
    `  With another reason, such as a release build its job makes anyway, add to ${EXCUSE_LIST}:`,
    `    "${finding.folder}": { "${RUST_TESTS_FOR_RELEASE_EXCUSE_KIND}": { "${finding.place}": "<why>" } }`,
  ].join('\n',);
  if (finding.problem === 'unrun') return [
    `${finding.folder}: no Pants target runs these test files, so they can fail without anyone seeing it:`,
    ...finding.files
      .slice(
      0,
      MOST_FILES_LISTED,
      )
      .map(function indented(file,): string {
        return `    ${file}`;
      },),
    ...(finding.files
      .length
      > MOST_FILES_LISTED
      ? [`    and ${String(finding.files
        .length
        - MOST_FILES_LISTED,)} more`,]
      : []),
    '  Name each file in a test target of its BUILD, or add to',
    `  ${EXCUSE_LIST}: "${finding.folder}": { "unrun-test-files": { "<file or pattern>": "<why no task runs it>" } }`,
  ].join('\n',);
  /**
   The package the example stands in.
   */
  const examplePackage = finding.example
    .split('/',)
    .slice(
    0,
    -1,
    );
  if (finding.kind === 'speed-test') return [
    `${finding.folder}: ${KIND_WORDS['speed-test']}.`,
    '  Write a speed test through one of these repository helpers, by the kind of package:',
    '  - a command a person waits for: expectDiskWorkOfRunWithin or countDiskWork from @monochromatic-dev/test-harness-core for disk work, expectWithinTimesOfControl from @monochromatic-dev/test-harness-core-expect for processor time timed in turns, or monochromatic-speed-comparison-in-turns in Rust;',
    '  - a hook or on-call process: expectAnswerWithinTimesOfDoingNothing from @monochromatic-dev/claude-code-plugin-source for a Claude Code hook, expectExtensionWithinTimesOfAnEmptyOne from @monochromatic-dev/pi-shared-extension-verification for a Pi extension, expectToolListWithinTimesOfAnEmptyServer from @monochromatic-dev/mcp-stdio for an MCP server, or expectWithinTimesOfControl;',
    '  - a function over large input: expectLinearTimeGrowth or expectLinearTimeGrowthAsync from @monochromatic-dev/test-harness-core-expect in TypeScript, monochromatic-time-growth-with-input-size in Rust, assertTimeGrowsWithInputSize in Kotlin, or countDiskWork when disk work is the cost;',
    '  - a window\'s or page\'s first picture: expectWithinTimesOfControl in TypeScript, expectBuiltPageWithinTimesOfAnEmptyOne from @monochromatic-dev/test-harness-core for a built web page against an empty page, or monochromatic-speed-comparison-in-turns in Rust, timed in turns against a control;',
    '  - an Android cost test: liveHeapBytes, liveHeapClasses or allocatedBytes.',
    ...((finding.example === '') ? [] : [`  One to use as a model: ${finding.example}`,]),
    '  Read package/monorepo-task/core-exec/README.md, "The package test kinds check", "The list of excuses" and "The list of speed-test entries".',
    `  Or add to ${SPEED_TEST_ENTRIES} one entry:`,
    `    "${finding.folder}": { "covered-by": { "package": "<a package whose speed test runs through it>", "reason": "<why>" } }`,
    `    "${finding.folder}": { "nothing-takes-time": "<why nothing takes time>" }`,
    `    "${finding.folder}": { "test-still-to-be-written": "<why it is still to be written>" }`,
  ].join('\n',);
  return [
    `${finding.folder}: ${KIND_WORDS[finding.kind]}${finding.command === '' ? '' : `: ${finding.command}`}.`,
    `  Write ${HOW_TO_SUPPLY[finding.kind]}.`,
    ...((finding.example === '') || (examplePackage.length === 0) ? [] : [`  One to copy from: ${finding.example}`,]),
    `  Or, when there is nothing to test, add to ${EXCUSE_LIST}:`,
    finding.kind === 'starts-the-command'
      ? `    "${finding.folder}": { "${finding.kind}": { "${finding.command}": "<why>" } }`
      : `    "${finding.folder}": { "${finding.kind}": "<why>" }`,
  ].join('\n',);
}
