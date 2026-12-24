// How much a block of code allocates on its thread, which is how a test sees work that follows a list's length
// without a clock. The classes are reached by name, because Android's compile classpath has no java.lang.management.
package dev.monochromatic.musicplayer

/** Bytes this thread allocated while [block] ran. */
internal fun allocatedBytes(block: () -> Unit): Long {
    val factory: Class<*> = Class.forName("java.lang.management.ManagementFactory")
    val bean: Any = factory.getMethod("getThreadMXBean").invoke(null)!!
    val allocated = Class.forName("com.sun.management.ThreadMXBean")
        .getMethod("getThreadAllocatedBytes", Long::class.javaPrimitiveType)
    @Suppress("DEPRECATION")
    val thread: Long = Thread.currentThread().id
    val before: Long = allocated.invoke(bean, thread) as Long
    block()
    return (allocated.invoke(bean, thread) as Long) - before
}
