// How many bytes of objects are still reachable, counted by the JVM itself. The classes are reached by name, because
// Android's compile classpath has no java.lang.management.
package dev.monochromatic.musicplayer

/**
 * Bytes of the objects alive after full collections: the total of the JVM's class histogram.
 *
 * What the runtime calls used heap (total less free) also holds what was allocated since the collection, a whole
 * thread buffer at a time, and dead room the collector left in place. In a JVM that has run many tests, that moved a
 * count of 100,000 songs by about 18 bytes a song. The histogram holds neither.
 */
internal fun liveHeapBytes(): Long = liveHeapSnapshot().first

/** Live bytes of each class of objects alive after full collections, as [liveHeapBytes] totals them. */
internal fun liveHeapClasses(): Map<String, Long> = liveHeapSnapshot().second

/**
 * The live bytes of all objects and of each class of objects, read from one class histogram.
 *
 * @returns the total bytes, then the bytes of each class
 */
internal fun liveHeapSnapshot(): Pair<Long, Map<String, Long>> {
    /** Probe time before the collections. */
    val probeStart: Long = System.nanoTime()
    /** The JVM's class histogram after full collections. */
    val histogram: String = liveHeapHistogram()
    println("PROBE heap snapshot ms=${(System.nanoTime() - probeStart) / 1_000_000L}")
    // The last line reads "Total", the number of instances, the number of bytes.
    /** Live bytes of all objects. */
    val total: Long = histogram.trimEnd().substringAfterLast(' ').toLong()
    /** Live bytes of each class of objects. */
    val classes: Map<String, Long> = histogram.lineSequence()
        .mapNotNull { line ->
            // A row reads "1:", the number of instances, the number of bytes, the class.
            val fields: List<String> = line.trim().split(Regex("\\s+"))
            if (fields.size < 4 || !fields[0].endsWith(':')) null else fields[3] to fields[2].toLong()
        }
        .groupingBy { row -> row.first }
        .fold(0L) { held, row -> held + row.second }
    return total to classes
}

/** The JVM's class histogram after full collections. */
private fun liveHeapHistogram(): String {
    // An object with a finalizer, as a cursor is, stays reachable after the collection that finds it until the
    // finalizer has run. Runtime.runFinalization() starts a thread that drains only what the ordinary finalizer thread
    // has not already taken and waits for that thread alone; it misses an object the reference thread has not queued
    // yet. A pause after each collection lets both threads finish, so waiting for time is better than that signal here.
    repeat(4) {
        /** Probe time before one collection. */
        val gcStart: Long = System.nanoTime()
        System.gc()
        println("PROBE gc ms=${(System.nanoTime() - gcStart) / 1_000_000L}")
        Thread.sleep(50L)
    }
    /** Probe time before reading the histogram. */
    val histogramStart: Long = System.nanoTime()
    val server: Any = Class.forName("java.lang.management.ManagementFactory")
        .getMethod("getPlatformMBeanServer")
        .invoke(null)!!
    val name: Class<*> = Class.forName("javax.management.ObjectName")
    val histogram: String = Class.forName("javax.management.MBeanServer")
        .getMethod("invoke", name, String::class.java, Array<Any>::class.java, Array<String>::class.java)
        .invoke(
            server,
            name.getConstructor(String::class.java).newInstance("com.sun.management:type=DiagnosticCommand"),
            "gcClassHistogram",
            arrayOf<Any>(emptyArray<String>()),
            arrayOf(Array<String>::class.java.name),
        ) as String
    println("PROBE histogram ms=${(System.nanoTime() - histogramStart) / 1_000_000L}")
    return histogram
}
