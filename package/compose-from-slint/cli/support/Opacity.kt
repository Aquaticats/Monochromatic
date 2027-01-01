package screensonce.runtime

// What: `import android.graphics.Paint` supplies the alpha paint for an offscreen opacity layer.
// Why: Slint composites an element at opacity under 1 as one picture, and the platform canvas saveLayer takes an alpha paint.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Paint } from 'android/graphics';
// ```
import android.graphics.Paint

// What: `import androidx.compose.ui.Modifier` is Compose's per-element configuration chain.
// Why: opacity is a drawing modifier attached before an element's own drawing and children.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.draw.drawWithContent` wraps all drawing of an element and its children.
// Why: opacity must composite the shadow, fill, border and children together instead of only what follows a layer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawWithContent } from '@compose/ui';
// ```
import androidx.compose.ui.draw.drawWithContent

// What: `import androidx.compose.ui.graphics.nativeCanvas` reaches the platform canvas for an offscreen layer.
// Why: `saveLayer` with an alpha paint composites the whole element and does not set a box-shaped buffer that cuts off a shadow.
//
// In TS you'd write (pseudocode):
// ```ts
// import { nativeCanvas } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.nativeCanvas

// What: `import kotlin.math.roundToInt` rounds the scaled opacity to a paint alpha byte.
// Why: Android's Paint takes an integer alpha from 0 to 255.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.round
// ```
import kotlin.math.roundToInt

// What: `fun Modifier.slintOpacity(state)` draws an element and its children through one alpha layer.
// Why: Slint's opacity dims the element's own shadow, fill, border and children as one picture, and at 1 it adds no layer.
//
// In TS you'd write (pseudocode):
// ```ts
// function Modifier.slintOpacity(state: ItemState): Modifier {
//   return this.drawWithContent(ctx => {
//     const alpha = state.opacity.value;
//     if (alpha >= 1) { ctx.drawContent(); return; }
//     if (alpha <= 0) return;
//     ctx.canvas.saveLayer(null, alphaPaint(alpha));
//     ctx.drawContent();
//     ctx.canvas.restore();
//   });
// }
// ```
internal fun Modifier.slintOpacity(state: ItemState): Modifier = drawWithContent {
    // Read the opacity in the draw phase so a fade recomposes nothing.
    val alpha = state.opacity.value
    // An opaque element draws directly with no offscreen layer.
    if (alpha >= 1f) {
        drawContent()
        return@drawWithContent
    }
    // A fully transparent element draws nothing, while its layout and input stay in place.
    if (alpha <= 0f) {
        return@drawWithContent
    }
    // The platform paint carrying the element's alpha for the saved layer.
    val paint = Paint()
    // Both alpha ends are already handled, so the remaining range lies between 0 and 1.
    paint.alpha = (alpha.coerceIn(0f, 1f) * 255f).roundToInt()
    // Open a layer with no rectangle bounds so a shadow or overflowing child is not cut to the element box.
    drawContext.canvas.nativeCanvas.saveLayer(null, paint)
    try {
        // Draw the shadow, fill, border and children into the layer as one picture.
        drawContent()
    } finally {
        // Composite the layer onto the screen at the authored alpha.
        drawContext.canvas.nativeCanvas.restore()
    }
}
