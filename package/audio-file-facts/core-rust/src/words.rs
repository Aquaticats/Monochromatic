//! What:
//!     Display text shared by the native metadata readers and both music player apps.
//!     It turns numbers and dates into the words File details shows,
//!     and cleans tag text before a dialog displays it.
//! Why:
//!     Both apps show the same rows.
//!     Building the words in one place keeps the desktop dialog and the Android dialog byte-for-byte equal.
//!     The reader also never decodes sound,
//!     so anything that needs a measurement arrives already worded from the app.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function humanSize(bytes: bigint): string { /* ... */ }
//! export function formatTime(secs: number): string { /* ... */ }
//! ```

/// What:
///     `RawValue` is one tag value before display formatting.
///     Its variants cover the value shapes the tag readers meet:
///     a binary blob stored only as its length,
///     a yes-or-no boolean,
///     a present flag with no value,
///     a floating point number,
///     a signed integer,
///     an unsigned integer,
///     one owned text string,
///     or a list of owned text strings.
///     The text string and string list variants are separate,
///     because a list joins its items with a semicolon and a space,
///     while one string shows as it stands.
/// Why:
///     A reader can hand over a typed value without pre-formatting it,
///     so the same formatting rule applies to Flac,
///     MP3 and Matroska tags.
///     `RawValue` owns its strings because tag byte buffers are dropped right after parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawValue =
///   | { kind: 'binary'; length: number }
///   | { kind: 'boolean'; value: boolean }
///   | { kind: 'flag' }
///   | { kind: 'float'; value: number }
///   | { kind: 'signedInt'; value: bigint }
///   | { kind: 'unsignedInt'; value: bigint }
///   | { kind: 'string'; value: string }
///   | { kind: 'stringList'; value: string[] };
/// ```
pub(crate) enum RawValue {
    /// What:
    ///     `Binary(usize)` carries only the byte length of binary data.
    ///     `usize` is the machine's unsigned memory-sized integer.
    ///     Its siblings `u32` and `u64` are fixed-width,
    ///     and `usize` matches the slice length the reader measured.
    /// Why:
    ///     Displaying a picture or encrypted block needs only "N bytes".
    ///     Keeping the bytes themselves would retain large data that no dialog shows.
    Binary(
        /// The byte length of the binary data.
        usize,
    ),
    /// What:
    ///     `Boolean(bool)` is a true or false value.
    /// Why:
    ///     Some tags spell a value as a number or word that means yes or no,
    ///     and the display writes it as Yes or No.
    Boolean(
        /// The true or false value.
        bool,
    ),
    /// What:
    ///     `Flag` is a tag that is present without a value,
    ///     such as a marker frame.
    /// Why:
    ///     `Option<bool>` from the tag table carries both "present with no value" and "absent",
    ///     and this variant represents the present case that displays as Yes.
    Flag,
    /// What:
    ///     `Float(f64)` is a floating point tag value.
    ///     `f64` is a 64-bit floating point number;
    ///     its siblings `f32` and `u32` are less precise or cannot hold the fraction a tag stores.
    /// Why:
    ///     A tag can store a decimal such as a replay gain in decibels,
    ///     and the display needs the number as text.
    Float(
        /// The floating point number in the tag.
        f64,
    ),
    /// What:
    ///     `SignedInt(i64)` is a whole number that may be negative.
    ///     `i64` is a signed 64-bit integer;
    ///     its siblings `i32` and `u64` are narrower or cannot hold a negative value.
    /// Why:
    ///     Tags such as gain values can be negative,
    ///     and `i64` holds the widest signed value the readers parse.
    SignedInt(
        /// The signed whole number in the tag.
        i64,
    ),
    /// What:
    ///     `UnsignedInt(u64)` is a non-negative whole number.
    /// Why:
    ///     Counters and sizes are never negative,
    ///     and `u64` holds a large value without the signed range's limit.
    UnsignedInt(
        /// The unsigned whole number in the tag.
        u64,
    ),
    /// What:
    ///     `String(String)` is one owned UTF-8 text value.
    ///     `String` is a growable heap buffer;
    ///     its sibling `&str` is a borrowed view that cannot outlive the tag parser's buffer.
    /// Why:
    ///     Most tag values are text,
    ///     and the record must keep the text after the parser drops its byte slice.
    String(
        /// The owned tag text.
        String,
    ),
    /// What:
    ///     `StringList(Vec<String>)` is a list of owned text values.
    ///     `Vec<T>` is a growable heap list;
    ///     its siblings `&[String]` and `[String; N]` borrow or fix the length.
    /// Why:
    ///     A tag such as a lyrics entry or an artist list can hold several strings,
    ///     and the list is joined for display after empty items are removed.
    StringList(
        /// The owned list of tag texts.
        Vec<String>,
    ),
}

/// What:
///     The `impl From<&[u8]> for RawValue` block converts borrowed raw bytes into the binary value variant.
///     `From` is the standard Rust conversion trait,
///     and `&[u8]` is a borrowed slice of bytes.
///     Its siblings are `Vec<u8>` and `[u8; N]`.
/// Why:
///     Unknown tag frames arrive as a byte slice,
///     and `RawValue::from(data)` records only its length without copying megabytes of artwork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueFromBytes(value: Uint8Array): RawValue {
///   return { kind: 'binary', length: value.length };
/// }
/// ```
impl From<&[u8]> for RawValue {
    /// What:
    ///     `from` turns a borrowed byte slice into `RawValue::Binary` holding its length.
    /// Why:
    ///     This is the conversion the unknown-frame path calls without naming the variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { kind: 'binary', length: value.length };
    /// ```
    fn from(value: &[u8]) -> Self {
        // `Self` means RawValue here; `Self::Binary` wraps the byte length measured by `value.len()`.
        return Self::Binary(value.len());
    }
}

/// What:
///     The `impl From<&str> for RawValue` block converts borrowed text into an owned string value.
///     `&str` is a borrowed UTF-8 view;
///     its sibling `String` owns the text on the heap.
/// Why:
///     Tag parsers often read a borrowed string slice,
///     and this convenience conversion copies it into the owned value variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueFromText(value: string): RawValue {
///   return { kind: 'string', value };
/// }
/// ```
impl From<&str> for RawValue {
    /// What:
    ///     `from` copies borrowed text into `RawValue::String`.
    ///     `.to_owned()` on a `&str` allocates a fresh owned `String` with the same bytes.
    /// Why:
    ///     The record must outlive the tag buffer the borrowed slice points into.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { kind: 'string', value };
    /// ```
    fn from(value: &str) -> Self {
        // `.to_owned()` copies the borrowed slice into an owned String.
        return Self::String(value.to_owned());
    }
}

/// What:
///     The `impl From<Vec<String>> for RawValue` block wraps an owned string list as a `RawValue`.
/// Why:
///     Some tag parsers already collect several texts into a vector,
///     and this conversion keeps the list as one string-list value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueFromList(value: string[]): RawValue {
///   return { kind: 'stringList', value };
/// }
/// ```
impl From<Vec<String>> for RawValue {
    /// What:
    ///     `from` moves an owned `Vec<String>` into `RawValue::StringList`.
    /// Why:
    ///     Moving avoids copying every item of a multi-value tag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { kind: 'stringList', value };
    /// ```
    fn from(value: Vec<String>) -> Self {
        // Move the vector whole into the string-list variant.
        return Self::StringList(value);
    }
}

/// What:
///     The `impl From<f64> for RawValue` block wraps a floating point number as a `RawValue`.
/// Why:
///     A reader that parses a decimal or gain value hands over the number and lets the display format it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueFromFloat(value: number): RawValue {
///   return { kind: 'float', value };
/// }
/// ```
impl From<f64> for RawValue {
    /// What:
    ///     `from` moves an `f64` into `RawValue::Float`.
    /// Why:
    ///     This is the conversion a tag reader calls after parsing a decimal field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { kind: 'float', value };
    /// ```
    fn from(value: f64) -> Self {
        // Wrap the floating point number as the float variant.
        return Self::Float(value);
    }
}

/// What:
///     The `impl From<i64> for RawValue` block wraps a signed integer as a `RawValue`.
/// Why:
///     A reader that parsed a signed count or offset hands over the number without formatting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueFromSigned(value: bigint): RawValue {
///   return { kind: 'signedInt', value };
/// }
/// ```
impl From<i64> for RawValue {
    /// What:
    ///     `from` moves an `i64` into `RawValue::SignedInt`.
    /// Why:
    ///     This is the conversion for signed numeric tag fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { kind: 'signedInt', value };
    /// ```
    fn from(value: i64) -> Self {
        // Wrap the signed number as the signed-integer variant.
        return Self::SignedInt(value);
    }
}

/// What:
///     The `impl From<u64> for RawValue` block wraps an unsigned integer as a `RawValue`.
/// Why:
///     Counters and frame counts are non-negative and arrive as `u64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueFromUnsigned(value: bigint): RawValue {
///   return { kind: 'unsignedInt', value };
/// }
/// ```
impl From<u64> for RawValue {
    /// What:
    ///     `from` moves a `u64` into `RawValue::UnsignedInt`.
    /// Why:
    ///     This is the conversion for counters and unsigned numeric fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { kind: 'unsignedInt', value };
    /// ```
    fn from(value: u64) -> Self {
        // Wrap the unsigned number as the unsigned-integer variant.
        return Self::UnsignedInt(value);
    }
}

/// What:
///     The `impl From<Option<bool>> for RawValue` block maps the tag table's optional boolean to a value.
///     `Option<bool>` is a boolean that may be absent;
///     `Some(true)` or `Some(false)` is a stated value while `None` is absence.
/// Why:
///     A tag table entry can mark a value as present without a value by storing `None`,
///     and the display shows that case as Yes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueFromOptionalBoolean(value: boolean | undefined): RawValue {
///   return value === undefined ? { kind: 'flag' } : { kind: 'boolean', value };
/// }
/// ```
impl From<Option<bool>> for RawValue {
    /// What:
    ///     `from` turns `Some(flag)` into `Boolean(flag)` and `None` into `Flag`.
    ///     `.map_or(default, f)` returns the default when the option is `None`;
    ///     otherwise it applies `f` to the inner value.
    /// Why:
    ///     The tag table and the display disagree on what stored absence means,
    ///     and this conversion is the one place that maps it to a displayed Yes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value === undefined ? { kind: 'flag' } : { kind: 'boolean', value };
    /// ```
    fn from(value: Option<bool>) -> Self {
        // `.map_or` substitutes Flag for None and otherwise calls Self::Boolean on the inner bool.
        return value.map_or(Self::Flag, Self::Boolean);
    }
}

/// What:
///     `KIB: f64` is the number of bytes in one kibibyte,
///     the step between the app's size words.
///     `f64` is a 64-bit floating point number;
///     its siblings `u32` and `u64` are integers,
///     while the size formatter divides and keeps one decimal digit.
/// Why:
///     The apps print sizes in KB,
///     MB and GB by dividing by 1024,
///     1024 squared and 1024 cubed,
///     so the divisor must be fractional for the decimal output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KIB = 1024;
/// ```
const KIB: f64 = 1024.0;
/// What:
///     `BITS_PER_KILOBIT: f64` is the number of bits in one kilobit,
///     the divisor that writes a bit rate in kbps.
///     `f64` matches the division that keeps the fractional rate before rounding;
///     its siblings `u32` and `u64` would truncate the quotient.
/// Why:
///     Both bit rate formatters divide a bits-per-second quantity by 1000 to show kbps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS_PER_KILOBIT = 1000;
/// ```
const BITS_PER_KILOBIT: f64 = 1000.0;
/// What:
///     `BITS_PER_BYTE: f64` is the number of bits in one byte.
///     `f64` matches the multiplication with a byte count that is already floating point;
///     its siblings `u32` and `u64` would need a separate cast at each use.
/// Why:
///     A file size is stored in bytes,
///     and the average bit rate is computed in bits per second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BITS_PER_BYTE = 8;
/// ```
const BITS_PER_BYTE: f64 = 8.0;

/// What:
///     `human_size` writes a byte count with one decimal in KB,
///     MB or GB,
///     matching the words both apps already show.
///     `bytes: u64` is the unsigned 64-bit byte count;
///     its siblings `u32` and `usize` can be too narrow for a large file.
///     The returned `String` is owned display text,
///     the type already explained above.
/// Why:
///     The File size row shows a short human word rather than a raw byte count.
///     The units divide by 1024 even though the labels say KB,
///     MB and GB,
///     which is how the apps worded sizes before this shared reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function humanSize(bytes: bigint): string {
///   const value = Number(bytes);
///   if (value >= 1024 ** 3) return `${(value / 1024 ** 3).toFixed(1)} GB`;
///   if (value >= 1024 ** 2) return `${(value / 1024 ** 2).toFixed(1)} MB`;
///   return `${(value / 1024).toFixed(1)} KB`;
/// }
/// ```
pub(crate) fn human_size(bytes: u64) -> String {
    // Widen the integer byte count to f64 so the divisions below can keep a decimal digit.
    let value = bytes as f64;
    // Check the largest unit first; 1024 cubed bytes is one gibibyte in the app's wording.
    if value >= KIB * KIB * KIB {
        return format!("{:.1} GB", value / (KIB * KIB * KIB));
    }
    // The next step is one mebibyte, again labelled MB as the apps already do.
    if value >= KIB * KIB {
        return format!("{:.1} MB", value / (KIB * KIB));
    }
    // Everything smaller is shown in KB with one decimal.
    return format!("{:.1} KB", value / KIB);
}

/// What:
///     `format_time` writes a number of seconds as minutes and two-digit seconds,
///     such as `3:07`,
///     matching the desktop app's existing `format_time`.
///     `secs: f64` is the duration in seconds;
///     its siblings `f32` and `u64` are less precise or cannot hold a fraction.
/// Why:
///     The Duration row shows a short clock word,
///     and a negative or missing duration becomes `0:00` instead of a negative time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatTime(secs: number): string {
///   const whole = secs > 0 ? Math.trunc(secs) : 0;
///   return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
/// }
/// ```
pub(crate) fn format_time(secs: f64) -> String {
    // A non-positive or NaN duration becomes zero whole seconds.
    let whole = if secs > 0.0 { secs as u64 } else { 0 };
    // Divide by 60 for minutes and print the remainder padded to two digits.
    return format!("{}:{:02}", whole / 60, whole % 60);
}

/// What:
///     `average_bit_rate` writes the average bit rate in kbps from a byte count and a duration in seconds.
///     `bytes` is a `u64` byte count and `seconds` is an `f64` duration,
///     the same types explained on `human_size` and `format_time`.
///     It returns `Option<String>`:
///     `Some` carries the formatted rate and `None` means no rate can be given,
///     because the duration is zero,
///     negative,
///     infinite or NaN.
/// Why:
///     When a container header has no explicit bit rate,
///     the ordering step divides the file's bytes by its duration.
///     An unknown or zero duration yields no rate rather than an infinity,
///     and the Sound group then shows Unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function averageBitRate(bytes: bigint, seconds: number): string | undefined {
///   if (!Number.isFinite(seconds) || seconds <= 0) return undefined;
///   const rate = Math.round((Number(bytes) * 8) / seconds / 1000);
///   if (!Number.isFinite(rate) || rate < 0) return undefined;
///   return numberWithUnit(BigInt(rate), ' kbps');
/// }
/// ```
pub(crate) fn average_bit_rate(
    bytes: u64,
    seconds: f64,
) -> Option<String> {
    // A zero, negative or non-finite duration cannot divide a file's bits into a rate.
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    // Convert the byte count to bits and divide by seconds and by 1000 bits per kilobit.
    let bits = bytes as f64 * BITS_PER_BYTE;
    // Round to the nearest whole kbps as both apps display it.
    let rate = (bits / seconds / BITS_PER_KILOBIT).round();
    // A tiny positive duration can overflow the quotient to infinity, and a guaranteed non-negative value is printed as a count.
    if !rate.is_finite() || rate < 0.0 {
        return None;
    }
    // Cast the rounded rate to u64 after the finiteness check and append the unit word.
    return Some(number_with_unit(rate as u64, " kbps"));
}

/// What:
///     `bit_rate_bits_text` writes a bit rate already stored in bits per second as kbps text.
///     `bits_per_second: u64` is the unsigned rate from a container field;
///     its siblings `u32` and `usize` are narrower or platform-sized.
/// Why:
///     Some containers store an explicit bit rate in bits per second,
///     and the Sound group shows it with the same rounded kbps wording as the average rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bitRateBitsText(bitsPerSecond: bigint): string | undefined {
///   const rate = Math.round(Number(bitsPerSecond) / 1000);
///   if (!Number.isFinite(rate) || rate < 0) return undefined;
///   return numberWithUnit(BigInt(rate), ' kbps');
/// }
/// ```
pub(crate) fn bit_rate_bits_text(bits_per_second: u64) -> Option<String> {
    // A u64 always casts to a finite non-negative f64 here, so the guard is defensive for the shared shape.
    let rate = (bits_per_second as f64 / BITS_PER_KILOBIT).round();
    // The same finiteness and sign check as the average rate keeps the unit writer's argument safe.
    if !rate.is_finite() || rate < 0.0 {
        return None;
    }
    // Cast the rounded value to u64 and append the kbps unit.
    return Some(number_with_unit(rate as u64, " kbps"));
}

/// What:
///     `number_with_unit` writes a whole number with a comma every three digits and appends a unit word.
///     `value: u64` is the number to group.
///     `unit: &str` is borrowed appended text;
///     its sibling `String` would allocate a second buffer for text the caller already owns.
///     The returned `String` is owned because the grouped digits are assembled freshly.
/// Why:
///     Sample rates and bit rates read more easily as `48,000 Hz` than as `48000 Hz`,
///     and one formatter keeps the comma grouping consistent across all rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberWithUnit(value: bigint, unit: string): string {
///   return BigInt(value).toLocaleString('en-US') + unit;
/// }
/// ```
fn number_with_unit(
    value: u64,
    unit: &str,
) -> String {
    // `to_string` allocates the decimal digit string; digits are ASCII, so byte indexing below is safe.
    let digits = value.to_string();
    // Reserve room for the digits, one comma per group and the unit word; `len()` on String is a byte count.
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + unit.len());
    // `%` gives the first group's width so the digits group from the right.
    let first = digits.len() % 3;
    // A non-empty first group is copied before the loop starts adding commas.
    if first > 0 {
        out.push_str(&digits[..first]);
    }
    // Walk the remaining digits in groups of three; `&` borrows the byte range read-only.
    let mut index = first;
    while index < digits.len() {
        // Put a comma before every group after the first one that was written.
        if !out.is_empty() {
            out.push(',');
        }
        // Copy the next three ASCII digits; the slice indexes are byte positions.
        out.push_str(&digits[index..index + 3]);
        index += 3;
    }
    // Append the caller's unit text and return the finished owned string.
    out.push_str(unit);
    return out;
}

/// What:
///     `frequency_text` writes a sample rate in hertz with comma grouping.
///     `rate: u32` is the sample rate from a container field;
///     its siblings `u64` and `usize` are wider or platform-sized,
///     and sample rates in sound headers are 32-bit.
/// Why:
///     The Sample rate row shows `48,000 Hz` through the shared number formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frequencyText(rate: number): string {
///   return numberWithUnit(BigInt(rate), ' Hz');
/// }
/// ```
pub(crate) fn frequency_text(rate: u32) -> String {
    // Widen u32 to u64 so it can use the common number writer.
    return number_with_unit(u64::from(rate), " Hz");
}

/// What:
///     `bit_depth_text` writes a codec name with its bit depth and optional float word,
///     such as `FLAC, 24-bit` or `FLAC, 32-bit float`.
///     `name: &str` is borrowed codec text;
///     its sibling `String` would copy a name the caller already holds.
/// `bits: u32` is the bit depth;
///     its siblings `u64` and `usize` are wider or platform-sized.
/// `is_float: bool` says whether the PCM samples are floating point.
/// Why:
///     The Format row combines codec and bit depth in one phrase,
///     and the float flag must be visible so 32-bit integer and 32-bit float PCM do not look alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bitDepthText(name: string, bits: number, isFloat: boolean): string {
///   return isFloat ? `${name}, ${bits}-bit float` : `${name}, ${bits}-bit`;
/// }
/// ```
pub(crate) fn bit_depth_text(
    name: &str,
    bits: u32,
    is_float: bool,
) -> String {
    // Float PCM adds the word float after the bit count.
    if is_float {
        return format!("{name}, {bits}-bit float");
    }
    // Integer PCM shows only the bit count.
    return format!("{name}, {bits}-bit");
}

/// What:
///     `channels_text` writes a channel count with a word for the common single and stereo cases.
///     `channels: usize` is the channel count;
///     its siblings `u32` and `u64` are fixed-width,
///     and `usize` matches the reader's slice and loop counts.
/// Why:
///     Listeners recognize "1 (mono)" and "2 (stereo)" faster than bare numbers,
///     while larger layouts show their count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function channelsText(channels: number): string {
///   if (channels === 1) return '1 (mono)';
///   if (channels === 2) return '2 (stereo)';
///   return String(channels);
/// }
/// ```
pub(crate) fn channels_text(channels: usize) -> String {
    // `match` selects the first arm whose pattern equals the number.
    return match channels {
        // One channel is named mono.
        1 => "1 (mono)".to_string(),
        // Two channels are named stereo.
        2 => "2 (stereo)".to_string(),
        // Any other count prints as its decimal digits.
        other => other.to_string(),
    };
}

/// What:
///     `single_line` collapses line breaks into spaces for a row that does not stand below its label.
///     `text: &str` is borrowed tag text;
///     its sibling `String` owns a copy.
/// Why:
///     A comment shown beside its label must stay on one line,
///     while the same text in a full-width row keeps its line breaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleLine(text: string): string {
///   return hasControlCharacter(text) ? cleanText(text).replaceAll('\n', ' ') : text;
/// }
/// ```
pub(crate) fn single_line(text: &str) -> String {
    // Only text with control characters can hold a line break that needs collapsing.
    if text.chars().any(char::is_control) {
        // Clean other controls first and then turn every remaining newline into a space.
        return clean_text(text).replace('\n', " ");
    }
    // Control-free text is copied unchanged as owned display text.
    return text.to_owned();
}

/// What:
///     `clean_text` keeps line breaks and drops every other control character from text shown in a dialog.
///     It also turns a carriage return and a carriage-return/newline pair into one newline.
///     `text: &str` is borrowed tag text and the returned `String` is an owned cleaned copy.
/// Why:
///     Tags can hide terminal escapes or other control bytes in plain text,
///     and the dialog must show the words without those bytes.
///     Normalizing the two common line-ending forms keeps a comment's lines intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanText(text: string): string {
///   if (!/[\u0000-\u001f\u007f-\u009f]/.test(text)) return text;
///   return text.replace(/\r\n?/g, '\n').replace(/[\u0000-\u0009\u000b-\u001f\u007f-\u009f]/g, '');
/// }
/// ```
pub(crate) fn clean_text(text: &str) -> String {
    // Text with no control character needs no scan of the cleaned copy.
    if !text.chars().any(char::is_control) {
        return text.to_owned();
    }
    // Build a fresh buffer; capacity bytes are only a hint and the text stays valid UTF-8.
    let mut cleaned = String::with_capacity(text.len());
    // `peekable` lets the carriage-return case look at the next character without consuming it twice.
    let mut chars = text.chars().peekable();
    // `while let Some` loops while the iterator yields a character.
    while let Some(ch) = chars.next() {
        // A carriage return becomes one newline and swallows a following line feed.
        if ch == '\r' {
            // `peek` returns `Option<&char>`; `Some(&'\n')` matches a following newline.
            if chars.peek() == Some(&'\n') {
                // Consume that newline so the pair produces one break.
                chars.next();
            }
            // Push the normalized line break and continue with the next character.
            cleaned.push('\n');
            continue;
        }
        // A line feed or any non-control character is kept; other control characters are dropped.
        if ch == '\n' || !ch.is_control() {
            cleaned.push(ch);
        }
    }
    // The caller needs owned text after the tag parser drops its byte buffer.
    return cleaned;
}

/// What:
///     `raw_value_text` turns a `RawValue` into display text.
///     Binary data says only how many bytes it holds,
///     a boolean or present flag says Yes or No,
///     numbers print in decimal,
///     and text is cleaned for display.
///     `value: &RawValue` borrows the value read-only;
///     the returned `String` is owned display text.
/// Why:
///     Readers hand over typed values and one rule turns every kind into the words the dialog shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawValueText(value: RawValue): string {
///   switch (value.kind) { /* format each variant */ }
/// }
/// ```
pub(crate) fn raw_value_text(value: &RawValue) -> String {
    // `match` selects the variant and each arm receives the payload by reference.
    return match value {
        // Binary data is summarized by its byte count.
        RawValue::Binary(length) => format!("{length} bytes"),
        // A boolean shows Yes or No; `*flag` copies the bool out of the borrowed payload.
        RawValue::Boolean(flag) => yes_or_no(*flag),
        // A present flag with no value shows Yes.
        RawValue::Flag => "Yes".to_string(),
        // A float prints in Rust's shortest decimal form and is cleaned like any display text.
        RawValue::Float(number) => clean_text(&format!("{number}")),
        // Signed and unsigned integers print in plain decimal.
        RawValue::SignedInt(number) => number.to_string(),
        RawValue::UnsignedInt(number) => number.to_string(),
        // One text value is cleaned of control characters.
        RawValue::String(text) => clean_text(text),
        // A list keeps non-empty cleaned items joined by a semicolon and a space.
        RawValue::StringList(list) => {
            // `Vec<String>` is the growable list type explained on RawValue.
            let mut parts: Vec<String> = Vec::new();
            // `iter()` borrows each item in order.
            for item in list.iter() {
                // Clean one item and skip it when it becomes empty.
                let text = clean_text(item);
                if !text.is_empty() {
                    parts.push(text);
                }
            }
            // `join` inserts the separator between items and returns one owned string.
            parts.join("; ")
        }
    };
}

/// What:
///     `yes_or_no` writes a boolean as the word Yes or No.
///     `value: bool` is the flag to word.
/// Why:
///     The tag table stores a marker as an optional boolean,
///     and both apps show the present cases as words rather than true or false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function yesOrNo(value: boolean): string {
///   return value ? 'Yes' : 'No';
/// }
/// ```
fn yes_or_no(value: bool) -> String {
    // True displays as Yes.
    if value {
        return "Yes".to_string();
    }
    // False displays as No.
    return "No".to_string();
}

/// What:
///     `format_name_for` names a container and codec,
///     treating a WebM file ending as WebM even when its container signature says Matroska.
///     `container_short: &str` is the reader's short container word,
///     `codec_name: Option<&str>` is an optional borrowed codec name,
///     and `extension: Option<&str>` is an optional borrowed file ending.
///     `Option` is the optional-value type explained above.
/// Why:
///     WebM and Matroska share the same on-disk container,
///     and listeners know a `.webm` file as WebM.
///     The file ending is the only place that distinction survives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatNameFor(containerShort: string, codecName?: string, extension?: string): string {
///   if (extension?.toLowerCase() === 'webm' && (containerShort === 'matroska' || containerShort === 'mkv')) {
///     return formatDisplayName('webm', codecName);
///   }
///   return formatDisplayName(containerShort, codecName);
/// }
/// ```
pub(crate) fn format_name_for(
    container_short: &str,
    codec_name: Option<&str>,
    extension: Option<&str>,
) -> String {
    // `matches!` checks the option against Some(pattern) without a full match arm.
    let is_webm = match extension {
        // Compare the ending without case so `.WEBM` counts as WebM.
        Some(ending) => ending.eq_ignore_ascii_case("webm"),
        // No ending means the file is not known to be WebM.
        None => false,
    };
    // Both the Matroska short names become WebM when the file has the WebM ending.
    if is_webm && matches!(container_short, "matroska" | "mkv") {
        return format_display_name("webm", codec_name);
    }
    // Otherwise the container's own short word decides the display name.
    return format_display_name(container_short, codec_name);
}

/// What:
///     `format_display_name` builds the Format row's name from a short container word and optional codec name.
///     `container_short: &str` is the reader's word for the container,
///     and `codec_name: Option<&str>` is the codec when the header names one.
/// Why:
///     The Format row reads "MP3" for an MP3 file,
///     "WAV" for PCM in WAVE,
///     "Opus" for Opus in Ogg,
///     and "AAC in MP4" when the codec and container differ in a way a listener cares about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatDisplayName(containerShort: string, codecName?: string): string { /* ... */ }
/// ```
pub(crate) fn format_display_name(
    container_short: &str,
    codec_name: Option<&str>,
) -> String {
    // Turn the short container word into its display spelling once.
    let container = container_name(container_short);
    // Treat an empty codec name as absent so the display does not show " in ".
    let codec = match codec_name {
        // Keep a non-empty borrowed codec name.
        Some(name) if !name.is_empty() => Some(name),
        // Empty or missing codec names are absent.
        _ => None,
    };
    // `match` chooses the display form; guards test the extracted codec name.
    return match codec {
        // A codec that is the container's own name needs no repetition.
        Some(name) if name.eq_ignore_ascii_case(&container) => container,
        // Containers whose codec is always theirs show only the container word.
        Some(_)
            if matches!(
                container_short,
                "wave" | "wav" | "aiff" | "flac" | "mp1" | "mp2" | "mp3"
            ) =>
        {
            container
        }
        // Opus and Vorbis in Ogg show the codec name alone.
        Some(name) if container_short == "ogg" && matches!(name, "Opus" | "Vorbis") => {
            name.to_string()
        }
        // Any other codec is named with its container.
        Some(name) => format!("{name} in {container}"),
        // No codec means only the container name shows.
        None => container,
    };
}

/// What:
///     `container_name` names a container alone from its short word.
///     `container_short: &str` is the reader's short word.
/// Why:
///     Format names need the display spelling for each container,
///     and an unknown short word still displays in uppercase rather than empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerName(containerShort: string): string {
///   return { ogg: 'Ogg', isomp4: 'MP4', /* ... */ }[containerShort] ?? containerShort.toUpperCase();
/// }
/// ```
fn container_name(container_short: &str) -> String {
    // `match` maps each known short word to its display spelling, and the last arm uppercases an unknown word.
    return match container_short {
        "ogg" => "Ogg".to_string(),
        "isomp4" | "mp4" => "MP4".to_string(),
        "matroska" | "mkv" => "Matroska".to_string(),
        "webm" => "WebM".to_string(),
        "wave" | "wav" => "WAV".to_string(),
        "aiff" => "AIFF".to_string(),
        "flac" => "FLAC".to_string(),
        "mp1" => "MP1".to_string(),
        "mp2" => "MP2".to_string(),
        "mp3" => "MP3".to_string(),
        "caf" => "CAF".to_string(),
        "aac" => "AAC".to_string(),
        "ape" => "APE".to_string(),
        // An unknown word is shown in uppercase instead of an empty value.
        other => other.to_ascii_uppercase(),
    };
}
