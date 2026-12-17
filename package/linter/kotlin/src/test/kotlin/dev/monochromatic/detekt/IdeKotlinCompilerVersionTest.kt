package dev.monochromatic.detekt

import org.junit.jupiter.api.Assertions.assertEquals
import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import java.io.File

/**
 * Verifies that the Kotlin compiler version recorded in `.idea/kotlinc.xml` matches
 * the Kotlin Gradle plugin this package compiles with.
 *
 * The IDE keeps its own JPS compiler pin separate from Gradle, so a Kotlin bump can
 * leave the IDE language engine behind the compiler CI uses and produce IDE-only
 * diagnostics on newer syntax.
 */
class IdeKotlinCompilerVersionTest {
    /** The IDE JPS compiler version equals the `kotlin("jvm")` plugin version in the build script. */
    @Test
    fun ideCompilerMatchesGradleKotlinPlugin() {
        val buildScript = read(File(packageRoot(), "build.gradle.kts"))
        val gradleVersion = Regex("""kotlin\("jvm"\)\s+version\s+"([^"]+)"""")
            .find(buildScript)
            ?.groupValues
            ?.get(1)
        assertTrue(gradleVersion != null, "build.gradle.kts must declare a Kotlin JVM plugin version")

        val kotlinc = read(File(repositoryRoot(), ".idea/kotlinc.xml"))
        val ideVersion = Regex("""name=['"]version['"]\s+value=['"]([^'"]+)['"]""")
            .find(kotlinc)
            ?.groupValues
            ?.get(1)
        assertTrue(ideVersion != null, ".idea/kotlinc.xml must declare a Kotlin JPS compiler version")

        assertEquals(
            gradleVersion,
            ideVersion,
            ".idea/kotlinc.xml must match the Kotlin Gradle plugin in package/linter/kotlin/build.gradle.kts",
        )
    }

    /** Reads one file, naming the resolved path when it is missing. */
    private fun read(file: File): String {
        assertTrue(file.isFile, "missing file: ${file.path}")
        return file.readText()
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

    /** Repository root, three levels above `package/linter/kotlin`. */
    private fun repositoryRoot(): File {
        val root = packageRoot().parentFile.parentFile.parentFile
        assertTrue(File(root, "package").isDirectory, "repository root not found at ${root.path}")
        return root
    }
}
