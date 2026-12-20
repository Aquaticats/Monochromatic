// Host JVM test of the unmodified generated Kotlin: it builds a SharedSearchIndex through the
// generated bindings, appends generated display paths and searches them against the host library
// the wiring tests build.

// What:     `package dev.monochromatic.musicplayer.search` places the case beside the generated
//           Kotlin package it calls.
// Why:      The generated records, answer states and index class live in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the path.
// ```
package dev.monochromatic.musicplayer.search

// What:     `loadPlayerLibrary` loads the host library copy the debug build supplies to tests.
// Why:      The test starts from the same native library state the wiring tests have before they
//           touch generated code.
//
// In TS you'd write (pseudocode):
// ```ts
// import { loadPlayerLibrary } from "../LoadPlayerLibrary";
// ```
import dev.monochromatic.musicplayer.loadPlayerLibrary

// What:     `assertTrue` reports a failed condition with its message.
// Why:      The case checks the append and search results without custom exception types.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertTrue } from "node:assert";
// ```
import org.junit.Assert.assertTrue

// What:     `Test` marks the method as a JUnit case.
// Why:      Gradle runs it through the Android unit-test task.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     `RunWith` attaches the Robolectric runner to the class.
// Why:      The question this case answers is whether Robolectric's sandbox loads the unmodified
//           generated Kotlin against the host library.
//
// In TS you'd write (pseudocode):
// ```ts
// // The test runner is configured by the harness, not by an import in the test file.
// ```
import org.junit.runner.RunWith

// What:     `RobolectricTestRunner` runs host JVM tests in Android framework sandboxes.
// Why:      It reproduces the class-loader-isolated Robolectric environment the app's wiring
//           tests run in.
//
// In TS you'd write (pseudocode):
// ```ts
// // A framework test environment provider supplied by the test harness.
// ```
import org.robolectric.RobolectricTestRunner

/** Alphabet size of each generated lowercase word; a word is one base-26 number. */
private const val GENERATED_ALPHABET_SIZE: Int = 26

/** Lowest ASCII code point of the generated lowercase letters, `'a'`. */
private const val GENERATED_LETTER_START: Int = 'a'.code

/** Length in letters of every generated name. */
private const val GENERATED_WORD_LENGTH: Int = 9

/** Generated names per display path: one folder word and two title words. */
private const val GENERATED_WORDS_PER_PATH: Int = 3

/** Number of generated display paths appended to the index. */
private const val GENERATED_PATH_COUNT: Int = 4

/** Library generation handed to the index constructor and append. */
private val GENERATION: ULong = 1UL

/**
 * Builds a generated lowercase word from [number] in base [GENERATED_ALPHABET_SIZE].
 * The test derives every folder and title name from this function rather than literals.
 */
private fun generatedWord(number: Int): String {
    /** Digits of [number], least significant first, padded to [GENERATED_WORD_LENGTH]. */
    val digits = IntArray(GENERATED_WORD_LENGTH)
    /** Value still to break into base-26 digits. */
    var remaining: Int = number
    for (position in digits.indices) {
        digits[position] = remaining % GENERATED_ALPHABET_SIZE
        remaining /= GENERATED_ALPHABET_SIZE
    }
    /** Builder for the generated letters. */
    val builder = StringBuilder(GENERATED_WORD_LENGTH)
    for (position in 0 until GENERATED_WORD_LENGTH) {
        builder.append((GENERATED_LETTER_START + digits[GENERATED_WORD_LENGTH - 1 - position]).toChar())
    }
    return builder.toString()
}

/** Builds one generated display path with a folder word and two title words. */
private fun generatedDisplayPath(index: Int): String {
    /** First generated word index of this path. */
    val base = index * GENERATED_WORDS_PER_PATH
    /** Generated folder name. */
    val folder = generatedWord(base)
    /** First generated title word. */
    val titleFirst = generatedWord(base + 1)
    /** Second generated title word. */
    val titleSecond = generatedWord(base + 2)
    return "$folder/$titleFirst $titleSecond.flac"
}

/**
 * Runs the generated Kotlin against the host library and answers whether its by-name load works.
 * Unapproved and non-final.
 */
@RunWith(RobolectricTestRunner::class)
class SharedSearchBindingsHostTest {
    /**
     * Builds a generated index, appends generated names and searches one of them.
     * The generated Kotlin calls the app's loader through the fork's loader_function setting,
     * so the case passes under Robolectric against the host library.
     */
    @Test(timeout = 60_000)
    fun generatedBindingsBuildAndSearchTheHostLibrary() {
        loadPlayerLibrary()
        /** Generated display paths the case appends. */
        val paths = List(GENERATED_PATH_COUNT) { index -> generatedDisplayPath(index) }
        /** Generated word only the first track title holds. */
        val query = generatedWord(1)
        /** Generated title of the first track. */
        val expectedTitle = paths.first().substringAfterLast('/').substringBeforeLast('.')
        /** Shared index constructed through the generated Kotlin. */
        val index = SharedSearchIndex(GENERATION)
        try {
            assertTrue("append the generated paths", index.append(GENERATION, paths))
            /** Search answer returned by the generated binding. */
            val answer = index.search(query)
            assertTrue("a generated name search returns Results, got $answer", answer is SearchAnswer.Results)
            /** Rows in the search answer. */
            val rows = (answer as SearchAnswer.Results).items
            assertTrue(
                "a row named $expectedTitle appears in ${rows.map { row -> row.name }}",
                rows.any { row -> row.name == expectedTitle },
            )
        } finally {
            index.close()
        }
    }
}
