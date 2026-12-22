//! What:
//!  Test-only reading of the committed trace-schedule reference corpus.
//! Why:
//!  The Rust tests compare captured TypeScript rows against the port,
//!  and one shared parser keeps the fixture shape conversions out of every test file.
//!  The production path reads the typed boundary records instead of JSON.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(fixture) helpers for tests
//! ```

/// Import the JSON value model used by the parsed fixture.
/// What:
///     `serde_json::Value` holds parsed JSON objects,
///     arrays,
///     strings,
///     numbers,
///     booleans and null.
/// Why:
///     The committed corpus is JSON and tests compare its rows field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse returns unknown values
/// ```
use serde_json::Value;
/// Import the seeded source whose row setup is verified here.
/// What:
///     `SeededRandom` is the Mulberry32 generator built from row seeds and fork labels.
/// Why:
///     Every captured row records its effective seed and first draw,
///     which the helper checks before returning a source for the case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSeededRandom } from './seeded-random-fixture';
/// ```
use crate::seeded_random::SeededRandom;
/// Import JavaScript text for fork labels read from JSON.
/// What:
///     `JavaScriptText` carries a label's UTF-16 code units,
///     a sibling of `String` that keeps unpaired surrogates.
/// Why:
///     Fork labels come from JSON and pass into `SeededRandom::fork` as that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // labels are strings
/// ```
use crate::seeded_random_javascript_text::JavaScriptText;
/// What:
///  Load and parse the committed trace-schedule fixture.
/// Why:
///  Every test reads the same committed JSON so no case is retyped in Rust.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(await readFile(fixturePath, 'utf8'))
/// ```
pub(crate) fn fixture() -> Value {
    // What: Parse the embedded corpus text as JSON.
    // Why: A broken fixture fails every test with the parser's message instead of at runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/trace-schedule/trace-schedule.json"
    ))
    .expect("the trace-schedule fixture is JSON");
}

/// What:
///  Read one named field from a fixture object.
/// Why:
///  A missing field is a fixture defect and should fail with a clear fixture message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// object[name]
/// ```
pub(crate) fn field<'a>(
    object: &'a Value,
    name: &str,
) -> &'a Value {
    // What: Look up the field by name or panic with the fixture message.
    // Why: Fixture rows always carry every field this reader expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = object[name];
    // if (value === undefined) throw new Error('the fixture field exists');
    // return value;
    // ```
    return object.get(name).expect("the fixture field exists");
}

/// What:
///  Read a string field from a fixture object.
/// Why:
///  Row identifiers,
///  errors,
///  names and shape words are JSON strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// object[name] as string
/// ```
pub(crate) fn text<'a>(
    object: &'a Value,
    name: &str,
) -> &'a str {
    // What: Require the field to be a JSON string and borrow its text.
    // Why: The caller compares or converts the exact captured text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return field(object, name) as string;
    // ```
    return field(
        object,
        name,
    )
    .as_str()
    .expect("the fixture field is text");
}

/// What:
///  Read a boolean field from a fixture object.
/// Why:
///  Binary flags,
///  removal flags and claim flags are JSON booleans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// object[name] as boolean
/// ```
pub(crate) fn flag(
    object: &Value,
    name: &str,
) -> bool {
    // What: Require the field to be a JSON boolean.
    // Why: The decision branches compare the exact captured flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return field(object, name) as boolean;
    // ```
    return field(
        object,
        name,
    )
    .as_bool()
    .expect("the fixture field is a boolean");
}

/// What:
///  Read an array field from a fixture object.
/// Why:
///  Change lists,
///  fork labels,
///  windows and operations are JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// object[name] as unknown[]
/// ```
pub(crate) fn array<'a>(
    object: &'a Value,
    name: &str,
) -> &'a Vec<Value> {
    // What: Require the field to be a JSON array and borrow its entries.
    // Why: Row loops visit these entries in their recorded order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return field(object, name) as unknown[];
    // ```
    return field(
        object,
        name,
    )
    .as_array()
    .expect("the fixture field is an array");
}

/// What:
///  Read a finite JSON number from a fixture field or value.
/// Why:
///  Seeds,
///  sizes,
///  counts and path IDs are JSON numbers compared as doubles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as number
/// ```
pub(crate) fn number(value: &Value) -> f64 {
    // What: Convert the JSON number to a double.
    // Why: Rust and JavaScript both compare these values as binary64.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value as number;
    // ```
    return value.as_f64().expect("the fixture value is a JSON number");
}

/// What:
///  Decode lowercase hexadecimal fixture bytes.
/// Why:
///  Captured buffers and input bytes are stored as hex text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(hex, 'hex')
/// ```
pub(crate) fn hex_bytes(encoded: &str) -> Vec<u8> {
    // What: Allocate one output byte per two hexadecimal digits.
    // Why: The fixture encodes each byte as exactly two lowercase hex digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = [];
    // ```
    let mut bytes: Vec<u8> = Vec::with_capacity(encoded.len() / 2);
    // What: Walk the encoded text two characters at a time.
    // Why: Each pair of digits spells one byte value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < encoded.length; index += 2) {
    //   bytes.push(parseInt(encoded.slice(index, index + 2), 16));
    // }
    // ```
    let mut index: usize = 0;
    while index < encoded.len() {
        // What: Parse the next two hexadecimal digits into a byte.
        // Why: The fixture text is ASCII so those two bytes form the digit pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pair = encoded.slice(index, index + 2);
        // const value = parseInt(pair, 16);
        // ```
        let pair: &str = &encoded[index..index + 2];
        let value: u8 = u8::from_str_radix(
            pair,
            16,
        )
        .expect("hex fixture digits decode");
        // What: Append the decoded byte.
        // Why: The caller compares or passes the complete byte vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bytes.push(value);
        // ```
        bytes.push(value);
        index += 2;
    }
    // What: Return the decoded bytes.
    // Why: The caller uses them as buffer contents or input bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(bytes);
    // ```
    return bytes;
}

/// What:
///  Assert one captured draw matches its JavaScript number bits and raw uint32.
/// Why:
///  The corpus records both the exact binary64 bits and the exact raw product
///  so draw order mismatches cannot hide behind decimal rounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toBe(expected.value)
/// ```
pub(crate) fn assert_draw_matches(
    actual: f64,
    expected: &Value,
    label: &str,
) {
    // What: Read the expected big-endian bits hex and compare with the actual value's bits.
    // Why: Bit equality proves the exact JavaScript double value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual).toBe(expected.value);
    // ```
    let bits_text: &str = text(
        expected,
        "bitsHex",
    );
    let expected_bits: u64 = u64::from_str_radix(
        bits_text,
        16,
    )
    .expect("bitsHex is hexadecimal");
    assert_eq!(
        actual.to_bits(),
        expected_bits,
        "{label} bits"
    );
    // What: Compute the exact raw uint32 product the corpus records.
    // Why: The product checks that the float came from the same 32-bit Mulberry32 output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Math.trunc(actual * 4294967296)).toBe(expected.rawUint32);
    // ```
    let expected_raw: u64 = field(
        expected,
        "rawUint32",
    )
    .as_u64()
    .expect("rawUint32 is an unsigned integer");
    let actual_raw: u64 = (actual * crate::seeded_random::SEED_MODULUS) as u64;
    assert_eq!(
        actual_raw, expected_raw,
        "{label} raw"
    );
}

/// What:
///  Build a seeded source from a captured randomSource object and check its start state.
/// Why:
///  Every row records the root seed,
///  fork labels,
///  effective seed and first draw,
///  so a fork or draw-order regression fails at the source setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let source = createSeededRandom(rootSeed);
/// for (const label of forkLabels) source = source.fork(label);
/// ```
pub(crate) fn source_from_row(row: &Value) -> SeededRandom {
    // What: Read the nested randomSource object.
    // Why: Its fields describe the seed and label chain for the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourceRow = row.randomSource;
    // ```
    let source_row: &Value = field(
        row,
        "randomSource",
    );
    // What: Read the root seed and narrow it to an unsigned 32-bit seed.
    // Why: Captured seeds are valid u32 values from the chosen set including the upper bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootSeed = sourceRow.rootSeed;
    // ```
    let root_seed_value: u64 = field(
        source_row,
        "rootSeed",
    )
    .as_u64()
    .expect("rootSeed is an unsigned integer");
    let root_seed: u32 = u32::try_from(root_seed_value).expect("rootSeed fits u32");
    // What: Start the generator at the root seed.
    // Why: The fork chain and every draw start from this state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let source = createSeededRandom(rootSeed);
    // ```
    let mut source: SeededRandom = SeededRandom::new(root_seed);
    // What: Apply every recorded fork label in order.
    // Why: Nested forks derive child seeds from each parent label chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const label of sourceRow.forkLabels) source = source.fork(label);
    // ```
    for label in array(
        source_row,
        "forkLabels",
    ) {
        // What: Convert this JSON label to JavaScript text and fork the source.
        // Why: `fork` hashes the label's UTF-16 code units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // source = source.fork(label);
        // ```
        let label_text: String = label.as_str().expect("a fork label is text").to_owned();
        source = source.fork(JavaScriptText::from(label_text));
    }
    // What: Compare the effective seed against the captured value.
    // Why: A changed FNV-1a derivation or label handling fails here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(source.seed).toBe(sourceRow.effectiveSeed);
    // ```
    let effective_value: u64 = field(
        source_row,
        "effectiveSeed",
    )
    .as_u64()
    .expect("effectiveSeed is an unsigned integer");
    assert_eq!(
        u64::from(source.seed_u32()),
        effective_value,
        "effectiveSeed"
    );
    // What: Rebuild a fresh source from the same root and labels for the first-draw check.
    // Why: Drawing on the returned source would consume state before the tested call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fresh = createForkedSource(rootSeed, forkLabels);
    // ```
    let mut fresh: SeededRandom = SeededRandom::new(root_seed);
    for label in array(
        source_row,
        "forkLabels",
    ) {
        // What: Fork the fresh source with the same label.
        // Why: It must match the returned source's derivation chain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fresh = fresh.fork(label);
        // ```
        let label_text: String = label.as_str().expect("a fork label is text").to_owned();
        fresh = fresh.fork(JavaScriptText::from(label_text));
    }
    // What: Draw and check the first captured draw without touching the returned source.
    // Why: The row's firstDraw pins the exact sequence start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fresh.next()).toBe(sourceRow.firstDraw.value);
    // ```
    let first_draw: f64 = fresh.next_float();
    assert_draw_matches(
        first_draw,
        field(
            source_row,
            "firstDraw",
        ),
        "firstDraw",
    );
    // What: Return the untouched source positioned at the row start.
    // Why: The tested call consumes its own draws from this state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return source;
    // ```
    return source;
}

/// What:
///  Assert the draw following a tested call matches the row's nextAfter record.
/// Why:
///  The following draw proves how many draws the call consumed and which state remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(source.next()).toBe(row.nextAfter.value)
/// ```
pub(crate) fn assert_next_after(
    random: &mut SeededRandom,
    row: &Value,
) {
    // What: Draw the next float from the source after the tested call.
    // Why: This one draw is the row's recorded state check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = random.next();
    // ```
    let next: f64 = random.next_float();
    // What: Compare the draw with the row's nextAfter object.
    // Why: A mismatch means the call consumed the wrong number of draws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(next).toBe(row.nextAfter.value);
    // ```
    assert_draw_matches(
        next,
        field(
            row,
            "nextAfter",
        ),
        "nextAfter",
    );
}

/// What:
///  Compare a thrown or returned typed error with one captured error object.
/// Why:
///  Rejected rows pin both the error class name and the exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect({ name: error.name, message: error.message }).toEqual(expected)
/// ```
pub(crate) fn assert_error_matches(
    error: &crate::seeded_random::SeededRandomError,
    expected: &Value,
) {
    // What: Read the expected error name and message.
    // Why: The fixture records `{ name, message }` for every rejected row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.name).toBe(expected.name);
    // expect(error.message).toBe(expected.message);
    // ```
    assert_eq!(
        error.name(),
        text(
            expected,
            "name"
        )
    );
    assert_eq!(
        error.message(),
        text(
            expected,
            "message"
        )
    );
}
