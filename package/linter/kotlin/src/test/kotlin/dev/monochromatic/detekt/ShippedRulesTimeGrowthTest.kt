// Every rule this package ships is timed at two sizes of made-up Kotlin source, one twice the
// other, through detekt's own way of running a rule. A rule that takes time in proportion to the
// pairs of declarations it reads instead of in proportion to the source fails here.
package dev.monochromatic.detekt

/**
 * What:
 *     `Config` is detekt's record of a rule's configuration settings; its `empty` value has none.
 *     It is the same shape a user's `detekt.yml` hands each rule.
 * Why:
 *     The rules are built the way detekt builds them from the provider, with no settings changed.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { Config } from "detekt";
 * ```
 */
import dev.detekt.api.Config

/**
 * What:
 *     `Rule` is the class every detekt rule extends; its `visitFile` runs the rule over one parsed
 *     source file and returns the findings.
 * Why:
 *     The provider's factories build `Rule` objects, and the measurement runs each one.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { Rule } from "detekt";
 * ```
 */
import dev.detekt.api.Rule

/**
 * What:
 *     `RuleName` is detekt's name for one rule in a rule set, such as `RequireKDoc`.
 * Why:
 *     This test asks the provider which rules the package ships and measures each by its name.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { RuleName } from "detekt";
 * ```
 */
import dev.detekt.api.RuleName

/**
 * What:
 *     `lint` is a helper of detekt's test library, called as if it were a method of a rule: it
 *     runs the rule over a parsed file, as detekt's analyzer does, and drops findings a `@Suppress`
 *     on the file or an enclosing declaration removes.
 * Why:
 *     The measurement calls the rule through detekt's own path rather than reaching inside it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { lint } from "detekt-test";
 * ```
 */
import dev.detekt.test.lint

/**
 * What:
 *     `compileContentForTest` parses a Kotlin source text into the compiler's tree for one file,
 *     without running any rule or type check.
 * Why:
 *     Detekt hands a rule a parsed file; the parse happens before any rule runs, so it is outside
 *     the timed work.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { parseSource } from "detekt-test-utils";
 * ```
 */
import dev.detekt.test.utils.compileContentForTest

/**
 * What:
 *     `LanguageVersionSettingsImpl` is the compiler's record of the Kotlin language version and
 *     features that are on; `DEFAULT` is the compiler's own default.
 * Why:
 *     Running a rule over a parsed file needs one, and detekt passes its configured one.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { LanguageVersionSettings } from "kotlin-compiler";
 * ```
 */
import org.jetbrains.kotlin.config.LanguageVersionSettingsImpl

/**
 * What:
 *     `KtFile` is the compiler's tree for one parsed Kotlin source file.
 * Why:
 *     The measurement works on a parsed file, the input type detekt hands to a rule.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { SourceFile } from "typescript";
 * ```
 */
import org.jetbrains.kotlin.psi.KtFile

/**
 * What:
 *     `assertTrue` is JUnit's check that a condition holds.
 * Why:
 *     The test checks that the package ships at least one rule to measure.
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
 *     `private data class` is a record type of this file: here, the made-up source for one rule
 *     and the first number of declaration blocks to try.
 *     `val` fields cannot be changed after construction.
 * Why:
 *     Every shipped rule names the shape that holds what it looks at, many times over, and this
 *     test refuses a rule that has no shape.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type RuleShape = {
 *   readonly name: string;
 *   readonly firstSize: number;
 *   readonly sourceOf: (size: number) => string;
 * };
 * ```
 */
private data class RuleShape(
    /** Shape of the made-up source, named in the printed report. */
    val name: String,
    /** Number of declaration blocks in the smaller input before it is doubled for being too short. */
    val firstSize: Int,
    /** Builds a source text holding `size` copies of the declaration block. */
    val sourceOf: (Int) -> String,
)

/**
 * What:
 *     Writes `count` blocks of made-up Kotlin source, each holding every kind of declaration the
 *     `RequireKDoc` rule looks at, some with a KDoc comment and some without, including the kinds
 *     it deliberately skips.
 * Why:
 *     The rule's work is proportional to the nodes and declarations of the file; a source with
 *     many of each exercised kind gives a measurement that can tell once-over-the-file work from
 *     work done for every pair of declarations.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function requireKDocSource(count: number): string
 * ```
 */
private fun requireKDocSource(count: Int): String {
    /**
     * What:     `StringBuilder` is a growable text buffer, where a `String` cannot change and
     *           adding to one in a loop copies all of it every time.
     * Why:      The source is built in one pass.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const source: string[] = [];
     * ```
     */
    val source = StringBuilder()
    // One block per repeat, with unique names so every declaration stands on its own.
    for (index in 0 until count) {
        // A class with a documented and an undocumented secondary constructor, properties with and
        // without KDoc, a documented and an undocumented member function, and the skipped kinds.
        source.append("/** Documented class. */\n")
        source.append("class C$index(val a: Int) {\n")
        source.append("    /** Documented secondary constructor. */\n")
        source.append("    constructor() : this(0)\n")
        source.append("    constructor(x: String) : this(x.length)\n")
        source.append("    /** Documented property. */\n")
        source.append("    val p$index: Int = 1\n")
        source.append("    val q$index: Int = 2\n")
        source.append("    /** Documented function. */\n")
        source.append("    fun f$index() {\n")
        source.append("        /** Documented local property. */\n")
        source.append("        val local$index: Int = 3\n")
        source.append("        val other$index: Int = 4\n")
        source.append("        /** Documented local function. */\n")
        source.append("        fun localFunction$index() = Unit\n")
        source.append("        fun otherLocalFunction$index() = Unit\n")
        source.append("    }\n")
        source.append("    fun member$index() = Unit\n")
        source.append("    init {\n")
        source.append("        val initialised$index: Int = a\n")
        source.append("    }\n")
        source.append("    /** Documented accessor property. */\n")
        source.append("    val accessor$index: Int\n")
        source.append("        get() = 1\n")
        source.append("}\n")
        // An undocumented class and interface.
        source.append("class UndocumentedClass$index\n")
        source.append("interface UndocumentedInterface$index\n")
        // A documented interface.
        source.append("/** Documented interface. */\n")
        source.append("interface Interface$index\n")
        // A documented object with a documented companion object, and one with an undocumented one.
        source.append("/** Documented object. */\n")
        source.append("object Object$index {\n")
        source.append("    /** Documented companion object. */\n")
        source.append("    companion object {\n")
        source.append("        /** Documented companion function. */\n")
        source.append("        fun companionFunction$index() = Unit\n")
        source.append("        fun otherCompanionFunction$index() = Unit\n")
        source.append("    }\n")
        source.append("}\n")
        source.append("object UndocumentedObject$index {\n")
        source.append("    companion object {\n")
        source.append("        fun innerCompanionFunction$index() = Unit\n")
        source.append("    }\n")
        source.append("}\n")
        // Top-level functions, with and without KDoc, one with an annotation after its KDoc, and one
        // whose KDoc sits after its annotation, inside the modifier list the rule also checks.
        source.append("/** Documented top-level function. */\n")
        source.append("@Deprecated(\"old\")\n")
        source.append("fun topLevelFunction$index() = Unit\n")
        source.append("fun undocumentedTopLevelFunction$index() = Unit\n")
        source.append("@Deprecated(\"old\")\n")
        source.append("fun annotatedUndocumentedFunction$index() = Unit\n")
        source.append("@Deprecated(\"old\") /** Documented after its annotation. */\n")
        source.append("fun documentedAfterAnnotationFunction$index() = Unit\n")
        // Top-level properties, with and without KDoc.
        source.append("/** Documented top-level property. */\n")
        source.append("val topLevelProperty$index: Int = 1\n")
        source.append("val undocumentedTopLevelProperty$index: Int = 2\n")
        // Type aliases, with and without KDoc.
        source.append("/** Documented type alias. */\n")
        source.append("typealias Alias$index = String\n")
        source.append("typealias UndocumentedAlias$index = String\n")
        // An enum class with a documented and an undocumented entry.
        source.append("/** Documented enum class. */\n")
        source.append("enum class Enum$index {\n")
        source.append("    /** Documented enum entry. */\n")
        source.append("    DOCUMENTED_ENTRY,\n")
        source.append("    UNDOCUMENTED_ENTRY,\n")
        source.append("}\n")
    }
    return source.toString()
}

/**
 * What:
 *     `class ShippedRulesTimeGrowthTest` groups the test; JUnit makes one object of it per test.
 * Why:
 *     JUnit runs test functions that are members of a class.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("shipped rules' time growth", () => { ... });
 * ```
 */
class ShippedRulesTimeGrowthTest {
    /**
     * Every rule the rule-set provider ships takes time in proportion to the source it reads, at
     * two sizes of made-up source one twice the other, through detekt's own runner.
     *
     * A bound of 3 lies between the 2 of reading the file once and the 4 of work for every pair of
     * declarations, so the bound tells a doubling from a square.
     */
    // What:     `@Test` marks the function below as a test.
    // Why:      JUnit runs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it("grows no faster than the source each rule reads", () => { ... });
    // ```
    @Test
    fun everyShippedRuleGrowsNoFasterThanTheSourceItReads() {
        /**
         * What:     The provider's rule set, read once; `rules` maps a rule's name to the factory
         *           detekt calls to build it with the user's settings.
         * Why:      Iterating it measures every rule the package ships, and refuses one that was
         *           added without a shape here.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const shipped: ReadonlyMap<string, (config: Config) => Rule> =
         *   KdocRuleSetProvider().instance().rules;
         * ```
         */
        val shipped: Map<RuleName, (Config) -> Rule> = KdocRuleSetProvider().instance().rules
        assertTrue(shipped.isNotEmpty(), "the package ships no rule to measure")

        /**
         * What:     The made-up source of each rule, by the rule's name in the provider.
         * Why:      Each rule is measured on source holding what that rule looks at, many times
         *           over.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const shapes: Record<string, RuleShape> = { RequireKDoc: { ... } };
         * ```
         */
        val shapes: Map<String, RuleShape> = mapOf(
            "RequireKDoc" to RuleShape(
                name = "RequireKDoc over declarations with and without KDoc",
                firstSize = 200,
                sourceOf = ::requireKDocSource,
            ),
        )

        // Each shipped rule is measured through detekt's runner; a missing shape fails the test.
        for ((ruleName, factory) in shipped) {
            /**
             * What:     The rule's name as plain text, such as `RequireKDoc`.
             * Why:      The shapes map and the printed report are keyed by plain text.
             *
             * In TS you'd write (pseudocode):
             * ```ts
             * const name = ruleName.value;
             * ```
             */
            val name: String = ruleName.value
            /**
             * What:     The shape for this rule, or an error naming the rule that has none.
             * Why:      A rule added later cannot pass unmeasured.
             *
             * In TS you'd write (pseudocode):
             * ```ts
             * const shape = shapes[name];
             * if (shape === undefined) throw new Error(`...`);
             * ```
             */
            val shape: RuleShape = shapes[name]
                ?: error("the package ships rule '$name' but this test has no made-up source for it")

            // What:     `factory(Config.empty)` builds the rule the way detekt does, with no settings.
            // Why:      The rule is ready to be run over the made-up source at both sizes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rule = factory({});
            // ```
            val rule: Rule = factory(Config.empty)

            // What:     `assertTimeGrowsWithInputSize(...)` is the shared growth measurement: it builds
            //           source at a size and at twice that size, runs `work` on each turn, keeps the
            //           quickest turn of each, prints the spread and machine, and fails over the bound.
            // Why:      The rule runs through `lint` on a parsed file, the way detekt's analyzer runs
            //           it over each file and drops findings a `@Suppress` removes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assertTimeGrowsWithInputSize({
            //   shape: shape.name,
            //   firstSize: shape.firstSize,
            //   makeInput: (size) => parse(shape.sourceOf(size)),
            //   work: (file) => rule.lint(file, LanguageVersionSettings.DEFAULT),
            // });
            // ```
            assertTimeGrowsWithInputSize(
                shape = shape.name,
                firstSize = shape.firstSize,
                makeInput = { size: Int -> compileContentForTest(shape.sourceOf(size)) },
                work = { file: KtFile ->
                    rule.lint(file, LanguageVersionSettingsImpl.DEFAULT)
                },
            )
        }
    }

    /**
     * The walk over twice as deep a source takes about twice as long.
     *
     * Everything is documented, so nothing is reported: a source holding undocumented declarations
     * this deeply nested would time detekt's own per-finding work, whose suppression search climbs
     * to the file root for each finding
     * (doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md). The rule itself looks
     * at every declaration once at any depth.
     */
    @Test
    fun nestedDocumentedDeclarationsGrowInProportionToTheirDepth() {
        // What:     `getValue(...).invoke(Config.empty)` builds the rule from the provider's factory.
        // Why:      This shape is measured through the same detekt runner as the rule's flat source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rule = KdocRuleSetProvider().instance().rules.get("RequireKDoc")!({});
        // ```
        val rule: Rule = KdocRuleSetProvider().instance().rules
            .getValue(RuleName("RequireKDoc"))
            .invoke(Config.empty)
        // The depth doubles between sizes, as the source's declarations do.
        assertTimeGrowsWithInputSize(
            shape = "RequireKDoc over documented declarations nested inside one another",
            firstSize = 1_000,
            makeInput = { depth: Int -> compileContentForTest(nestedDocumentedBlocks(depth)) },
            work = { file: KtFile -> rule.lint(file, LanguageVersionSettingsImpl.DEFAULT) },
        )
    }
}
