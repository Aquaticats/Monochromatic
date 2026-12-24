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
internal fun liveHeapBytes(): Long {
    // An object with a finalizer, as a cursor is, stays reachable after the collection that finds it until the
    // finalizer has run: a few collections with a pause between them give it the time.
    repeat(4) {
        System.gc()
        Thread.sleep(50L)
    }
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
    // The last line reads "Total", the number of instances, the number of bytes.
    return histogram.trimEnd().substringAfterLast(' ').toLong()
}
