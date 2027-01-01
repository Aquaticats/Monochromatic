package screensonce.runtime

// What: draws a blurred, offset, rounded drop shadow behind a rectangle.
// Why: Slint's drop-shadow-* properties paint a CSS-like shadow behind the rectangle's fill, and Compose's
// elevation shadow does not take an offset or a colour.
//
// In TS you'd write (pseudocode):
// ```ts
// function Modifier.slintDropShadow(blur, offsetX, offsetY, color, cornerRadius): Modifier
// ```

// What: `import android.graphics.BlurMaskFilter`, `Paint`, `Path` and `RectF` are Android's drawing objects.
// Why: Compose has no offset shadow paint, while the platform canvas still exposes the blur mask and rounded path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BlurMaskFilter, Paint, Path, RectF } from 'android.graphics';
// ```
import android.graphics.BlurMaskFilter
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
// What: `import androidx.compose.ui.draw.drawWithCache` caches the paint and rounded path per size and setting.
// Why: the shadow must not allocate a paint and path on every frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawWithCache } from '@compose/ui/draw';
// ```
import androidx.compose.ui.draw.drawWithCache
// What: `import androidx.compose.ui.Modifier` is the chain this shadow modifier returns.
// Why: callers attach the shadow before their background and border modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `import androidx.compose.ui.graphics.Color`, `nativeCanvas` and `toArgb` pass the shadow colour to the paint.
// Why: Slint's drop-shadow-color is a Compose colour and the platform paint takes an ARGB integer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color, nativeCanvas, toArgb } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
// What: `import androidx.compose.ui.graphics.drawscope.drawIntoCanvas` reaches the platform canvas inside a draw pass.
// Why: BlurMaskFilter is only available on the Android paint, not through Compose's DrawScope helpers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawIntoCanvas } from '@compose/ui/graphics/drawscope';
// ```
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
// What: `import androidx.compose.ui.unit.dp` converts Slint's logical blur, offsets and corner radius to pixels.
// Why: Slint lengths are logical pixels and the platform canvas draws in device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `import kotlin.math.min` clamps the rounded corner radius to half the rectangle's shorter side.
// Why: Android's rounded rectangle path needs a radius no larger than the box it is added to.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.min
// ```
import kotlin.math.min

// What: `blurMaskRadiusForSigma` turns the Gaussian sigma Slint uses into Android's BlurMaskFilter radius.
// Why: Slint's drop-shadow-blur is a radius whose blur sigma is half of it, while BlurMaskFilter takes its own
// radius with a different conversion to sigma.
//
// In TS you'd write (pseudocode):
// ```ts
// function blurMaskRadiusForSigma(sigma: number): number { return Math.max(0.1, (sigma - 0.5) / 0.57735); }
// ```
private fun blurMaskRadiusForSigma(sigmaPixels: Float): Float {
    // Skia's BlurMaskFilter maps radius r to sigma 0.57735 * r + 0.5; invert that mapping.
    val radius = (sigmaPixels - 0.5f) / 0.57735f
    return if (radius < 0.1f) 0.1f else radius
}

// What: `slintDropShadow` draws Slint's drop shadow behind the node it is attached to.
// Why: the Rectangle views attach it before their background, so the shadow sits under a rounded card.
//
// In TS you'd write (pseudocode):
// ```ts
// function Modifier.slintDropShadow(blur: number, offsetX: number, offsetY: number, color: Color, cornerRadius: number): Modifier {
//   return this.drawWithCache {
//     const paint = new Paint(ANTI_ALIAS);
//     const sigma = Math.max(0, blur) * density / 2;
//     if (sigma > 0) paint.maskFilter = new BlurMaskFilter(blurMaskRadiusForSigma(sigma), NORMAL);
//     paint.color = color.toArgb();
//     const path = new Path();
//     const radius = Math.min(cornerRadius * density, Math.min(size.width, size.height) / 2);
//     path.addRoundRect(new RectF(offsetX * density, offsetY * density, offsetX * density + size.width, offsetY * density + size.height), radius, radius, CW);
//     onDrawBehind { drawIntoCanvas { it.nativeCanvas.drawPath(path, paint) } };
//   };
// }
// ```
fun Modifier.slintDropShadow(
    // Slint's drop-shadow-blur in logical pixels; zero or less draws no blur.
    blur: Float,
    // Horizontal shadow offset in logical pixels.
    offsetX: Float,
    // Vertical shadow offset in logical pixels.
    offsetY: Float,
    // The shadow's colour and alpha.
    color: Color,
    // The rectangle's border-radius in logical pixels.
    cornerRadius: Float,
): Modifier = this.drawWithCache {
    // The platform paint reused for every draw of this cached size and setting.
    val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    // Slint ignores negative blur and uses sigma = blur / 2.
    val clampedBlur = if (blur > 0f) blur else 0f
    val sigmaPixels = clampedBlur.dp.toPx() / 2f
    if (sigmaPixels > 0f) {
        paint.maskFilter = BlurMaskFilter(
            blurMaskRadiusForSigma(sigmaPixels),
            BlurMaskFilter.Blur.NORMAL,
        )
    }
    paint.color = color.toArgb()
    paint.style = Paint.Style.FILL
    // The shadow path follows the node's box shifted by the authored offset.
    val offsetXPixels = offsetX.dp.toPx()
    val offsetYPixels = offsetY.dp.toPx()
    val shadowPath = Path()
    val radiusPixels = min(cornerRadius.dp.toPx(), min(size.width, size.height) / 2f)
    shadowPath.addRoundRect(
        RectF(
            offsetXPixels,
            offsetYPixels,
            offsetXPixels + size.width,
            offsetYPixels + size.height,
        ),
        radiusPixels,
        radiusPixels,
        Path.Direction.CW,
    )
    onDrawBehind {
        drawIntoCanvas { canvas ->
            canvas.nativeCanvas.drawPath(shadowPath, paint)
        }
    }
}
