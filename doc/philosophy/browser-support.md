# Browser Support

## Firefox ESR 140 (June 2025)

Modern features without workarounds:

1. **CSS Container Queries**:
    `@container` and container units
1. **`:has()` selector**
1. **CSS Nesting**
1. **`content-visibility`**
1. **Text Fragments**
1. **CSS `@scope`**
1. **Popover API**
1. **View Transitions API**

## iOS Safari touch gestures

iOS Safari ignores `touch-action: none` for some gesture patterns and fires `pointercancel` mid-gesture,
which cuts off drawing strokes and pointer-driven controls.
Interactive surfaces using `touch-action: none` also prevent default on `touchstart` and `touchmove`
with `{ passive: false }` and on `pointerdown`;
see [`doc/troubleshooting/ios-safari-touch.md`](../troubleshooting/ios-safari-touch.md)
for the browser behaviour and workaround.
