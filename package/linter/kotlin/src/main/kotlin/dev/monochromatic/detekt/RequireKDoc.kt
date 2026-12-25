package dev.monochromatic.detekt

import dev.detekt.api.Config
import dev.detekt.api.Configuration
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.config
/**
 * What:
 *     `PsiElement` is the type of every node of the compiler's syntax tree, which the compiler
 *     library calls PSI: a file, a declaration, a brace, a comment, a space. A node knows its
 *     parent, its first child and its next sibling.
 * Why:
 *     The walk moves over the tree node by node.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { Node } from "typescript";
 * ```
 */
import com.intellij.psi.PsiElement
/**
 * What:
 *     `KDoc` is the node of a documentation comment, the `/** ... */` form.
 * Why:
 *     The rule asks whether a declaration has one.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { JSDoc } from "typescript";
 * ```
 */
import org.jetbrains.kotlin.kdoc.psi.api.KDoc
import org.jetbrains.kotlin.lexer.KtTokens
import org.jetbrains.kotlin.psi.KtClass
import org.jetbrains.kotlin.psi.KtDeclaration
/**
 * What:
 *     `KtDeclarationModifierList` is the node that holds a declaration's modifiers and
 *     annotations, such as `private` or `@Test`.
 * Why:
 *     A comment written after an annotation sits inside this node, not beside it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { ModifiersArray } from "typescript";
 * ```
 */
import org.jetbrains.kotlin.psi.KtDeclarationModifierList
import org.jetbrains.kotlin.psi.KtEnumEntry
/**
 * What:
 *     `KtFile` is the root node of the tree for one Kotlin source file.
 * Why:
 *     detekt hands the rule a whole file, and the walk starts there.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import type { SourceFile } from "typescript";
 * ```
 */
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtNamedDeclaration
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtObjectDeclaration
import org.jetbrains.kotlin.psi.KtProperty
import org.jetbrains.kotlin.psi.KtSecondaryConstructor
import org.jetbrains.kotlin.psi.KtTypeAlias

/**
 * Requires a KDoc comment on every documentable declaration, including private,
 * local, and nested ones, across every Kotlin source in the monorepo.
 *
 * This is the Kotlin counterpart of the `require-tsdoc` oxlint rule that the repo
 * applies to TypeScript: documentation is mandatory everywhere, not only on the
 * public API surface (which is all detekt's built-in `Undocumented*` rules cover).
 *
 * Covered declarations: classes, interfaces, objects (including companions), named
 * functions (top-level, member, and local), properties (top-level, member, and
 * local `val`/`var`), secondary constructors, type aliases, and enum entries.
 *
 * Deliberately not covered, mirroring how `require-tsdoc` excludes parameters,
 * get/set owned by the property, and for-loop bindings: parameters (documented via
 * the owner's `@param`), primary constructors (documented by the class KDoc),
 * property accessors (documented by the property), anonymous object literals,
 * destructuring entries, and `init` blocks. These never reach a report because
 * [documentableKind] returns null for them.
 *
 * The tree is walked without recursion (see [visit]), so no depth of nesting overflows the stack
 * in this rule. detekt's own metrics and built-in rules still walk by recursion:
 * doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md.
 *
 * Test sources and build scripts are skipped by the global excludes hardcoded in
 * this package's `detektCheck` task, the same way `require-tsdoc` skips `.test.ts` files.
 *
 * @example
 * ```kotlin
 * // Bad; missing KDoc on a local val
 * /** Doubles a value. */
 * fun double(n: Int): Int {
 *     val result = n * 2
 *     return result
 * }
 *
 * // Good
 * /** Doubles a value. */
 * fun double(n: Int): Int {
 *     /** Computed double of the input. */
 *     val result = n * 2
 *     return result
 * }
 * ```
 */
class RequireKDoc(config: Config = Config.empty) : Rule(
    config,
    description = "Every declaration must carry a KDoc comment.",
) {
    /**
     * When true, `override` members may inherit their documentation from the
     * supertype and so need no KDoc of their own. Defaults to false to mirror
     * `require-tsdoc`, which requires documentation on every declaration.
     */
    @Configuration("if `override` members may inherit documentation and need no KDoc of their own")
    private val allowOverride: Boolean by config(false)

    /**
     * What:
     *     `override fun visit(root: KtFile)` replaces the walk that `Rule` comes with. It visits
     *     every node below the file exactly once, children before their parent, which reaches
     *     local and nested declarations, and hands each declaration to `inspect`.
     * Why:
     *     The inherited walk calls itself once for every level of the tree, so source nested a
     *     few hundred levels deep ended the run with a StackOverflowError. This one holds only
     *     the node it is at and follows the tree's own links, so depth costs no stack.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * override visit(root: SourceFile): void
     * ```
     */
    override fun visit(root: KtFile) {
        /**
         * What:     `var element: PsiElement` is a variable that can be given another node later;
         *           its sibling `val` cannot. `deepestFirstChild` goes down to the first leaf.
         * Why:      The walk starts at the bottom left of the tree.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * let element: Node = deepestFirstChild(root);
         * ```
         */
        var element: PsiElement = deepestFirstChild(root)
        // What:     `!==` asks whether two names refer to different objects.
        // Why:      The file node comes last and is no declaration, so the walk stops there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (element !== root) { ... }
        // ```
        while (element !== root) {
            // What:     `is` tests an object's type, and afterwards Kotlin treats it as that type.
            // Why:      Only declarations are looked at further.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isDeclaration(element)) inspect(element);
            // ```
            if (element is KtDeclaration) {
                inspect(element)
            }
            /**
             * What:     `val sibling: PsiElement?`: the `?` says the value may be missing (`null`).
             * Why:      The last child of a node has no next sibling.
             *
             * In TS you'd write (pseudocode):
             * ```ts
             * const sibling: Node | null = element.nextSibling;
             * ```
             */
            val sibling: PsiElement? = element.nextSibling
            if (sibling == null) {
                // Every child of the parent is done, so the parent is next.
                element = element.parent
            } else {
                // The next subtree starts at its own first leaf.
                element = deepestFirstChild(sibling)
            }
        }
    }

    /**
     * What:
     *     Follows first children from `start` down to a node that has none, and returns it.
     * Why:
     *     Children are visited before their parent, so this is where each subtree begins.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function deepestFirstChild(start: Node): Node
     * ```
     */
    private fun deepestFirstChild(start: PsiElement): PsiElement {
        /** The node reached so far. */
        var current: PsiElement = start
        // What:     `while (true)` repeats until a `return` leaves it. `a ?: return b` gives `a`, and
        //           returns `b` from the function when `a` is missing.
        // Why:      Go down until there is no child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { const child = current.firstChild; if (!child) return current; current = child; }
        // ```
        while (true) {
            current = current.firstChild ?: return current
        }
    }

    /**
     * Reports one declaration when it is a covered kind that carries no KDoc.
     * Every Kotlin declaration kind is a [KtDeclaration], and the walk meets each node once,
     * so there is no [KtEnumEntry]-is-a-[KtClass] double report to avoid.
     *
     * @param dcl declaration the walk reached
     */
    private fun inspect(dcl: KtDeclaration) {
        // What:     A planted cost for showing the growth test red: reads the whole file's text
        //           once per declaration, so twice the source reads four times as much text.
        // Why:      The planted cost makes the test fail at the bound of 3; the next commit takes
        //           it out again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wholeFileText = declaration.getContainingFile().getText();
        // let plantedCount = 0;
        // for (const character of wholeFileText) if (character === '\u0000') plantedCount += 1;
        // if (plantedCount < 0) throw new Error('unreachable');
        // ```
        /** Planted cost: the whole file's text, read once for every declaration. */
        val wholeFileText: String = (dcl.containingFile as KtFile).text
        /** Planted cost: how many NUL characters the text held, always zero. */
        var plantedCount: Int = 0
        for (character in wholeFileText) {
            if (character == '\u0000') {
                plantedCount += 1
            }
        }
        // What:     `error(...)` throws when the count is negative, which it never is.
        // Why:      Keeps the planted loop from being dropped as unused work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (plantedCount < 0) throw new Error('unreachable');
        // ```
        if (plantedCount < 0) {
            error("a count of characters cannot be negative")
        }
        /** Finding noun for this declaration, or null when it is a kind to skip. */
        val kind = documentableKind(dcl)
        if (kind != null) {
            /** Whether this override can rely on the supertype's documentation. */
            val overrideMayInherit = allowOverride && dcl.hasModifier(KtTokens.OVERRIDE_KEYWORD)
            /** Whether this declaration already carries its own KDoc. */
            val hasOwnKDoc = hasKDoc(dcl)
            if (!overrideMayInherit && !hasOwnKDoc) {
                report(Finding(entityOf(dcl), "Missing KDoc on $kind ${displayName(dcl)}."))
            }
        }
    }

    /**
     * What:
     *     Whether a KDoc comment is one of the declaration's own child nodes, or a child of its
     *     modifier list. These are the two places the compiler's `docComment` property looks.
     * Why:
     *     `docComment` first asks the declaration for its file, which climbs one parent after
     *     another to the top. On nested source that made the run's time grow with the square of
     *     the depth. Looking only downwards costs the same at any depth.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function hasKDoc(declaration: Node): boolean
     * ```
     */
    private fun hasKDoc(dcl: KtDeclaration): Boolean {
        /**
         * What:     The declaration's first child, or `null` when it has none; `PsiElement?` says
         *           the variable may hold `null`.
         * Why:      Start of the list of children.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * let child: Node | null = declaration.firstChild;
         * ```
         */
        var child: PsiElement? = dcl.firstChild
        while (child != null) {
            // What:     `is` tests the node's type.
            // Why:      A KDoc comment among the children is the declaration's own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isJSDoc(child)) return true;
            // ```
            if (child is KDoc) {
                return true
            }
            // What:     `child.children` is the array of a node's child nodes; `any { ... }` asks whether
            //           the block says yes for at least one; `it` is that child.
            // Why:      A KDoc comment written after an annotation is inside the modifier list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isModifierList(child) && child.children.some(isJSDoc)) return true;
            // ```
            if (child is KtDeclarationModifierList && child.children.any { it is KDoc }) {
                return true
            }
            // On to the next child of the declaration.
            child = child.nextSibling
        }
        // No KDoc in either place.
        return false
    }

    /**
     * Maps a declaration to the noun used in its finding message, or null when the
     * declaration is one KDoc enforcement deliberately ignores. [KtEnumEntry] is
     * matched before [KtClass] because it is a subtype of it.
     *
     * @param dcl declaration to classify
     * @return finding noun for covered kinds, null to skip
     */
    private fun documentableKind(dcl: KtDeclaration): String? = when (dcl) {
        is KtEnumEntry -> "enum entry"
        is KtClass -> if (dcl.isInterface()) "interface" else "class"
        is KtObjectDeclaration -> if (dcl.isObjectLiteral()) null else "object"
        is KtNamedFunction -> "function"
        is KtProperty -> "property"
        is KtSecondaryConstructor -> "secondary constructor"
        is KtTypeAlias -> "type alias"
        else -> null
    }

    /**
     * Points the finding at the declaration's name identifier when it has one, so
     * the report underlines the name rather than the whole declaration; falls back
     * to the element start for the unnamed secondary constructor.
     *
     * @param dcl declaration being reported
     * @return entity locating the finding
     */
    private fun entityOf(dcl: KtDeclaration): Entity =
        if (dcl is KtNamedDeclaration && dcl.nameIdentifier != null) {
            Entity.atName(dcl)
        } else {
            Entity.from(dcl)
        }

    /**
     * Quotes the declaration's name for the message, or names it generically when
     * the declaration has none (a secondary constructor).
     *
     * @param dcl declaration being reported
     * @return quoted name or a generic noun
     */
    private fun displayName(dcl: KtDeclaration): String =
        (dcl as? KtNamedDeclaration)?.name?.let { "'$it'" } ?: "declaration"
}
