// A Compose side that refuses to draw, so the bench can show a missing picture is a failure and not two differing lines.
package fixtures.compose_throws

import androidx.compose.runtime.Composable

@Composable
fun ComposeThrowsExampleContent(dark: Boolean, rtl: Boolean, textScale: Float) {
    error("this fixture refuses to draw on the Compose side")
}
