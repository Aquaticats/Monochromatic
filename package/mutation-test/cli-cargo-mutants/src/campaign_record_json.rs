//! What:
//!  An insertion-ordered JSON value that prints exactly as JavaScript `JSON.stringify` does.
//! Why:
//!  Campaign identity and outcomes records depend on object key order,
//!  JavaScript string escaping and the exact pretty-print layout,
//!  which a sorted map serialization would change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.stringify(record, null, 2) + '\n'
//! ```

/// What:
///  `JsNumber` keeps the integer or floating-point form of a JavaScript number value.
///       Its siblings are `i64`-only and `f64`-only numbers;
///  an enum keeps whole JSON counts exact while still holding fractional `success` values.
/// Why:
///  The report records whole counts and fractional sums,
///  and JavaScript prints both without trailing `.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsNumber = number;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum JsNumber {
    /// What:
    ///  `Integer(i64)` holds a whole JSON number that fit in a signed 64-bit integer.
    ///       `i64` is the widest signed integer JSON parsers return (siblings `i32`,
    ///  `u64`).
    /// Why:
    ///  Counts and version numbers print without floating-point formatting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 2
    /// ```
    Integer(/** The signed whole JSON number value. */ i64),
    /// What:
    ///  `Float(f64)` holds a JSON number with a fraction or an exponent.
    ///       `f64` matches JavaScript's double-precision number (siblings `f32`,
    ///  `f64`-only decimal crates).
    /// Why:
    ///  `success` can be fractional and JavaScript numbers are doubles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 1.5
    /// ```
    Float(/** The fractional or exponential JSON number value. */ f64),
}

/// What:
///  `impl JsNumber` provides value access,
///  strict equality with a wanted number and JavaScript text formatting.
/// Why:
///  Identity checks compare against the number two and report output prints the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// number === 2; String(number);
/// ```
impl JsNumber {
    /// What:
    ///  `as_f64(&self) -> f64` returns the number as a double.
    ///       `&self` borrows the value (sibling `self` would move it),
    ///  and `f64` keeps fractional values.
    /// Why:
    ///  `succeededCount` sums the parsed `success` values as JavaScript numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return success;
    /// ```
    pub fn as_f64(&self) -> f64 {
        // What: Match the stored number form before converting it.
        // Why:  An integer converts to the same double JavaScript uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Number(success);
        // ```
        match self {
            JsNumber::Integer(value) => {
                // What: `*value as f64` converts the borrowed integer to a double.
                // Why:  Arithmetic and comparisons use JavaScript double precision.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return value;
                // ```
                return *value as f64;
            }
            JsNumber::Float(value) => {
                // What: `*value` copies the stored double out of the shared reference.
                // Why:  The caller needs the number value, not the reference.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return value;
                // ```
                return *value;
            }
        }
    }

    /// What:
    ///  `equals_number(&self, wanted: f64) -> bool` performs JavaScript strict number equality.
    /// Why:
    ///  `parsed.passes === 2` decides whether a directory holds a two-pass campaign.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// parsed.passes === 2;
    /// ```
    pub fn equals_number(
        &self,
        wanted: f64,
    ) -> bool {
        // What: Compare the stored value as a double.
        // Why:  JavaScript compares every number as a double.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return parsed.passes === wanted;
        // ```
        match self {
            JsNumber::Integer(value) => {
                return (*value as f64) == wanted;
            }
            JsNumber::Float(value) => {
                return *value == wanted;
            }
        }
    }

    /// What:
    ///  `format_js(&self) -> String` renders the number as JavaScript `JSON.stringify` does.
    ///       `String` owns the rendered digits because the serializer appends them into its output buffer.
    /// Why:
    ///  The captured outcomes files compare byte for byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.stringify(number);
    /// ```
    pub fn format_js(&self) -> String {
        // What: Match the stored number form before formatting it.
        // Why:  Integers print directly and doubles follow JavaScript number formatting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number.isInteger(number) && Math.abs(number) < 1e21) return String(number);
        // ```
        match self {
            JsNumber::Integer(value) => {
                // What: `value.to_string()` allocates the decimal digits of the owned integer.
                // Why:  The serializer appends text into the output buffer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return String(value);
                // ```
                return value.to_string();
            }
            JsNumber::Float(value) => {
                // What: `format_js_float` applies JavaScript number formatting to the double.
                // Why:  Fractional sums print without a trailing `.0`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return JSON.stringify(value);
                // ```
                return format_js_float(*value);
            }
        }
    }
}

/// What:
///  `format_js_float(value: f64) -> String` renders a double the way JavaScript `JSON.stringify` does.
///       `f64` receives the number by value (siblings `f32`,
///  `JsNumber`).
/// Why:
///  Whole doubles print as digits and exponent forms use JavaScript's sign and thresholds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatJsFloat(value: number): string {
///   if (!Number.isFinite(value)) return 'null';
///   if (value === 0) return '0';
///   return String(value);
/// }
/// ```
fn format_js_float(value: f64) -> String {
    // What: Check for infinite or not-a-number values first.
    // Why:  JSON has no spelling for them, so JSON.stringify writes null.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isFinite(value)) return 'null';
    // ```
    if !value.is_finite() {
        return "null".to_string();
    }
    // What: Treat both positive and negative zero as the single text `0`.
    // Why:  JavaScript JSON.stringify(-0) prints `0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === 0) return '0';
    // ```
    if value == 0.0 {
        return "0".to_string();
    }
    // What: Remember whether the number is negative before formatting its magnitude.
    // Why:  The sign is prefixed after the magnitude digits are arranged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const negative = value < 0;
    // ```
    let negative = value < 0.0;
    // What: Take the positive magnitude of the double.
    // Why:  JavaScript number formatting always formats a nonnegative digit string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const magnitude = Math.abs(value);
    // ```
    let magnitude = value.abs();
    // What: Format the magnitude in shortest scientific notation.
    // Why:  Rust's `{:e}` yields the shortest round-trip digits JavaScript uses,
    //  with one leading digit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scientific = magnitude.toExponential();
    // ```
    let scientific = format!("{magnitude:e}");
    // What: Split the scientific text into its mantissa and exponent parts.
    // Why:  JavaScript's plain and exponent layout rules work from those two parts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mantissa, exponentText] = scientific.split('e');
    // ```
    let (mantissa, exponent_text) = match scientific.split_once('e') {
        Some(parts) => parts,
        None => {
            return "null".to_string();
        }
    };
    // What: Create the digit sequence without the mantissa's decimal point.
    // Why:  JavaScript places the decimal point by position within the digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digits = mantissa.replace('.', '');
    // ```
    let mut digits = String::new();
    for character in mantissa.chars() {
        if character != '.' {
            digits.push(character);
        }
    }
    // What: Trim trailing zeros from the digit sequence.
    // Why:  Shortest scientific output normally has none,
    //  and trimming keeps the layout rules stable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (digits.length > 1 && digits.endsWith('0')) digits = digits.slice(0, -1);
    // ```
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    // What: Parse the exponent as a signed whole number.
    // Why:  The decimal point position is one past the scientific exponent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exponent = Number(exponentText);
    // ```
    let exponent: i64 = match exponent_text.parse::<i64>() {
        Ok(parsed) => parsed,
        Err(_error) => {
            return "null".to_string();
        }
    };
    // What: Count the significant digits in the digit sequence.
    // Why:  JavaScript's layout compares this count with the decimal position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digitCount = digits.length;
    // ```
    let digit_count = digits.len() as i64;
    // What: Compute where the decimal point falls relative to the first digit.
    // Why:  The layout rules choose plain digits or exponent form from this position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pointPosition = exponent + 1;
    // ```
    let point_position = exponent + 1;
    // What: Create the layout prefix decision and digit body.
    // Why:  JavaScript prints plain digits between its small and large thresholds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = layoutDigits(digits, pointPosition);
    // ```
    let body = layout_js_digits(&digits, digit_count, point_position);
    // What: Prefix a negative sign when the original number was negative.
    // Why:  Magnitude formatting dropped the sign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return negative ? `-${body}` : body;
    // ```
    if negative {
        return format!("-{body}");
    }
    return body;
}

/// What:
///  `layout_js_digits(digits: &str, digit_count: i64, point_position: i64) -> String` arranges significant digits by ECMAScript rules.
///       `&str` borrows the digits and `String` owns the arranged number text.
/// Why:
///  Python-style or Rust-style exponent thresholds differ from JavaScript's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layoutDigits(digits: string, k: number, n: number): string { ... }
/// ```
fn layout_js_digits(
    digits: &str,
    digit_count: i64,
    point_position: i64,
) -> String {
    // What: Check the whole-number range where no decimal point appears.
    // Why:  JavaScript writes plain digits for positions one through twenty-one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k <= n && n <= 21) return digits + '0'.repeat(n - k);
    // ```
    if digit_count <= point_position && point_position <= 21 {
        // What: Count the trailing zeros needed after the digits.
        // Why:  The decimal point sits at the end of the integer text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const zeros = n - k;
        // ```
        let zeros = (point_position - digit_count) as usize;
        let mut body = digits.to_owned();
        let mut index: usize = 0;
        while index < zeros {
            body.push('0');
            index += 1;
        }
        return body;
    }
    // What: Check the range where the decimal point falls inside the digits.
    // Why:  JavaScript writes a plain fractional number above one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (0 < n && n <= 21) return `${digits.slice(0, n)}.${digits.slice(n)}`;
    // ```
    if 0 < point_position && point_position <= 21 {
        let split = point_position as usize;
        let (left, right) = digits.split_at(split);
        return format!("{left}.{right}");
    }
    // What: Check the range where leading zeros follow the decimal point.
    // Why:  JavaScript writes plain `0.` forms down to ten to the minus six.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (-6 < n && n <= 0) return `0.${'0'.repeat(-n)}${digits}`;
    // ```
    if -6 < point_position && point_position <= 0 {
        let zeros = (-point_position) as usize;
        let mut prefix = String::from("0.");
        let mut index: usize = 0;
        while index < zeros {
            prefix.push('0');
            index += 1;
        }
        return format!("{prefix}{digits}");
    }
    // What: Render the remaining values in exponent form.
    // Why:  JavaScript uses one digit before any decimal point and a signed exponent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exponent = n - 1; return k === 1 ? `${digits}e${sign(exponent)}` : `${digits[0]}.${digits.slice(1)}e${sign(exponent)}`;
    // ```
    let exponent_value = point_position - 1;
    // What: Build the signed exponent suffix.
    // Why:  JavaScript prints `e+21` for positive and `e-7` for negative exponents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suffix = exponentValue >= 0 ? `e+${exponentValue}` : `e${exponentValue}`;
    // ```
    let suffix = if exponent_value >= 0 {
        format!("e+{exponent_value}")
    } else {
        format!("e{exponent_value}")
    };
    // What: Check whether only one significant digit exists.
    // Why:  A single digit prints without a decimal point before the exponent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k === 1) return `${digits}${suffix}`;
    // ```
    if digit_count == 1 {
        return format!("{digits}{suffix}");
    }
    let split = 1;
    let (left, right) = digits.split_at(split);
    return format!("{left}.{right}{suffix}");
}

/// What:
///  `JsObject` stores JSON object members in insertion order.
///       Its sibling `BTreeMap` would sort keys and change the captured bytes;
///  `Vec<(String, JsValue)>` keeps document order and lets a repeated key update in place.
/// Why:
///  JavaScript keeps the first position of a key when a later object spread overwrites its value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsObject = Map<string, unknown>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct JsObject {
    /// What:
    ///  `entries` owns the ordered key-value pairs of the object.
    /// Why:
    ///  Walking these pairs prints object members in JavaScript property order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const entries: [string, unknown][] = [];
    /// ```
    entries: Vec<(String, JsValue)>,
}

/// What:
///  `impl JsObject` reads,
///  sets and removes ordered object members.
/// Why:
///  Composition copies a later record and overwrites only named fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// object[key] = value; delete object[key]; object[key];
/// ```
impl JsObject {
    /// What:
    ///  `new() -> JsObject` builds an empty ordered object.
    /// Why:
    ///  Every record builder starts from an empty object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const record = {};
    /// ```
    pub fn new() -> JsObject {
        // What: `Vec::new()` creates an empty growable list of key-value pairs.
        // Why:  A new record has no members yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = [];
        // ```
        return JsObject {
            entries: Vec::new(),
        };
    }

    /// What:
    ///  `get(&self, key: &str) -> Option<&JsValue>` looks a member up by name.
    ///       `&self` borrows the object read-only,
    ///  `&str` borrows the wanted key (sibling `String` would take ownership),
    ///  and `Option<&JsValue>` borrows the stored value or reports absence.
    /// Why:
    ///  Records are read without copying their values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return record[key];
    /// ```
    pub fn get(
        &self,
        key: &str,
    ) -> Option<&JsValue> {
        // What: Walk the entries in order until the key matches.
        // Why:  The object is small and insertion order is the lookup order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [name, value] of entries) if (name === key) return value;
        // ```
        let mut index: usize = 0;
        while index < self.entries.len() {
            // What: Compare the stored key with the wanted borrowed key.
            // Why:  Matching both sides borrows and leaves the entry untouched.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (entries[index][0] === key) return entries[index][1];
            // ```
            if self.entries[index].0 == key {
                // What: Borrow only the value field of the matched entry.
                // Why:  The caller reads the value without moving it out of the object.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return entries[index][1];
                // ```
                return Some(&self.entries[index].1);
            }
            index += 1;
        }
        // What: `None` reports that the member is absent.
        // Why:  Optional record fields distinguish absence from a stored null.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    /// What:
    ///  `set(&mut self, key: String, value: JsValue)` stores a member,
    ///  replacing an existing member in its original position or appending a new one.
    ///       `&mut self` borrows the object for mutation,
    ///  `String` owns the key and `JsValue` owns the stored value so both outlive the call.
    /// Why:
    ///  JavaScript property assignment keeps the first position of an overwritten key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record[key] = value;
    /// ```
    pub fn set(
        &mut self,
        key: String,
        value: JsValue,
    ) {
        // What: Find an existing member with the same key.
        // Why:  Overwriting must keep the key where it already stood.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const existing = entries.findIndex(([name]) => name === key);
        // ```
        let mut index: usize = 0;
        while index < self.entries.len() {
            if self.entries[index].0 == key {
                // What: Replace the stored value in place.
                // Why:  The key position and the new value both matter for JSON output.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // entries[index][1] = value;
                // ```
                self.entries[index].1 = value;
                return;
            }
            index += 1;
        }
        // What: `push` appends the new key-value pair at the end.
        // Why:  A newly assigned property prints after the earlier members.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push([key, value]);
        // ```
        self.entries.push((key, value));
    }

    /// What:
    ///  `remove(&mut self, key: &str) -> Option<JsValue>` deletes a member by name.
    ///       `&mut self` borrows the object for mutation and `Option<JsValue>` owns the removed value.
    /// Why:
    ///  JavaScript assigns an explicit `undefined` property,
    ///  which JSON.stringify omits even when a spread copied that key earlier.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// delete record[key];
    /// ```
    pub fn remove(
        &mut self,
        key: &str,
    ) -> Option<JsValue> {
        // What: Search entries for the key to delete.
        // Why:  The value leaves the object at the found position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = entries.findIndex(([name]) => name === key);
        // ```
        let mut index: usize = 0;
        while index < self.entries.len() {
            if self.entries[index].0 == key {
                // What: `remove` takes the pair out and shifts later entries left.
                // Why:  JSON.stringify writes no property whose value is undefined.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return entries.splice(index, 1)[0][1];
                // ```
                let removed: (String, JsValue) = self.entries.remove(index);
                return Some(removed.1);
            }
            index += 1;
        }
        // What: `None` reports that no member had the key.
        // Why:  Removing an absent member is not an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    /// What:
    ///  `entries(&self) -> &[(String, JsValue)]` borrows the ordered members for reading.
    ///       `&[(String, JsValue)]` is a borrowed slice of pairs (sibling `Vec<(String, JsValue)>` owns them).
    /// Why:
    ///  Report composition and the serializer walk the members in order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...entries];
    /// ```
    pub fn entries(&self) -> &[(String, JsValue)] {
        // What: `as_slice` borrows the vector's elements without copying.
        // Why:  Readers only inspect the ordered members.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return entries;
        // ```
        return self.entries.as_slice();
    }
}

/// What:
///  `impl Default for JsObject` creates an empty ordered object.
/// Why:
///  Clippy expects a `Default` companion beside `new`,
///  and the default record has no members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = {};
/// ```
impl Default for JsObject {
    /// What:
    ///  `default() -> JsObject` returns an empty ordered object.
    /// Why:
    ///  Default construction and `JsObject::new` produce the same record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return {};
    /// ```
    fn default() -> JsObject {
        // What: `JsObject::new()` builds the empty ordered object.
        // Why:  There is one construction path for an empty record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {};
        // ```
        return JsObject::new();
    }
}

/// What:
///  `JsValue` is the ordered JSON tree the mutation record modules parse,
///  compose and serialize.
///       Its siblings are `serde_json::Value` (sorts object keys) and `Box<RawValue>` (unparsed text);
///  this enum keeps JavaScript property order and accepts every JSON value.
/// Why:
///  Campaign identity and composed outcomes must print in the exact key order TypeScript produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsValue = null | boolean | number | string | JsValue[] | Record<string, JsValue>;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum JsValue {
    /// What:
    ///  `Null` is the JSON null literal.
    /// Why:
    ///  A parsed null field must stay distinct from an absent field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// null
    /// ```
    Null,
    /// What:
    ///  `Bool(bool)` is a JSON true or false value.
    /// Why:
    ///  Records pass arbitrary fields through when composing outcomes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// true
    /// ```
    Bool(/** The JSON true or false value. */ bool),
    /// What:
    ///  `Number(JsNumber)` is a JSON number value.
    /// Why:
    ///  Counts and sums must print as JavaScript numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 42
    /// ```
    Number(/** The JavaScript number with its integer or floating-point form. */ JsNumber),
    /// What:
    ///  `String(String)` is an owned JSON string value.
    ///       `String` owns the UTF-8 text because a parsed document outlives the input buffer (sibling `&str` borrows).
    /// Why:
    ///  Record fields keep their exact text after parsing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'text'
    /// ```
    String(/** The owned UTF-8 JSON string text. */ String),
    /// What:
    ///  `Array(Vec<JsValue>)` is an ordered JSON list.
    ///       `Vec<JsValue>` owns a growable list (siblings `&[JsValue]` and `[JsValue; N]`);
    ///  the parser does not know the element count ahead of time.
    /// Why:
    ///  Outcomes and mutant lists have arbitrary lengths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [1, 2]
    /// ```
    Array(/** The owned ordered list of JSON elements. */ Vec<JsValue>),
    /// What:
    ///  `Object(JsObject)` is an insertion-ordered JSON object.
    /// Why:
    ///  Key order affects the exact bytes of outcomes.json and campaign.json.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { a: 1 }
    /// ```
    Object(/** The owned insertion-ordered object of JSON members. */ JsObject),
}

/// What:
///  `impl JsValue` builds JSON values and inspects their kind and members.
/// Why:
///  Records are composed from typed fields without a separate JSON macro crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'object'; Array.isArray(value); value[key];
/// ```
impl JsValue {
    /// What:
    ///  `string(text: &str) -> JsValue` builds an owned JSON string from borrowed text.
    ///       `&str` borrows the input (sibling `String` would take ownership from the caller).
    /// Why:
    ///  Record builders hold text that outlives the caller's borrow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return text;
    /// ```
    pub fn string(text: &str) -> JsValue {
        // What: `text.to_owned()` allocates an owned copy of the borrowed string.
        // Why:  A parsed record owns its text after the caller's buffer is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(text);
        // ```
        return JsValue::String(text.to_owned());
    }

    /// What:
    ///  `strings(items: &[String]) -> JsValue` builds a JSON array of owned strings.
    ///       `&[String]` borrows the list (sibling `Vec<String>` would take ownership).
    /// Why:
    ///  Campaign keys and identity files serialize command and condition lists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return [...items];
    /// ```
    pub fn strings(items: &[String]) -> JsValue {
        // What: Create an empty output list before cloning each item into it.
        // Why:  The JSON value must own its elements after the borrow ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const values: JsValue[] = [];
        // ```
        let mut values: Vec<JsValue> = Vec::new();
        // What: Walk each borrowed string in order.
        // Why:  Command order and condition order are part of the campaign key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const item of items) values.push(item);
        // ```
        let mut index: usize = 0;
        while index < items.len() {
            // What: `JsValue::string` clones the borrowed string into an owned value.
            // Why:  The JSON array cannot borrow the caller's list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // values.push(String(items[index]));
            // ```
            values.push(JsValue::string(&items[index]));
            index += 1;
        }
        // What: Wrap the owned list in the array variant.
        // Why:  The caller receives one JSON array value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return values;
        // ```
        return JsValue::Array(values);
    }

    /// What:
    ///  `array(items: Vec<JsValue>) -> JsValue` wraps an owned list as a JSON array.
    /// Why:
    ///  Composed outcome entries and protocol lists build arrays from owned values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return items;
    /// ```
    pub fn array(items: Vec<JsValue>) -> JsValue {
        // What: `JsValue::Array(items)` wraps the owned list.
        // Why:  The enum carries which JSON kind the value is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return items;
        // ```
        return JsValue::Array(items);
    }

    /// What:
    ///  `object(object: JsObject) -> JsValue` wraps an ordered object as a JSON object value.
    /// Why:
    ///  Records serialize through the same value enum.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return object;
    /// ```
    pub fn object(object: JsObject) -> JsValue {
        // What: `JsValue::Object(object)` wraps the ordered object.
        // Why:  The enum carries which JSON kind the value is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return object;
        // ```
        return JsValue::Object(object);
    }

    /// What:
    ///  `number_from_integer(value: i64) -> JsValue` wraps a signed whole number.
    /// Why:
    ///  Counts and the protocol version print without fractional digits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    pub fn number_from_integer(value: i64) -> JsValue {
        // What: `JsNumber::Integer(value)` stores the whole number exactly.
        // Why:  Counts and version numbers never need double formatting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return JsValue::Number(JsNumber::Integer(value));
    }

    /// What:
    ///  `number_from_f64(value: f64) -> JsValue` wraps a double that may be fractional.
    /// Why:
    ///  `success` sums and `total_mutants` can hold fractional or whole doubles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value;
    /// ```
    pub fn number_from_f64(value: f64) -> JsValue {
        // What: `JsNumber::Float(value)` stores the double with its fractional form.
        // Why:  The formatter decides whether it prints as whole digits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return JsValue::Number(JsNumber::Float(value));
    }

    /// What:
    ///  `get(&self, key: &str) -> Option<&JsValue>` reads a member of an object value.
    ///       `&self` borrows the value and `&str` borrows the key.
    /// Why:
    ///  Record readers look fields up without copying the document.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return typeof value === 'object' && !Array.isArray(value) ? value[key] : undefined;
    /// ```
    pub fn get(
        &self,
        key: &str,
    ) -> Option<&JsValue> {
        // What: Match only the object variant.
        // Why:  An array or primitive has no named fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value === null || Array.isArray(value) || typeof value !== 'object') return undefined;
        // ```
        match self {
            JsValue::Object(object) => {
                return object.get(key);
            }
            JsValue::Null
            | JsValue::Bool(_)
            | JsValue::Number(_)
            | JsValue::String(_)
            | JsValue::Array(_) => {
                return None;
            }
        }
    }

    /// What:
    ///  `as_array(&self) -> Option<&[JsValue]>` borrows the items when this value is a JSON array.
    /// Why:
    ///  `mutants.json` and `outcomes.outcomes` fields are read only when they are lists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return Array.isArray(value) ? value : undefined;
    /// ```
    pub fn as_array(&self) -> Option<&[JsValue]> {
        // What: Match only the array variant.
        // Why:  Other JSON kinds are not lists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Array.isArray(value)) return undefined; return value;
        // ```
        match self {
            JsValue::Array(items) => {
                return Some(items.as_slice());
            }
            JsValue::Null
            | JsValue::Bool(_)
            | JsValue::Number(_)
            | JsValue::String(_)
            | JsValue::Object(_) => {
                return None;
            }
        }
    }

    /// What:
    ///  `as_str(&self) -> Option<&str>` borrows the text when this value is a JSON string.
    /// Why:
    ///  Mutant names and identity fields must be actual strings to count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return typeof value === 'string' ? value : undefined;
    /// ```
    pub fn as_str(&self) -> Option<&str> {
        // What: Match only the string variant.
        // Why:  Other JSON kinds are not text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof value !== 'string') return undefined; return value;
        // ```
        match self {
            JsValue::String(text) => {
                return Some(text.as_str());
            }
            JsValue::Null
            | JsValue::Bool(_)
            | JsValue::Number(_)
            | JsValue::Array(_)
            | JsValue::Object(_) => {
                return None;
            }
        }
    }

    /// What:
    ///  `as_number(&self) -> Option<&JsNumber>` borrows the number when this value is a JSON number.
    /// Why:
    ///  `succeededCount` uses a field only when its value is a number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return typeof value === 'number' ? value : undefined;
    /// ```
    pub fn as_number(&self) -> Option<&JsNumber> {
        // What: Match only the number variant.
        // Why:  Strings and null are not numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof value !== 'number') return undefined; return value;
        // ```
        match self {
            JsValue::Number(number) => {
                return Some(number);
            }
            JsValue::Null
            | JsValue::Bool(_)
            | JsValue::String(_)
            | JsValue::Array(_)
            | JsValue::Object(_) => {
                return None;
            }
        }
    }

    /// What:
    ///  `is_null(&self) -> bool` says whether this value is JSON null.
    /// Why:
    ///  JavaScript nullish coalescing treats null like an absent key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return value === null || value === undefined;
    /// ```
    pub fn is_null(&self) -> bool {
        // What: Match only the null variant.
        // Why:  Null is the sole value that reports true.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value === null;
        // ```
        match self {
            JsValue::Null => return true,
            JsValue::Bool(_)
            | JsValue::Number(_)
            | JsValue::String(_)
            | JsValue::Array(_)
            | JsValue::Object(_) => return false,
        }
    }
}
