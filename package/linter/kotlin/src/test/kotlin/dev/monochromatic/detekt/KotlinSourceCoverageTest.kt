package dev.monochromatic.detekt

import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import java.io.File

/**
 * Verifies that every package declaring a `detektCheck` task passes an input root that
 * covers every non-test Kotlin source in that package, so a source directory such as
 * Android's `src/debug/kotlin` cannot stay silently unscanned.
 */
class KotlinSourceCoverageTest {
    /**
     * The local `mise.toml` task inputs cover every non-test Kotlin source of each
     * package declaring `detektCheck`.
     */
    @Test
    fun miseTasksCoverEveryNonTestKotlinSource() {
        assertCoverage("mise.toml")
    }

    /**
     * The CI `task.ts` task inputs cover every non-test Kotlin source of each package
     * declaring `detektCheck`.
     */
    @Test
    fun taskFilesCoverEveryNonTestKotlinSource() {
        assertCoverage("task.ts")
    }

    /** Checks one task-file name across every package that declares a detekt scan. */
    private fun assertCoverage(taskFileName: String) {
        val repoRoot = repositoryRoot()
        val packages = packageDirectories(repoRoot)
        val failures = mutableListOf<String>()
        var checkedPackages = 0
        var checkedSources = 0
        for (packageDir in packages) {
            val taskFile = File(packageDir, taskFileName)
            if (!taskFile.isFile) {
                continue
            }
            val text = taskFile.readText()
            if (!text.contains("detektCheck")) {
                continue
            }
            checkedPackages += 1
            val packagePath = packageDir.relativeTo(repoRoot).invariantSeparatorsPath
            val inputs = detektInputs(text, packageDir, repoRoot, packagePath)
            if (inputs.isEmpty()) {
                failures += "$packagePath $taskFileName declares detektCheck with no -PdetektInput path"
                continue
            }
            val uncovered = kotlinSources(packageDir)
                .filterNot { source -> inputs.any { input -> source.toPath().startsWith(input.toPath()) } }
            checkedSources += kotlinSources(packageDir).size
            for (source in uncovered) {
                failures += "$packagePath $taskFileName detektInput misses ${source.relativeTo(packageDir).invariantSeparatorsPath}"
            }
        }
        assertTrue(checkedPackages > 0, "no package file named $taskFileName declares detektCheck")
        assertTrue(checkedSources > 0, "no Kotlin source was checked for $taskFileName")
        assertTrue(failures.isEmpty(), failures.joinToString("\n"))
    }

    /** Extracts and resolves every `-PdetektInput=` path a task file passes. */
    private fun detektInputs(
        text: String,
        packageDir: File,
        repoRoot: File,
        packagePath: String,
    ): List<File> {
        return Regex("""-PdetektInput=([^\s'"`]+)""")
            .findAll(text)
            .map { match ->
                val expanded = match.groupValues[1]
                    .replace("{{config_root}}", packageDir.absolutePath)
                    .replace("\$TASK_REPO_ROOT", repoRoot.absolutePath)
                    .replace("\$TASK_PACKAGE_PATH", packagePath)
                val candidate = File(expanded)
                val resolved = if (candidate.isAbsolute) candidate else File(packageDir, expanded)
                resolved.canonicalFile
            }
            .toList()
    }

    /** Lists every non-test Kotlin source file in one package, skipping build and tool folders. */
    private fun kotlinSources(packageDir: File): List<File> {
        return packageDir.walkTopDown()
            .onEnter { directory -> directory.name !in EXCLUDED_DIRECTORIES }
            .filter { file -> file.isFile && file.extension == "kt" }
            .filterNot { file ->
                val path = file.invariantSeparatorsPath
                path.contains("/src/test/") || path.contains("/src/androidTest/")
            }
            .map { file -> file.canonicalFile }
            .toList()
    }

    /** Lists every package directory under `package/<category>/<name>`. */
    private fun packageDirectories(repoRoot: File): List<File> {
        val packageRoot = File(repoRoot, "package")
        val categories = packageRoot.listFiles() ?: emptyArray()
        return categories
            .filter { category -> category.isDirectory && category.name != ".gradle" }
            .flatMap { category -> category.listFiles()?.filter { it.isDirectory } ?: emptyList() }
            .filter { packageDir -> File(packageDir, "mise.toml").isFile }
    }

    /** Repository root, three levels above `package/linter/kotlin`. */
    private fun repositoryRoot(): File {
        val root = packageRoot().parentFile.parentFile.parentFile
        assertTrue(File(root, "package").isDirectory, "repository root not found at ${root.path}")
        return root
    }

    /**
     * Walks up from the Gradle test working directory to the folder holding both
     * `mise.toml` and `gradle.properties`.
     */
    private fun packageRoot(): File {
        val start = File(System.getProperty("user.dir")).absoluteFile
        val found = generateSequence(start) { directory -> directory.parentFile }
            .firstOrNull { directory ->
                File(directory, "mise.toml").isFile && File(directory, "gradle.properties").isFile
            }
        if (found == null) {
            error("no package folder with mise.toml and gradle.properties above ${start.path}")
        }
        return found
    }

    /** Directory names a source walk never enters. */
    private companion object {
        val EXCLUDED_DIRECTORIES = setOf(
            "build",
            ".gradle",
            ".git",
            "node_modules",
            "target",
            "dist",
        )
    }
}
