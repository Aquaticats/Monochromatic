// Conversions between the shared crate's 8-bit sRGB record and Android's packed integer and hex forms.
//
// What:
// the shared `theme-roles` crate exports `Srgb8` as a generated Kotlin record with unsigned byte channels;
// Android reads its system accent as a packed ARGB integer and formats hex for logs and test vectors, so the
// conversions live beside the generated package as extensions instead of in the deleted Kotlin color math.
// Why:
// this is byte packing only: no OKLCH conversion, role table, contrast fit or color derivation lives here.

package dev.monochromatic.musicplayer.theme

/** Opaque alpha byte in packed ARGB. */
private const val OPAQUE_ALPHA: Int = 0xFF

/** Bit position of the alpha byte in packed ARGB. */
private const val ALPHA_SHIFT: Int = 24

/** Bit position of the red byte in packed ARGB. */
private const val RED_SHIFT: Int = 16

/** Bit position of the green byte in packed ARGB. */
private const val GREEN_SHIFT: Int = 8

/** Low 24 bits of packed ARGB, which hold the three color channels. */
private const val RGB_MASK: Int = 0xFFFFFF

/** Reads the three color channels of a packed ARGB or RGB integer and ignores its alpha byte. */
fun Srgb8.Companion.fromRgbInt(packed: Int): Srgb8 {
    /** The three color bytes of the packed integer. */
    val rgb: Int = packed and RGB_MASK
    return Srgb8(
        red = ((rgb shr RED_SHIFT) and OPAQUE_ALPHA).toUByte(),
        green = ((rgb shr GREEN_SHIFT) and OPAQUE_ALPHA).toUByte(),
        blue = (rgb and OPAQUE_ALPHA).toUByte(),
    )
}

/** Packs the channels as opaque ARGB, the form Compose's `Color(Int)` takes. */
fun Srgb8.toArgb(): Int =
    (OPAQUE_ALPHA shl ALPHA_SHIFT) or
        (red.toInt() shl RED_SHIFT) or
        (green.toInt() shl GREEN_SHIFT) or
        blue.toInt()

/** Formats the channels as six upper-case hexadecimal digits, the form the shared test vector stores. */
fun Srgb8.toHex(): String = "%02X%02X%02X".format(red.toInt(), green.toInt(), blue.toInt())
