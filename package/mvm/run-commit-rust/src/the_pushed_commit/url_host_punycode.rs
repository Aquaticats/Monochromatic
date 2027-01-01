//! One domain name written the way the URL standard writes a host:
//! lowercased labels,
//! non-ASCII labels in punycode behind `xn--`.
//!
//! This file replaces the host conversion that
//! `package/mvm/cli/src/backend/run-commit/commit-remote.ts` gets from
//! JavaScript's `new URL`.

/// The value of one lowercase or uppercase hex digit.
/// What:
///     `fn hex_value_of(byte: u8) -> Option<u8>` answers 0 to 15 for a hex digit
///     and nothing for any other byte.
///     Its sibling is a full byte parse,
///     which would accept a digit outside a percent escape.
/// Why:
///     A percent escape holds exactly two hex digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexValueOf(byte: number): number | undefined { ... }
/// ```
pub(super) fn hex_value_of(byte: u8) -> Option<u8> {
    // What: `match` reads the digit by its character range.
    // Why:  the three ranges give the value directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (byte >= 48 && byte <= 57) return byte - 48; ...
    // ```
    return match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    };
}

/// Encode one punycode digit.
/// What:
///     `fn punycode_digit(digit: u32) -> char` maps 0 to 25 to `a` to `z`
///     and 26 to 35 to `0` to `9`.
///     Its sibling is the RFC 3492 decoder's digit reader,
///     which this folder does not need.
/// Why:
///     A non-ASCII host label is written in punycode behind `xn--`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function punycodeDigit(digit: number): string { ... }
/// ```
fn punycode_digit(digit: u32) -> char {
    // What: `digit < 26` chooses a letter.
    // Why:  punycode writes its first 26 digits as lowercase letters.
    if digit < 26 {
        // What: `(b'a' + digit as u8) as char` turns the sum into a character.
        // Why:  the digit names the letter's place in the alphabet.
        return (b'a' + digit as u8) as char;
    }
    // What: `digit - 26` chooses the number's place.
    // Why:  the remaining ten digits are written as decimal digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String.fromCharCode(48 + digit - 26);
    // ```
    return (b'0' + (digit - 26) as u8) as char;
}

/// One punycode bias from the count of code points already coded.
/// What:
///     `fn punycode_adapt(delta: u64, points: u64, first: bool) -> u64`
///     scales the delta and answers the next bias,
/// as RFC 3492 sets it.
///     Its sibling is the starting bias,
///     which is the value before any delta is adapted.
/// Why:
///     The punycode digit lengths depend on the bias,
///     so the host label matches what the URL standard writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function punycodeAdapt(delta: number, points: number, first: boolean): number { ... }
/// ```
fn punycode_adapt(
    mut delta: u64,
    points: u64,
    first: bool,
) -> u64 {
    // What: `if first { 700 } else { 2 }` is RFC 3492's damping divisor.
    // Why:  the first delta is damped more than later ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // delta = Math.floor(delta / (first ? 700 : 2));
    // ```
    delta = delta / if first { 700 } else { 2 };
    // What: `points + 1` is the divisor of the delta's share.
    // Why:  a longer label has more points to spread the delta over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // delta += Math.floor(delta / points);
    // ```
    delta += delta / points;
    // What: `0` is the bias built so far.
    // Why:  each turn adds the base while the delta stays large.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let k = 0;
    // ```
    let mut bias: u64 = 0;
    // What: `455` is `(36 - 1) * 26 / 2`, RFC 3492's threshold.
    // Why:  while the delta is above it, the bias grows by the base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (delta > 455) { ... }
    // ```
    while delta > 455 {
        // What: `delta /= 36` divides by the punycode base.
        // Why:  the next digit takes its place in base 36.
        delta /= 36;
        // What: `bias += 36` adds the base to the bias.
        // Why:  the answer counts the bases crossed.
        bias += 36;
    }
    // What: `bias + 36 * delta / (delta + 38)` finishes RFC 3492's bias.
    // Why:  the last partial base is added proportionally to the delta.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return k + Math.floor(36 * delta / (delta + 38));
    // ```
    return bias + 36 * delta / (delta + 38);
}

/// One host label written in punycode behind `xn--`.
/// What:
///     `fn punycode_encode(label: &str) -> Option<String>` writes a label
///     that holds a non-ASCII character as its ASCII basic characters,
///     a dash when any stood,
/// then the coded code points,
///     behind the `xn--` prefix.
///     Its sibling is the label unchanged,
///     which serves when every character is ASCII.
/// Why:
///     The URL standard writes a non-ASCII host label in punycode,
///     so `https://münchen.invalid` becomes `https://xn--mnchen-3ya.invalid`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function punycodeEncode(label: string): string | undefined { ... }
/// ```
fn punycode_encode(label: &str) -> Option<String> {
    // What: `.chars().map(|c| c as u32).collect()` turns the label into Unicode code points.
    // Why:  punycode's arithmetic works on code point numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = [...label].map((c) => c.codePointAt(0));
    // ```
    let input: Vec<u32> = label.chars().map(|character| character as u32).collect();
    // What: `String::from("xn--")` starts the output with the punycode prefix.
    // Why:  a rewritten label is marked as punycode by that prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = 'xn--';
    // ```
    let mut output: String = String::from("xn--");
    // What: `.iter()` borrows each code point in order.
    // Why:  basic ASCII code points are copied first, unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const point of input) if (point < 128) output += String.fromCharCode(point);
    // ```
    for point in input.iter() {
        if *point < 128 {
            // What: `*point as u8 as char` turns a basic code point back into its character.
            // Why:  basic code points stand first in a punycode label.
            output.push(*point as u8 as char);
        }
    }
    // What: `input.iter().filter(|p| **p < 128).count()` counts the basic code points.
    // Why:  the dash after them is written only when there are any.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const basic = input.filter((p) => p < 128).length;
    // ```
    let basic: u64 = input.iter().filter(|point| **point < 128).count() as u64;
    // What: `if basic > 0 { output.push('-'); }` writes the separator.
    // Why:  RFC 3492 writes a dash between the basic part and the coded part.
    if basic > 0 {
        output.push('-');
    }
    // What: `input.len() as u64` is the total number of code points.
    // Why:  the loop ends when every code point is coded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = input.length;
    // ```
    let total: u64 = input.len() as u64;
    // What: `basic` code points are coded so far.
    // Why:  the coded count is the next loop's progress.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let handled = basic;
    // ```
    let mut handled: u64 = basic;
    // What: `128` is the first code point above ASCII.
    // Why:  the coded part starts at the first non-ASCII code point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let n = 128;
    // ```
    let mut n: u32 = 128;
    // What: `0` is the delta before any code point is coded.
    // Why:  each new code point adds its distance to this delta.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let delta = 0;
    // ```
    let mut delta: u64 = 0;
    // What: `72` is RFC 3492's starting bias.
    // Why:  the first digits are written with this bias.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bias = 72;
    // ```
    let mut bias: u64 = 72;
    // What: `while handled < total` codes one more code point per outer turn.
    // Why:  each turn finds the smallest code point not yet coded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (handled < total) { ... }
    // ```
    while handled < total {
        // What: `.iter().filter(|p| **p >= n).min()` finds the smallest code point not yet coded.
        // Why:  punycode codes code points in ascending order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const m = Math.min(...input.filter((p) => p >= n));
        // ```
        let next: u32 = match input.iter().filter(|point| **point >= n).min() {
            // What: `Some(point)` unwraps the smallest remaining code point.
            // Why:  its distance from the last one enters the delta.
            Some(point) => *point,
            // What: `None` is the arm for no remaining code point, which cannot happen while handled < total.
            // Why:  returning nothing keeps the function from panicking on a broken state.
            None => return None,
        };
        // What: `(next - n) as u64 * (handled + 1)` is the delta added by the gap.
        // Why:  a gap costs more when more points remain to code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // delta += (m - n) * (handled + 1);
        // ```
        delta += (next - n) as u64 * (handled + 1);
        // What: `n = next` moves the current code point up.
        // Why:  the following loop codes every occurrence of this code point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // n = m;
        // ```
        n = next;
        // What: `input.iter()` walks all code points in order.
        // Why:  each occurrence of `n` is coded in its place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const point of input) { ... }
        // ```
        for point in input.iter() {
            // What: `*point < n` adds one to the delta.
            // Why:  crossing a smaller code point moves the position forward.
            if *point < n {
                delta += 1;
            }
            // What: `*point == n` codes this occurrence.
            // Why:  every other code point is just passed over.
            if *point == n {
                // What: `q` holds the delta still to write in base 36.
                // Why:  digits are written until the delta is spent.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let q = delta;
                // ```
                let mut q: u64 = delta;
                // What: `36` is the punycode base.
                // Why:  each turn writes one base-36 digit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let k = 36;
                // ```
                let mut k: u64 = 36;
                // What: `loop` writes digits until the delta is spent.
                // Why:  the digit ends when q is below the threshold.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // while (true) { ... }
                // ```
                loop {
                    // What: `threshold` is RFC 3492's smallest legal digit at this bias.
                    // Why:  the last digits must hold the remaining value.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const t = k <= bias ? 1 : k >= bias + 26 ? 26 : k - bias;
                    // ```
                    let threshold: u64 = if k <= bias {
                        1
                    } else if k >= bias + 26 {
                        26
                    } else {
                        k - bias
                    };
                    // What: `q < threshold` is true at the last digit.
                    // Why:  the remaining q is then written as it stands.
                    if q < threshold {
                        break;
                    }
                    // What: `threshold + (q - threshold) % (36 - threshold)` is one full digit.
                    // Why:  digits above the threshold stay in range.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // output += punycodeDigit(t + (q - t) % (36 - t));
                    // ```
                    let digit: u32 =
                        (threshold + (q - threshold) % (36 - threshold)) as u32;
                    output.push(punycode_digit(digit));
                    // What: `(q - threshold) / (36 - threshold)` is the delta left.
                    // Why:  the written digit is taken out of the delta.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // q = Math.floor((q - t) / (36 - t));
                    // ```
                    q = (q - threshold) / (36 - threshold);
                    // What: `k += 36` moves to the next digit's base.
                    // Why:  each digit's threshold rises with its place.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // k += 36;
                    // ```
                    k += 36;
                }
                // What: `punycode_digit(q as u32)` writes the last digit.
                // Why:  the remaining q is the final base-36 value.
                output.push(punycode_digit(q as u32));
                // What: `punycode_adapt(delta, handled + 1, handled == basic)` sets the next bias.
                // Why:  the next digits use the adapted bias.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // bias = punycodeAdapt(delta, handled + 1, handled === basic);
                // ```
                bias = punycode_adapt(delta, handled + 1, handled == basic);
                // What: `0` resets the delta for the next code point.
                // Why:  each code point starts its own delta.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // delta = 0;
                // ```
                delta = 0;
                // What: `handled += 1` counts this occurrence as coded.
                // Why:  the outer loop ends when every point is done.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // handled += 1;
                // ```
                handled += 1;
            }
        }
        // What: `delta += 1` and `n += 1` move to the next code point.
        // Why:  punycode's delta counts code points, not positions in the text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // delta += 1;
        // n += 1;
        // ```
        delta += 1;
        n += 1;
    }
    // What: `return Some(output)` answers the whole punycode label.
    // Why:  the host parser joins it with the other labels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return Some(output);
}

/// One domain name written as the URL standard writes it.
/// What:
///     `fn idna_to_ascii(domain: &str) -> String` lowercases each label,
///     writes a label holding a non-ASCII character in punycode behind `xn--`,
///     and keeps the dots between labels,
/// including an empty last label.
///     Its sibling is the domain as given,
///     which may hold uppercase and non-ASCII letters.
/// Why:
///     The URL standard converts a special-scheme host this way,
///     and today's program returns the converted host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new URL(trimmed).hostname
/// ```
pub(super) fn idna_to_ascii(domain: &str) -> String {
    // What: `.split('.')` yields every label, including the empty one after a trailing dot.
    // Why:  an empty label stands for itself, as the trailing dot of a domain stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const labels = domain.split('.');
    // ```
    let labels: Vec<&str> = domain.split('.').collect();
    // What: `Vec::new()` is an owned list of rewritten labels holding nothing yet.
    // Why:  the labels are rewritten one at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rewritten = [];
    // ```
    let mut rewritten: Vec<String> = Vec::new();
    // What: `.iter()` borrows each label in order.
    // Why:  each label is lowered and, when needed, punycoded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const label of labels) { ... }
    // ```
    for label in labels.iter() {
        // What: `.chars().flat_map(char::to_lowercase).collect()` lowers every character.
        // Why:  the URL standard lowercases a domain before writing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lowered = label.toLowerCase();
        // ```
        let lowered: String = label.chars().flat_map(char::to_lowercase).collect();
        // What: `lowered.is_ascii()` is true when every character is ASCII.
        // Why:  an ASCII label is kept as lowered text, not punycoded.
        if lowered.is_ascii() {
            rewritten.push(lowered);
            continue;
        }
        // What: `punycode_encode(lowered.as_str())` writes the label behind `xn--`.
        // Why:  the URL standard writes a non-ASCII label as punycode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rewritten.push(punycodeEncode(lowered));
        // ```
        match punycode_encode(lowered.as_str()) {
            // What: `Some(encoded)` unwraps the punycode label.
            // Why:  the host is built from those labels.
            Some(encoded) => rewritten.push(encoded),
            // What: `None` falls back to the lowered label itself.
            // Why:  a label that cannot be encoded stays readable rather than ending the program.
            None => rewritten.push(lowered),
        }
    }
    // What: `.join(".")` joins the labels back with dots.
    // Why:  the host is one text again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rewritten.join('.');
    // ```
    return rewritten.join(".");
}
