// The rule the way a user runs it: detekt's command line program, started as a process of its own,
// loading this package's built jar as a plugin, over source files on disk.
// The build passes the program's classpath, the jar and `detekt.yml` (see build.gradle.kts).
package dev.monochromatic.detekt

/**
 * What:
 *     `assertEquals` is JUnit's check that two values are equal.
 * Why:
 *     Compare exit statuses and counts of findings.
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

/**
 * What:
 *     `TempDir` marks a test parameter for which JUnit makes a new empty folder,
 *     and deletes it after the test.
 * Why:
 *     Each run of the program gets its own sources, its own home and its own output file.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { mkdtemp, rm } from "node:fs/promises";
 * ```
 */
import org.junit.jupiter.api.io.TempDir

/**
 * What:
 *     `File` is the Java platform's name for a path, of a file or of a folder.
 * Why:
 *     The test writes sources and reads the program's output.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import path from "node:path";
 * ```
 */
import java.io.File

/**
 * What:
 *     `TimeUnit` names units of time.
 * Why:
 *     Waiting for the program takes a number and a unit.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * // Built in: a number of milliseconds, so there is nothing to import.
 * ```
 */
import java.util.concurrent.TimeUnit

/** Declarations in the long file. Every second one lacks KDoc where the test expects findings. */
private const val LONG_FILE: Int = 5_000

/**
 * Levels in the nested file. The inherited walk overflowed at 400 levels through the command line;
 * detekt's own filter for `@Suppress` overflows somewhere above 800, for any rule's findings.
 */
private const val NESTED_FILE: Int = 600

/** Minutes a run of the program may take before the test stops it and fails. */
private const val DEADLINE_MINUTES: Long = 5

/** detekt's exit status for a run that reported issues. */
private const val ISSUES_FOUND: Int = 2

/**
 * What:
 *     `private data class` is a record type of this file: here, what one run of the program left.
 *     `val` fields cannot be changed. `Int` is the type of an exit status.
 * Why:
 *     A test looks at both the status and the output.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type Run = { readonly exitStatus: number; readonly output: string };
 * ```
 */
private data class Run(val exitStatus: Int, val output: String)

/** Tests of the rule through detekt's command line program. */
class RequireKDocThroughDetektCommandLineTest {
    /** A long file is read whole: each undocumented function is one finding, and the status says so. */
    // What:     `@Test` marks the function below as a test.
    // Why:      JUnit runs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it("reports every undocumented declaration of a long file", () => { ... });
    // ```
    @Test
    fun reportsEveryUndocumentedDeclarationOfALongFile(
        // What:     `@TempDir folder: File` is a parameter JUnit fills with a new folder.
        // Why:      The sources and the run's home go there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = await mkdtemp(join(tmpdir(), "require-kdoc-"));
        // ```
        @TempDir folder: File,
    ) {
        writeSource(folder, flatFunctions(LONG_FILE, documentedEvery = 2))

        /**
         * What:     `listOf(...)` is a list that cannot change.
         * Why:      These are the arguments `detektCheck` in build.gradle.kts adds as well.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const run = detekt(folder, ["--config", config, "--build-upon-default-config"]);
         * ```
         */
        val run: Run = detekt(folder, listOf("--config", required("detekt.config"), "--build-upon-default-config"))

        assertEquals(ISSUES_FOUND, run.exitStatus, run.output)
        assertEquals(LONG_FILE / 2, findingsIn(run), run.output)
    }

    /** The same file with every function documented is accepted. */
    @Test
    fun acceptsALongFileThatIsDocumentedThroughout(@TempDir folder: File) {
        // `documentedEvery = 1` documents every function.
        writeSource(folder, flatFunctions(LONG_FILE, documentedEvery = 1))

        /** The same arguments as for the undocumented file. */
        val run: Run = detekt(folder, listOf("--config", required("detekt.config"), "--build-upon-default-config"))

        assertEquals(0, run.exitStatus, run.output)
    }

    /**
     * Sources that end inside a comment or a quoted string, or before a closing brace, still get a
     * finding for every declaration the compiler could read, and the run ends as one with findings.
     */
    @Test
    fun reportsTheDeclarationsOfSourcesThatBreakOff(@TempDir folder: File) {
        writeSource(folder, "fun a() = 1\nfun b() = 2\n/* never closed\nfun c() = 3\n")
        /** The folder `writeSource` made, which takes two more broken files. */
        val sources = File(folder, "src")
        // A class that never closes: the class and its function are read.
        File(sources, "Brace.kt").writeText("class Brace {\n    fun f() = 1\n")
        // A string that never closes: the line breaks it off, and the lines after it are read.
        File(sources, "Quote.kt").writeText("fun a() = 1\nval s = \"never closed\nfun b() = 2\n")

        // The arguments `detektCheck` uses.
        val run: Run = detekt(folder, listOf("--config", required("detekt.config"), "--build-upon-default-config"))

        assertEquals(ISSUES_FOUND, run.exitStatus, run.output)
        // What:     Each string is the end of one expected finding: a list of them, and `filterNot`
        //           keeps those the output does not contain.
        // Why:      Which declarations were reported, by file, is the meaning; `c` is inside the comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing = expected.filter((finding) => !run.output.includes(finding));
        // ```
        val expected: List<String> = listOf(
            "Large.kt:1:5 Missing KDoc on function 'a'.",
            "Large.kt:2:5 Missing KDoc on function 'b'.",
            "Brace.kt:1:7 Missing KDoc on class 'Brace'.",
            "Brace.kt:2:9 Missing KDoc on function 'f'.",
            "Quote.kt:1:5 Missing KDoc on function 'a'.",
            "Quote.kt:2:5 Missing KDoc on property 's'.",
            "Quote.kt:3:5 Missing KDoc on function 'b'.",
        )
        assertEquals(emptyList<String>(), expected.filterNot { run.output.contains(it) }, run.output)
        assertEquals(expected.size, findingsIn(run), run.output)
    }

    /**
     * Functions nested far deeper than a call stack allows are all reported.
     *
     * detekt's own metrics and built-in rules walk the tree by calling themselves and overflow on
     * such a file before any plugin is asked, so both are switched off here and what runs is this
     * rule (doc/troubleshooting/detekt-stack-overflow-on-deeply-nested-source.md).
     */
    @Test
    fun reportsDeeplyNestedDeclarationsWhenOnlyThisRuleWalksTheTree(@TempDir folder: File) {
        writeSource(folder, nestedFunctions(NESTED_FILE, documentedEvery = 2))
        /**
         * What:     `File(folder, "name")` is the path of a file inside the folder.
         *           `writeText` creates it with that content.
         *           `"""..."""` is a text over several lines; `trimIndent()` removes the
         *           indentation the source code gives it.
         * Why:      A configuration that turns detekt's metrics off and this rule on.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * writeFileSync(join(folder, "only-this-rule.yml"), yaml);
         * ```
         */
        val config = File(folder, "only-this-rule.yml")
        config.writeText(
            """
            processors:
              active: false
            require-kdoc:
              active: true
              severity: error
              RequireKDoc:
                active: true
            """.trimIndent(),
        )

        /** `--disable-default-rulesets` leaves out every rule that does not come from a plugin. */
        val run: Run = detekt(folder, listOf("--config", config.path, "--disable-default-rulesets"))

        assertEquals(ISSUES_FOUND, run.exitStatus, run.output)
        assertEquals(NESTED_FILE / 2, findingsIn(run), run.output)
    }

    /**
     * What:
     *     Writes the one source file of a run into `src` inside the folder.
     * Why:
     *     The program reads folders of files, as a package's `lint:detekt` task gives it one.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function writeSource(folder: string, source: string): void
     * ```
     */
    private fun writeSource(folder: File, source: String) {
        /**
         * What:     `mkdir()` creates the folder.
         * Why:      The sources are kept apart from the run's other files.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * mkdirSync(join(folder, "src"));
         * ```
         */
        val sources = File(folder, "src")
        sources.mkdir()
        // A file named after the class detekt would expect in it is not needed: it declares functions only.
        File(sources, "Large.kt").writeText(source)
    }

    /**
     * What:
     *     The number of findings of this rule in a run's output: detekt ends each with `[RequireKDoc]`.
     * Why:
     *     Compare what was found with what the source was written to hold.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function findingsIn(run: Run): number
     * ```
     */
    private fun findingsIn(run: Run): Int {
        // What:     `lineSequence()` goes through the text line by line;
        //           `count { ... }` counts the lines the block says yes to; `it` is the line.
        // Why:      One finding, one line with the rule's name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return run.output.split("\n").filter((line) => line.includes("[RequireKDoc]")).length;
        // ```
        return run.output.lineSequence().count { it.contains("[RequireKDoc]") }
    }

    /**
     * What:
     *     A system property is a named value handed to a Java program when it starts.
     *     This reads one, and fails with its name when the build did not set it.
     * Why:
     *     A missing classpath or jar must fail the test, never skip it.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function required(name: string): string
     * ```
     */
    private fun required(name: String): String {
        // What:     `?:` gives the value on its right when the one on its left is missing (`null`).
        //           `error(...)` throws with that message.
        // Why:      The property is absent when the tests are started by something other than Gradle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return process.env[name] ?? fail(`${name} is not set`);
        // ```
        return System.getProperty(name) ?: error("system property $name is not set: run these tests with ./gradlew test")
    }

    /**
     * What:
     *     Starts detekt's command line program on `src` with this package's jar, waits for it,
     *     and returns its exit status and everything it printed.
     * Why:
     *     This is what a user starts, with a home folder of its own.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function detekt(folder: string, extra: string[]): Run
     * ```
     */
    private fun detekt(folder: File, extra: List<String>): Run {
        /**
         * What:     The `java` program of the Java installation that runs the tests.
         * Why:      The same Java for both, so nothing else has to be installed.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const java = process.execPath;
         * ```
         */
        val java = File(System.getProperty("java.home"), "bin/java")
        /**
         * What:     `+` joins two lists into a new one.
         * Why:      The fixed arguments, then the ones of this test.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const command = [java, "-cp", classpath, "dev.detekt.cli.Main", ...fixed, ...extra];
         * ```
         */
        val command: List<String> = listOf(
            java.path,
            "-Duser.home=${folder.path}",
            "-cp",
            required("detekt.cli.classpath"),
            "dev.detekt.cli.Main",
            "--input",
            File(folder, "src").path,
            "--plugins",
            required("detekt.rule.jar"),
        ) + extra
        /** Everything the program prints goes to this file. */
        val printed = File(folder, "detekt-output.txt")
        /**
         * What:     `ProcessBuilder` describes a program to start: its arguments, its folder,
         *           where its output goes. `redirectErrorStream(true)` sends errors there too.
         * Why:      A file, so a long output cannot fill a pipe and stall the program.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const child = spawn(command[0], command.slice(1), { cwd: folder, stdio: [..., output, output] });
         * ```
         */
        val builder = ProcessBuilder(command).directory(folder).redirectErrorStream(true).redirectOutput(printed)
        // What:     `environment()` is the map of environment variables the program will see.
        // Why:      Its home is the test's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env.HOME = folder;
        // ```
        builder.environment()["HOME"] = folder.path
        /** The program starts here. */
        val process = builder.start()
        // What:     `waitFor(n, unit)` waits that long at most and says whether the program ended.
        //           `!` turns the answer around.
        // Why:      Nothing may wait forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!(await endedWithin(child, DEADLINE_MINUTES))) { child.kill("SIGKILL"); throw ... }
        // ```
        if (!process.waitFor(DEADLINE_MINUTES, TimeUnit.MINUTES)) {
            process.destroyForcibly()
            error("detekt did not end within $DEADLINE_MINUTES minutes")
        }
        // What:     `Run(...)` builds the record; `exitValue()` is the status, `readText()` the file's content.
        // Why:      The tests look at both.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { exitStatus: child.exitCode, output: readFileSync(output, "utf8") };
        // ```
        return Run(process.exitValue(), printed.readText())
    }
}
