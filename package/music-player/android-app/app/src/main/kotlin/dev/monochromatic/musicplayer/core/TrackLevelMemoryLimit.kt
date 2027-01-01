// Pure rules for the "Memory for track levels" setting (D144): the Automatic size, the chosen whole-MB size,
// clamping to the device's memory, the next power-of-two step, the typed field's parse rule and the supporting line.
// This file has no Android imports, so every rule is host-tested on the JVM.

// What:     `package dev.monochromatic.musicplayer.core` places these rules beside the other pure page helpers.
// Why:      The rules take plain numbers only, so they share the core package and need no import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal const val TRACK_LEVEL_MEMORY_MIN_MB: Int = 1` is the smallest limit a person may choose.
// Why:      D144 gives the typed field and the minus button a one-megabyte floor.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_MIN_MB = 1;
// ```
/** Smallest memory limit in whole megabytes that the setting allows. */
internal const val TRACK_LEVEL_MEMORY_MIN_MB: Int = 1

// What:     `internal const val TRACK_LEVEL_MEMORY_AUTOMATIC_MAX_MB: Int = 100` caps the Automatic size.
// Why:      D144 names the Automatic default as the smaller of one hundred megabytes and one hundred twenty-eighth of
//           the device's memory, the same bound `truepeak-core` `cache_budget.rs` uses.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_AUTOMATIC_MAX_MB = 100;
// ```
/** Largest size in whole megabytes that Automatic can choose. */
internal const val TRACK_LEVEL_MEMORY_AUTOMATIC_MAX_MB: Int = 100

// What:     `internal const val TRACK_LEVEL_MEMORY_AUTOMATIC_DIVISOR: Int = 128` is the memory fraction of Automatic.
// Why:      The device's memory divided by this number is the scaled candidate the one-hundred megabyte cap bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_AUTOMATIC_DIVISOR = 128;
// ```
/** Divisor that turns the device's memory in megabytes into the scaled Automatic candidate. */
internal const val TRACK_LEVEL_MEMORY_AUTOMATIC_DIVISOR: Int = 128

// What:     `internal const val TRACK_LEVEL_MEMORY_UNIT: String = "MB"` is the unit shown beside the number.
// Why:      The control, the supporting line and the spoken button labels all name the same unit.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_UNIT = "MB";
// ```
/** Unit text of the memory limit, shown beside the number and spoken in every label. */
internal const val TRACK_LEVEL_MEMORY_UNIT: String = "MB"

// What:     `internal const val TRACK_LEVEL_MEMORY_DIGIT_BASE: Long = 10L` is the base of the typed decimal number.
// Why:      Accumulating digits multiplies the partial value by ten for each new digit.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_DIGIT_BASE = 10;
// ```
/** Base ten of the typed whole-MB number, multiplied into the value for each digit. */
internal const val TRACK_LEVEL_MEMORY_DIGIT_BASE: Long = 10L

// What:     `internal const val TRACK_LEVEL_MEMORY_GROUP_HEADING: String = "Memory"` names the Settings group.
// Why:      D144 puts the setting in a group of its own, and its heading is the same in every form of the page.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_GROUP_HEADING = "Memory";
// ```
/** Heading of the Settings group that holds the memory limit row. */
internal const val TRACK_LEVEL_MEMORY_GROUP_HEADING: String = "Memory"

// What:     `internal const val TRACK_LEVEL_MEMORY_SETTING_TITLE: String = "Memory for track levels"` is the row title.
// Why:      The title is the row's visible label and part of the number's and buttons' spoken names.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_SETTING_TITLE = "Memory for track levels";
// ```
/** Title of the memory limit row. */
internal const val TRACK_LEVEL_MEMORY_SETTING_TITLE: String = "Memory for track levels"

// What:     `internal const val TRACK_LEVEL_MEMORY_BACK_DESCRIPTION: String = "Back to Settings"` names the Back
//           target.
// Why:      Android's detail pages say where Back leads, so TalkBack reads "Back to Settings" on the memory page.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LEVEL_MEMORY_BACK_DESCRIPTION = "Back to Settings";
// ```
/** Spoken name of the Back target of the Memory for track levels page. */
internal const val TRACK_LEVEL_MEMORY_BACK_DESCRIPTION: String = "Back to Settings"

// What:     `sealed interface TrackLevelMemoryLimit` is either Automatic or one chosen whole-MB size.
// Why:      The setting has two kinds of answer, and the applier function takes exactly that answer: Automatic, or a
//           number of megabytes, so the mode is never lost in a plain optional number.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackLevelMemoryLimit = { kind: "automatic" } | { kind: "chosen"; megabytes: number };
// ```
/** The chosen memory limit for track levels: Automatic, or a whole number of megabytes. */
sealed interface TrackLevelMemoryLimit {
    // What:     `data object Automatic` stands for the default size computed from this device's memory.
    // Why:      A missing or reset setting is this value, and the native cap is then derived from the device's memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const Automatic = { kind: "automatic" } as const;
    // ```
    /** The default limit, the smaller of one hundred megabytes and a hundred twenty-eighth of the device's memory. */
    data object Automatic : TrackLevelMemoryLimit

    // What:     `data class Chosen(val megabytes: Int)` holds a whole-MB size a person picked or typed.
    // Why:      Equality on the number lets the runtime ignore a choice that changes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type Chosen = { kind: "chosen"; megabytes: number };
    // ```
    /**
     * A whole number of megabytes the person chose.
     *
     * @param megabytes the chosen size in whole megabytes.
     */
    data class Chosen(val megabytes: Int) : TrackLevelMemoryLimit
}

// What:     `internal fun memoryRangeMaxMb(deviceMemoryMb: Int): Int` bounds the setting's range.
// Why:      D144 limits the typed number and the plus button to the device's own memory, and a device report of zero
//           still leaves the one-megabyte floor.
//
// In TS you'd write (pseudocode):
// ```ts
// const memoryRangeMaxMb = (deviceMemoryMb: number) => Math.max(1, deviceMemoryMb);
// ```
/**
 * Largest limit in whole megabytes the device allows.
 *
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun memoryRangeMaxMb(deviceMemoryMb: Int): Int =
    deviceMemoryMb.coerceAtLeast(TRACK_LEVEL_MEMORY_MIN_MB)

// What:     `internal fun automaticTrackLevelMemoryLimitMb(deviceMemoryMb: Int): Int` computes Automatic's size.
// Why:      The supporting line and the number at rest show this size, and it is the cache's default cap.
//
// In TS you'd write (pseudocode):
// ```ts
// const automatic = (deviceMemoryMb: number) =>
//   Math.min(100, Math.max(1, Math.floor(deviceMemoryMb / 128)), Math.max(1, deviceMemoryMb));
// ```
/**
 * Automatic limit in whole megabytes for a device with [deviceMemoryMb] megabytes: the smaller of one hundred and a
 * hundred twenty-eighth of the memory, held inside the allowed range.
 *
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun automaticTrackLevelMemoryLimitMb(deviceMemoryMb: Int): Int {
    // What:     `maxMb` is the largest allowed size for this device, never below one megabyte.
    // Why:      Automatic must always lie inside the range its own minus and plus buttons step through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxMb = memoryRangeMaxMb(deviceMemoryMb);
    // ```
    /** `maxMb` is the largest allowed size for this device, never below one megabyte. */
    val maxMb: Int = memoryRangeMaxMb(deviceMemoryMb)
    // What:     `scaled` is the device's memory divided by one hundred twenty-eight, rounded down.
    // Why:      The same division as `cache_budget::cap_for` starts with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scaled = maxMb / TRACK_LEVEL_MEMORY_AUTOMATIC_DIVISOR;
    // ```
    /** `scaled` is the device's memory divided by one hundred twenty-eight, rounded down. */
    val scaled: Int = maxMb / TRACK_LEVEL_MEMORY_AUTOMATIC_DIVISOR
    // What:     `capped` keeps the scaled value at or below one hundred megabytes.
    // Why:      D144 names one hundred megabytes as the largest Automatic size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capped = Math.min(TRACK_LEVEL_MEMORY_AUTOMATIC_MAX_MB, scaled);
    // ```
    /** `capped` keeps the scaled value at or below one hundred megabytes. */
    val capped: Int = minOf(TRACK_LEVEL_MEMORY_AUTOMATIC_MAX_MB, scaled)
    // What:     `inRange` keeps the answer at least the one-megabyte floor.
    // Why:      A tiny device still shows Automatic as a value the control can hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(1, capped);
    // ```
    return capped.coerceAtLeast(TRACK_LEVEL_MEMORY_MIN_MB)
}

// What:     `internal fun clampTrackLevelMemoryLimitMb(megabytes, deviceMemoryMb): Int` pulls a number into range.
// Why:      D144 makes a typed number outside the range become the nearest allowed one, and the same clamp guards the
//           stored size and the plus step.
//
// In TS you'd write (pseudocode):
// ```ts
// const clamp = (mb: number, deviceMemoryMb: number) => Math.min(Math.max(1, mb), Math.max(1, deviceMemoryMb));
// ```
/**
 * Pulls [megabytes] into the range from one megabyte to [deviceMemoryMb] megabytes.
 *
 * @param megabytes the unclamped whole-MB size.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun clampTrackLevelMemoryLimitMb(megabytes: Int, deviceMemoryMb: Int): Int =
    megabytes.coerceIn(TRACK_LEVEL_MEMORY_MIN_MB, memoryRangeMaxMb(deviceMemoryMb))

// What:     `internal fun effectiveTrackLevelMemoryLimitMb(limit, deviceMemoryMb): Int` resolves the shown number.
// Why:      The number and supporting line show a concrete size whether the setting is Automatic or chosen.
//
// In TS you'd write (pseudocode):
// ```ts
// const effective = (limit, deviceMemoryMb) => limit.kind === "automatic"
//   ? automatic(deviceMemoryMb) : clamp(limit.megabytes, deviceMemoryMb);
// ```
/**
 * Whole-MB size the limit stands for on this device: Automatic's size, or the chosen size clamped into range.
 *
 * @param limit the setting's current choice.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun effectiveTrackLevelMemoryLimitMb(limit: TrackLevelMemoryLimit, deviceMemoryMb: Int): Int = when (limit) {
    TrackLevelMemoryLimit.Automatic -> automaticTrackLevelMemoryLimitMb(deviceMemoryMb)
    is TrackLevelMemoryLimit.Chosen -> clampTrackLevelMemoryLimitMb(limit.megabytes, deviceMemoryMb)
}

// What:     `internal fun nextSmallerPowerOfTwoMb(megabytes: Int): Int?` gives the minus button's target.
// Why:      D144 moves to the next smaller power of two in MB, and one megabyte has no smaller allowed size.
//
// In TS you'd write (pseudocode):
// ```ts
// const nextSmaller = (mb: number) => { if (mb <= 1) return null; let p = 1; while (p * 2 < mb) p *= 2; return p; };
// ```
/**
 * Largest power of two strictly smaller than [megabytes], or null when there is none at or above one megabyte.
 *
 * @param megabytes the current size in whole megabytes.
 */
internal fun nextSmallerPowerOfTwoMb(megabytes: Int): Int? {
    // What:     `return null` answers "no smaller allowed size" at or below one megabyte.
    // Why:      The minus button is then disabled instead of moving to a size outside the range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (megabytes <= 1) return null;
    // ```
    if (megabytes <= TRACK_LEVEL_MEMORY_MIN_MB) {
        return null
    }
    // What:     `limit` is the largest whole number below the current size that a power of two may reach.
    // Why:      The loop stops at the largest power of two that is still strictly smaller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = megabytes - 1;
    // ```
    /** `limit` is the largest whole number below the current size that a power of two may reach. */
    val limit: Int = megabytes - 1
    // What:     `candidate` walks upward through the powers of two until doubling would pass `limit`.
    // Why:      A loop avoids floating-point rounding and integer-bit tricks a TypeScript reader would not know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let candidate = 1;
    // while (candidate <= limit / 2) candidate *= 2;
    // ```
    /** `candidate` walks upward through the powers of two until doubling would pass `limit`. */
    var candidate: Int = 1
    while (candidate <= limit / 2) {
        candidate *= 2
    }
    // What:     `return candidate` hands back the power of two the loop stopped on.
    // Why:      It is the next smaller power of two for the current size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return candidate;
    // ```
    return candidate
}

// What:     `internal fun nextLargerPowerOfTwoMb(megabytes, deviceMemoryMb): Int?` gives the plus button's target.
// Why:      D144 moves to the next larger power of two in MB, clamped to the device's memory at the range's top.
//
// In TS you'd write (pseudocode):
// ```ts
// const nextLarger = (mb, deviceMemoryMb) => {
//   const max = Math.max(1, deviceMemoryMb);
//   if (mb >= max) return null;
//   let p = 1;
//   while (p <= mb) p *= 2;
//   return Math.min(p, max);
// };
// ```
/**
 * Smallest power of two strictly larger than [megabytes], clamped to [deviceMemoryMb], or null when
 * [megabytes] is already at the largest allowed size.
 *
 * @param megabytes the current size in whole megabytes.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun nextLargerPowerOfTwoMb(megabytes: Int, deviceMemoryMb: Int): Int? {
    // What:     `maxMb` is the largest allowed size for this device.
    // Why:      The plus target is clamped to it and the button is disabled when it is already reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxMb = memoryRangeMaxMb(deviceMemoryMb);
    // ```
    /** `maxMb` is the largest allowed size for this device. */
    val maxMb: Int = memoryRangeMaxMb(deviceMemoryMb)
    // What:     `if (megabytes >= maxMb) return null` reports that no larger allowed size exists.
    // Why:      The plus button is disabled at the top of the range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (megabytes >= maxMb) return null;
    // ```
    if (megabytes >= maxMb) {
        return null
    }
    // What:     `candidate` is the growing power of two, held in a 64-bit integer.
    // Why:      `Long` (not `Int`) cannot wrap when doubling past the largest `Int` a huge device could report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let candidate = 1n;
    // ```
    /** `candidate` is the growing power of two, held in a 64-bit integer. */
    var candidate: Long = 1L
    while (candidate <= megabytes.toLong()) {
        candidate *= 2L
        // What:     `if (candidate > Int.MAX_VALUE) return maxMb` stops a doubling past the `Int` range.
        // Why:      No device can allow a size beyond `Int.MAX_VALUE`, so the clamp to `maxMb` is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (candidate > Number.MAX_SAFE_INTEGER) return maxMb;
        // ```
        if (candidate > Int.MAX_VALUE.toLong()) {
            return maxMb
        }
    }
    // What:     `return minOf(candidate, maxMb.toLong()).toInt()` clamps the power of two to the device's memory.
    // Why:      A next power of two above the device's memory becomes the largest allowed size instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(Number(candidate), maxMb);
    // ```
    return minOf(candidate, maxMb.toLong()).toInt()
}

// What:     `internal fun stepTrackLevelMemoryLimit(limit, larger, deviceMemoryMb): TrackLevelMemoryLimit?` steps.
// Why:      The minus and plus buttons share one rule, including the move from Automatic's shown size
//           into a chosen one.
//
// In TS you'd write (pseudocode):
// ```ts
// const step = (limit, larger, deviceMemoryMb) => {
//   const current = effective(limit, deviceMemoryMb);
//   const target = larger ? nextLarger(current, deviceMemoryMb) : nextSmaller(current);
//   return target === null ? null : { kind: "chosen", megabytes: target };
// };
// ```
/**
 * The choice one button press leads to, or null when that button is at the end of the range.
 *
 * @param limit the setting's current choice.
 * @param larger true for the plus button, false for the minus button.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun stepTrackLevelMemoryLimit(
    limit: TrackLevelMemoryLimit,
    larger: Boolean,
    deviceMemoryMb: Int,
): TrackLevelMemoryLimit? {
    // What:     `current` is the whole-MB number the body shows for the current choice.
    // Why:      A button press steps from the shown number, including while Automatic holds the setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const current = effective(limit, deviceMemoryMb);
    // ```
    /** `current` is the whole-MB number the body shows for the current choice. */
    val current: Int = effectiveTrackLevelMemoryLimitMb(limit = limit, deviceMemoryMb = deviceMemoryMb)
    // What:     `target` is the next power of two in the pressed direction, or null at the end of the range.
    // Why:      The null answer disables the button, and a non-null answer becomes a chosen size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = larger ? nextLarger(current, deviceMemoryMb) : nextSmaller(current);
    // ```
    /** `target` is the next power of two in the pressed direction, or null at the end of the range. */
    val target: Int? = if (larger) {
        nextLargerPowerOfTwoMb(megabytes = current, deviceMemoryMb = deviceMemoryMb)
    } else {
        nextSmallerPowerOfTwoMb(megabytes = current)
    }
    if (target == null) {
        return null
    }
    // What:     `TrackLevelMemoryLimit.Chosen(target)` wraps the target number as a chosen size.
    // Why:      Pressing a button picks that size as a chosen limit, leaving Automatic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "chosen", megabytes: target };
    // ```
    return TrackLevelMemoryLimit.Chosen(megabytes = target)
}

// What:     `internal fun isTrackLevelMemoryDigits(text: String): Boolean` accepts only ASCII digits, or empty.
// Why:      D144 lets the typed field hold digits only, and an empty field keeps the old value.
//
// In TS you'd write (pseudocode):
// ```ts
// const onlyDigits = (text: string) => /^[0-9]*$/.test(text);
// ```
/**
 * Whether [text] is empty or consists only of ASCII digits 0 to 9.
 *
 * @param text the text the typed number field holds.
 */
internal fun isTrackLevelMemoryDigits(text: String): Boolean = text.all { character -> character in '0'..'9' }

// What:     `internal fun parseTypedTrackLevelMemoryMb(text, oldValueMb, deviceMemoryMb): Int` applies a typed number.
// Why:      D144 makes an empty field keep the old value, only digits allowed, and an out-of-range number the nearest
//           allowed one, and this plain rule is the same for the field and its host test.
//
// In TS you'd write (pseudocode):
// ```ts
// const parseTyped = (text, oldValueMb, deviceMemoryMb) => {
//   if (text === "" || !/^[0-9]*$/.test(text)) return clamp(oldValueMb, deviceMemoryMb);
//   const value = BigInt(text);
//   return clamp(Number(value), deviceMemoryMb);
// };
// ```
/**
 * The whole-MB size a typed [text] applies: the clamped old size for empty or non-digit text, and a digit-only
 * number clamped into the allowed range.
 *
 * @param text the text typed into the number field.
 * @param oldValueMb the size shown before typing began, kept when the field is empty.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun parseTypedTrackLevelMemoryMb(text: String, oldValueMb: Int, deviceMemoryMb: Int): Int {
    // What:     `kept` is the old size already inside the allowed range.
    // Why:      An empty or non-digit field keeps exactly the value the control showed before editing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = clamp(oldValueMb, deviceMemoryMb);
    // ```
    /** `kept` is the old size already inside the allowed range. */
    val kept: Int = clampTrackLevelMemoryLimitMb(megabytes = oldValueMb, deviceMemoryMb = deviceMemoryMb)
    if (text.isEmpty() || !isTrackLevelMemoryDigits(text)) {
        return kept
    }
    // What:     `maxMb` is the largest allowed size for this device.
    // Why:      The digit loop stops as soon as the typed number reaches it, so a long pasted number cannot overflow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxMb = memoryRangeMaxMb(deviceMemoryMb);
    // ```
    /** `maxMb` is the largest allowed size for this device. */
    val maxMb: Int = memoryRangeMaxMb(deviceMemoryMb)
    // What:     `value` accumulates the typed digits as a 64-bit whole number.
    // Why:      `Long` (not `Int`) holds the partial value past `Int.MAX_VALUE` before the early return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0n;
    // ```
    /** `value` accumulates the typed digits as a 64-bit whole number. */
    var value: Long = 0L
    for (character in text) {
        value = value * TRACK_LEVEL_MEMORY_DIGIT_BASE + (character - '0').toLong()
        // What:     `if (value >= maxMb) return maxMb` clamps a very large typed number to the device's memory.
        // Why:      D144 makes an out-of-range typed number the nearest allowed one, which is the top of the range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value >= BigInt(maxMb)) return maxMb;
        // ```
        if (value >= maxMb.toLong()) {
            return maxMb
        }
    }
    // What:     `return clampTrackLevelMemoryLimitMb(value.toInt(), deviceMemoryMb)` clamps the parsed digits.
    // Why:      A typed zero becomes one megabyte, and every number inside the range stays as typed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return clamp(Number(value), deviceMemoryMb);
    // ```
    return clampTrackLevelMemoryLimitMb(megabytes = value.toInt(), deviceMemoryMb = deviceMemoryMb)
}

// What:     `internal fun trackLevelMemorySupportingLine(limit, deviceMemoryMb): String` words the row's second line.
// Why:      D144 gives Automatic a line naming its size on this device and a chosen size a plain up-to line.
//
// In TS you'd write (pseudocode):
// ```ts
// const supporting = (limit, deviceMemoryMb) => limit.kind === "automatic"
//   ? `Automatic, up to ${effective(limit, deviceMemoryMb)} MB on this device`
//   : `Up to ${effective(limit, deviceMemoryMb)} MB`;
// ```
/**
 * Supporting line under the row title for [limit] on a device with [deviceMemoryMb] megabytes.
 *
 * @param limit the setting's current choice.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun trackLevelMemorySupportingLine(limit: TrackLevelMemoryLimit, deviceMemoryMb: Int): String {
    // What:     `shownMb` is the whole-MB number the control shows and the line names.
    // Why:      Automatic names its computed size and a chosen size names its own clamped number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shownMb = effective(limit, deviceMemoryMb);
    // ```
    /** `shownMb` is the whole-MB number the control shows and the line names. */
    val shownMb: Int = effectiveTrackLevelMemoryLimitMb(limit = limit, deviceMemoryMb = deviceMemoryMb)
    return when (limit) {
        TrackLevelMemoryLimit.Automatic ->
            "Automatic, up to $shownMb $TRACK_LEVEL_MEMORY_UNIT on this device"
        is TrackLevelMemoryLimit.Chosen -> "Up to $shownMb $TRACK_LEVEL_MEMORY_UNIT"
    }
}

// What:     `internal fun trackLevelMemoryResetLine(limit, deviceMemoryMb): String` words the line under the reset row.
// Why:      The generated page says whether Automatic is already in use or what the reset restores, as the
//           desktop page does.
//
// In TS you'd write (pseudocode):
// ```ts
// const resetLine = (limit, deviceMemoryMb) => limit.kind === "automatic"
//   ? "Automatic is already in use"
//   : `Use the automatic limit, up to ${automatic(deviceMemoryMb)} MB on this device`;
// ```
/**
 * Line under the Reset to Automatic row for [limit]: whether Automatic holds, or the automatic size a reset restores.
 *
 * @param limit the setting's current choice.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun trackLevelMemoryResetLine(limit: TrackLevelMemoryLimit, deviceMemoryMb: Int): String {
    // What:     `automaticMb` is the size Automatic uses on this device.
    // Why:      The chosen state names the limit a reset returns to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const automaticMb = automatic(deviceMemoryMb);
    // ```
    /** `automaticMb` is the size Automatic uses on this device. */
    val automaticMb: Int = automaticTrackLevelMemoryLimitMb(deviceMemoryMb = deviceMemoryMb)
    return when (limit) {
        TrackLevelMemoryLimit.Automatic -> "Automatic is already in use"
        is TrackLevelMemoryLimit.Chosen ->
            "Use the automatic limit, up to $automaticMb $TRACK_LEVEL_MEMORY_UNIT on this device"
    }
}

// What:     `internal fun trackLevelMemoryStepMb(limit, deviceMemoryMb): Int` gives the step a screen reader announces.
// Why:      The generated stepper reports one increment that follows the powers of two its buttons lead to, as
//           desktop does.
//
// In TS you'd write (pseudocode):
// ```ts
// const stepMb = (limit, deviceMemoryMb) => {
//   const shown = effective(limit, deviceMemoryMb);
//   const next = nextLarger(shown, deviceMemoryMb);
//   if (next !== null) return next - shown;
//   const previous = nextSmaller(shown);
//   return previous !== null ? shown - previous : 1;
// };
// ```
/**
 * Step in whole megabytes a screen reader reports for one increment of [limit] on a device with [deviceMemoryMb]
 * megabytes.
 *
 * @param limit the setting's current choice.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun trackLevelMemoryStepMb(limit: TrackLevelMemoryLimit, deviceMemoryMb: Int): Int {
    // What:     `shownMb` is the whole-MB size both buttons step from.
    // Why:      The step follows the same power-of-two targets the buttons use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shownMb = effective(limit, deviceMemoryMb);
    // ```
    /** `shownMb` is the whole-MB size both buttons step from. */
    val shownMb: Int = effectiveTrackLevelMemoryLimitMb(limit = limit, deviceMemoryMb = deviceMemoryMb)
    // What:     `largerMb` is the next larger power of two, or null at the top of the range.
    // Why:      A larger target gives the announced step first, as desktop reports it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const largerMb = nextLarger(shownMb, deviceMemoryMb);
    // ```
    /** `largerMb` is the next larger power of two, or null at the top of the range. */
    val largerMb: Int? = nextLargerPowerOfTwoMb(megabytes = shownMb, deviceMemoryMb = deviceMemoryMb)
    if (largerMb != null) {
        return largerMb - shownMb
    }
    // What:     `smallerMb` is the next smaller power of two, or null at the one-megabyte floor.
    // Why:      At the top of the range the distance to the smaller target is the step, and both ends use one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const smallerMb = nextSmaller(shownMb);
    // ```
    /** `smallerMb` is the next smaller power of two, or null at the one-megabyte floor. */
    val smallerMb: Int? = nextSmallerPowerOfTwoMb(megabytes = shownMb)
    if (smallerMb != null) {
        return shownMb - smallerMb
    }
    return 1
}

// What:     `internal fun trackLevelMemoryStepDescription(larger, targetMb, deviceMemoryMb): String` names a button.
// Why:      D144 makes each button say what it does and the size it leads to, and at a range end name that boundary.
//
// In TS you'd write (pseudocode):
// ```ts
// const stepDescription = (larger, targetMb, deviceMemoryMb) => {
//   const action = larger ? "Larger" : "Smaller";
//   if (targetMb !== null) return `${action}, ${targetMb} MB`;
//   return larger
//     ? `${action}, at the largest size of ${Math.max(1, deviceMemoryMb)} MB`
//     : `${action}, at the smallest size of 1 MB`;
// };
// ```
/**
 * Spoken description of one step button: its action and the size it leads to, or the range end it cannot pass.
 *
 * @param larger true for the plus button, false for the minus button.
 * @param targetMb the size the button leads to, or null when the button is at the end of the range.
 * @param deviceMemoryMb the device's total memory in whole megabytes, as the app read it from the system.
 */
internal fun trackLevelMemoryStepDescription(
    larger: Boolean,
    targetMb: Int?,
    deviceMemoryMb: Int,
): String {
    // What:     `action` is the plain word the button does, Small or Large.
    // Why:      TalkBack reads it first in every state of the button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const action = larger ? "Larger" : "Smaller";
    // ```
    /** `action` is the plain word the button does, Small or Large. */
    val action: String = if (larger) "Larger" else "Smaller"
    if (targetMb != null) {
        return "$action, $targetMb $TRACK_LEVEL_MEMORY_UNIT"
    }
    // What:     `edgeMb` is the size at the end of the range the button cannot pass.
    // Why:      A disabled button still says where it stopped, not only that it is disabled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edgeMb = larger ? memoryRangeMaxMb(deviceMemoryMb) : 1;
    // ```
    /** `edgeMb` is the size at the end of the range the button cannot pass. */
    val edgeMb: Int = if (larger) memoryRangeMaxMb(deviceMemoryMb) else TRACK_LEVEL_MEMORY_MIN_MB
    // What:     `edgeWord` names that end of the range.
    // Why:      The sentence stays plain: "at the largest size of 256 MB".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edgeWord = larger ? "largest" : "smallest";
    // ```
    /** `edgeWord` names that end of the range. */
    val edgeWord: String = if (larger) "largest" else "smallest"
    return "$action, at the $edgeWord size of $edgeMb $TRACK_LEVEL_MEMORY_UNIT"
}

// What:     `internal fun deliverNewestMemoryLimit(openedWith, newest, send)` sends the newest limit until the cache
//           has it, and sends nothing when the cache already opened under it.
// Why:      A person can change the limit on the main thread while a worker is still creating the cache, and nothing on
//           the main thread may wait for that. Reading again after each send also covers a change during the send.
//
// In TS you'd write (pseudocode):
// ```ts
// function deliverNewestMemoryLimit(openedWith: number, newest: () => number, send: (limit: number) => void): void {
//   let delivered = openedWith;
//   let wanted = newest();
//   while (wanted !== delivered) { send(wanted); delivered = wanted; wanted = newest(); }
// }
// ```
/**
 * Gives a cache that was just created every limit chosen while it was being created, the newest one last.
 *
 * @param openedWith limit the cache opened under
 * @param newest reads the limit chosen last
 * @param send hands one limit to the cache
 */
internal fun deliverNewestMemoryLimit(
    openedWith: Int,
    newest: () -> Int,
    send: (Int) -> Unit,
) {
    /** Limit the cache was given last. */
    var delivered: Int = openedWith
    /** Limit chosen last. */
    var wanted: Int = newest()
    while (wanted != delivered) {
        send(wanted)
        delivered = wanted
        wanted = newest()
    }
}
