/**
 What one rendered branch check keeps of a step's output: the placeholders that keep machine names, addresses and
 identifiers out of a log, the failed test names nextest printed, the summary sentence, and the rule that makes a step
 red.

 The nextest lines below are captured forms from this repository's own records.
 */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  failedTestNamesOf,
  maskMachineText,
  newFailedTestNamesOf,
  stepIsBad,
  summaryLinesOf,
} from './native-rented-branch-mask.ts';

/**
 A nextest FAIL line with its progress indent, copied from `native-rented-gate-pid-namespace-controls.unit.test.ts:382`
 where it stands for the emitter's own line.
 */
const FAIL_LINE
  = '        FAIL [   0.500s] (2/2) monochromatic-git-policy-cli a_module::tests::a_failing_control';

/**
 A nextest TIMEOUT line with its progress indent, copied from
 `doc/the-relative-part-control-left-the-manager-it-no-longer-meets-and-keeps-a-bound-evidence/red-1-the-control-s-timed-out-run-on-de-r1-2026-12-06.txt:629`.
 */
const TIMEOUT_LINE
  = '     TIMEOUT [ 300.006s] (1/1) monochromatic-git-policy-cli::native_binary long_runtime_directory::a_first_commit_is_made_where_the_long_runtime_directory_has_a_relative_part_and_is_not_there_yet';

/**
 A nextest signal-ended line with its progress indent, copied from
 `doc/the-gate-after-the-release-of-0.6.1-alpha.61-2026-12-04.md:218`.
 */
const SIGNAL_LINE
  = '  SIGTERM [   0.015s] (10048/13770) monochromatic-git-policy-cli worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_stop_that_is_refused_ends_the_units_tasks_and_says_which_happened';

/**
 A nextest summary line, copied from
 `doc/the-three-service-pruned-controls-stage-a-removal-the-landing-really-meets-2026-12-08.md:381`.
 */
const SUMMARY_LINE
  = '     Summary [  24.057s] 290 tests run: 290 passed, 12356 skipped';

/**
 A nextest run count of no tests, which no test step may call green.
 */
const NO_TESTS_SUMMARY = '     Summary [   0.001s] 0 tests run: 0 passed, 1453 skipped';

await describe({
  name: 'native-rented-branch masking and step judgement',
  children: [
    it({
      name: 'masks terminal colours, both prefixes, mvm-prefixed names, addresses and identifiers',
      fn: async () => {
        /**
         One output holding every kind of value the mask removes.
         */
        const text = [
          '\u001B[31mqa-r1\u001B[0m and qb-r2 and mvm-qa-r1',
          'an address 10.20.30.40 and an id 12345678-1234-1234-1234-123456789abc',
          'a long id 0123456789abcdef0123456789abcdef and another round zc-r1',
          '',
        ].join('\n',);
        /**
         The masked text.
         */
        const masked = maskMachineText({
          text,
          letters: 'qa',
          testLetters: 'qb',
        },);
        expect(masked,).toContain('<machine> and <machine> and <machine>',);
        expect(masked,).toContain('<address>',);
        expect(masked,).toContain('<id>',);
        expect(masked,).not.toContain('qa-r1',);
        expect(masked,).not.toContain('qb-r2',);
        expect(masked,).not.toContain('10.20.30.40',);
        expect(masked,).not.toContain('\u001B',);
        expect(masked,).toContain('zc-r1',);
      },
    },),
    it({
      name: 'reads every failed, timed out and signalled test name once and sorted',
      fn: async () => {
        /**
         One output holding two failures, a timeout, a signal and a passing line.
         */
        const text = [
          FAIL_LINE,
          FAIL_LINE,
          TIMEOUT_LINE,
          SIGNAL_LINE,
          '        PASS [   0.002s] (1654/1685) monochromatic-git-policy-cli::native_binary a_pass',
          '',
        ].join('\n',);
        expect(failedTestNamesOf({ text, },),).toEqual([
          'a_module::tests::a_failing_control',
          'long_runtime_directory::a_first_commit_is_made_where_the_long_runtime_directory_has_a_relative_part_and_is_not_there_yet',
          'worktree_clone_forced_removal::the_stops_the_act_makes::tests::a_stop_that_is_refused_ends_the_units_tasks_and_says_which_happened',
        ],);
      },
    },),
    it({
      name: 'excuses every failed name a known pattern matches',
      fn: async () => {
        expect(newFailedTestNamesOf({
          failed: [
            'a::b',
            'c::d',
          ],
          known: [
            // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the settings hold patterns as regular expressions; input: two short test names; backtracking: anchored literal, so no repetition nests
            /^a::/u,
            // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the settings hold patterns as regular expressions; input: two short test names; backtracking: one literal, so no repetition nests
            /never/u,
          ],
        },),).toEqual(['c::d',],);
      },
    },),
    it({
      name: 'reads every summary sentence from its word to its line end',
      fn: async () => {
        /**
         One output holding the summary line and another line that names Summary in error prose.
         */
        const text = `${SUMMARY_LINE}\nSummary] asking Git failed\n`;
        expect(summaryLinesOf({ text, },),).toEqual([
          'Summary [  24.057s] 290 tests run: 290 passed, 12356 skipped',
          'Summary] asking Git failed',
        ],);
      },
    },),
    it({
      name: 'judges a step red by the scratch rule: new failure, no failure line, or no tests run',
      fn: async () => {
        expect(stepIsBad({
          what: 'check',
          status: 0,
          failed: [],
          newFailed: [],
          text: '',
        },),).toBe(false,);
        expect(stepIsBad({
          what: 'check',
          status: 1,
          failed: [
            'a::b',
          ],
          newFailed: [
            'a::b',
          ],
          text: '',
        },),).toBe(true,);
        expect(stepIsBad({
          what: 'check',
          status: 1,
          failed: [],
          newFailed: [],
          text: 'error: failed\n',
        },),).toBe(true,);
        expect(stepIsBad({
          what: 'test',
          status: 0,
          failed: [],
          newFailed: [],
          text: SUMMARY_LINE,
        },),).toBe(false,);
        expect(stepIsBad({
          what: 'test',
          status: 0,
          failed: [],
          newFailed: [],
          text: NO_TESTS_SUMMARY,
        },),).toBe(true,);
        expect(stepIsBad({
          what: 'test:binary',
          status: 100,
          failed: [
            'a::b',
          ],
          newFailed: [],
          text: SUMMARY_LINE,
        },),).toBe(false,);
      },
    },),
  ],
},);
