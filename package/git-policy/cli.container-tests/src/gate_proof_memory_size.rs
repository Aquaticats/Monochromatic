//! Reading the memory bound text a gate manifest records.
//!
//! What:
//!  Validates a Podman memory size and converts it to bytes,
//!  matching the shared TypeScript `memoryBytes` error the gate proof reader prints.
//! Why:
//!  Gate evidence proof compares memory bounds in bytes,
//!  and a manifest whose bound is not a whole size cannot establish the limit it ran under.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mutation-test/cli-cargo-mutants/src/container-limits.ts: memoryBytes
//! ```

/// What:
///  `struct CargoMutantsToolingError` carries the message of a refused memory size.
/// Why:
///  The reference reader prints `String(error)`,
///  which carries the error name `CargoMutantsToolingError` before the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CargoMutantsToolingError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoMutantsToolingError {
    /// What:
    ///  `message: String` is the owned sentence after the error name;
    ///  its sibling `&str` cannot outlive the error when the caller keeps it.
    /// Why:
    ///  The reader appends the owned text to its diagnostic line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly message: string;
    /// ```
    message: String,
}

/// What:
///  The constructors and name of a refused memory size.
/// Why:
///  The same error name and sentence must appear whichever gate proof caller reads the refused manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // CargoMutantsToolingError methods below
/// ```
impl CargoMutantsToolingError {
    /// What:
    ///  `new(message: String)` builds the refused-tooling error.
    /// Why:
    ///  Callers build the sentence with the offending size and keep it owned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(message: string): CargoMutantsToolingError { return new CargoMutantsToolingError(message); }
    /// ```
    pub fn new(message: String) -> Self {
        // What: `Self { message }` constructs the struct with the owned sentence.
        // Why:  The error owns the string for the caller to read and format later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new CargoMutantsToolingError(message);
        // ```
        return Self {
            message,
        };
    }

    /// What:
    ///  `name()` returns the error class name the reference prints.
    /// Why:
    ///  `String(error)` in TypeScript starts with this name before the colon.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // "CargoMutantsToolingError"
    /// ```
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }

    /// What:
    ///  `message()` returns the sentence without the error name prefix.
    /// Why:
    ///  A caller comparing a refusal reads the sentence on its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// What:
///  `Display for CargoMutantsToolingError` prints the TypeScript `String(error)` form.
/// Why:
///  `console.error` in the reference appends `${String(error)}` to its refusal line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error); // `${error.name}: ${error.message}`
/// ```
impl std::fmt::Display for CargoMutantsToolingError {
    /// What:
    ///  Writes the error name,
    ///  a colon and space,
    ///  then the sentence.
    /// Why:
    ///  The gate proof diagnostic keeps the exact prefix the reference prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(`${this.name}: ${this.message}`);
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(formatter, "{}: {}", self.name(), self.message());
    }
}

/// What:
///  Marks the refusal as a standard error so callers can propagate it.
/// Why:
///  The error travels through `Result` unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error subclass already carries the Error prototype.
/// ```
impl std::error::Error for CargoMutantsToolingError {}

/// What:
///  `is_positive_whole_number(text)` reports a non-empty decimal whole number without a leading zero.
/// Why:
///  Podman memory sizes forbid zero,
///  fractional digits and leading zeros before the unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPositiveWholeNumber(text: string): boolean {
///   if (text.length === 0 || text.startsWith('0')) return false;
///   for (const c of text) if (!'0123456789'.includes(c)) return false;
///   return true;
/// }
/// ```
fn is_positive_whole_number(text: &str) -> bool {
    if text.is_empty() || text.starts_with('0') {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///  `multiplier_of(unit)` returns bytes per memory unit,
///  or none for another character.
/// Why:
///  Podman reads `b`,
///  `k`,
///  `m` and `g` as powers of 1024 and has no other unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function multiplierOf(unit: string): number | undefined {
///   return ({ b: 1, k: 1024, m: 1048576, g: 1073741824 } as Record<string, number>)[unit];
/// }
/// ```
fn multiplier_of(unit: char) -> Option<f64> {
    if unit == 'b' {
        // What: `Some(1.0)` is the present variant for bytes.
        // Why:  A bare byte count multiplies by one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 1;
        // ```
        return Some(1.0);
    }
    if unit == 'k' {
        return Some(1_024.0);
    }
    if unit == 'm' {
        return Some(1_048_576.0);
    }
    if unit == 'g' {
        return Some(1_073_741_824.0);
    }
    // What: `None` is the absent variant when no unit matched.
    // Why:  The last character is then part of the number, which must be all digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  `is_memory_size(text)` reports whether `text` is a positive whole number with an optional unit.
/// Why:
///  The reader must refuse zero,
///  decimal,
///  sign and unknown-unit memory bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isMemorySize(text: string): boolean {
///   if (text.length === 0) return false;
///   const last = text.slice(-1);
///   return isPositiveWholeNumber('bkmg'.includes(last) ? text.slice(0, -1) : text);
/// }
/// ```
fn is_memory_size(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let last: char = match text.chars().next_back() {
        // What: `Some(character)` is the present variant of the last character lookup.
        // Why:  Every non-empty string has a final character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = text.slice(-1);
        // ```
        Some(character) => character,
        // What: `None` is the absent variant, unreachable because the string is non-empty.
        // Why:  Return a refusal rather than panic on an impossible state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('unreachable');
        // ```
        None => return false,
    };
    if multiplier_of(last).is_some() {
        let without_unit: &str = match text.strip_suffix(last) {
            Some(prefix) => prefix,
            None => return false,
        };
        return is_positive_whole_number(without_unit);
    }
    return is_positive_whole_number(text);
}

/// What:
///  `memory_bytes(size)` converts a Podman memory size to bytes or refuses it.
/// Why:
///  Limits are compared across units (`4g` and `4096m` are equal),
///  and a bad bound must fail with the reference's exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryBytes(size: string): number {
///   if (!isMemorySize(size)) throw new CargoMutantsToolingError(`${size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g.`);
///   const last = size.slice(-1);
///   return 'bkmg'.includes(last) ? Number(size.slice(0, -1)) * bytesPerUnit[last] : Number(size);
/// }
/// ```
pub(crate) fn memory_bytes(size: &str) -> Result<f64, CargoMutantsToolingError> {
    if !is_memory_size(size) {
        let message: String = format!(
            "{size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
        );
        // What: `Err(...)` constructs the failure variant of `Result`.
        // Why:  The gate proof reader catches the refusal and prints it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new CargoMutantsToolingError(message);
        // ```
        return Err(CargoMutantsToolingError::new(message));
    }
    let last: char = match size.chars().next_back() {
        Some(character) => character,
        None => {
            return Err(CargoMutantsToolingError::new(
                "a memory size was empty".to_string(),
            ));
        }
    };
    if let Some(multiplier) = multiplier_of(last) {
        let number_text: &str = match size.strip_suffix(last) {
            Some(prefix) => prefix,
            None => {
                return Err(CargoMutantsToolingError::new(format!(
                    "{size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
                )));
            }
        };
        let number: f64 = match number_text.parse::<f64>() {
            Ok(value) => value,
            Err(_) => {
                return Err(CargoMutantsToolingError::new(format!(
                    "{size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
                )));
            }
        };
        return Ok(number * multiplier);
    }
    match size.parse::<f64>() {
        Ok(value) => return Ok(value),
        Err(_) => {
            return Err(CargoMutantsToolingError::new(format!(
                "{size} is not a memory size: a whole number of bytes with an optional unit b, k, m or g."
            )));
        }
    }
}
