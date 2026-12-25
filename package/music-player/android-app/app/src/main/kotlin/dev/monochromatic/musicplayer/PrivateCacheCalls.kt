// The calls into the private cache that take or describe a music file, held where a host test can stand in for them.

package dev.monochromatic.musicplayer

import android.content.Context

/**
 * The native calls of the private cache that the counts of file openings depend on.
 *
 * `object` is a single instance for the process. The `var`s are the calls into the native library, replaced by
 * tests, which cannot load it; every opening of a music file stays outside them, in Kotlin.
 */
internal object PrivateCacheCalls {
    /** Reads the cached peak and length of one track, without its file; null or empty when none is cached. */
    var peekOne: (Context, TrackFingerprint.CacheMeta) -> FloatArray? = ::nativePeekOne

    /** Reads what is cached for every row of one page, without any file; the reply `nativePeekPeaks` gives. */
    var peekPage: (Context, PagePeekRequest) -> FloatArray = ::nativePeekRows

    /** Measures the file open on a descriptor into the private cache and answers its gain. */
    var warm: (Context, Int, TrackFingerprint.CacheMeta) -> Float = ::nativeWarm

    /** Puts a level measured elsewhere into the private cache, named by its content identity. */
    var store: (Context, ContentIdentity, TrackFingerprint.CacheMeta, MusicFolderMeasuredLevel) -> Unit =
        ::nativeStore

    /** Has this thread's native reads take turns behind the playing song from now on. */
    var giveWayOnThisThread: () -> Unit = ::nativeGiveWay

    /** Puts the calls into the native library back, after a test replaced them. */
    fun resetForTests() {
        peekOne = ::nativePeekOne
        peekPage = ::nativePeekRows
        warm = ::nativeWarm
        store = ::nativeStore
        giveWayOnThisThread = ::nativeGiveWay
    }
}

/** The rows one page lookup asks about, one array slot for each row, and the rows on screen. */
internal class PagePeekRequest(
    /** Unit identity shared by the rows. */
    val unit: String,
    /** Parent folder name of each row. */
    val folders: Array<String>,
    /** File name of each row. */
    val names: Array<String>,
    /** Byte size of each row. */
    val sizes: LongArray,
    /** Modification time in nanoseconds of each row. */
    val mtimes: LongArray,
    /** First row on screen, or negative for a whole page. */
    val screenStart: Int,
    /** Rows on screen, or negative for a whole page. */
    val screenCount: Int,
    /** Whether the rows around the screen are wanted too. */
    val ahead: Boolean,
)

/** Asks the native cache for one track. */
private fun nativePeekOne(context: Context, meta: TrackFingerprint.CacheMeta): FloatArray? =
    NativeBridge.nativePeekPeak(
        TruePeakGain.handle(context),
        meta.unit,
        meta.folder,
        meta.name,
        meta.size,
        meta.mtimeNs,
    )

/** Asks the native cache for one page. */
private fun nativePeekRows(context: Context, request: PagePeekRequest): FloatArray {
    /** Native cache service. */
    val handle: Long = TruePeakGain.handle(context)
    return if (request.ahead) {
        NativeBridge.nativePeekPeaksAhead(
            handle,
            request.unit,
            request.folders,
            request.names,
            request.sizes,
            request.mtimes,
            request.screenStart,
            request.screenCount,
        )
    } else {
        NativeBridge.nativePeekPeaks(
            handle,
            request.unit,
            request.folders,
            request.names,
            request.sizes,
            request.mtimes,
            request.screenStart,
            request.screenCount,
        )
    }
}

/** Stores one measured level natively. */
private fun nativeStore(
    context: Context,
    content: ContentIdentity,
    meta: TrackFingerprint.CacheMeta,
    level: MusicFolderMeasuredLevel,
) {
    NativeBridge.nativeStoreMeasured(
        TruePeakGain.handle(context),
        content.high,
        content.low,
        meta.unit,
        meta.folder,
        meta.name,
        meta.size,
        meta.mtimeNs,
        level.gain,
        level.kind,
        level.measuredPeak,
        level.durationSeconds,
    )
}

/** Tells the native library that this thread's reads give way. */
private fun nativeGiveWay() {
    NativeBridge.nativeGiveWayOnThisThread()
}

/** Warms one track natively. */
private fun nativeWarm(context: Context, fd: Int, meta: TrackFingerprint.CacheMeta): Float =
    NativeBridge.nativeWarmTrack(
        TruePeakGain.handle(context),
        fd,
        meta.unit,
        meta.folder,
        meta.name,
        meta.size,
        meta.mtimeNs,
    )
