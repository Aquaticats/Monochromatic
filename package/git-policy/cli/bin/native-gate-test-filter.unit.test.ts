import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  acceptedGateOptions,
  gateTestFilterOf,
  suiteCommandOf,
  testFilterOption,
  unknownOptionRefusal,
} from './native-gate-test-filter.ts';
import {
  runArguments,
} from './native-test-containerfile.ts';
import {
  NativeVerificationError,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 One filter holding every character a shell would read: a single quote, a double quote, a space, a semicolon, a dollar
 sign and a newline. A suite has no test whose name holds these, so nothing runs it; the words are what the tests below
 hand the module under test.
 */
const filterWithShellSyntax = 'waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::a control\'s "name"; $HOME\nsecond line';

await describe({
  name: '',
  children: [
    describe({
      name: suiteCommandOf.name,
      children: [
        it({
          name: 'leaves the image\'s own command in place when no filter is given',
          fn: async () => {
            expect(suiteCommandOf({},),).toEqual([],);
          },
          timeout: 10_000,
        },),
        it({
          name: 'appends the filter after the image\'s own run words',
          fn: async () => {
            expect(suiteCommandOf({ filter: 'known_instants_match_to_iso_string', },),).toEqual([
              ...runArguments,
              'known_instants_match_to_iso_string',
            ],);
          },
          timeout: 10_000,
        },),
        it({
          name: 'keeps a filter holding a quote, a space, a semicolon and a dollar sign as one word',
          fn: async () => {
            /**
             The words the suite's container is given when that filter names the test.
             */
            const words = suiteCommandOf({ filter: filterWithShellSyntax, },);
            expect(words,).toHaveLength(runArguments.length + 1,);
            expect(words.at(-1,),).toBe(filterWithShellSyntax,);
          },
          timeout: 10_000,
        },),
      ],
    },),
    describe({
      name: gateTestFilterOf.name,
      children: [
        it({
          name: 'answers no filter when the option is absent',
          fn: async () => {
            expect(gateTestFilterOf({ options: [], },),).toEqual({
              unknown: [],
            },);
          },
          timeout: 10_000,
        },),
        it({
          name: 'reads the value the task\'s parser kept beside the option',
          fn: async () => {
            expect(gateTestFilterOf({ options: [testFilterOption, filterWithShellSyntax,], },),).toEqual({
              filter: filterWithShellSyntax,
              unknown: [],
            },);
          },
          timeout: 10_000,
        },),
        it({
          name: 'keeps the last repeat of the option, as the limit options do',
          fn: async () => {
            expect(gateTestFilterOf({
              options: [
                testFilterOption,
                'the-first',
                testFilterOption,
                'the-last',
              ],
            },),).toEqual({
              filter: 'the-last',
              unknown: [],
            },);
          },
          timeout: 10_000,
        },),
        it({
          name: 'names an option the task does not know, with the value beside it',
          fn: async () => {
            expect(gateTestFilterOf({ options: ['--unknown', 'its-value',], },),).toEqual({
              unknown: ['--unknown', 'its-value',],
            },);
          },
          timeout: 10_000,
        },),
        it({
          name: 'refuses the option with no value, naming it',
          fn: async () => {
            expect(() => gateTestFilterOf({ options: [testFilterOption,], },),).toThrow(NativeVerificationError,);
            expect(() => gateTestFilterOf({ options: [testFilterOption,], },),).toThrow(testFilterOption,);
          },
          timeout: 10_000,
        },),
        it({
          name: 'refuses an empty filter, which would name no test and run every one',
          fn: async () => {
            expect(() => gateTestFilterOf({ options: [testFilterOption, '',], },),).toThrow(NativeVerificationError,);
            expect(() => gateTestFilterOf({ options: [testFilterOption, '',], },),).toThrow(testFilterOption,);
          },
          timeout: 10_000,
        },),
      ],
    },),
    describe({
      name: unknownOptionRefusal.name,
      children: [
        it({
          name: 'names the option the task does not know and every option it accepts',
          fn: async () => {
            /**
             The refusal a person reads after passing an option this task has never had.
             */
            const text = unknownOptionRefusal({ unknown: ['--unknown', 'its-value',], },);
            expect(text,).toContain('--unknown its-value',);
            expect(text,).toContain(acceptedGateOptions,);
            expect(text,).toContain(testFilterOption,);
          },
          timeout: 10_000,
        },),
      ],
    },),
  ],
},);
