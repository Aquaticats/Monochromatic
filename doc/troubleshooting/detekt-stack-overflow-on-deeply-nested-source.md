# detekt 2.0.0-alpha.6 ends with `StackOverflowError` on Kotlin nested a few hundred levels deep

Observed on 2026-12-24 with detekt `2.0.0-alpha.6`,
the Kotlin compiler `2.4.10` it brings,
and Temurin `21.0.13` on Linux x86-64 with the default thread stack.
The rule that `package/linter/kotlin` adds to detekt had its own share of the problem,
which is fixed there.

## Symptom

A run over a file with declarations or blocks nested inside one another a few hundred deep ends with exit status 1:

```text
java.lang.StackOverflowError
```

With a finding's ancestors in the way,
it comes wrapped:

```text
java.lang.IllegalStateException: Analyzing <file> led to an exception.
Caused by: java.lang.StackOverflowError
```

The files that trigger it are generated ones.
Source written by hand nests a few dozen levels at most,
and no file of this repository comes near.

A second effect shows without any overflow:
time grows with the square of the nesting depth.

## Root cause

Four separate walks recurse on the depth of the syntax tree.

1. detekt's metrics processors walk each file before any rule runs.
   [`AbstractProcessor.onProcess`](https://github.com/detekt/detekt/blob/401c64bf232db0dcb054a7cfd0ca5fed3a095bc6/detekt-metrics/src/main/kotlin/dev/detekt/metrics/processors/AbstractProcessor.kt#L14-L16)
   hands the file to a visitor:

   ```kotlin
   // detekt-metrics/src/main/kotlin/dev/detekt/metrics/processors/AbstractProcessor.kt
   override fun onProcess(file: KtFile) {
       file.accept(visitor)
   }
   ```

   The complexity metric
   [calls its parent class's walk](https://github.com/detekt/detekt/blob/401c64bf232db0dcb054a7cfd0ca5fed3a095bc6/detekt-metrics/src/main/kotlin/dev/detekt/metrics/CyclomaticComplexity.kt#L37-L47),
   which calls back into it for each nested function,
   and climbs to the top of the file for each one (`isInsideObjectLiteral`):

   ```kotlin
   // detekt-metrics/src/main/kotlin/dev/detekt/metrics/CyclomaticComplexity.kt
   override fun visitNamedFunction(function: KtNamedFunction) {
       if (!isInsideObjectLiteral(function)) {
           complexity++
           if (!isInsideNamedFunction(function) || !config.ignoreLocalFunctions) {
               super.visitNamedFunction(function)
           }
       }
   }
   ```

2. Every rule inherits the Kotlin compiler's visitor,
   [which calls itself for each child](https://github.com/JetBrains/kotlin/blob/5687445832cd835b4509b9fbc264cdf1a8201093/compiler/psi/psi-api/src/org/jetbrains/kotlin/psi/KtTreeVisitorVoid.java#L22-L27):

   ```java
   // compiler/psi/psi-api/src/org/jetbrains/kotlin/psi/KtTreeVisitorVoid.java
   public void visitElement(@NotNull PsiElement element) {
       element.acceptChildren(this);
   }
   ```

3. After a rule reports,
   detekt looks for `@Suppress` on every ancestor of the finding,
   [one nested sequence per ancestor](https://github.com/detekt/detekt/blob/401c64bf232db0dcb054a7cfd0ca5fed3a095bc6/detekt-core/src/main/kotlin/dev/detekt/core/suppressors/Suppressions.kt#L37-L46):

   ```kotlin
   // detekt-core/src/main/kotlin/dev/detekt/core/suppressors/Suppressions.kt
   private fun KtElement.allAnnotationEntries(): Sequence<KtAnnotationEntry> {
       val element = this
       return sequence {
           if (element is KtAnnotated) {
               yieldAll(element.annotationEntries)
           }

           element.getStrictParentOfType<KtAnnotated>()?.let { yieldAll(it.allAnnotationEntries()) }
       }
   }
   ```

   The test library has
   [the same function for `lint`](https://github.com/detekt/detekt/blob/401c64bf232db0dcb054a7cfd0ca5fed3a095bc6/detekt-test/src/main/kotlin/dev/detekt/test/RuleExtensions.kt#L84-L93).
   Its cost per finding grows with the finding's depth.

4. The Kotlin parser calls itself for each nested class body (`KotlinParsing.parseClassBody` in the trace).

One more cost is quadratic without overflowing.
`KtDeclaration.docComment`
[asks for the containing file first](https://github.com/JetBrains/kotlin/blob/5687445832cd835b4509b9fbc264cdf1a8201093/compiler/psi/psi-api/src/org/jetbrains/kotlin/psi/FindDocComment.kt#L25-L29):

```kotlin
// compiler/psi/psi-api/src/org/jetbrains/kotlin/psi/FindDocComment.kt
fun findDocComment(declaration: KtDeclaration): KDoc? {
    val containingFile = declaration.containingFile
```

and the containing file is found by
[climbing to the topmost parent](https://github.com/JetBrains/intellij-community/blob/6309e042380d2d3904fd0116181b95af3e63bca7/platform/core-impl/src/com/intellij/psi/impl/source/tree/SharedImplUtil.java#L76-L87).
That IntelliJ link is to the platform's current source,
not to the exact build inside the compiler jar;
that the cost grows with depth in the jar was measured.

The rule's own part was the inherited visitor of item 2 and `docComment`.
It now walks the tree by following parent and sibling links,
and looks for KDoc among a declaration's own child nodes.

## Verification

Run from `package/linter/kotlin`.

```sh
# doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md: reproduction
mkdir --parents "${HOME}/temp/agent/detekt-nesting/src"
node --eval "process.stdout.write(Array.from({length:400},(_,i)=>'fun f'+i+'() {\\n').join('')+'}\\n'.repeat(400))" \
  > "${HOME}/temp/agent/detekt-nesting/src/Deep.kt"
./gradlew detektCheck -PdetektInput="${HOME}/temp/agent/detekt-nesting/src" --offline --no-daemon
```

The build fails,
and the trace starts in `dev.detekt.metrics.CyclomaticComplexity`.

The rule on deeply nested source,
and on what detekt still allows through its command line,
is covered by the package's `test` task
(`RequireKDocOnLargeSourcesTest` and `RequireKDocThroughDetektCommandLineTest`).

### What works

Measured with generated files,
through detekt's command line with this package's jar as a plugin.

- Default rules on,
  100 nested classes.
- Only the plugin (`--disable-default-rulesets`) with `processors: active: false`,
  after the rule's fix:
  800 nested functions,
  800 nested `run` blocks,
  600 nested classes.
- Default rules on with `-Xss64m`:
  2,000 nested functions,
  1,600 nested `run` blocks,
  1,000 nested classes.

### What fails

- Default rules on,
  default thread stack,
  400 nested functions,
  classes or `run` blocks:
  the metrics processor.
- Only the plugin,
  processors on,
  400 nested classes:
  the metrics processor.
- Only the plugin,
  processors off,
  after the rule's fix,
  1,200 nested functions or 1,600 nested `run` blocks:
  the `@Suppress` search.
- Default rules on,
  1,000 nested classes:
  the Kotlin parser.

## Verified workarounds

### Give the Java machine a larger thread stack

```sh
# doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md: larger stack
java -Xss64m -cp "${DETEKT_CLI_CLASSPATH}" dev.detekt.cli.Main --input src --config detekt.yml \
  --build-upon-default-config --plugins build/libs/kotlin-linter-0.1.0.jar
```

`DETEKT_CLI_CLASSPATH` is the resolved `detektCli` configuration of `package/linter/kotlin`.
Tradeoffs:
it raises the depth at which the run fails and removes no limit,
every thread of the run reserves that much address space,
and the quadratic time stays.
It was not tried on the `detektCheck` Gradle task.

### Run only the rules that do not recurse

`--disable-default-rulesets` with `processors: active: false` in the configuration.
Tradeoffs:
every built-in rule and every metric is gone,
and the `@Suppress` search still overflows at about a thousand levels when there are findings.

## What does not work

- Fixing only the rule.
  detekt's metrics processors overflow first at 400 levels,
  whatever the plugins do.
- Turning off the built-in rules alone.
  The metrics processors still run.
- Turning off the built-in rules and the processors,
  with findings below about 1,200 levels.
  The `@Suppress` search is not configurable.

## Upstream filing decision

Do not file.

1. Upstream's fault:
   yes for the metrics walk and the `@Suppress` search,
   which recurse by their own choice.
2. Can upstream fix it:
   the `@Suppress` search and the metrics,
   yes.
   The walk every rule inherits is the compiler's visitor,
   so a detekt with its default rules cannot be made safe at any depth without replacing that walk in each rule.
3. Supported use:
   not met.
   No documentation,
   test or issue covers source nested hundreds of levels.
4. Contributions welcome:
   [`CONTRIBUTING.md`][contributing] lines 19 to 32 and [`AGENTS.md`][agents]
   "AI Contribution Policy" accept AI-assisted work with a person's review and a disclosure.
5. Likely to be fixed:
   no signal either way.
6. Prototype:
   not built.
   Constraint 3 fails,
   so the prototype this repository asks for when constraints one to five hold is not owed.

[contributing]: https://github.com/detekt/detekt/blob/d8ea649f0970a2b0b2ecdfd5e95d17a700220550/.github/CONTRIBUTING.md
[agents]: https://github.com/detekt/detekt/blob/d8ea649f0970a2b0b2ecdfd5e95d17a700220550/AGENTS.md

Searched on 2026-12-24 with `gh search issues` and `gh search prs` on `detekt/detekt`:
`stack overflow`,
`StackOverflowError`,
`deeply nested`,
`StackOverflowError suppression`,
`allAnnotationEntries`,
`recursive`.
No issue or pull request about this was among the results.
The last commits to `Suppressions.kt` on that day do not touch the recursion,
and `main` at `d8ea649f09` still recurses in the three detekt places.
The releases `2.0.0-alpha.7` and `2.0.0-alpha.8` were not run.
No `.out-of-scope/` entry names detekt.
No vouch or block list was seen in the repository's `.github` folder.

Filing would put a person's account in front of the maintainers with a report about input no one writes by hand;
whether to do so is that person's decision.

### Draft, not to be filed as it is

~~~text
Title: StackOverflowError on Kotlin nested about 400 declarations or blocks deep (2.0.0-alpha.6)

detekt ends with java.lang.StackOverflowError on a generated file holding 400 functions,
classes or run blocks inside one another, with the default configuration and thread stack.

The trace starts in the metrics processors:
https://github.com/detekt/detekt/blob/401c64bf232db0dcb054a7cfd0ca5fed3a095bc6/detekt-metrics/src/main/kotlin/dev/detekt/metrics/processors/AbstractProcessor.kt#L14-L16

With processors and default rule sets off, a plugin rule that reports at about 1,200 levels
still overflows in the @Suppress search, which nests one sequence per ancestor:
https://github.com/detekt/detekt/blob/401c64bf232db0dcb054a7cfd0ca5fed3a095bc6/detekt-core/src/main/kotlin/dev/detekt/core/suppressors/Suppressions.kt#L37-L46

Reproduction: 400 lines of "fun fN() {" followed by 400 lines of "}".

Suggested fix for the second: walk the parents in a loop (generateSequence over
getStrictParentOfType) instead of a sequence that yields from a new sequence per ancestor.
-Xss64m raises the limit and is a workaround.

This report was drafted with AI assistance. The reproduction and the source reading were done
by an agent; no person has re-run them, and no fix was prototyped.
~~~
