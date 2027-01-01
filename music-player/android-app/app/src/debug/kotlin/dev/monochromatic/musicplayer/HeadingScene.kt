package dev.monochromatic.musicplayer

import android.content.Intent
import android.util.Log
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import dev.monochromatic.musicplayer.queue.PlaybackMode

/** The deck review used the Pixel cover density of 356 dpi and the three Android font scales. */
private const val REVIEW_DENSITY = 356f / android.util.DisplayMetrics.DENSITY_DEFAULT

/** Render the actual transport deck with invented names, without granting access to a library. */
@Composable
internal fun headingScene(input: Intent) {
    /** Snapshot inputs are restricted to the density and scale range used in review. */
    val scale = input.getFloatExtra("scale", 1f).coerceIn(1f, 2f)
    /** The fixed fields match the clock, mode and caption in the approved screenshots. */
    val model = TransportDeckModel(
        folderLabel = input.getStringExtra("album").orEmpty(),
        title = input.getStringExtra("song").orEmpty(),
        subtitle = "11 of 11  +2.3 dBTP",
        positionSec = 1.0,
        durationSec = 217.0,
        playing = false,
        mode = PlaybackMode.REPEAT,
        shuffleFolderLabel = if (scale >= 1.5f) "超銀河鉄道 (Cosmic Polaris Express)" else "Blue Hour",
    )
    CompositionLocalProvider(LocalDensity provides Density(REVIEW_DENSITY, scale)) {
        playerTheme {
            Surface(modifier = Modifier.fillMaxSize()) {
                Box(contentAlignment = Alignment.BottomCenter) {
                    transportDeck(
                        model = model,
                        actions = TransportDeckActions({}, {}, {}, {}, {}, {}, {}),
                        modifier = Modifier.onGloballyPositioned { bounds ->
                            Log.i("DeckReview", "top=${bounds.positionInWindow().y} height=${bounds.size.height}")
                        },
                    )
                }
            }
        }
    }
}
