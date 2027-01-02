// What: resolves one Slint font request (a family name and OpenType axis values) to a Compose family.
// Why: a generated screen knows no app font file, so the host answers the family by name and axes and the
// support keeps that family while its values stay the same.
package screensonce.runtime

// What: `androidx.compose.runtime.Composable` marks the helpers that read composition locals.
// Why: the host answer and the current default family are composition values.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Component } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the default family and the family cache.
// Why: a window's default family reaches every text below it without a parameter on every composable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.runtime.remember` keeps the host cache across recompositions.
// Why: the same request must produce the same family object until its values change.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.remember
// What: `androidx.compose.runtime.staticCompositionLocalOf` declares a composition local whose provider rarely changes.
// Why: the host answer and font defaults live for the whole screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { staticCompositionLocalOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.staticCompositionLocalOf
// What: `androidx.compose.ui.text.font.FontFamily` is Compose's font family with optional variation settings.
// Why: the host returns a family built from the app's bundled font file and the requested axes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FontFamily } from '@compose/ui/text';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.sp
import java.lang.ref.WeakReference
import java.util.WeakHashMap

// What: `data class SlintFontAxis` is one OpenType axis tag and its numeric value.
// Why: the generated screen passes CSS variation settings and the host needs the axis values separately.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintFontAxis = { tag: string; value: number };
// ```
data class SlintFontAxis(
    // The four-character OpenType axis tag, such as `opsz` or `GRAD`.
    val tag: String,
    // The requested value of that axis.
    val value: Float,
)

// What: `data class SlintFontRequest` is one family request: the family name and its axis values.
// Why: both the family cache and the host answer are keyed by exactly these values.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintFontRequest = { family: string; axes: SlintFontAxis[] };
// ```
data class SlintFontRequest(
    // The written family name, such as `Roboto Flex`.
    val family: String,
    // The axis values parsed from the text's `font-variations` settings.
    val axes: List<SlintFontAxis>,
)

// What: `fun interface SlintFontHost` answers one family request with a Compose family.
// Why: the app brings its font file and builds the family, while the generated screen only names the family
// and its axes.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SlintFontHost { familyFor(request: SlintFontRequest): FontFamily; }
// ```
fun interface SlintFontHost {
    // What: `fun familyFor(request)` builds the family for the requested name and axes.
    // Why: the host owns the font file and does not let the generated screen know its resource names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // familyFor(request: SlintFontRequest): FontFamily;
    // ```
    fun familyFor(request: SlintFontRequest): FontFamily
}

// What: `val LocalSlintFontHost` holds the host's font answer for the composition.
// Why: a composition with no host still draws, using whatever family its text style inherits.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintFontHost = createContext<SlintFontHost | null>(null);
// ```
val LocalSlintFontHost = staticCompositionLocalOf<SlintFontHost?> { null }

// What: `val LocalSlintDefaultFontFamily` holds the window's default family for texts below it.
// Why: Slint's `default-font-family` on the window reaches every text that names no family of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintDefaultFontFamily = createContext('');
// ```
val LocalSlintDefaultFontFamily = staticCompositionLocalOf { "" }

// What: `val LocalSlintDefaultFontVariations` holds the window's default variation settings.
// Why: a text with an empty `font-variations` list falls back to the enclosing window's default settings.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintDefaultFontVariations = createContext<string[]>([]);
// ```
val LocalSlintDefaultFontVariations = staticCompositionLocalOf<List<String>> { emptyList() }

// What: `class SlintFontFamilyCache` keeps one family per request while its name and axes stay equal.
// Why: recomposition and a scroll must reuse the family instead of building a new one for the same values.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFontFamilyCache {
//   private families = new Map<string, FontFamily>();
//   familyFor(request) { const key = JSON.stringify(request); ... }
// }
// ```
class SlintFontFamilyCache(
    // The host whose answer each distinct request asks for once.
    private val host: SlintFontHost,
) {
    // Families made so far, keyed by the exact family name and resolved axis values.
    private val families = HashMap<SlintFontRequest, FontFamily>()

    // What: `fun familyFor(request)` returns the cached family or asks the host once.
    // Why: a repeated request must not rebuild the variable font family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // familyFor(request) { return this.families.get(request) ?? this.families.set(request, this.host.familyFor(request)).get(request); }
    // ```
    fun familyFor(request: SlintFontRequest): FontFamily =
        families.getOrPut(request) { host.familyFor(request) }

    // The text measuring tools in use, each with what it was made for, oldest first.
    private val measuringTools = ArrayList<Pair<SlintTextMetricsInputs, SlintTextMetrics>>()

    // What: `fun metricsFor(inputs, make)` returns the one measuring tool for these inputs.
    // Why: every part of a window asks for a tool. When each part had one of its own, a text was handed one after the
    // other, from the window, its page and its row, and each new one made it be measured and composed again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // metricsFor(inputs, make) { return this.tools.find((t) => isEqual(t.inputs, inputs))?.tool ?? this.keep(inputs, make()); }
    // ```
    internal fun metricsFor(
        inputs: SlintTextMetricsInputs,
        make: () -> SlintTextMetrics,
    ): SlintTextMetrics {
        for ((madeFor, tool) in measuringTools) {
            if (madeFor == inputs) return tool
        }
        // The tool for inputs nobody has asked for lately.
        val made = make()
        if (measuringTools.size == MEASURING_TOOLS_KEPT) measuringTools.removeAt(0)
        measuringTools.add(inputs to made)
        return made
    }

    private companion object {
        // Enough for what stands at one time: the window's own, one of a part with another text style, and both again
        // for the text size that was just left.
        const val MEASURING_TOOLS_KEPT: Int = 4
    }
}

// What: `val LocalSlintFontFamilyCache` shares one cache across the screen's composables.
// Why: several texts asking for the same family and axes must not each build their own copy.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintFontFamilyCache = createContext<SlintFontFamilyCache | null>(null);
// ```
val LocalSlintFontFamilyCache = staticCompositionLocalOf<SlintFontFamilyCache?> { null }

// What: `familyCaches` finds the cache of a host again. A `WeakHashMap` forgets an entry once nobody else holds its key,
// and a `WeakReference` does not keep what it points at, so a host that is gone leaves nothing behind.
// Why: a window measures its texts before the cache it publishes below itself exists, and both have to be the same one,
// or every family would be made twice.
//
// In TS you'd write (pseudocode):
// ```ts
// const familyCaches = new WeakMap<SlintFontHost, WeakRef<SlintFontFamilyCache>>();
// ```
private val familyCaches = WeakHashMap<SlintFontHost, WeakReference<SlintFontFamilyCache>>()

// What: `fun familyCacheOf(host)` returns the one cache of a host and makes it when there is none.
// Why: see `familyCaches`. `synchronized` lets one thread at a time look and add.
//
// In TS you'd write (pseudocode):
// ```ts
// function familyCacheOf(host) { const kept = familyCaches.get(host)?.deref(); if (kept) return kept; const made = new SlintFontFamilyCache(host); familyCaches.set(host, new WeakRef(made)); return made; }
// ```
private fun familyCacheOf(host: SlintFontHost): SlintFontFamilyCache = synchronized(familyCaches) {
    familyCaches[host]?.get() ?: SlintFontFamilyCache(host).also { made -> familyCaches[host] = WeakReference(made) }
}

// What: `@Composable fun rememberSlintFontFamilyCache()` returns the cache in force here, or null without a host.
// Why: drawing, measuring and the window's own provider all ask here, so they share one cache.
//
// In TS you'd write (pseudocode):
// ```ts
// function useSlintFontFamilyCache() { const host = useContext(Host); return useContext(Cache) ?? useMemo(() => host && familyCacheOf(host), [host]); }
// ```
@Composable
internal fun rememberSlintFontFamilyCache(): SlintFontFamilyCache? {
    // The host answer in force.
    val host = LocalSlintFontHost.current
    // The host's one cache, kept as long as this caller stands.
    val own = remember(host) { host?.let(::familyCacheOf) }
    return LocalSlintFontFamilyCache.current ?: own
}

// What: `fun parseSlintFontVariations(settings)` turns CSS-style variation strings into axis values.
// Why: Slint writes `["'opsz' 16", "'GRAD' 150"]`, while the host wants each axis tag and number.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseSlintFontVariations(settings: string[]): SlintFontAxis[] { ... }
// ```
fun parseSlintFontVariations(settings: List<String>): List<SlintFontAxis> {
    // One axis per well-formed setting.
    val axes = ArrayList<SlintFontAxis>()
    // Walk every written setting string.
    for (setting in settings) {
        // Position of the next token inside this setting string.
        var index = 0
        while (index < setting.length) {
            // Skip spaces and commas between settings.
            while (index < setting.length && (setting[index].isWhitespace() || setting[index] == ',')) {
                index += 1
            }
            if (index >= setting.length) break
            // Whether the axis tag is wrapped in single or double quotes.
            val quote = setting[index]
            val quoted = quote == '\'' || quote == '"'
            if (quoted) index += 1
            // Start of the four-character axis tag.
            val tagStart = index
            // Read the tag up to its closing quote or the next delimiter.
            while (
                index < setting.length &&
                !setting[index].isWhitespace() &&
                setting[index] != ',' &&
                (!quoted || setting[index] != quote)
            ) {
                index += 1
            }
            val tag = setting.substring(tagStart, index)
            if (quoted && index < setting.length && setting[index] == quote) index += 1
            // Skip spaces between the tag and its value.
            while (index < setting.length && setting[index].isWhitespace()) index += 1
            // Start of the numeric value.
            val valueStart = index
            // Read the optional sign, digits, decimal point and exponent.
            while (
                index < setting.length &&
                (setting[index].isDigit() || setting[index] in "+-.eE")
            ) {
                index += 1
            }
            val value = setting.substring(valueStart, index).toFloatOrNull()
            if (tag.length == 4 && value != null) {
                axes.add(SlintFontAxis(tag, value))
            }
            // Stop on an unreadable setting instead of looping on the same character.
            if (index == tagStart && valueStart == index) break
        }
    }
    return axes
}

// What: `@Composable fun ProvideSlintFontDefaults(family, variations, content)` publishes a window's font defaults.
// Why: a text below the window resolves its empty family or variation list against these values.
//
// In TS you'd write (pseudocode):
// ```ts
// const ProvideSlintFontDefaults = ({ family, variations, children }) => (
//   <Provider family={family} variations={variations}>{children}</Provider>
// );
// ```
@Composable
fun ProvideSlintFontDefaults(
    // The canvas's default family name; empty keeps the inherited default.
    family: String,
    // The canvas's default variation settings; empty keeps the inherited defaults.
    variations: List<String>,
    // The elements below the window that read the defaults.
    content: @Composable () -> Unit,
) {
    // The default family above this window, kept when this window names none.
    val inheritedFamily = LocalSlintDefaultFontFamily.current
    // The default variations above this window, kept when this window names none.
    val inheritedVariations = LocalSlintDefaultFontVariations.current
    // The effective family for this subtree.
    val effectiveFamily = if (family.isEmpty()) inheritedFamily else family
    // The effective variation settings for this subtree.
    val effectiveVariations = if (variations.isEmpty()) inheritedVariations else variations
    // Share one family cache for this subtree while reusing any cache from above.
    val inheritedCache = LocalSlintFontFamilyCache.current
    // The cache every text below this window shares.
    val cache = rememberSlintFontFamilyCache()
    // A nested component whose parent already published the same values needs no second provider.
    if (effectiveFamily == inheritedFamily && effectiveVariations == inheritedVariations && cache == inheritedCache) {
        content()
        return
    }
    // Count the three locals this host provides while an opening is measured.
    SlintMeasurement.recordCompositionLocals(3)
    CompositionLocalProvider(
        LocalSlintDefaultFontFamily provides effectiveFamily,
        LocalSlintDefaultFontVariations provides effectiveVariations,
        LocalSlintFontFamilyCache provides cache,
    ) {
        content()
    }
}

// What: `@Composable fun rememberSlintFontFamily(familyName, variations)` resolves one text's family.
// Why: every drawn and measured text asks the host once for its effective family and axes.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function rememberSlintFontFamily(familyName: string, variations: string[]): FontFamily | null { ... }
// ```
@Composable
fun rememberSlintFontFamily(
    // The text's own `font-family`, or empty to use the window default.
    familyName: String,
    // The text's own `font-variations`, or empty to use the window default.
    variations: List<String>,
): FontFamily? {
    // The host that answers the family request, or null when no app supplied one.
    val host = LocalSlintFontHost.current
    if (host == null) return null
    // The default family published by the enclosing window.
    val defaultFamily = LocalSlintDefaultFontFamily.current
    // The default variations published by the enclosing window.
    val defaultVariations = LocalSlintDefaultFontVariations.current
    // The effective family name of this text.
    val effectiveFamily = if (familyName.isEmpty()) defaultFamily else familyName
    // The effective variation settings of this text.
    val effectiveVariations = if (variations.isEmpty()) defaultVariations else variations
    // No request means the text keeps the style family it inherited.
    if (effectiveFamily.isEmpty() && effectiveVariations.isEmpty()) return null
    // The device density turns an optical size in text pixels into its drawn logical size.
    val density = LocalDensity.current
    // The request whose name and resolved axes identify the family.
    val request = SlintFontRequest(effectiveFamily, resolveOpsz(effectiveVariations, density))
    // The cache asked for this family.
    val cache = rememberSlintFontFamilyCache()
    // Keep the made family while the request values stay the same.
    return remember(cache, request) { cache?.familyFor(request) }
}

// What: `fun resolveOpsz(variations, density)` scales each `opsz` axis to its drawn logical size.
// Why: Slint's optical size follows the text size, which the device text scale changes.
//
// In TS you'd write (pseudocode):
// ```ts
// function resolveOpsz(variations: string[], density: Density): SlintFontAxis[] {
//   return parseSlintFontVariations(variations).map((axis) =>
//     axis.tag.toLowerCase() === 'opsz' ? { ...axis, value: density.toDp(axis.value) } : axis);
// }
// ```
private fun resolveOpsz(
    // The written variation settings, such as `"'opsz' 16"`.
    variations: List<String>,
    // The density whose text scale scales the optical size.
    density: Density,
): List<SlintFontAxis> = parseSlintFontVariations(variations).map { axis ->
    if (axis.tag.equals("opsz", ignoreCase = true)) {
        SlintFontAxis(axis.tag, with(density) { axis.value.sp.toDp().value })
    } else {
        axis
    }
}

// What: `fun resolveSlintFontFamily(name, variations, density, host, cache)` asks a host, off composition.
// Why: a layout measures a text before its composable ran, and must still use the drawn font, not the base style's.
//
// In TS you'd write (pseudocode):
// ```ts
// function resolveSlintFontFamily(familyName, variations, density, host, cache): FontFamily | null {
//   if (host === null) return null;
//   if (familyName === '' && variations.length === 0) return null;
//   return cache.familyFor({ family: familyName, axes: resolveOpsz(variations, density) });
// }
// ```
internal fun resolveSlintFontFamily(
    // The text's effective written family name, empty when it names none.
    familyName: String,
    // The text's effective written variation settings, such as `"'opsz' 16"`.
    variations: List<String>,
    // The density whose text scale scales the optical size.
    density: Density,
    // The host that answers the family request, or null when no app supplied one.
    host: SlintFontHost?,
    // The cache that keeps one family per name and axes.
    cache: SlintFontFamilyCache?,
): FontFamily? {
    if (host == null) return null
    if (familyName.isEmpty() && variations.isEmpty()) return null
    if (cache == null) return null
    val request = SlintFontRequest(familyName, resolveOpsz(variations, density))
    return cache.familyFor(request)
}
