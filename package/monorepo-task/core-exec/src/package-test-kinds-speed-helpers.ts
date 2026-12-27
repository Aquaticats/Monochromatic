/**
 Which files supply a speed test (`HFM`): those that use one of the repository's speed-test helpers, never a name alone.

 A test file counts when a task runs it; a comment never counts because the facts of each language skip comments. The
 helpers are listed by the kind of package they fit, so the message of a missing kind says what to write.

 @module
 */

import type { KotlinFacts, } from './package-test-kinds-kotlin.ts';
import type { Repository, } from './package-test-kinds-repository.ts';
import type { RustFacts, } from './package-test-kinds-rust.ts';
import type { TestProgram, } from './package-test-kinds-test-programs.ts';

//region TypeScript and JavaScript

/**
 Identifiers exported by the repository's shared speed-test helpers, and by the test-side helpers that already time a
 package's work in turns.

 - `@monochromatic-dev/test-harness-core`: `countDiskWork`, `expectDiskWorkOfRunWithin`, `readingEachFileOnce`;
 - `@monochromatic-dev/test-harness-core-expect`: `expectDiskWorkWithin`, `expectLinearTimeGrowth`,
   `expectLinearTimeGrowthAsync`, `measureTwoSizeRatio`, `measureTwoSizeRatioAsync`, `expectWithinTimesOfControl`;
 - `@monochromatic-dev/test-harness-core`: `expectBuiltPageWithinTimesOfAnEmptyOne`, `expectWithinTimesOfControl`, `timeAProgramRun`;
 - `@monochromatic-dev/claude-code-plugin-source`: `expectAnswerWithinTimesOfDoingNothing`;
 - `@monochromatic-dev/pi-shared-extension-verification`: `expectExtensionWithinTimesOfAnEmptyOne`;
 - `@monochromatic-dev/mcp-stdio`: `expectToolListWithinTimesOfAnEmptyServer`;
 - `desktop-notification/core`: `runPostingProgram`, which runs the posting program against a stand-in in turns.
 */
const SCRIPT_SPEED_HELPER_IDENTIFIERS: ReadonlySet<string> = new Set([
  'countDiskWork',
  'expectAnswerWithinTimesOfDoingNothing',
  'expectBuiltPageWithinTimesOfAnEmptyOne',
  'expectDiskWorkOfRunWithin',
  'expectDiskWorkWithin',
  'expectExtensionWithinTimesOfAnEmptyOne',
  'expectLinearTimeGrowth',
  'expectLinearTimeGrowthAsync',
  'expectToolListWithinTimesOfAnEmptyServer',
  'expectWithinTimesOfControl',
  'measureTwoSizeRatio',
  'measureTwoSizeRatioAsync',
  'readingEachFileOnce',
  'runPostingProgram',
  'timeAProgramRun',
],);

/**
 Parts of module specifiers that name a shared speed-test helper module, for a test whose import is aliased or only
 names a helper module.
 */
const SCRIPT_SPEED_HELPER_MODULE_PARTS: readonly string[] = [
  'answer-time-against-a-hook-that-does-nothing',
  'count-disk-work',
  'disk-work',
  'expect-disk-work',
  'time-a-built-extension',
  'time-a-program-run',
  'time-a-started-server',
  'time-against-control',
  'two-size-ratio',
];

/**
 Whether a test file or test-task driver uses a speed-test helper.

 @param repository - the loaded repository

 @param program - the test file with the test-side files it imports

 @returns true when its code uses one of the helpers

 @example
 ```ts
 scriptUsesSpeedHelper({ repository, program });
 ```
 */
export function scriptUsesSpeedHelper({
  repository,
  program,
}: {
  readonly repository: Repository;
  readonly program: TestProgram;
},): boolean {
  return program.specifiers
    .some(function namesHelperModule({ specifier, },): boolean {
      return SCRIPT_SPEED_HELPER_MODULE_PARTS.some(function isPart(part,): boolean {
        return specifier.includes(part,);
      },);
    },)
    || program.testSide
      .some(function usesHelperIdentifier(path,): boolean {
        /**
         What the helper file imports.
         */
        const facts = repository.scripts
          .get(path,);
        if (facts === undefined) return false;
        return [...facts.identifiers,].some(function isHelper(name,): boolean {
          return SCRIPT_SPEED_HELPER_IDENTIFIERS.has(name,);
        },);
      },);
}

//endregion TypeScript and JavaScript

//region Rust

/**
 Identifiers and string paths of the repository's Rust speed-test helpers.

 - the crates `package/time-growth-with-input-size/core-rust` and
   `package/speed-comparison-in-turns/core-rust`;
 - the source path of the growth crate, for a crate that reads it with `#[path]` instead of a dependency;
 - `count-disk-work-for-a-test-in-another-language.ts`, which a Rust test starts through `node`;
 - `assert_count_grows_linearly`, the counted-growth helper of the shared search core's speed test;
 - `expect_first_window_within_times_of`, through which the window programs time their first picture against the
   smallest window;
 - `spread_of`, the timing helper of the desktop music player's scale tests;
 - `time_of_the_children`, the processor-time reader of the secret-store command's speed test.
 */
const RUST_SPEED_HELPER_IDENTIFIERS: ReadonlySet<string> = new Set([
  'assert_count_grows_linearly',
  'assert_time_grows_linearly',
  'compare_two_programs',
  'expect_first_window_within_times_of',
  'measure_growth',
  'monochromatic_speed_comparison_in_turns',
  'monochromatic_time_growth_with_input_size',
  'spread_of',
  'time_of_the_children',
],);

/**
 Strings that name a shared Rust speed-test helper file or source.
 */
const RUST_SPEED_HELPER_STRINGS: readonly string[] = [
  'count-disk-work-for-a-test-in-another-language.ts',
  'speed-comparison-in-turns/core-rust/src/lib.rs',
  'time-growth-with-input-size/core-rust/src/lib.rs',
];

/**
 Whether a Rust source uses a speed-test helper.

 @param facts - what the source declares

 @returns true when its code or a string names one of the helpers

 @example
 ```ts
 rustFactsUseSpeedHelper(rustFactsOf({ sourceText: 'use monochromatic_speed_comparison_in_turns::compare_two_programs;' })); // true
 ```
 */
export function rustFactsUseSpeedHelper(facts: RustFacts,): boolean {
  return [...facts.identifiers,].some(function isHelper(name,): boolean {
    return RUST_SPEED_HELPER_IDENTIFIERS.has(name,);
  },)
    || facts.strings
      .some(function namesHelperFile(text,): boolean {
        return RUST_SPEED_HELPER_STRINGS.some(function isPart(part,): boolean {
          return text.includes(part,);
        },);
      },);
}

//endregion Rust

//region Kotlin

/**
 Identifiers of the Kotlin test helpers that count a cost, or time a function at two input sizes.

 - `liveHeapBytes` and `liveHeapClasses`: the JVM's own live-heap count, shared by android-app's cost tests;
 - `allocatedBytes`: bytes a test's thread allocated, shared by android-app's cost tests;
 - `assertTimeGrowsWithInputSize`: processor time of the measuring thread at two input sizes, one twice the
   other, in the test support of `package/linter/kotlin`.
 */
const KOTLIN_SPEED_HELPER_IDENTIFIERS: ReadonlySet<string> = new Set([
  'allocatedBytes',
  'assertTimeGrowsWithInputSize',
  'liveHeapBytes',
  'liveHeapClasses',
]);

/**
 Whether a Kotlin test uses one of the Kotlin cost or growth helpers.

 @param facts - what the source declares

 @returns true when its code names one of the helpers

 @example
 ```ts
 kotlinFactsUseSpeedHelper(kotlinFactsOf({ sourceText: 'liveHeapBytes()' })); // true
 ```
 */
export function kotlinFactsUseSpeedHelper(facts: KotlinFacts,): boolean {
  return [...facts.identifiers,].some(function isHelper(name,): boolean {
    return KOTLIN_SPEED_HELPER_IDENTIFIERS.has(name,);
  },);
}

//endregion Kotlin
