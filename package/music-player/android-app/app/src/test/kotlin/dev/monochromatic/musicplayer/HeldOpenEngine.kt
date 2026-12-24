package dev.monochromatic.musicplayer

/**
 * Engine double that opens as the real engine does: a load behind the loaded track leaves that track playing and
 * reported until [open] lets it take over, or [fail] ends it. A load with nothing to keep takes over at once.
 */
class HeldOpenEngine : AudioEngine {
    /** Track the engine sounds and answers for. */
    var loadedUri: String? = null
        private set

    /** Track still opening behind [loadedUri], or null. */
    var openingUri: String? = null
        private set

    /** Whether the track still opening is wanted playing. */
    var openingPlays: Boolean = false
        private set

    /** Second the track still opening is to start at. */
    var openingSeek: Double = 0.0
        private set

    /** Second of the loaded track, moved by the case itself and by seeks. */
    var position: Double = 0.0

    /** Length of the loaded track. */
    var length: Double = 0.0

    /** Every address asked for, in order. */
    val requests: MutableList<String> = mutableListOf()

    var playing: Boolean = false
        private set

    private var onPlayingChanged: ((Boolean) -> Unit)? = null

    private var onLoadFailed: ((String, LoadFailure) -> Unit)? = null

    private var onOpened: ((String) -> Unit)? = null

    private var onTrackEnded: (() -> Unit)? = null

    private fun setPlaying(value: Boolean) {
        if (playing == value) {
            return
        }
        playing = value
        onPlayingChanged?.invoke(value)
    }

    private fun takeOver(uri: String, play: Boolean, second: Double) {
        loadedUri = uri
        position = second
        length = 0.0
        setPlaying(play)
    }

    /** Lets the track still opening take over. */
    fun open() {
        val uri: String = openingUri ?: error("Nothing is opening")
        openingUri = null
        takeOver(uri, openingPlays, openingSeek)
        onOpened?.invoke(uri)
    }

    /** The worker takes [uri], handed to it before the choice still opening, which then fails. */
    fun tellTaken(uri: String) {
        openingUri = null
        onLoadFailed?.invoke(requests.last(), LoadFailure.UNREADABLE)
        takeOver(uri, play = true, second = 0.0)
        onOpened?.invoke(uri)
    }

    override fun needsFilesUnder(folder: String): Boolean = loadedUri?.let { LeavingVolumes.liesOn(it, folder) } == true

    /** Ends the track still opening with [reason]. */
    fun fail(reason: LoadFailure = LoadFailure.TIMED_OUT) {
        val uri: String = openingUri ?: silentUri ?: error("Nothing is opening")
        openingUri = null
        silentUri = null
        onLoadFailed?.invoke(uri, reason)
    }

    fun reachTheEnd() {
        position = length
        setPlaying(false)
        onTrackEnded?.invoke()
    }

    /** Whether a load with nothing to keep waits for [openFromSilence], as a slow library makes it. */
    var holdsFromSilence: Boolean = false

    private var silentUri: String? = null

    private var onOpenedFromSilence: (() -> Unit)? = null

    override fun load(uri: String, play: Boolean, savedSessionGain: Float?) {
        requests += uri
        openingUri = null
        if (holdsFromSilence) {
            silentUri = uri
            return
        }
        takeOver(uri, play, 0.0)
    }

    override fun opensFromSilence(): Boolean = silentUri != null

    override fun setOnOpenedFromSilence(callback: () -> Unit) {
        onOpenedFromSilence = callback
    }

    /** Lets the load with nothing to keep get its file. */
    fun openFromSilence() {
        val uri: String = silentUri ?: error("Nothing is opening")
        silentUri = null
        takeOver(uri, play = false, second = 0.0)
        onOpenedFromSilence?.invoke()
    }

    override fun keepsCurrentWhileOpening(): Boolean = loadedUri != null

    override fun loadBehindCurrent(uri: String, play: Boolean, savedSessionGain: Float?) {
        requests += uri
        openingUri = uri
        openingPlays = play
        openingSeek = 0.0
    }

    /** Whether the worker holds the track still opening, so its open can no longer be withdrawn. */
    private var handedOver: Boolean = false

    /** Hands the track still opening to the worker, which has not told yet that it took it. */
    fun handOver() {
        check(openingUri != null) { "Nothing is opening" }
        handedOver = true
    }

    private var onReadFailed: (() -> Unit)? = null

    /** How many loads were marked as replacements of a file that could not be played. */
    var replacements: Int = 0
        private set

    override fun setOnReadFailed(callback: () -> Unit) {
        onReadFailed = callback
    }

    override fun loadInPlaceOfUnplayable(load: () -> Unit) {
        replacements += 1
        load()
    }

    /** A read of the loaded track fails and stays failed: the sound stops and, after the wait, this is told. */
    fun failRead() {
        setPlaying(false)
        onReadFailed?.invoke()
    }

    private var onPausedByPhone: (() -> Unit)? = null

    override fun setOnPausedByPhone(callback: () -> Unit) {
        onPausedByPhone = callback
    }

    /** Pulls the headphones: everything pauses, without the controller having asked. */
    fun pullHeadphones() {
        openingPlays = false
        setPlaying(false)
        onPausedByPhone?.invoke()
    }

    override fun cancelOpening(): LeftBehind? {
        val handed: String = openingUri?.takeIf { handedOver } ?: run {
            openingUri = null
            return null
        }
        handedOver = false
        openingUri = null
        val left = LeftBehind(positionSec = position, wasPlaying = playing)
        // The worker has the newer track: it is what sounds unless the earlier one is asked for again. The real
        // engine tells nobody any more.
        takeOver(handed, openingPlays, openingSeek)
        return left
    }

    override fun playOpening() {
        openingPlays = true
    }

    override fun seekOpening(positionSec: Double) {
        openingSeek = positionSec
    }

    override fun setOnOpened(callback: (uri: String) -> Unit) {
        onOpened = callback
    }

    override fun play() {
        openingPlays = true
        setPlaying(true)
    }

    override fun pause() {
        openingPlays = false
        setPlaying(false)
    }

    override fun seekTo(positionSec: Double) {
        position = positionSec
    }

    override fun unload() {
        openingUri = null
        silentUri = null
        loadedUri = null
        position = 0.0
        length = 0.0
        setPlaying(false)
    }

    override fun setVolume(volume: Float) {
    }

    override fun positionSec(): Double = position

    override fun durationSec(): Double = length

    override fun playWhenReady(): Boolean = playing

    override fun setOnPlayingChanged(callback: (Boolean) -> Unit) {
        onPlayingChanged = callback
    }

    override fun setOnTrackEnded(callback: () -> Unit) {
        onTrackEnded = callback
    }

    override fun setOnLoadFailed(callback: (uri: String, reason: LoadFailure) -> Unit) {
        onLoadFailed = callback
    }

    override fun release() {
    }
}
