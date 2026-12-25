// [RequireKDoc] on very large sources: the right findings, no stack overflow however deep the
// source nests, and time that grows in proportion to the source.
package dev.monochromatic.detekt

/**
 * What:
 *     `Finding` is detekt's record of one complaint: a message and the place it is about.
 * Why:
 *     The tests read the names out of the messages.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { Finding } from "detekt";
 * ```
 */
import dev.detekt.api.Finding

/**
 * What:
 *     `lint` is a helper of detekt's test library. It is an extension: a function written outside
 *     `Rule` that is called as if it were one of its methods. It parses a source text, runs the
 *     rule over it and drops findings the source suppresses.
 * Why:
 *     The findings tests want exactly what a detekt run would report for a text.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { lint } from "detekt-test";
 * ```
 */
import dev.detekt.test.lint

/**
 * What:
 *     `compileContentForTest` parses a source text into the compiler's tree for a file,
 *     without running any rule.
 * Why:
 *     The timing tests parse once and then time the rule's walk alone.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { parse } from "detekt-test-utils";
 * ```
 */
import dev.detekt.test.utils.compileContentForTest

/**
 * What:
 *     `LanguageVersionSettingsImpl` is the compiler's record of which Kotlin language version
 *     and features are on. Its `DEFAULT` value is the compiler's own default.
 * Why:
 *     Running a rule over a parsed file needs one.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { LanguageVersionSettings } from "kotlin-compiler";
 * ```
 */
import org.jetbrains.kotlin.config.LanguageVersionSettingsImpl

/**
 * What:
 *     `KtFile` is the compiler's tree for one parsed source file.
 * Why:
 *     The timing helper takes two parsed files.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { SourceFile } from "typescript";
 * ```
 */
import org.jetbrains.kotlin.psi.KtFile

/**
 * What:
 *     `assertEquals` is JUnit's check that two values are equal.
 *     JUnit is the usual test library on the Java platform.
 * Why:
 *     Compare the reported names with the expected ones.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { strictEqual } from "node:assert";
 * ```
 */
import org.junit.jupiter.api.Assertions.assertEquals

/**
 * What:
 *     `assertTrue` is JUnit's check that a condition holds, with a message when it does not.
 * Why:
 *     A time ratio is checked against a bound.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { ok } from "node:assert";
 * ```
 */
import org.junit.jupiter.api.Assertions.assertTrue

/**
 * What:
 *     `Test` is the mark JUnit looks for to find the test functions.
 * Why:
 *     Without `@Test` above it, a function is not run.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { it } from "node:test";
 * ```
 */
import org.junit.jupiter.api.Test

/**
 * What:
 *     `ManagementFactory` is the Java platform's door to measurements of the running program.
 * Why:
 *     It gives the processor time of one thread, which other programs on a busy machine
 *     cannot stretch the way they stretch elapsed time.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { threadCpuUsage } from "node:process";
 * ```
 */
import java.lang.management.ManagementFactory

/** Declarations in the long file, far more than any source file holds. */
private const val MANY_DECLARATIONS: Int = 20_000

/**
 * What:
 *     `private const val` is a constant of this file only, fixed when the program is built.
 *     This one is a nesting depth.
 * Why:
 *     The inherited walk overflowed a test thread's stack below 800 levels,
 *     so this is well past what a walk that calls itself can read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const DEEP_NESTING = 2_000;
 * ```
 */
private const val DEEP_NESTING: Int = 2_000

/** Rounds run and thrown away first, while the Java machine is still compiling the hot code. */
private const val WARMUP_ROUNDS: Int = 10

/** Nesting at the smaller size of the depth timing, doubled for the larger one. */
private const val TIMED_NESTING: Int = 250

/** Measured rounds. An odd number, so the middle one is a round that happened. */
private const val MEASURED_ROUNDS: Int = 9

/** Walks timed together as one sample of the long file, whose walk takes tens of milliseconds. */
private const val WALKS_OF_THE_LONG_FILE: Int = 3

/** Walks timed together as one sample of the nested file, whose walk takes well under a millisecond. */
private const val WALKS_OF_THE_NESTED_FILE: Int = 200

/**
 * Largest accepted ratio of the time at full size to the time at half size.
 * Work in proportion to the source measures near 2 and work in proportion to its square near 4.
 */
private const val MAX_GROWTH: Double = 3.0

/**
 * What:
 *     `class RequireKDocOnLargeSourcesTest` groups the tests; JUnit makes one object of it per test.
 * Why:
 *     JUnit runs test functions that are members of a class.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("RequireKDoc on large sources", () => { ... });
 * ```
 */
class RequireKDocOnLargeSourcesTest {
    /** Every second one of very many functions lacks KDoc, and exactly those are reported. */
    // What:     `@Test` is an annotation: a mark attached to the declaration below it.
    // Why:      It tells JUnit to run this function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it("reports every undocumented declaration of a long file", () => { ... });
    // ```
    @Test
    fun reportsEveryUndocumentedDeclarationOfALongFile() {
        /**
         * What:     `compile = false` is a named argument: the parameter's name is written at the call.
         *           `false` tells `lint` not to type-check the text before the rule reads it.
         * Why:      The rule reads syntax only, and type-checking a file this large takes far longer.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const findings = lint(rule, source, { compile: false });
         * ```
         */
        val findings: List<Finding> = RequireKDoc().lint(flatFunctions(MANY_DECLARATIONS, documentedEvery = 2), compile = false)

        assertEquals(oddNames(MANY_DECLARATIONS), reportedNames(findings))
    }

    /** Functions nested far deeper than a call stack allows are all read, and reported. */
    @Test
    fun reportsEveryUndocumentedDeclarationOfDeeplyNestedFunctions() {
        /** The findings of the rule's own walk over a nested source. */
        val findings: List<Finding> = findingsOfTheRule(nestedFunctions(DEEP_NESTING, documentedEvery = 2))

        assertEquals(oddNames(DEEP_NESTING), reportedNames(findings))
    }

    /** Declarations around very many nested blocks are found. */
    @Test
    fun reportsTheDeclarationsAroundVeryManyNestedBlocks() {
        /** The findings of the rule's own walk over nested blocks. */
        val findings: List<Finding> = findingsOfTheRule(nestedBlocks(DEEP_NESTING))

        // What:     `setOf(...)` builds a set, a collection where order does not count.
        // Why:      Which names are reported is the meaning; the order is not promised.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // new Set(["f", "x"])
        // ```
        assertEquals(setOf("f", "x"), reportedNames(findings))
    }

    /** The walk over twice as many declarations takes about twice as long. */
    @Test
    fun takesTimeInProportionToTheNumberOfDeclarations() {
        assertTimeInProportion(
            shape = "declarations side by side",
            half = compileContentForTest(flatFunctions(MANY_DECLARATIONS / 2, documentedEvery = 2)),
            full = compileContentForTest(flatFunctions(MANY_DECLARATIONS, documentedEvery = 2)),
            walksPerSample = WALKS_OF_THE_LONG_FILE,
        )
    }

    /**
     * The walk over twice as deep a source takes about twice as long.
     *
     * Everything is documented, so nothing is reported: for each finding detekt itself
     * climbs from the declaration to the top of the file, which would measure detekt
     * (doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md).
     */
    @Test
    fun takesTimeInProportionToTheDepthOfNesting() {
        assertTimeInProportion(
            shape = "declarations inside one another",
            half = compileContentForTest(nestedDocumentedBlocks(TIMED_NESTING)),
            full = compileContentForTest(nestedDocumentedBlocks(TIMED_NESTING * 2)),
            walksPerSample = WALKS_OF_THE_NESTED_FILE,
        )
    }

    /**
     * What:
     *     Parses a source and returns what the rule reports for it: `visitFile` is the rule's own
     *     entry point, without the filter for `@Suppress` that `lint` adds afterwards.
     * Why:
     *     detekt's filter climbs from each finding to the top of the file by calling itself, so
     *     on deeply nested source it overflows before the rule's answer can be seen
     *     (doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md).
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function findingsOfTheRule(source: string): Finding[]
     * ```
     */
    private fun findingsOfTheRule(source: String): List<Finding> {
        // What:     `compileContentForTest` parses the text; `visitFile` runs the rule over the tree.
        //           `LanguageVersionSettingsImpl.DEFAULT` is the compiler's default language settings.
        // Why:      These two steps are what `lint` does before it filters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return rule.visitFile(parse(source), LanguageVersionSettings.DEFAULT);
        // ```
        return RequireKDoc().visitFile(compileContentForTest(source), LanguageVersionSettingsImpl.DEFAULT)
    }

    /**
     * What:
     *     `private fun reportedNames(findings: List<Finding>): Set<String>` reads the quoted name
     *     out of each message. `Set` and its sibling `List`: a set forgets order and repeats.
     *     The count is checked first, so a repeated name cannot hide.
     * Why:
     *     Compare which declarations were reported, not the wording of the messages.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function reportedNames(findings: Finding[]): Set<string>
     * ```
     */
    private fun reportedNames(findings: List<Finding>): Set<String> {
        /**
         * What:     `map { ... }` calls the block once per finding; `it` is the finding.
         *           `substringAfter` and `substringBefore` cut at the first quote mark.
         * Why:      The name stands between the two quote marks of the message.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const names = findings.map((finding) => finding.message.split("'")[1]);
         * ```
         */
        val names: List<String> = findings.map { it.message.substringAfter('\'').substringBefore('\'') }
        /**
         * What:     `toSet()` turns a list into a set, dropping repeats.
         * Why:      If any name was reported twice, the set is smaller than the list.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const unique = new Set(names);
         * ```
         */
        val unique: Set<String> = names.toSet()
        assertEquals(names.size, unique.size, "a declaration was reported twice")
        return unique
    }

    /**
     * What:
     *     The names `f1`, `f3`, `f5` and so on below `count`.
     * Why:
     *     Those are the functions the sources with `documentedEvery = 2` leave without KDoc.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function oddNames(count: number): Set<string>
     * ```
     */
    private fun oddNames(count: Int): Set<String> {
        // What:     `1 until count step 2` is every second number from 1.
        //           `map` turns each into a name; `toSet` makes a set of them.
        // Why:      The expected answer, worked out from the size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Set(Array.from({ length: count / 2 }, (_, i) => `f${2 * i + 1}`));
        // ```
        return (1 until count step 2).map { "f$it" }.toSet()
    }

    /**
     * What:
     *     Times the rule's walk over a parsed file and over one twice its size, in turns
     *     (half, full, half), and fails when the middle ratio reaches [MAX_GROWTH].
     *     The two half-size runs of a round are equal runs: how far they differ is the noise.
     * Why:
     *     A ratio taken within one round says how the time grows on any machine at any load,
     *     where a fixed number of milliseconds would not.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function assertTimeInProportion(shape: string, half: SourceFile, full: SourceFile, walksPerSample: number): void
     * ```
     */
    private fun assertTimeInProportion(shape: String, half: KtFile, full: KtFile, walksPerSample: Int) {
        /**
         * What:     `ManagementFactory.getThreadMXBean()` returns the object that reports on threads.
         * Why:      Its `currentThreadCpuTime` is the processor time of this thread, in nanoseconds.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const threads = process;
         * ```
         */
        val threads = ManagementFactory.getThreadMXBean()
        assertTrue(threads.isCurrentThreadCpuTimeSupported, "this Java machine cannot measure a thread's processor time")

        // What:     `fun walk(file: KtFile): Long` is a function declared inside a function.
        //           `Long` and not `Int`: nanoseconds pass two billion within seconds.
        // Why:      The same measurement is taken many times.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const walk = (file: SourceFile): number => { ... };
        // ```
        fun walk(file: KtFile): Long {
            /** The thread's processor time before the walks. */
            val started: Long = threads.currentThreadCpuTime
            // Several walks in one sample, so a sample is long enough to measure.
            repeat(walksPerSample) {
                RequireKDoc().visitFile(file, LanguageVersionSettingsImpl.DEFAULT)
            }
            return threads.currentThreadCpuTime - started
        }

        // What:     `repeat(n) { ... }` runs the block `n` times.
        // Why:      The first walks also finish parsing the lazily parsed blocks of the files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let round = 0; round < WARMUP_ROUNDS; round++) { walk(half); walk(full); }
        // ```
        repeat(WARMUP_ROUNDS) {
            walk(half)
            walk(full)
        }

        /**
         * What:     `mutableListOf<Double>()` is an empty list that can grow; `listOf` cannot.
         *           `Double` is the 64-bit fraction type, its sibling `Float` the 32-bit one.
         * Why:      One ratio and one noise figure are collected per round.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const ratios: number[] = [];
         * ```
         */
        val ratios = mutableListOf<Double>()
        /** The noise figure of each round. */
        val differences = mutableListOf<Double>()
        repeat(MEASURED_ROUNDS) {
            /** Half size, full size, half size again. */
            val before: Long = walk(half)
            val doubled: Long = walk(full)
            val after: Long = walk(half)
            // What:     `toDouble()` converts a whole number to a fraction type.
            // Why:      Dividing two `Long`s would drop everything after the point.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ratios.push(doubled / ((before + after) / 2));
            // ```
            ratios.add(doubled.toDouble() / ((before + after).toDouble() / 2))
            // What:     `maxOf` and `minOf` pick the larger and the smaller of two values.
            // Why:      How far apart two runs of the same size are, always as a figure of at least 1.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // differences.push(Math.max(before, after) / Math.min(before, after));
            // ```
            differences.add(maxOf(before, after).toDouble() / minOf(before, after).toDouble())
        }

        /**
         * What:     `sorted()` returns a sorted copy; `[MEASURED_ROUNDS / 2]` is its middle element.
         * Why:      One disturbed round cannot decide the answer.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const median = [...ratios].sort((a, b) => a - b)[Math.floor(MEASURED_ROUNDS / 2)];
         * ```
         */
        val median: Double = ratios.sorted()[MEASURED_ROUNDS / 2]
        /**
         * What:     A text with values in it; `%.2f`.format(x) writes a fraction with two decimals.
         * Why:      A passing run still shows what was measured and how noisy it was.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const report = `${shape}: ratio ${median.toFixed(2)}, equal runs differ by up to ${worst.toFixed(2)}x`;
         * ```
         */
        val report = "$shape: full size takes ${"%.2f".format(median)} times half size; " +
            "two equal runs differ by up to ${"%.2f".format(differences.max())} times"
        println(report)
        assertTrue(median < MAX_GROWTH, report)
    }
}
