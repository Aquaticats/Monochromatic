// Test support that times one piece of work at two sizes of made-up input, one twice the other,
// and fails the test when the larger size took much more than twice as long.
//
// Input that doubles makes work in proportion to the input take about twice as long, and work done
// for every pair of items take about four times as long. A bound of 3 lies between 2 and 4, so a
// rule that reads its file once passes and a rule that does something for every pair of
// declarations fails.
//
// The time is the processor time of the measuring thread alone, so another program on a busy
// computer waiting with this thread does not count. Each turn measures both sizes once, the size
// that goes first changes from turn to turn, and the quickest run of each size is the one compared,
// so a turn another program disturbed does not turn the test red.
package dev.monochromatic.detekt

/**
 * What:
 *     `assertTrue` is JUnit's check that a condition holds, with a message shown when it does not.
 *     JUnit is the usual test library on the Java platform.
 * Why:
 *     The growth bound is checked with a report of every measured time beside it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { ok } from "node:assert";
 * ```
 */
import org.junit.jupiter.api.Assertions.assertTrue

/**
 * What:
 *     `ManagementFactory` is the Java platform's door to measurements of the running program.
 * Why:
 *     It gives the processor-time reader of one thread, whose time waiting for a processor on a
 *     busy computer is not counted.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * import { threadCpuUsage } from "node:process";
 * ```
 */
import java.lang.management.ManagementFactory

/**
 * What:
 *     `ThreadMXBean` is the type of the object that reports on threads.
 *     Its sibling `OperatingSystemMXBean` reports on the whole process instead, which would count
 *     helper threads the work starts and time of other work in the same program.
 * Why:
 *     The measurement reads one thread's own processor time from it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type ThreadMXBean = { currentThreadCpuTime: number };
 * ```
 */
import java.lang.management.ThreadMXBean

/**
 * What:
 *     `private const val` is a constant of this file only, fixed when the program is built.
 *     This one is how many times larger the larger input is than the smaller one.
 * Why:
 *     At twice the input, reading it once takes about twice as long and work for every pair of
 *     items about four times, so a bound between 2 and 4 tells one from the other.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const LARGER_PER_SMALLER = 2;
 * ```
 */
private const val LARGER_PER_SMALLER: Int = 2

/**
 * What:
 *     `Double` is the 64-bit number with a fraction, like a TS `number` (its sibling `Float` is
 *     the 32-bit one). This is the highest growth of time that still passes.
 * Why:
 *     Twice the factor of the sizes is the middle, by factors, between one pass over the input
 *     (2) and work for every pair of items (4): a first pass and a doubled one measure 2.0 to
 *     2.5, while a square measures near 4.0.
 *     Five measurements of `ShippedRulesTimeGrowthTest` on a rented 2-vCPU, 8 GiB machine
 *     (Linux amd64, Java 21.0.13.1, 2026-12-26) gave 1.78 to 1.97 for the flat source and 1.60
 *     to 1.90 for the 1,000-to-2,000-deep nested source, with each run's five turns ranging 1.49
 *     to 2.22. The spread and the machine are also in the package README beside this test.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const HIGHEST_PASSING_GROWTH = 3;
 * ```
 */
private const val HIGHEST_PASSING_GROWTH: Double = 3.0

/**
 * What:
 *     `Int` is the 32-bit whole number, its siblings `Long` (64-bit) and `Short` (16-bit).
 *     This is how many turns are timed at each size.
 * Why:
 *     The quickest turn of several is compared, so one turn slowed by another program on the
 *     computer does not decide the answer, and five is enough to see the spread printed beside
 *     the bound.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const MEASURED_TURNS = 5;
 * ```
 */
private const val MEASURED_TURNS: Int = 5

/**
 * What:
 *     How many runs of each size happen before the measured turns, their times thrown away.
 * Why:
 *     The first runs of Java code still compile it to machine code, so they would look slower
 *     than the steady work of the same size.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const WARMUP_TURNS = 2;
 * ```
 */
private const val WARMUP_TURNS: Int = 2

/**
 * What:
 *     How many runs of a candidate input size decide whether it is large enough to time.
 * Why:
 *     The quickest of them counts, so one slow first run cannot make a tiny input look large
 *     enough.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const SIZING_TURNS = 3;
 * ```
 */
private const val SIZING_TURNS: Int = 3

/**
 * What:
 *     `Long` is the 64-bit whole number, its sibling `Int` is 32-bit. This is the shortest
 *     processor time the smaller input must take before its measurement is trusted: 250 millionths
 *     of a second (250 microseconds).
 * Why:
 *     The processor clock counts in billionths of a second, so this is long enough for the odd
 *     interruption to matter little, and short enough to keep the work quick.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const LEAST_NANOS = 250_000;
 * ```
 */
private const val LEAST_NANOS: Long = 250_000

/**
 * What:
 *     How often the starting input size may be doubled to reach [LEAST_NANOS], so at most
 *     sixty-four times the starting size.
 * Why:
 *     Work that gives up early on its input would otherwise be given ever larger inputs until
 *     memory ran out.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const MOST_DOUBLINGS = 6;
 * ```
 */
private const val MOST_DOUBLINGS: Int = 6

/**
 * What:
 *     `data class` is a Kotlin record type: it stores the named values, compares them by value and
 *     prints them readably. This one holds the figures of one measurement, in nanoseconds and as
 *     the ratio of the two sizes' quickest runs.
 * Why:
 *     The caller and a reader of the report see the sizes, both quickest times, the ratio judged
 *     against the bound and the spread of the five turns.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type TimeGrowth = {
 *   smallerSize: number; largerSize: number;
 *   smallerBestNanos: number; largerBestNanos: number;
 *   ratio: number; smallestRatio: number; largestRatio: number;
 * };
 * ```
 */
internal data class TimeGrowth(
    /** Number of repeats in the smaller input, after it was doubled until long enough to time. */
    val smallerSize: Int,
    /** Number of repeats in the larger input, twice the smaller. */
    val largerSize: Int,
    /** Quickest measured run at the smaller size, in nanoseconds. */
    val smallerBestNanos: Long,
    /** Quickest measured run at the larger size, in nanoseconds. */
    val largerBestNanos: Long,
    /** How many times longer the larger size's quickest run took. */
    val ratio: Double,
    /** Smallest ratio of the five turns. */
    val smallestRatio: Double,
    /** Largest ratio of the five turns. */
    val largestRatio: Double,
)

/**
 * What:
 *     `private fun threadProcessorNanos(threads: ThreadMXBean): Long` reads how much processor
 *     time the calling thread has used so far, in nanoseconds (`Long`, the 64-bit whole number;
 *     `Int` would overflow after about two seconds).
 * Why:
 *     Time this thread spends waiting for a processor is not added to this clock, so other
 *     programs on a busy computer do not count as this work's time.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function threadProcessorNanos(threads: ThreadMXBean): number
 * ```
 */
private fun threadProcessorNanos(threads: ThreadMXBean): Long = threads.currentThreadCpuTime

/**
 * What:
 *     Times one run of `work` on `input` and answers the processor time it took, in nanoseconds.
 *     `<Input>` is a placeholder for whatever type the input has, like a TS generic;
 *     `(Input) -> Unit` is "a function taking that input and returning nothing".
 * Why:
 *     Only the run is between the two clock readings; the input was built by the caller before.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function timeOneRun<Input>(input: Input, work: (input: Input) => void, threads: ThreadMXBean): number
 * ```
 */
private fun <Input> timeOneRun(input: Input, work: (Input) -> Unit, threads: ThreadMXBean): Long {
    /**
     * What:     The thread's processor time before the work.
     * Why:      Subtracting it from the reading afterwards gives the time of this run.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const started = threads.currentThreadCpuTime;
     * ```
     */
    val started: Long = threadProcessorNanos(threads)
    work(input)
    // The difference is the processor time this run used.
    return threadProcessorNanos(threads) - started
}

/**
 * What:
 *     The machine the measurement ran on, in words that identify its kind of processor and Java
 *     version without naming a particular computer.
 * Why:
 *     The report prints it beside the bound so a reader knows what a ratio came from.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function machineDescription(): string
 * ```
 */
private fun machineDescription(): String {
    /** Number of logical processors the Java machine may use. */
    val processors: Int = Runtime.getRuntime().availableProcessors()
    /** Operating system name, such as `Linux`. */
    val operatingSystem: String = System.getProperty("os.name")
    /** Processor architecture, such as `amd64`. */
    val architecture: String = System.getProperty("os.arch")
    /** Version of the Java runtime, such as `21.0.13`. */
    val javaVersion: String = System.getProperty("java.version")
    return "$processors processors, $operatingSystem $architecture, Java $javaVersion"
}

/**
 * What:
 *     Measures `work` at a size of input made by `makeInput` and at twice that size, takes the
 *     quickest of [MEASURED_TURNS] turns of each, prints the figures beside the bound and fails
 *     the test when the larger size's time grew more than [HIGHEST_PASSING_GROWTH] times.
 *     `makeInput` is asked for an input at a size of repeats, and `work` gets that input in every
 *     run.
 * Why:
 *     The input doubles, so work in proportion to the input takes about twice as long and work
 *     for every pair of items about four times; the bound of 3 lies between them. Measuring the
 *     processor time of this thread and taking the best of several turns keeps a busy computer
 *     from turning a sound test red.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function assertTimeGrowsWithInputSize<Input>(options: {
 *   shape: string; firstSize: number;
 *   makeInput: (size: number) => Input;
 *   work: (input: Input) => void;
 * }): TimeGrowth
 * ```
 */
internal fun <Input> assertTimeGrowsWithInputSize(
    shape: String,
    firstSize: Int,
    makeInput: (Int) -> Input,
    work: (Input) -> Unit,
): TimeGrowth {
    /**
     * What:     The JVM's bean that reports on threads.
     * Why:      It reads the processor time of the calling thread.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const threads = process; // thread processor time reader
     * ```
     */
    val threads: ThreadMXBean = ManagementFactory.getThreadMXBean()
    assertTrue(threads.isCurrentThreadCpuTimeSupported, "this Java machine cannot measure a thread's processor time")

    /**
     * What:     The size of repeats being tried, starting at the caller's first size.
     * Why:      The smaller input is doubled until one run of the work takes long enough to time.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let size = firstSize;
     * ```
     */
    var size: Int = firstSize
    /** How many doublings were tried so far. */
    var doublings: Int = 0
    /** The smaller input at the size currently tried. */
    var smaller: Input = makeInput(size)
    while (true) {
        /**
         * What:     `(1..SIZING_TURNS).minOf { ... }` runs the block once per number in the range
         *           and answers the smallest value.
         * Why:      The quickest of a few runs is the time of the work itself, not of a slow first
         *           run.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * const quickest = Math.min(...Array.from({ length: SIZING_TURNS }, () => timeOneRun(...)));
         * ```
         */
        val quickest: Long = (1..SIZING_TURNS).minOf { timeOneRun(smaller, work, threads) }
        if (quickest >= LEAST_NANOS) break
        // The input is too short to time, so double it, up to the limit.
        if (doublings == MOST_DOUBLINGS) {
            error(
                "$shape: the work stayed under $LEAST_NANOS ns with size $firstSize doubled " +
                    "$MOST_DOUBLINGS times; give a larger first size or look whether the work gives up early",
            )
        }
        size *= LARGER_PER_SMALLER
        doublings += 1
        smaller = makeInput(size)
    }

    /**
     * What:     The larger input, twice as many repeats as the smaller one.
     * Why:      Comparing the two sizes tells proportional time from squared time.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const larger = makeInput(size * LARGER_PER_SMALLER);
     * ```
     */
    val larger: Input = makeInput(size * LARGER_PER_SMALLER)

    // Runs before the measured turns, so compiled code and earlier memory costs are not timed.
    repeat(WARMUP_TURNS) {
        timeOneRun(smaller, work, threads)
        timeOneRun(larger, work, threads)
    }

    /** The five measured times at the smaller size, in nanoseconds. */
    val smallerTimes: MutableList<Long> = mutableListOf()
    /** The five measured times at the larger size, in nanoseconds. */
    val largerTimes: MutableList<Long> = mutableListOf()
    /** The five ratios, one from each turn. */
    val ratios: MutableList<Double> = mutableListOf()
    repeat(MEASURED_TURNS) { turn ->
        /**
         * What:     The two times of this turn; each is assigned once below.
         * Why:      Which size runs first changes from turn to turn, so a computer getting faster
         *           or slower during the test touches both sizes alike.
         *
         * In TS you'd write (pseudocode):
         * ```ts
         * let smallerTime: number; let largerTime: number;
         * ```
         */
        val smallerTime: Long
        val largerTime: Long
        if (turn % 2 == 0) {
            smallerTime = timeOneRun(smaller, work, threads)
            largerTime = timeOneRun(larger, work, threads)
        } else {
            largerTime = timeOneRun(larger, work, threads)
            smallerTime = timeOneRun(smaller, work, threads)
        }
        smallerTimes.add(smallerTime)
        largerTimes.add(largerTime)
        // What:     `toDouble()` turns a whole number into a number with a fraction; dividing two
        //           `Long`s would drop everything after the point.
        // Why:      The ratio of the two times describes growth on any machine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ratios.push(largerTime / smallerTime);
        // ```
        ratios.add(largerTime.toDouble() / smallerTime.toDouble())
    }

    /**
     * What:     The quickest measured run of each size.
     * Why:      `min()` picks the best of the five turns, so a turn slowed by other work on the
     *           computer cannot turn the test red.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const smallerBest = Math.min(...smallerTimes);
     * const largerBest = Math.min(...largerTimes);
     * ```
     */
    val smallerBest: Long = smallerTimes.minOf { it }
    val largerBest: Long = largerTimes.minOf { it }
    /** How many times longer the larger size's quickest run took than the smaller's. */
    val ratio: Double = largerBest.toDouble() / smallerBest.toDouble()
    /**
     * What:     `ratios.min()` and `ratios.max()` are the smallest and largest of the five ratios.
     * Why:      They are the spread printed beside the bound.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const smallestRatio = Math.min(...ratios);
     * const largestRatio = Math.max(...ratios);
     * ```
     */
    val smallestRatio: Double = ratios.minOf { it }
    val largestRatio: Double = ratios.maxOf { it }

    /**
     * What:     The one line printed for every measurement, holding the bound, the spread of the
     *           five turns and the machine.
     * Why:      A passing run's log still shows what was measured and how noisy it was, and a
     *           failing test shows the same line as its message.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const report = `${shape}: ...`;
     * ```
     */
    val report: String = ("$shape: the larger input took %.2f times the smaller's processor time " +
        "while the input grew %d times (bound %.2f). Sizes: %d and %d repeats; quickest of %d turns: " +
        "%d ns and %d ns; the %d turns' ratios ranged %.2f to %.2f; machine: %s; " +
        "clock: current thread's processor time")
        .format(
            ratio,
            LARGER_PER_SMALLER,
            HIGHEST_PASSING_GROWTH,
            size,
            size * LARGER_PER_SMALLER,
            MEASURED_TURNS,
            smallerBest,
            largerBest,
            MEASURED_TURNS,
            smallestRatio,
            largestRatio,
            machineDescription(),
        )
    println(report)
    assertTrue(ratio <= HIGHEST_PASSING_GROWTH, report)
    return TimeGrowth(
        smallerSize = size,
        largerSize = size * LARGER_PER_SMALLER,
        smallerBestNanos = smallerBest,
        largerBestNanos = largerBest,
        ratio = ratio,
        smallestRatio = smallestRatio,
        largestRatio = largestRatio,
    )
}
