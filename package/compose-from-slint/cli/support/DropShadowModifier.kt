package screensonce.runtime

// What: the RectangleState wrapper over the Compose drop-shadow modifier.
// Why: a generated Rectangle binds its four drop-shadow properties on RectangleState and its drawing asks this
// extension to paint the shadow behind its background.
//
// In TS you'd write (pseudocode):
// ```ts
// function Modifier.slintDropShadow(state: RectangleState): Modifier
// ```

// What: `import androidx.compose.ui.Modifier` is the modifier chain this extension returns.
// Why: the Rectangle views add the shadow modifier before their background.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `fun Modifier.slintDropShadow(state)` reads a RectangleState's shadow properties and draws its shadow.
// Why: Drawing.kt attaches it before the background with one call, and an invisible shadow adds no modifier.
//
// In TS you'd write (pseudocode):
// ```ts
// function Modifier.slintDropShadow(state: RectangleState): Modifier {
//   const color = state.dropShadowColor.value;
//   if (color.alpha <= 0) return this;
//   return this.slintDropShadow(state.dropShadowBlur.value, state.dropShadowOffsetX.value, state.dropShadowOffsetY.value, color, state.borderRadius.value);
// }
// ```
fun Modifier.slintDropShadow(state: RectangleState): Modifier {
    // The shadow colour; a fully transparent one draws nothing.
    val shadowColor = state.dropShadowColor.value
    if (shadowColor.alpha <= 0f) {
        return this
    }
    // Delegate the rounded shape and blur to the pure drop-shadow modifier.
    return this.slintDropShadow(
        blur = state.dropShadowBlur.value,
        offsetX = state.dropShadowOffsetX.value,
        offsetY = state.dropShadowOffsetY.value,
        color = shadowColor,
        cornerRadius = state.borderRadius.value,
    )
}
