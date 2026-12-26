package dev.monochromatic.musicplayer

/**
 * Test double of [AudioEngine] that, unlike [FakeAudioEngine], reports what the real engine reports: a change of the
 * playing state reaches the controller's callback, and a load of a URI listed in [unreadable] ends in a load failure
 * with playback stopped. It lets a controller test see the playing flag the deck and the rows are drawn from.
 *
 * It also carries a playhead and a duration, and [reachTheEnd] reports the loaded track's natural end the way the real
 * engine's poller does, so a case can drive what happens once a track has played to its last frame.
 */
class ReportingAudioEngine : AudioEngine {
    /** URIs whose load fails, as a file the provider refuses to open does. */
    val unreadable: MutableSet<String> = mutableSetOf()

    /** URI of the last load, whether it succeeded or not. */
    var loadedUri: String? = null

    /** Every load call in order, as pairs of the URI and the play flag it asked for. */
    val loads: MutableList<Pair<String, Boolean>> = mutableListOf()

    /** Saved-session gain of each load in order, null for an ordinary load, aligned with [loads]. */
    val loadSavedGains: MutableList<Float?> = mutableListOf()

    /** Gain this fake reports as known for the loaded track, or null when the track is unmeasured. */
    var knownGainValue: Float? = null

    /** Every seek position the controller asked for, in seconds and in order, which a resume case reads. */
    val seeks: MutableList<Double> = mutableListOf()

    /** True when a seek only sends its message, so the playhead moves when a case sets it on a later frame. */
    var seekDeferred: Boolean = false

    /** Number of times the controller asked the engine to pause. */
    var pauseCount: Int = 0

    /** Playhead the engine holds now, in seconds; a seek moves it, as the real engine's worker does. */
    var positionSecValue: Double = 0.0

    /** Length of the loaded track in seconds, which a case sets when the end of a track matters; 0 means unknown. */
    var durationSecValue: Double = 0.0

    /** How many times the player asked the engine for its playhead, so a case can count those questions. */
    var positionReads: Int = 0
        private set

    /** Whether the engine is playing now, which the controller learns only through its callback. */
    var playing: Boolean = false
        private set

    /** Handler told when [playing] changes, or null before the controller registers one. */
    private var onPlayingChanged: ((Boolean) -> Unit)? = null

    /** Handler told when a load fails, or null before the controller registers one. */
    private var onLoadFailed: ((String, LoadFailure) -> Unit)? = null

    /** Handler told when the loaded track reached its last frame, or null before the controller registers one. */
    private var onTrackEnded: (() -> Unit)? = null

    /** Sets [playing] and tells the controller when the value changed. */
    private fun setPlaying(value: Boolean) {
        if (playing == value) {
            return
        }
        playing = value
        onPlayingChanged?.invoke(value)
    }

    /**
     * Reports the loaded track's natural end: the playhead sits at the duration and playback stops, which is how the
     * real engine reports it once its decoder has delivered the last frame.
     */
    fun reachTheEnd() {
        positionSecValue = durationSecValue
        setPlaying(false)
        onTrackEnded?.invoke()
    }

    /** Records the load, which starts the playhead at the track's beginning. */
    override fun load(uri: String, play: Boolean, savedSessionGain: Float?) {
        loadedUri = uri
        loads += uri to play
        loadSavedGains += savedSessionGain
        positionSecValue = 0.0
        if (uri in unreadable) {
            setPlaying(false)
            onLoadFailed?.invoke(uri, LoadFailure.UNREADABLE)
            return
        }
        setPlaying(play)
    }

    /** Reports [knownGainValue] for the loaded track only, or null for any other address. */
    override fun knownGain(uri: String): Float? = if (uri == loadedUri) knownGainValue else null

    /** Starts playback of what is loaded. */
    override fun play() {
        setPlaying(true)
    }

    /** Stops playback and counts the call. */
    override fun pause() {
        pauseCount += 1
        setPlaying(false)
    }

    /** Records the seek position and moves the playhead there, as the real engine's worker does, unless deferred. */
    override fun seekTo(positionSec: Double) {
        seeks += positionSec
        if (!seekDeferred) {
            positionSecValue = positionSec
        }
    }

    /** Ignores the output gain, which no row test reads. */
    override fun setVolume(volume: Float) {
    }

    /** Reports the playhead the engine holds now and counts the question. */
    override fun positionSec(): Double {
        positionReads += 1
        return positionSecValue
    }

    /** Handler told when a missing output opened again, or null before the controller registers one. */
    private var onOutputReturned: (() -> Unit)? = null

    /** Reports a failure of the loaded track after its load, as the real engine's poller does for its output. */
    fun reportFailure(reason: LoadFailure) {
        onLoadFailed?.invoke(loadedUri ?: error("Nothing is loaded"), reason)
    }

    /** Reports that a missing output opened again. */
    fun returnOutput() {
        onOutputReturned?.invoke()
    }

    /** Keeps the handler, which [returnOutput] calls. */
    override fun setOnOutputReturned(callback: () -> Unit) {
        onOutputReturned = callback
    }

    /** Reports the loaded track's length, or 0 when the case did not say one. */
    override fun durationSec(): Double = durationSecValue

    /** Reports the playing state. */
    override fun playWhenReady(): Boolean = playing

    /** Keeps the handler, which [setPlaying] calls. */
    override fun setOnPlayingChanged(callback: (Boolean) -> Unit) {
        onPlayingChanged = callback
    }

    /** Keeps the handler, which [reachTheEnd] calls. */
    override fun setOnTrackEnded(callback: () -> Unit) {
        onTrackEnded = callback
    }

    /** Keeps the handler, which [load] calls for an unreadable URI. */
    override fun setOnLoadFailed(callback: (uri: String, reason: LoadFailure) -> Unit) {
        onLoadFailed = callback
    }

    /** Has nothing to free. */
    override fun release() {
    }
}
