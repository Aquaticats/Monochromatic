// Shared collector for Search answers delivered on a worker thread, so the core search and ingest tests wait the
// same way and name one timeout.

// What:     `package dev.monochromatic.musicplayer.core` places this helper beside the core tests that use it.
// Why:      Both the search service tests and the library ingest tests collect answers from the same service type.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import java.util.concurrent.LinkedBlockingQueue` is the thread-safe queue that holds the answers.
// Why:      The service delivers answers on its own thread while the test thread takes them in order.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LinkedBlockingQueue } from "java/util/concurrent";
// ```
import java.util.concurrent.LinkedBlockingQueue

// What:     `import java.util.concurrent.TimeUnit` names the unit of the answer wait limit.
// Why:      The queue poll takes a timeout and a unit, not milliseconds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TimeUnit } from "java/util/concurrent";
// ```
import java.util.concurrent.TimeUnit

// What:     `internal const val SEARCH_ANSWER_WAIT_SECONDS: Long = 30L` is the longest wait for one Search answer.
// Why:      A missing answer must fail the case after a bounded wait instead of hanging the test run.
//
// In TS you'd write (pseudocode):
// ```ts
// const SEARCH_ANSWER_WAIT_SECONDS = 30;
// ```
/** Longest wait in seconds for any one Search answer or scan event in the core search tests. */
internal const val SEARCH_ANSWER_WAIT_SECONDS: Long = 30L

// What:     `internal class SearchAnswers` collects the answers a Search service delivers, in order.
// Why:      One owner keeps the wait limit, the failure message, and the refresh count beside each other.
//
// In TS you'd write (pseudocode):
// ```ts
// class SearchAnswers {
//   readonly answers: LinkedBlockingQueue<SearchAnswer>;
//   refreshesTaken = 0;
//   next(): SearchAnswer { /* poll with timeout */ }
//   until(wanted: (answer: SearchAnswer) => boolean): SearchAnswer { /* take until predicate */ }
// }
// ```
/** Collects the answers a service delivers, in order. */
internal class SearchAnswers {
    /** Answers in delivery order. */
    val answers: LinkedBlockingQueue<SearchAnswer> = LinkedBlockingQueue()

    /** Number of refresh answers that [until] and [next] have taken so far. */
    var refreshesTaken: Int = 0
        private set

    // What:     `fun next(): SearchAnswer` takes the next answer or fails the case after the wait.
    // Why:      Every answer must arrive before the shared wait limit or the case fails with one message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // next(): SearchAnswer {
    //   const answer = this.answers.poll(SEARCH_ANSWER_WAIT_SECONDS, TimeUnit.SECONDS);
    //   if (answer == null) throw new Error("no answer in time");
    //   if (answer.refresh) this.refreshesTaken += 1;
    //   return answer;
    // }
    // ```
    /**
     * Takes the next answer or fails the case after [SEARCH_ANSWER_WAIT_SECONDS].
     *
     * @return next answer in delivery order, counting it when it is a refresh
     */
    fun next(): SearchAnswer {
        /** Next delivered answer, or null when the wait limit passed first. */
        val answer: SearchAnswer = answers.poll(SEARCH_ANSWER_WAIT_SECONDS, TimeUnit.SECONDS)
            ?: error("no answer in time")
        if (answer.refresh) {
            refreshesTaken += 1
        }
        return answer
    }

    // What:     `fun until(wanted: (SearchAnswer) -> Boolean): SearchAnswer` takes answers until one matches.
    // Why:      Most cases want the next non-refresh answer or an answer for their own query sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // until(wanted: (answer: SearchAnswer) => boolean): SearchAnswer {
    //   while (true) { const answer = this.next(); if (wanted(answer)) return answer; }
    // }
    // ```
    /**
     * Takes answers until one satisfies [wanted].
     *
     * @param wanted predicate that names the answer the case needs
     * @return first answer that satisfies [wanted]
     */
    fun until(wanted: (SearchAnswer) -> Boolean): SearchAnswer {
        while (true) {
            /** Next answer in delivery order. */
            val answer: SearchAnswer = next()
            if (wanted(answer)) {
                return answer
            }
        }
    }
}
