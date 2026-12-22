/**
 The gate task's test filter: the one option that reruns named tests in the gate's own image, and the words it adds to the
 suite's container command line.

 A gate that failed one control had to be rerun whole, because the task accepted only its three limit options; a round
 with one failing control ran it on the host instead, against the host's Git rather than the image's, which answers a
 different question and cost a round each time (issue 6438, entry 1). `--test-filter <name>` narrows the suite's
 container to nextest's own name filter and leaves every other step of the gate as it was.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  runArguments,
} from './native-test-containerfile.ts';
import {
  NativeVerificationError,
} from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

//region The option and the words the task accepts

/**
 The option's own word, given after the `--` of the task.
 */
export const testFilterOption = '--test-filter';

/**
 Every option the task accepts, as its refusal names them: three container limits and the test filter.
 */
export const acceptedGateOptions: string =
  `--memory <size>, --cpus <count>, --pids-limit <count> and ${testFilterOption} <name>`;

//endregion The option and the words the task accepts

//region Reading the option

/**
 The test filter one task run was given, and every option the task does not know.
 */
export type GateTestFilter = {
  /**
   The test name filter nextest receives, which is one word whatever it holds, absent when no option was given.
   */
  readonly filter?: string;
  /**
   Every option the task does not know, each with the token beside it, as the task's refusal names them.
   */
  readonly unknown: readonly string[];
};

/**
 One leftover argument of the task and the token beside it.

 `parseContainerLimitOptions` keeps every option it does not own together with the token after it, so this pair is the
 unit every reader here works on, and a limit option's value is never read as an option of this task.
 */
type OptionPair = {
  /**
   The option or stray argument this pair names.
   */
  readonly option: string;
  /**
   The token beside it, absent when the option ends the arguments.
   */
  readonly value?: string;
};

/**
 The leftover arguments as the pairs `parseContainerLimitOptions` kept.

 @param options - the arguments `parseContainerLimitOptions` left over, in command-line order

 @returns one pair per option, in command-line order, the last argument alone when it has no token beside it

 @example
 ```ts
 optionPairsOf({ options: ['--unknown', 'its-value'] });
 // [{ option: '--unknown', value: 'its-value' }]
 ```
 */
function optionPairsOf({ options }: { readonly options: readonly string[]; },): readonly OptionPair[] {
  /**
   The pairs read so far.
   */
  const pairs: OptionPair[] = [];
  for (let index = 0; index < options.length; index += 2) {
    /**
     The option this pair names.
     */
    const option = options[index] ?? '';
    /**
     The token beside it, absent when the option ends the arguments.
     */
    const value = options[index + 1];
    pairs.push({
      option,
      ...(value === undefined ? {} : { value, }),
    });
  }
  return pairs;
}

/**
 The filter one repeat of the option names, refusing the two values that name no test.

 @param pair - one leftover pair whose option is {@link testFilterOption}

 @returns the filter that repeat gave

 @throws NativeVerificationError when the repeat has no value, or an empty one, which names no test and would leave the
   suite running every one

 @example
 ```ts
 const filter = filterValueOf({ pair: { option: '--test-filter', value: 'waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::one_control' } });
 ```
 */
function filterValueOf({ pair }: { readonly pair: OptionPair; },): string {
  if (pair.value === undefined)
    throw new NativeVerificationError(`${testFilterOption} needs a test name filter as the argument after it, as in ${testFilterOption} waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::one_control.`);
  // nextest reads an empty filter as one that matches every test, so a run given one would look filtered while running
  // the whole suite; refusing it here is what keeps a green filtered run a run of the test it names.
  if (pair.value === '')
    throw new NativeVerificationError(`${testFilterOption} was given an empty test name filter, which names no test and would leave the suite running every one; give a test's own name, as in ${testFilterOption} waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::one_control.`);
  return pair.value;
}

/**
 The refusal text a task throws when it is given an option it does not know.

 @param unknown - every option the task does not know, each with the token beside it

 @returns one sentence naming the options and the whole grammar the task accepts

 @example
 ```ts
 throw new NativeVerificationError(unknownOptionRefusal({ unknown: ['--unknown'] }));
 ```
 */
export function unknownOptionRefusal({ unknown }: { readonly unknown: readonly string[]; },): string {
  return `Only ${acceptedGateOptions} are accepted, got ${unknown.join(' ',)}.`;
}

/**
 Read the task's test filter out of the arguments its limit parser left.

 The last repeat of the option wins, as it does for the limit options; every repeat is still checked, so a run that named
 one filter without a value is refused rather than quietly run with an earlier one.

 @param options - the arguments `parseContainerLimitOptions` left over, in command-line order

 @returns the filter the last repeat gave, and every option the task does not know

 @throws NativeVerificationError when a repeat of the option arrives with no value, or with an empty one

 @example
 ```ts
 const { filter, unknown } = gateTestFilterOf({ options: ['--test-filter', 'waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::one_control'] });
 ```
 */
export function gateTestFilterOf({ options }: { readonly options: readonly string[]; },): GateTestFilter {
  /**
   The leftover arguments as the pairs the limit parser kept.
   */
  const pairs = optionPairsOf({ options, },);
  /**
   The filter the last repeat of the option gave.
   */
  const filter = pairs
    .filter(function isThisOption(pair: OptionPair,): boolean {
      return pair.option === testFilterOption;
    },)
    .map(function readFilter(pair: OptionPair,): string {
      return filterValueOf({ pair, },);
    },)
    .at(-1,);
  /**
   Every option the task does not know, each with the token beside it.
   */
  const unknown = pairs
    .filter(function isAnotherOption(pair: OptionPair,): boolean {
      return pair.option !== testFilterOption;
    },)
    .flatMap(function wordsOf(pair: OptionPair,): readonly string[] {
      if (pair.value === undefined)
        return [pair.option,];
      return [
        pair.option,
        pair.value,
      ];
    },);
  return {
    ...(filter === undefined ? {} : { filter, }),
    unknown,
  };
}

//endregion Reading the option

//region The suite's container command line

/**
 The words the suite's container is given after its image: none when no filter is given, so the image's own `CMD` runs
 unchanged, and the image's own run words plus the filter as one word when one is.

 `bin/native-test-containerfile.ts` declares the image's `CMD` from {@link runArguments}, so the words here are that same
 list: a filtered run compiles and runs what the whole gate runs, narrowed to the tests nextest's name filter matches.
 The filter is inserted as one element of the array `podman run` receives, and nothing between this task and nextest
 re-reads it: `package/test-container/core/src/native-verification-process.ts` starts the container engine from an argument array with no shell, the
 image declares a `CMD` array with no `ENTRYPOINT` and no `SHELL`, and the engine execs the container's command array as
 it stands. So a quote, a space, a semicolon or a dollar sign is one byte sequence inside one word: there is no line to
 quote it for, and quoting it would hand nextest the quotes instead of the characters they name.

 @param choice - the option the task read, whose filter is what narrows the suite

 @returns the words after the image, empty when no filter was given

 @example
 ```ts
 const words = suiteCommandOf({ filter: 'waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::one_control' });
 // [...runArguments, 'waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::tests::one_control']
 ```
 */
export function suiteCommandOf(choice: { readonly filter?: string; },): readonly string[] {
  if (choice.filter === undefined)
    return [];
  return [
    ...runArguments,
    choice.filter,
  ];
}

//endregion The suite's container command line
