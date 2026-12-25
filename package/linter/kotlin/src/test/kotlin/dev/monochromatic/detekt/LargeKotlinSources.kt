// The Kotlin sources the large-input tests of this package hand to the rule.
// Both test files build them here, so the count of undocumented declarations each one expects
// follows from the same code that wrote the source.
package dev.monochromatic.detekt

/**
 * What:
 *     `internal fun ... (count: Int, documentedEvery: Int): String` is a function the other test
 *     files of this module can call (`internal` means "this build only", its siblings being
 *     `private`, this file only, and `public`, everyone).
 *     It writes `count` one-line functions named `f0`, `f1` and so on,
 *     and puts a KDoc comment on every `documentedEvery`th one, `f0` included.
 * Why:
 *     A file with very many declarations, some of which the rule must report.
 *     `internal` and not `private`, because two test files use it.
 *     `Int` and not `Long`: the counts are far below two billion.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export function flatFunctions(count: number, documentedEvery: number): string
 * ```
 */
internal fun flatFunctions(count: Int, documentedEvery: Int): String {
    /**
     * What:     `StringBuilder()` is a growable text buffer; its sibling `String` cannot change,
     *           so adding to a `String` in a loop copies all of it every time.
     * Why:      The source is built in one pass.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const source: string[] = [];
     * ```
     */
    val source = StringBuilder()
    // What:     `0 until count` is the range of whole numbers from 0 up to but not including `count`.
    // Why:      One declaration per number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < count; index++)
    // ```
    for (index in 0 until count) {
        if (index % documentedEvery == 0) {
            source.append("/** Documented. */\n")
        }
        // What:     `"...$index..."` is a text with a value put into it.
        // Why:      Each function needs a name of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `fun f${index}() = Unit\n`
        // ```
        source.append("fun f$index() = Unit\n")
    }
    // What:     `toString()` turns the buffer into a finished `String`.
    // Why:      The rule reads a `String`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return source.join("");
    // ```
    return source.toString()
}

/**
 * What:
 *     Functions `f0` to `f(depth - 1)`, each declared inside the one before it,
 *     with a KDoc comment on every `documentedEvery`th one.
 * Why:
 *     Source that is nested far deeper than a person writes,
 *     which is what a walk that calls itself once per level cannot read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export function nestedFunctions(depth: number, documentedEvery: number): string
 * ```
 */
internal fun nestedFunctions(depth: Int, documentedEvery: Int): String {
    /** A growable text buffer, as in `flatFunctions`. */
    val source = StringBuilder()
    // One opening line per level.
    for (index in 0 until depth) {
        if (index % documentedEvery == 0) {
            source.append("/** Documented. */\n")
        }
        // The level's number goes into the function's name.
        source.append("fun f$index() {\n")
    }
    // What:     `"}\n".repeat(depth)` is the text `}` and a line break, `depth` times over.
    // Why:      Every function that was opened is closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // "}\n".repeat(depth)
    // ```
    source.append("}\n".repeat(depth))
    // The finished text.
    return source.toString()
}

/**
 * What:
 *     A function `f` holding `depth` blocks of `run { ... }` inside one another,
 *     with one property `x` in the innermost. Neither declaration has a KDoc comment.
 * Why:
 *     Deep nesting with almost no declarations: what overflows here is the walk itself,
 *     not anything done for a finding.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export function nestedBlocks(depth: number): string
 * ```
 */
internal fun nestedBlocks(depth: Int): String {
    // What:     `+` joins texts; `repeat` writes the opening and closing lines `depth` times.
    // Why:      One expression, so the whole source can be seen at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return "fun f() {\n" + "run {\n".repeat(depth) + "val x = 1\n" + "}\n".repeat(depth) + "}\n";
    // ```
    return "fun f() {\n" + "run {\n".repeat(depth) + "val x = 1\n" + "}\n".repeat(depth) + "}\n"
}

/**
 * What:
 *     A function holding `depth` blocks of `run { ... }` inside one another, each preceded by a
 *     property, with a KDoc comment on the function and on every property.
 * Why:
 *     Every declaration is deeper than the one before and none is reported, so the time the rule
 *     takes on it is the time of looking, not of reporting. A block adds several levels to the
 *     compiler's tree, which makes any step that climbs from a declaration to the top show up.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export function nestedDocumentedBlocks(depth: number): string
 * ```
 */
internal fun nestedDocumentedBlocks(depth: Int): String {
    /** A growable text buffer, started with the outer function. */
    val source = StringBuilder("/** Documented. */\nfun f() {\n")
    // One documented property and one opening block per level.
    for (index in 0 until depth) {
        source.append("/** Documented. */\nval p$index = 1\nrun {\n")
    }
    // Every block, then the function, is closed.
    source.append("}\n".repeat(depth + 1))
    // The finished text.
    return source.toString()
}
