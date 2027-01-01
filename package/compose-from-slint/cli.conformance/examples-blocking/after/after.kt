// Hand-written Compose for the blocking fixture's screen after the never-resting one: the right example, so the
// bench can compare it against examples/right/right.slint in the batch after the screen that never rests.
package examples.after

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun ExampleContent(dark: Boolean, rtl: Boolean, textScale: Float) {
    val canvas = if (dark) Color(0xFF14181F) else Color(0xFFFFFFFF)
    val ink = if (dark) Color(0xFFE2E2E6) else Color(0xFF1A1C1E)
    val panelColor = if (dark) Color(0xFF2B3445) else Color(0xFFD7E3F4)
    val accent = if (dark) Color(0xFFBAC5EE) else Color(0xFF415F91)
    Box(Modifier.fillMaxSize().background(canvas)) {
        Text(
            text = "Hello world",
            color = ink,
            fontSize = 20.sp,
            modifier = Modifier.offset(16.dp, 16.dp).testTag("greeting"),
        )
        Box(Modifier.offset(16.dp, 64.dp).size(160.dp, 56.dp).background(panelColor).testTag("panel"))
        Box(
            Modifier.offset(200.dp, 72.dp).size(80.dp, 48.dp).background(accent)
                .testTag("play")
                .semantics {
                    role = Role.Button
                    contentDescription = "Play"
                }
                .clickable { },
        )
    }
}
