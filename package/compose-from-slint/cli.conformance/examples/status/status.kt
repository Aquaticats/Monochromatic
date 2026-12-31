// Hand-written Compose for the status example: a track, a fill that mirrors in a right-to-left layout, and a text.
package examples.status

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun ExampleContent(dark: Boolean, rtl: Boolean) {
    val canvas = if (dark) Color(0xFF14181F) else Color(0xFFFFFFFF)
    val trackColor = if (dark) Color(0xFF44464F) else Color(0xFFC5C6D0)
    val fillColor = if (dark) Color(0xFFBAC5EE) else Color(0xFF455481)
    val ink = if (dark) Color(0xFFC5C6D0) else Color(0xFF585A65)
    Box(Modifier.fillMaxSize().background(canvas)) {
        Box(Modifier.offset(16.dp, 16.dp).size(208.dp, 8.dp).background(trackColor).testTag("track"))
        Box(
            Modifier.offset(if (rtl) 160.dp else 16.dp, 16.dp).size(64.dp, 8.dp).background(fillColor).testTag("fill"),
        )
        Text(
            text = "42% done",
            color = ink,
            fontSize = 14.sp,
            modifier = Modifier.offset(16.dp, 40.dp).testTag("caption"),
        )
    }
}
