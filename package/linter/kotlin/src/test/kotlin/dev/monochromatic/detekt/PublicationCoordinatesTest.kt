package dev.monochromatic.detekt

import org.junit.jupiter.api.Assertions.assertTrue
import org.junit.jupiter.api.Test
import java.io.File

/**
 * Verifies that the publication consumer tasks name the coordinates the published
 * artifact actually carries, derived from `gradle.properties` and `build.gradle.kts`
 * rather than repeated as literals.
 */
class PublicationCoordinatesTest {
    /** Coordinates the publication carries, group from the properties and artifact from the build script. */
    private val publishedCoordinates: String = publishedCoordinates()

    /**
     * The CI task file's consumer resolves the published artifact through the
     * coordinates the publication carries and runs a task that proves resolution.
     */
    @Test
    fun taskFileConsumerUsesPublishedCoordinates() {
        val taskFile = read("task.ts")
        assertTrue(
            taskFile.contains(publishedCoordinates),
            "task.ts publication consumer must resolve $publishedCoordinates",
        )
        assertTrue(
            taskFile.contains("resolvePublication"),
            "task.ts publication consumer must run resolvePublication so a missing artifact fails",
        )
    }

    /** The mise twin names the same published coordinates so the two task runners cannot drift apart. */
    @Test
    fun miseTomlConsumerUsesPublishedCoordinates() {
        val miseFile = read("mise.toml")
        assertTrue(
            miseFile.contains(publishedCoordinates),
            "mise.toml publication consumer must resolve $publishedCoordinates",
        )
    }

    /** Derives the coordinates from the publication's own two owners. */
    private fun publishedCoordinates(): String {
        val group = property("group")
        val buildScript = read("build.gradle.kts")
        val match = Regex("""artifactId = "([^"]+)"""").find(buildScript)
        if (match == null) {
            error("build.gradle.kts declares no publication artifactId")
        }
        return "$group:${match.groupValues[1]}"
    }

    /** Reads one property from `gradle.properties`, failing with its name when absent. */
    private fun property(name: String): String {
        val line = read("gradle.properties")
            .lineSequence()
            .firstOrNull { candidate -> candidate.startsWith("$name=") }
        if (line == null) {
            error("gradle.properties declares no $name entry")
        }
        return line.substringAfter('=').trim()
    }

    /** Reads one package file by name, naming the resolved path when it is missing. */
    private fun read(name: String): String {
        val file = File(packageRoot(), name)
        assertTrue(file.isFile, "missing package file: ${file.path}")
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
}
