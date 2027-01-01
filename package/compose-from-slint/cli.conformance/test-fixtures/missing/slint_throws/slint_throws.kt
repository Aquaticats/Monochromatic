// The Compose side of the Slint-throws fixture: a white box the reader never compares because Slint did not draw.
package fixtures.slint_throws

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color

@Composable
fun SlintThrowsExampleContent(dark: Boolean, rtl: Boolean, textScale: Float) {
    Box(Modifier.fillMaxSize().background(Color.White))
}
