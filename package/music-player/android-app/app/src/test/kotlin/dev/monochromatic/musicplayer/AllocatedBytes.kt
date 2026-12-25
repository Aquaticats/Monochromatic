// How much a block of code allocates on its thread, which is how a test sees work that follows a list's length
// without a clock. The classes are reached by name, because Android's compile classpath has no java.lang.management.
package dev.monochromatic.musicplayer

/**
 * What:     reads the current thread's running total of bytes allocated, through the JVM's thread bean.
 * Why:      a caller that records this after each piece can read several points, not only wrap one block.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function allocatedSoFar(): number
 * ```
 */
internal fun allocatedSoFar(): Long {
    // What:     `Class.forName` loads a class whose name is a string; Android's compile classpath lacks this one, so
    //           the test reaches the JVM's management factory by name.
    // Why:      the allocation counter is read without a compile-time dependency on java.lang.management.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const factory = Java.type("java.lang.management.ManagementFactory");
    // ```
    /** The factory that hands out the JVM's management beans. */
    val factory: Class<*> = Class.forName("java.lang.management.ManagementFactory")
    /** The bean that reports allocations made by this thread. */
    val bean: Any = factory.getMethod("getThreadMXBean").invoke(null)!!
    /** The allocating-thread method on the extended thread bean. */
    val allocated = Class.forName("com.sun.management.ThreadMXBean")
        .getMethod("getThreadAllocatedBytes", Long::class.javaPrimitiveType)
    @Suppress("DEPRECATION")
    /** This thread's number, which the bean asks for. */
    val thread: Long = Thread.currentThread().id
    /** Bytes the thread has allocated so far. */
    val before: Long = allocated.invoke(bean, thread) as Long
    return before
}

/** Bytes this thread allocated while [block] ran. */
internal fun allocatedBytes(block: () -> Unit): Long {
    /** Bytes allocated before the block. */
    val before: Long = allocatedSoFar()
    block()
    return allocatedSoFar() - before
}
