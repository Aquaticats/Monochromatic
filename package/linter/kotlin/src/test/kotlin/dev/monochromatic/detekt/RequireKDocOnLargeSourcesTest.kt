// [RequireKDoc] on very large sources: the right findings and no stack overflow however deep the
// source nests.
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
 *     The large-source tests parse a text and then run the rule over its tree.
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

}
