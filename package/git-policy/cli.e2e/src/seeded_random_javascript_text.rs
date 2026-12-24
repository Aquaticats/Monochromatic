//! What:
//!  Text held the way JavaScript stores a string:
//!  a sequence of UTF-16 code units that may include an unpaired surrogate.
//! Why:
//!  Scenario labels and seed text are hashed one UTF-16 index at a time,
//!  and some captured labels hold a lone high or low surrogate that a Rust
//!  `String` cannot carry because Rust text must be valid Unicode.
//!  Keeping the raw code units lets the hash follow JavaScript exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type JavaScriptText = readonly number[]; // UTF-16 code units, possibly unpaired
//! ```

/// What:
///  A JavaScript string stored as its exact UTF-16 code units.
/// Why:
///  Rust `String` (the sibling that owns valid UTF-8) rejects unpaired surrogates,
///  while `Vec<u16>` keeps every unit the JavaScript capture held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JavaScriptText { codeUnits: number[] }
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct JavaScriptText {
    /// What:
    ///  The UTF-16 code units of the text in order.
    /// Why:
    ///  `Vec<u16>` (not `String`,
    ///  not `Vec<u32>`) stores one value per JavaScript string index,
    ///  including unpaired surrogates.
    code_units: Vec<u16>,
}

/// What:
///  Build a `JavaScriptText` from a Rust string slice by encoding it as UTF-16.
/// Why:
///  Ordinary labels in Rust source are `&str`,
///  and this conversion keeps their JavaScript code-unit indexing without asking callers to encode by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromStr(text: string): JavaScriptText {
///   return { codeUnits: Array.from(text, (_, i) => text.charCodeAt(i)) };
/// }
/// ```
impl From<&str> for JavaScriptText {
    /// What:
    ///  Encode a Rust string slice into UTF-16 code units.
    /// Why:
    ///  Every harness call with a plain label string converts through this one rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const text = "workload";
    /// const units = [...text].map((_, i) => text.charCodeAt(i));
    /// ```
    fn from(text: &str) -> Self {
        // What: `encode_utf16()` yields `u16` units, including two units for an astral character.
        // Why: JavaScript string length and indexing count exactly those units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units = [];
        // for (let i = 0; i < text.length; i += 1) units.push(text.charCodeAt(i));
        // ```
        let code_units: Vec<u16> = text.encode_utf16().collect();
        // What: `Self { ... }` constructs the same type this `impl` block belongs to.
        // Why: The conversion must return the wrapper type, not the bare vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codeUnits: units };
        // ```
        return Self {
            code_units,
        };
    }
}

/// What:
///  Build a `JavaScriptText` from an owned Rust `String`.
/// Why:
///  Owned labels from parsing or formatting can convert without borrowing the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromString(text: string): JavaScriptText
/// ```
impl From<String> for JavaScriptText {
    /// What:
    ///  Encode an owned `String` into UTF-16 code units.
    /// Why:
    ///  A caller holding a freshly formatted label can hand ownership straight in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return fromStr(text);
    /// ```
    fn from(text: String) -> Self {
        // What: `text.as_str()` borrows the owned bytes without copying them.
        // Why: The shared `&str` conversion already owns the UTF-16 encoding rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return fromStr(text);
        // ```
        return JavaScriptText::from(text.as_str());
    }
}

/// What:
///  Build a `JavaScriptText` from a borrowed owned Rust `String`.
/// Why:
///  Reading a String field in a fixture or caller should not require cloning it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromStringRef(text: string): JavaScriptText
/// ```
impl From<&String> for JavaScriptText {
    /// What:
    ///  Encode a borrowed `String` into UTF-16 code units.
    /// Why:
    ///  `&String` appears where a structure is borrowed rather than moved.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return fromStr(text);
    /// ```
    fn from(text: &String) -> Self {
        // What: `text.as_str()` narrows the borrowed String to a borrowed string slice.
        // Why: The slice conversion is the single place UTF-16 encoding happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return fromStr(text);
        // ```
        return JavaScriptText::from(text.as_str());
    }
}

/// What:
///  Build a `JavaScriptText` from another borrowed `JavaScriptText`.
/// Why:
///  Generic label arguments accept both `&JavaScriptText` and owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromText(text: JavaScriptText): JavaScriptText
/// ```
impl From<&JavaScriptText> for JavaScriptText {
    /// What:
    ///  Clone the UTF-16 code units of a borrowed `JavaScriptText`.
    /// Why:
    ///  Passing an existing text by reference into `derive_seed` or `fork`
    ///  should keep the caller's value usable afterwards.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { codeUnits: [...text.codeUnits] };
    /// ```
    fn from(text: &JavaScriptText) -> Self {
        // What: `.clone()` duplicates the owned `Vec<u16>` (unlike `From<&str>` which encodes).
        // Why: The returned value owns its units independently of the borrowed input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codeUnits: [...text.codeUnits] };
        // ```
        return text.clone();
    }
}

/// What:
///  Build a `JavaScriptText` from an owned list of UTF-16 code units.
/// Why:
///  Captured unpaired surrogate labels arrive as code-unit arrays and must stay exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromCodeUnits(units: number[]): JavaScriptText
/// ```
impl From<Vec<u16>> for JavaScriptText {
    /// What:
    ///  Wrap an already-built code-unit vector without altering any unit.
    /// Why:
    ///  The fixture stores unpaired surrogates as explicit unit arrays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { codeUnits: units };
    /// ```
    fn from(code_units: Vec<u16>) -> Self {
        // What: `Self { code_units }` moves the vector into the wrapper field.
        // Why: The wrapper exists precisely to keep arbitrary code units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codeUnits: units };
        // ```
        return Self {
            code_units,
        };
    }
}

/// What:
///  Build a `JavaScriptText` from a borrowed slice of UTF-16 code units.
/// Why:
///  Fixture and test code often holds a `&[u16]` slice it does not need to move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromCodeUnitsSlice(units: readonly number[]): JavaScriptText
/// ```
impl From<&[u16]> for JavaScriptText {
    /// What:
    ///  Copy a slice of UTF-16 code units into an owned wrapper.
    /// Why:
    ///  A borrowed slice cannot outlive the call,
    ///  so the text owns its copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { codeUnits: [...units] };
    /// ```
    fn from(code_units: &[u16]) -> Self {
        // What: `.to_vec()` copies the borrowed slice into a growable owned vector.
        // Why: The `JavaScriptText` field owns its units and must not borrow the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codeUnits: [...units] };
        // ```
        let owned: Vec<u16> = code_units.to_vec();
        // What: `Self { code_units: owned }` stores the copied vector.
        // Why: The wrapper constructor needs the owned vector field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codeUnits: owned };
        // ```
        return Self {
            code_units: owned,
        };
    }
}

/// What:
///  Operations a JavaScript string offers that this crate needs.
/// Why:
///  Hashing uses `length` and `codePointAt` at every UTF-16 index,
///  so those two JavaScript operations live together on the text type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JavaScriptText {
///   readonly length: number;
///   codePointAt(index: number): number | undefined;
/// }
/// ```
impl JavaScriptText {
    /// What:
    ///  Wrap an already-built code-unit vector without altering any unit.
    /// Why:
    ///  This named constructor reads clearly for captures that store units directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JavaScriptText.fromCodeUnits([0xd83d]);
    /// ```
    pub fn from_code_units(code_units: Vec<u16>) -> Self {
        // What: `Self { code_units }` moves the units into the wrapper.
        // Why: No conversion is wanted when the caller already has JavaScript units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codeUnits };
        // ```
        return Self {
            code_units,
        };
    }

    /// What:
    ///  Borrow the exact UTF-16 code units.
    /// Why:
    ///  Tests compare captured unit arrays directly and hashing walks them by index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.codeUnits
    /// ```
    pub fn code_units(&self) -> &[u16] {
        // What: `self.code_units.as_slice()` lends the vector's storage as a slice.
        // Why: A borrowed slice shares the units without cloning them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.codeUnits;
        // ```
        return self.code_units.as_slice();
    }

    /// What:
    ///  The number of UTF-16 code units,
    ///  matching JavaScript `string.length`.
    /// Why:
    ///  `deriveSeed` iterates `text.length` indices,
    ///  which counts a surrogate pair as two.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.length
    /// ```
    pub fn utf16_length(&self) -> usize {
        // What: `.len()` returns how many `u16` units the vector holds.
        // Why: That count is JavaScript's string length for this text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.codeUnits.length;
        // ```
        return self.code_units.len();
    }

    /// What:
    ///  Read the JavaScript `codePointAt(index)` value at one UTF-16 index.
    /// Why:
    ///  At a high surrogate followed by a low one JavaScript returns the astral code point;
    ///  at the low surrogate's own index it returns that low unit,
    ///  and a lone surrogate returns its own unit value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text.codePointAt(index) // number | undefined
    /// ```
    pub fn code_point_at(
        &self,
        index: usize,
    ) -> Option<u32> {
        // What: `.get(index)` returns `Option<&u16>` because an out-of-range index has no value.
        // Why: JavaScript `codePointAt` returns `undefined` outside the string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = index < text.length ? text.charCodeAt(index) : undefined;
        // if (first === undefined) return undefined;
        // ```
        // What: `?` returns `None` from this function when `.get(index)` returns `None`.
        // Why: An index at or past the string length has no code unit, matching `undefined`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = units[index];
        // if (unit === undefined) return undefined;
        // ```
        let unit_ref: &u16 = self.code_units.get(index)?;
        // What: `*unit_ref` dereferences the borrowed code unit into a copied `u16`.
        // Why: The numeric comparisons below need the value, not the borrow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = unit;
        // ```
        let first: u16 = *unit_ref;
        // What: A high surrogate value lies in 0xD800..=0xDBFF.
        // Why: Only a high surrogate can pair with the next unit to form an astral code point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isHigh = first >= 0xd800 && first <= 0xdbff;
        // ```
        let is_high_surrogate: bool = (0xD800..=0xDBFF).contains(&first);
        if is_high_surrogate {
            // What: `.get(index.saturating_add(1))` looks one unit ahead without overflow.
            // Why: A high surrogate's paired low surrogate sits at the next UTF-16 index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const second = units[index + 1];
            // ```
            if let Some(second) = self.code_units.get(index.saturating_add(1)) {
                // What: A low surrogate value lies in 0xDC00..=0xDFFF.
                // Why: Only a low surrogate following a high one completes a pair.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (second >= 0xdc00 && second <= 0xdfff) { ... }
                // ```
                let is_low_surrogate: bool = (0xDC00..=0xDFFF).contains(second);
                if is_low_surrogate {
                    // What: The astral value is 0x10000 plus the 10-bit halves from each surrogate.
                    // Why: This is JavaScript's codePointAt formula for a valid pair.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return (first - 0xd800) * 0x400 + (second - 0xdc00) + 0x10000;
                    // ```
                    let high_part: u32 = u32::from(first - 0xD800) << 10;
                    let low_part: u32 = u32::from(*second - 0xDC00);
                    let code_point: u32 = high_part + low_part + 0x10000;
                    // What: `Some(code_point)` wraps the present value for the caller.
                    // Why: A valid pair yields the full astral code point.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return codePoint;
                    // ```
                    return Some(code_point);
                }
            }
        }
        // What: `u32::from(first)` widens the 16-bit code unit to the return's 32-bit type.
        // Why: A lone surrogate or ordinary unit is returned at its own numeric value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return first;
        // ```
        let unit_value: u32 = u32::from(first);
        // What: `Some(unit_value)` wraps the unit result for the caller.
        // Why: Every in-range index returns a value, even an unpaired surrogate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return unitValue;
        // ```
        return Some(unit_value);
    }

    /// What:
    ///  Render the text for a human with invalid surrogates replaced by U+FFFD.
    /// Why:
    ///  Diagnostic messages may need a printable label while hashing still uses exact units.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text; // JavaScript keeps the original units, display may replace them
    /// ```
    pub fn to_lossy_string(&self) -> String {
        // What: `String::from_utf16_lossy` decodes UTF-16 and substitutes U+FFFD for invalid pairs.
        // Why: The result is valid Rust text suitable for a message, without changing the stored units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text; // display only; exact units remain in codeUnits
        // ```
        return String::from_utf16_lossy(self.code_units.as_slice());
    }
}
