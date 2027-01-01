// Host JVM measurement of the Search service: a load of 100,000 generated names in appends of 128, then queries of one
// character and a few characters, each paired with a control from the same build. Every name comes from the synthetic
// library generator. The test only runs when MUSIC_PLAYER_SEARCH_MEASURE is set, so a normal suite skips it.

// What:     `package dev.monochromatic.musicplayer.core` places the measurement beside the service it measures.
// Why:      It reaches the service through its public members and builds names from the test-only generator.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import java.nio.file.Files` and `java.nio.file.Paths` write the measured lines to the log file.
// Why:      Gradle hides test standard output, so the run writes its raw samples where the report reads them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { appendFileSync } from "node:fs";
// ```
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Paths
import java.nio.file.StandardOpenOption
// What:     `import java.util.concurrent.LinkedBlockingQueue` passes answers from the worker thread to this thread.
// Why:      A blocking queue gives the measurement a bounded wait without polling sleeps.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Channel } from "node:worker_threads";
// ```
import java.util.concurrent.LinkedBlockingQueue
// What:     `import java.util.concurrent.TimeUnit` names the timeout unit of the answer queue.
// Why:      A stuck worker must fail the test instead of hanging.
//
// In TS you'd write (pseudocode):
// ```ts
// // A millisecond count is passed directly in Node.
// ```
import java.util.concurrent.TimeUnit
// What:     `import org.junit.Assert.assertTrue` checks every append was accepted.
// Why:      A refused append would make the measured library smaller than the requested generated library.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strict as assert } from "node:assert";
// ```
import org.junit.Assert.assertTrue
// What:     `import org.junit.Assume.assumeTrue` skips the measurement unless its environment flag is set.
// Why:      The normal unit-test run must not spend seconds on a measurement it does not report.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// // The test callback starts with an early return when an environment flag is absent.
// ```
import org.junit.Assume.assumeTrue
// What:     `import org.junit.Test` marks the method as a JUnit case.
// Why:      Gradle runs it through the unit-test task with a --tests filter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

/** Environment variable that enables this measurement. */
private const val MEASURE_ENABLED_ENV: String = "MUSIC_PLAYER_SEARCH_MEASURE"

/** Environment variable naming the file that receives the raw measurement lines. */
private const val MEASURE_OUTPUT_ENV: String = "MUSIC_PLAYER_SEARCH_MEASURE_OUT"

/** Environment variable naming the run's label, such as before-1. */
private const val MEASURE_LABEL_ENV: String = "MUSIC_PLAYER_SEARCH_MEASURE_LABEL"

/** Generated artists loaded into the service: 100 artists of 1,000 tracks make 100,000 names. */
private const val MEASURE_ARTISTS: Int = 100

/** Number of repeated timed queries for each measured query. */
private const val MEASURE_REPEATS: Int = 5

/** Number of passes over the generated names in one control sample. */
private const val CONTROL_PASSES: Int = 3

/** Longest wait for one answer, in seconds. */
private const val ANSWER_WAIT_SECONDS: Long = 120L

/** Queries measured after the load: one character, then a few characters. */
private val MEASURE_QUERIES: List<String> = listOf("k", "ka")

/** Milliseconds elapsed since [start] in nanoseconds. */
private fun elapsedMillis(start: Long): Double = (System.nanoTime() - start) / 1_000_000.0

/** Returns the median of [values], which must not be empty. */
private fun medianOf(values: List<Double>): Double {
    /** Values sorted ascending. */
    val sorted = values.sorted()
    /** Middle index. */
    val middle = sorted.size / 2
    return if (sorted.size % 2 == 1) sorted[middle] else (sorted[middle - 1] + sorted[middle]) / 2.0
}

/** Returns the value at the 95th percentile of [values], which must not be empty. */
private fun p95Of(values: List<Double>): Double {
    /** Values sorted ascending. */
    val sorted = values.sorted()
    /** Index of the rounded-up 95th percentile. */
    val index = ((sorted.size * 95 + 99) / 100 - 1).coerceIn(0, sorted.size - 1)
    return sorted[index]
}

/** A control workload over generated names that no Search implementation changes. */
private fun controlMillis(names: List<String>, passes: Int): Double {
    /** Start time of the control. */
    val started = System.nanoTime()
    /** Accumulator that keeps the loop's result observable. */
    var mixed = 0L
    repeat(passes) {
        for (name in names) {
            for (character in name) {
                mixed = mixed * 31L + character.code
            }
        }
    }
    check(mixed != Long.MIN_VALUE) { "the control result must stay observable" }
    return elapsedMillis(started)
}

/** Builds the generated 100,000-name library once per measurement process. */
private fun generatedMeasurementLibrary(): SyntheticLibrary = buildSyntheticLibrary(artists = MEASURE_ARTISTS)

/** Queues to receive service answers. */
private class MeasurementInbox {
    /** Answers in delivery order. */
    val answers = LinkedBlockingQueue<SearchAnswer>()

    /** Takes answers until one matches [sequence] and is not a refresh. */
    fun awaitAnswer(sequence: Long): SearchAnswer {
        while (true) {
            /** Next delivered answer, or failure after the timeout. */
            val answer = answers.poll(ANSWER_WAIT_SECONDS, TimeUnit.SECONDS)
                ?: error("no answer for sequence $sequence in time")
            if (answer.sequence == sequence && !answer.refresh) {
                return answer
            }
        }
    }
}

/** Measures 100,000 generated names in appends of 128 and queries of one and a few characters. */
class SearchServiceHostMeasurementTest {
    /** Runs one measurement and appends its raw lines to the output file. */
    @Test(timeout = 600_000)
    fun measureLoadAndSearches() {
        assumeTrue(System.getenv(MEASURE_ENABLED_ENV) == "1")
        /** Label of this run. */
        val label: String = System.getenv(MEASURE_LABEL_ENV) ?: "run"
        /** File that receives the raw lines. */
        val outputPath = Paths.get(
            System.getenv(MEASURE_OUTPUT_ENV) ?: error("$MEASURE_OUTPUT_ENV is unset"),
        )
        /** Generated library, built outside every timed section. */
        val library = generatedMeasurementLibrary()
        /** Generated display paths in library order. */
        val names: List<String> = library.names
        /** Generated URIs in library order. */
        val uris: List<String> = library.tracks.map { track -> track.uri }
        /** Answers delivered by the service. */
        val inbox = MeasurementInbox()
        /** Raw lines of this run. */
        val lines = ArrayList<String>()

        lines.add("$label library_tracks=${names.size}")
        SearchService(deliver = { answer -> inbox.answers.put(answer) }).use { service ->
            /** Current generation before the first append. */
            val generation: Long = service.generation
            /** Control sample taken before the load. */
            val controlBefore = controlMillis(names, CONTROL_PASSES)
            /** Per-append costs in milliseconds. */
            val appendMillis = ArrayList<Double>()
            /** Start time of the whole load. */
            val loadStarted = System.nanoTime()
            /** Start index of the next batch. */
            var from = 0
            while (from < names.size) {
                /** End index of this batch. */
                val to: Int = minOf(names.size, from + LIBRARY_BATCH_SIZE)
                /** Start time of this batch append. */
                val started = System.nanoTime()
                /** Whether the service accepted this batch. */
                val accepted: Boolean = service.append(
                    generation,
                    names.subList(from, to),
                    uris.subList(from, to),
                )
                appendMillis.add(elapsedMillis(started))
                assertTrue("batch at $from appended", accepted)
                from = to
            }
            /** Whole load time in milliseconds. */
            val totalLoad = elapsedMillis(loadStarted)
            /** Control sample taken after the load. */
            val controlAfter = controlMillis(names, CONTROL_PASSES)
            assertTrue("all generated names loaded", service.trackCount == names.size)
            lines.add(
                ("$label load_total_ms=%.3f append_count=%d append_median_ms=%.3f append_p95_ms=%.3f " +
                    "append_max_ms=%.3f append_min_ms=%.3f control_before_ms=%.3f control_after_ms=%.3f").format(
                    totalLoad,
                    appendMillis.size,
                    medianOf(appendMillis),
                    p95Of(appendMillis),
                    appendMillis.max(),
                    appendMillis.min(),
                    controlBefore,
                    controlAfter,
                ),
            )
            for (query in MEASURE_QUERIES) {
                /** Round-trip query times in milliseconds. */
                val roundTrip = ArrayList<Double>()
                /** Service-reported ranking times in milliseconds. */
                val answerTimes = ArrayList<Double>()
                /** Paired control times in milliseconds. */
                val controls = ArrayList<Double>()
                for (repeat in 0 until MEASURE_REPEATS) {
                    /** Control taken beside this query sample. */
                    val control = controlMillis(names, CONTROL_PASSES)
                    controls.add(control)
                    /** Start time of the query round trip. */
                    val started = System.nanoTime()
                    /** Sequence number of the query. */
                    val sequence = service.query(query)
                    /** Delivered answer. */
                    val answer = inbox.awaitAnswer(sequence)
                    roundTrip.add(elapsedMillis(started))
                    answerTimes.add(answer.elapsedMillis)
                    /** Rows in the answer when it is a results state, or -1 otherwise. */
                    val rows = (answer.state as? SearchState.Results)?.items?.size ?: -1
                    lines.add(
                        ("$label query=$query repeat=$repeat roundtrip_ms=%.3f elapsed_ms=%.3f " +
                            "control_ms=%.3f rows=%d known=%d").format(
                            roundTrip.last(),
                            answer.elapsedMillis,
                            control,
                            rows,
                            answer.knownTracks,
                        ),
                    )
                }
                lines.add(
                    ("$label query_summary=$query roundtrip_median_ms=%.3f roundtrip_min_ms=%.3f " +
                        "roundtrip_max_ms=%.3f elapsed_median_ms=%.3f control_median_ms=%.3f " +
                        "control_min_ms=%.3f control_max_ms=%.3f").format(
                        medianOf(roundTrip),
                        roundTrip.min(),
                        roundTrip.max(),
                        medianOf(answerTimes),
                        medianOf(controls),
                        controls.min(),
                        controls.max(),
                    ),
                )
            }
        }
        Files.write(
            outputPath,
            (lines.joinToString("\n") + "\n").toByteArray(StandardCharsets.UTF_8),
            StandardOpenOption.CREATE,
            StandardOpenOption.APPEND,
        )
    }
}
