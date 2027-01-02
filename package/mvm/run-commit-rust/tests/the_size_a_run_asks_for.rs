//! Comparison of the size a run asks for with today's TypeScript program.
//!
//! One Node start imports the four TypeScript files this folder replaces,
//! answers a whole list of made-up inputs as JSON,
//! and the Rust functions
//! must give the same size,
//! the same reason and the same line.
//! The records here are made up boundary inputs,
//! not captures of any real run:
//! each holds only the fields the choice reads,
//! plus damaged and hostile ones the choice must skip or carry verbatim.

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import JSON building and parsing for the Node exchange.
use serde_json::Value;

/// Import the record and provider shapes this folder defines.
use monochromatic_mvm_run_commit::the_size_a_run_asks_for::{
    ProviderSize,
    RecordCost,
    RecordForSizeChoice,
    RecordSize,
    RecordUsage,
    SizeChoiceReason,
    choose_size_from_records,
    is_usable_record,
    recorded_size_for_call,
};

/// Import process spawning for the one Node start.
use std::process::{
    Command,
    Stdio,
};

/// Import writing the JSON request to the child's standard input.
use std::io::Write;

/// Bytes in one gibibyte for the made up memory peaks.
const BYTES_PER_GIBIBYTE: f64 = 1_073_741_824.0;

/// A JSON value for one plain scalar.
/// Why:
/// `json!` expands to a disallowed `Result::unwrap`;
/// this compiles without one.
fn value_of<T: Into<Value>>(value: T) -> Value {
    return value.into();
}

/// A JSON object from its fields in order.
/// Why:
/// builds the cases without the `json!` macro's disallowed `unwrap`.
fn object_value(fields: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (field, value) in fields {
        map.insert(String::from(field), value);
    }
    return Value::Object(map);
}

/// One comparison case:
/// the inputs both programs read.
struct SizeCase {
    /// Name printed when a comparison fails.
    name: &'static str,
    /// Currency compared in,
    /// absent to take the newest usable record's.
    currency: Option<String>,
    /// Sizes the provider offers,
    /// as JSON objects holding a vcpus number.
    provider_sizes: Value,
    /// Records the choice reads,
    /// as JSON values of every shape.
    records: Value,
    /// What the caller named and whether the provider rents a machine.
    args: ArgsCase,
}

/// What one run-commit caller named before the recorded size applies.
struct ArgsCase {
    /// Virtual CPUs the caller named,
    /// absent when neither was named.
    named_vcpus: Option<f64>,
    /// Memory the caller named,
    /// in gibibytes.
    named_memory_gib: Option<f64>,
    /// Whether this provider rents a virtual machine for the run.
    rents_vm: bool,
    /// Whether naming the job failed,
    /// so no records are the job's.
    no_job: bool,
    /// Whether reading the provider's sizes fails in today's program.
    provider_throws: bool,
}

/// An args case where the caller named neither number on a renting provider.
fn renting_args() -> ArgsCase {
    return ArgsCase {
        named_vcpus: None,
        named_memory_gib: None,
        rents_vm: true,
        no_job: false,
        provider_throws: false,
    };
}

/// One clean made up record at four processors,
/// half the peak of its memory.
///
/// Only the fields the choice reads stand here beyond the record's identity,
/// which the file filter of the other folder reads.
fn base_record() -> Value {
    return object_value(vec![
        ("commandSeconds", value_of(10)),
        (
            "cost",
            object_value(vec![
                ("amount", value_of(0.01)),
                ("currency", value_of("USD")),
            ]),
        ),
        (
            "job",
            object_value(vec![
                ("command", value_of("true")),
                ("packageFolder", value_of(".")),
                (
                    "repository",
                    value_of("https://example.invalid/owner/repo.git"),
                ),
            ]),
        ),
        ("provider", value_of("beam")),
        (
            "size",
            object_value(vec![("memoryGiB", value_of(8)), ("vcpus", value_of(4))]),
        ),
        ("setupSeconds", value_of(20)),
        ("status", value_of(0)),
        (
            "usage",
            object_value(vec![
                ("averageProcessors", value_of(2)),
                ("highestProcessors", value_of(3)),
                ("memoryKills", value_of(0)),
                ("peakMemoryBytes", value_of(BYTES_PER_GIBIBYTE / 2.0)),
            ]),
        ),
    ]);
}

/// A copy of the base record with whole fields replaced,
/// null removing.
fn record_with(changes: &[(&str, Value)]) -> Value {
    let mut record = base_record();
    let object = record
        .as_object_mut()
        .expect("the base record is an object");
    for (field, value) in changes {
        if value.is_null() {
            object.remove(*field);
        } else {
            object.insert(String::from(*field), value.clone());
        }
    }
    return record;
}

/// A copy of the base record with one usage field replaced,
/// null removing.
fn record_with_usage(
    field: &str,
    value: Value,
) -> Value {
    let mut record = base_record();
    let usage = record["usage"]
        .as_object_mut()
        .expect("the base usage is an object");
    if value.is_null() {
        usage.remove(field);
    } else {
        usage.insert(String::from(field), value);
    }
    return record;
}

/// A copy of the base record with one size field replaced,
/// null removing.
fn record_with_size(
    field: &str,
    value: Value,
) -> Value {
    let mut record = base_record();
    let size = record["size"]
        .as_object_mut()
        .expect("the base size is an object");
    if value.is_null() {
        size.remove(field);
    } else {
        size.insert(String::from(field), value);
    }
    return record;
}

/// A copy of the base record with one cost field replaced,
/// null removing.
fn record_with_cost(
    field: &str,
    value: Value,
) -> Value {
    let mut record = base_record();
    let cost = record["cost"]
        .as_object_mut()
        .expect("the base cost is an object");
    if value.is_null() {
        cost.remove(field);
    } else {
        cost.insert(String::from(field), value);
    }
    return record;
}

/// A whole record of this job with the given usage numbers.
fn record_at(
    average: f64,
    highest: f64,
    vcpus: f64,
    memory_gib: f64,
    cost: f64,
) -> Value {
    let mut record = record_with_usage("averageProcessors", value_of(average));
    record["usage"]["highestProcessors"] = value_of(highest);
    record["size"] = object_value(vec![
        ("memoryGiB", value_of(memory_gib)),
        ("vcpus", value_of(vcpus)),
    ]);
    record["cost"] = object_value(vec![
        ("amount", value_of(cost)),
        ("currency", value_of("USD")),
    ]);
    return record;
}

/// The provider sizes most cases offer:
/// two,
/// four and eight processors.
fn offered_sizes() -> Value {
    return Value::Array(vec![
        object_value(vec![("vcpus", value_of(2))]),
        object_value(vec![("vcpus", value_of(4))]),
        object_value(vec![("vcpus", value_of(8))]),
    ]);
}

/// Every comparison case over made up records of every named shape.
fn made_up_cases() -> Vec<SizeCase> {
    let long_currency = "X".repeat(400);
    let mut cases: Vec<SizeCase> = vec![SizeCase {
        name: "no record",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![]),
        args: renting_args(),
    }];
    cases.push(SizeCase {
        name: "one record at half use",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "the cheaper of two sizes",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_at(1.5, 1.8, 4.0, 8.0, 0.02),
            record_at(1.2, 1.8, 2.0, 4.0, 0.01),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a failed cheaper run is ignored",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with(&[
                ("status", value_of(1)),
                (
                    "size",
                    object_value(vec![("memoryGiB", value_of(16)), ("vcpus", value_of(8))]),
                ),
                (
                    "cost",
                    object_value(vec![
                        ("amount", value_of(0.001)),
                        ("currency", value_of("USD")),
                    ]),
                ),
            ]),
            base_record(),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "half busy at the highest tries half",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_at(0.4, 2.0, 4.0, 8.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "two idle processors stay",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_at(0.2, 0.5, 2.0, 4.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "one processor at half a processor stays",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_at(0.5, 0.5, 1.0, 2.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "the smaller neighbour was tried dearer",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_at(0.3, 1.0, 4.0, 8.0, 0.01),
            record_at(0.3, 1.0, 2.0, 4.0, 0.05),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "saturated tries double",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_at(3.9, 4.0, 4.0, 8.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "saturated at the offered maximum stays",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_at(7.9, 8.0, 8.0, 16.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "the larger neighbour was tried dearer",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_at(3.9, 4.0, 4.0, 8.0, 0.01),
            record_at(3.9, 8.0, 8.0, 16.0, 0.04),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "nearly equal costs take the faster",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with(&[
                ("commandSeconds", value_of(60)),
                (
                    "size",
                    object_value(vec![("memoryGiB", value_of(8)), ("vcpus", value_of(4))]),
                ),
            ]),
            record_with(&[
                ("commandSeconds", value_of(10)),
                (
                    "cost",
                    object_value(vec![
                        ("amount", value_of(0.01025)),
                        ("currency", value_of("USD")),
                    ]),
                ),
                (
                    "size",
                    object_value(vec![("memoryGiB", value_of(4)), ("vcpus", value_of(2))]),
                ),
            ]),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "the peak plus headroom raises memory",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with_usage(
            "peakMemoryBytes",
            value_of(7.0 * BYTES_PER_GIBIBYTE),
        )]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a kill on a finished run doubles memory",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with(&[(
            "usage",
            object_value(vec![
                ("averageProcessors", value_of(2)),
                ("highestProcessors", value_of(3)),
                ("memoryKills", value_of(1)),
                ("peakMemoryBytes", value_of(6.0 * BYTES_PER_GIBIBYTE)),
            ]),
        )])]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a run that ran out of memory alone",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with(&[
            ("status", value_of(137)),
            (
                "usage",
                object_value(vec![
                    ("averageProcessors", value_of(2)),
                    ("highestProcessors", value_of(3)),
                    ("memoryKills", value_of(1)),
                    ("peakMemoryBytes", value_of(8.0 * BYTES_PER_GIBIBYTE)),
                ]),
            ),
        ])]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a run that ran out beside a success",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with(&[
                ("status", value_of(137)),
                (
                    "usage",
                    object_value(vec![
                        ("averageProcessors", value_of(2)),
                        ("highestProcessors", value_of(3)),
                        ("memoryKills", value_of(1)),
                        ("peakMemoryBytes", value_of(8.0 * BYTES_PER_GIBIBYTE)),
                    ]),
                ),
            ]),
            base_record(),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "another currency is ignored",
        currency: Some(String::from("USD")),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with_cost("currency", value_of("CAD")),
            record_with(&[(
                "cost",
                object_value(vec![
                    ("amount", value_of(0.02)),
                    ("currency", value_of("USD")),
                ]),
            )]),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "no record in the asked currency",
        currency: Some(String::from("EUR")),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "the newest usable record names the currency",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with_cost("currency", value_of("CAD")),
            record_with(&[(
                "cost",
                object_value(vec![
                    ("amount", value_of(0.001)),
                    ("currency", value_of("USD")),
                ]),
            )]),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a wanted count maps onto the offered list",
        currency: None,
        provider_sizes: Value::Array(vec![
            object_value(vec![("vcpus", value_of(6))]),
            object_value(vec![("vcpus", value_of(12))]),
        ]),
        records: Value::Array(vec![record_at(5.5, 6.0, 6.0, 12.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "no offered list doubles without a cap",
        currency: None,
        provider_sizes: Value::Array(vec![]),
        records: Value::Array(vec![record_at(3.9, 4.0, 4.0, 8.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "offered counts are filtered and deduped",
        currency: None,
        provider_sizes: Value::Array(vec![
            object_value(vec![("vcpus", value_of(8))]),
            object_value(vec![("vcpus", value_of(2))]),
            object_value(vec![("vcpus", value_of(8))]),
            object_value(vec![("vcpus", value_of(1))]),
            object_value(vec![("vcpus", value_of(2.5))]),
            object_value(vec![("vcpus", value_of("4"))]),
            object_value(vec![]),
        ]),
        records: Value::Array(vec![record_at(3.9, 4.0, 4.0, 8.0, 0.01)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a record of another provider counts",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with(&[
            ("provider", value_of("someone-else")),
            ("kind", value_of("container")),
        ])]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "even medians average the two middles",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with(&[
                (
                    "cost",
                    object_value(vec![
                        ("amount", value_of(0.01)),
                        ("currency", value_of("USD")),
                    ]),
                ),
                ("commandSeconds", value_of(10)),
            ]),
            record_with(&[
                (
                    "cost",
                    object_value(vec![
                        ("amount", value_of(0.03)),
                        ("currency", value_of("USD")),
                    ]),
                ),
                ("commandSeconds", value_of(30)),
            ]),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a zero cost and a small cost print their decimals",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with_cost("amount", value_of(0)),
            record_with(&[
                (
                    "cost",
                    object_value(vec![
                        ("amount", value_of(0.001)),
                        ("currency", value_of("USD")),
                    ]),
                ),
                (
                    "size",
                    object_value(vec![("memoryGiB", value_of(16)), ("vcpus", value_of(8))]),
                ),
            ]),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a record without stated memory asks by its peak",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with_size("memoryGiB", Value::Null),
            record_with_usage("peakMemoryBytes", value_of(BYTES_PER_GIBIBYTE)),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "negative processor use",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with_usage("averageProcessors", value_of(-1)),
            record_with_usage("highestProcessors", value_of(-1)),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "damaged records beside a good one",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            Value::Null,
            value_of("text"),
            value_of(42),
            Value::Array(vec![]),
            object_value(vec![]),
            record_with(&[("cost", Value::Null)]),
            record_with(&[("status", value_of("0"))]),
            base_record(),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "only damaged records",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![
            record_with_size("vcpus", value_of(2.5)),
            record_with_size("vcpus", value_of(0)),
            record_with_cost("amount", value_of(-1)),
            record_with_cost("amount", value_of("x")),
            record_with_cost("currency", value_of("")),
            record_with_size("memoryGiB", value_of(0)),
            record_with_usage("memoryKills", value_of("1")),
            record_with(&[("setupSeconds", Value::Null)]),
        ]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a usable record without a kill count",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with_usage("memoryKills", Value::Null)]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a kill count without a peak is no kill",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with(&[
            ("status", value_of(137)),
            (
                "usage",
                object_value(vec![
                    ("averageProcessors", value_of(2)),
                    ("highestProcessors", value_of(3)),
                    ("memoryKills", value_of(1)),
                ]),
            ),
        ])]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a currency with a quote",
        currency: Some(String::from("US\"D")),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with_cost("currency", value_of("US\"D"))]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a currency with a newline",
        currency: Some(String::from("US\nD")),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with_cost("currency", value_of("US\nD"))]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a currency of other scripts",
        currency: Some(String::from("\u{65e5}\u{672c}\u{8a9e}")),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with_cost(
            "currency",
            value_of("\u{65e5}\u{672c}\u{8a9e}"),
        )]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a lone dash currency",
        currency: Some(String::from("-")),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with_cost("currency", value_of("-"))]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a very long currency",
        currency: Some(long_currency.clone()),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with_cost(
            "currency",
            value_of(long_currency.as_str()),
        )]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "an empty asked currency",
        currency: Some(String::new()),
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "the caller named processors",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: ArgsCase {
            named_vcpus: Some(2.0),
            named_memory_gib: None,
            rents_vm: true,
            no_job: false,
            provider_throws: false,
        },
    });
    cases.push(SizeCase {
        name: "the caller named memory",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: ArgsCase {
            named_vcpus: None,
            named_memory_gib: Some(4.0),
            rents_vm: true,
            no_job: false,
            provider_throws: false,
        },
    });
    cases.push(SizeCase {
        name: "the caller named both",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: ArgsCase {
            named_vcpus: Some(2.0),
            named_memory_gib: Some(4.0),
            rents_vm: true,
            no_job: false,
            provider_throws: false,
        },
    });
    cases.push(SizeCase {
        name: "the provider rents no machine",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: ArgsCase {
            named_vcpus: None,
            named_memory_gib: None,
            rents_vm: false,
            no_job: false,
            provider_throws: false,
        },
    });
    cases.push(SizeCase {
        name: "no job named takes the defaults",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![base_record()]),
        args: ArgsCase {
            named_vcpus: None,
            named_memory_gib: None,
            rents_vm: true,
            no_job: true,
            provider_throws: false,
        },
    });
    cases.push(SizeCase {
        name: "no usable record asks no catalogue",
        currency: None,
        provider_sizes: offered_sizes(),
        records: Value::Array(vec![record_with(&[("status", value_of(1))])]),
        args: renting_args(),
    });
    cases.push(SizeCase {
        name: "a refused catalogue reads as none",
        currency: None,
        provider_sizes: Value::Array(vec![
            object_value(vec![("vcpus", value_of(2))]),
            object_value(vec![("vcpus", value_of(4))]),
        ]),
        records: Value::Array(vec![record_at(3.9, 4.0, 4.0, 8.0, 0.01)]),
        args: ArgsCase {
            named_vcpus: None,
            named_memory_gib: None,
            rents_vm: true,
            no_job: false,
            provider_throws: true,
        },
    });
    return cases;
}

/// One numeric field as the choice sees it.
///
/// Absent stays absent;
/// a present non-number arrives as NaN,
/// which every finite check in the choice rejects,
/// so damage keeps today's answer at this layer.
fn number_field(
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> Option<f64> {
    return match object.get(field) {
        None => None,
        Some(Value::Number(number)) => number.as_f64().or(Some(f64::NAN)),
        Some(_other) => Some(f64::NAN),
    };
}

/// One string field as the choice sees it,
/// absent when not a string.
fn string_field(
    object: &serde_json::Map<String, Value>,
    field: &str,
) -> Option<String> {
    return object
        .get(field)
        .and_then(|value| return value.as_str().map(String::from));
}

/// One object field's numbers,
/// absent when the field is no object.
fn record_from_json(value: &Value) -> Option<RecordForSizeChoice> {
    let object = value.as_object()?;
    let cost = object.get("cost").and_then(|cost_value| {
        let cost_object = cost_value.as_object()?;
        return Some(RecordCost {
            amount: number_field(cost_object, "amount"),
            currency: string_field(cost_object, "currency"),
        });
    });
    let size = object.get("size").and_then(|size_value| {
        let size_object = size_value.as_object()?;
        return Some(RecordSize {
            vcpus: number_field(size_object, "vcpus"),
            memory_gib: number_field(size_object, "memoryGiB"),
        });
    });
    let usage = object.get("usage").and_then(|usage_value| {
        let usage_object = usage_value.as_object()?;
        return Some(RecordUsage {
            average_processors: number_field(usage_object, "averageProcessors"),
            highest_processors: number_field(usage_object, "highestProcessors"),
            peak_memory_bytes: number_field(usage_object, "peakMemoryBytes"),
            memory_kills: number_field(usage_object, "memoryKills"),
        });
    });
    return Some(RecordForSizeChoice {
        status: number_field(object, "status"),
        cost,
        size,
        usage,
        setup_seconds: number_field(object, "setupSeconds"),
        command_seconds: number_field(object, "commandSeconds"),
    });
}

/// The provider sizes of one case,
/// as this folder reads them.
fn provider_sizes_from_json(value: &Value) -> Vec<ProviderSize> {
    let mut sizes: Vec<ProviderSize> = Vec::new();
    if let Some(list) = value.as_array() {
        for entry in list {
            let vcpus = entry
                .as_object()
                .and_then(|object| return number_field(object, "vcpus"))
                .unwrap_or(f64::NAN);
            sizes.push(ProviderSize {
                vcpus,
            });
        }
    }
    return sizes;
}

/// The Node script answering every case with today's program.
///
/// It imports the pure choice and the arguments wrapper,
/// writes each case's records file where today's reader looks,
/// and prints one JSON answer per case on standard output.
fn node_script() -> &'static str {
    return concat!(
        "const { mkdtempSync, mkdirSync, writeFileSync } = await import('node:fs');\n",
        "const { join } = await import('node:path');\n",
        "const { tmpdir } = await import('node:os');\n",
        "const choiceModule = await import(process.env.SIZE_CHOICE_TS);\n",
        "const appliedModule = await import(process.env.APPLIED_TS);\n",
        "const jobModule = await import(process.env.JOB_TS);\n",
        "const input = JSON.parse(await new Promise((resolve) => { let text = ''; process.stdin.setEncoding('utf8'); process.stdin.on('data', (chunk) => { text += chunk; }); process.stdin.on('end', () => resolve(text)); }));\n",
        "const recordsDir = mkdtempSync(join(process.env.TMPDIR ?? tmpdir(), 'mvm-size-choice-'));\n",
        "process.env.MVM_RUN_RECORDS_DIR = recordsDir;\n",
        "const answers = [];\n",
        "for (const testCase of input.cases) {\n",
        "  const choice = choiceModule.chooseSizeFromRunRecords({ ...(testCase.currency === undefined ? {} : { currency: testCase.currency }), providerSizes: testCase.providerSizes, records: testCase.records });\n",
        "  const usable = testCase.records.map((record) => choiceModule.isUsableRunRecord(record));\n",
        "  writeFileSync(join(recordsDir, jobModule.jobKeyOf(testCase.job) + '.json'), JSON.stringify({ version: 1, job: testCase.job, records: testCase.records }));\n",
        "  const written = [];\n",
        "  const originalWrite = process.stderr.write.bind(process.stderr);\n",
        "  process.stderr.write = (chunk) => { written.push(String(chunk)); return true; };\n",
        "  let sizedArgs;\n",
        "  try {\n",
        "    sizedArgs = await appliedModule.runCommitArgsWithRecordedSize({ args: { words: ['true'], ...(testCase.args.vcpus === undefined ? {} : { vcpus: testCase.args.vcpus }), ...(testCase.args.memoryGiB === undefined ? {} : { memoryGiB: testCase.args.memoryGiB }) }, ...(testCase.args.noJob ? {} : { job: testCase.job }), ...(testCase.args.rentsVm ? { recordedSize: { providerSizesOf: async () => { if (testCase.args.providerThrows) throw new Error('refused'); return testCase.providerSizes; } } } : {}) });\n",
        "  } finally { process.stderr.write = originalWrite; }\n",
        "  answers.push({ choice, usable, args: { vcpus: sizedArgs.vcpus ?? null, memoryGiB: sizedArgs.memoryGiB ?? null }, line: written.join('') === '' ? null : written.join('') });\n",
        "}\n",
        "process.stdout.write(JSON.stringify(answers));\n",
    );
}

/// Run today's program over every case in one Node start.
fn typescript_answers(cases: &[SizeCase]) -> Value {
    let manifest_folder = env!("CARGO_MANIFEST_DIR");
    let crate_folder = std::path::Path::new(manifest_folder);
    let repository_root = crate_folder
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root must resolve");
    let report_folder = repository_root
        .join("package")
        .join("mvm")
        .join("cli")
        .join("src")
        .join("backend")
        .join("run-report");
    let size_choice_ts = report_folder.join("size-choice-from-run-records.ts");
    let job_ts = report_folder.join("job.ts");
    let applied_ts = repository_root
        .join("package")
        .join("mvm")
        .join("cli")
        .join("src")
        .join("backend")
        .join("run-commit")
        .join("run-commit-recorded-size.ts");
    let case_values: Vec<Value> = cases
        .iter()
        .map(|case| {
            let mut value = object_value(vec![
                ("providerSizes", value_of(case.provider_sizes.clone())),
                ("records", value_of(case.records.clone())),
                (
                    "job",
                    object_value(vec![
                        ("command", value_of("true")),
                        ("packageFolder", value_of(".")),
                        (
                            "repository",
                            value_of("https://example.invalid/owner/repo.git"),
                        ),
                    ]),
                ),
                (
                    "args",
                    object_value(vec![
                        ("rentsVm", value_of(case.args.rents_vm)),
                        ("noJob", value_of(case.args.no_job)),
                        ("providerThrows", value_of(case.args.provider_throws)),
                    ]),
                ),
            ]);
            if let Some(currency) = &case.currency {
                value["currency"] = value_of(currency.as_str());
            }
            if let Some(vcpus) = case.args.named_vcpus {
                value["args"]["vcpus"] = Value::from(vcpus);
            }
            if let Some(memory_gib) = case.args.named_memory_gib {
                value["args"]["memoryGiB"] = Value::from(memory_gib);
            }
            return value;
        })
        .collect();
    let input = object_value(vec![("cases", value_of(case_values))]).to_string();
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(node_script())
        .env("SIZE_CHOICE_TS", size_choice_ts.as_os_str())
        .env("APPLIED_TS", applied_ts.as_os_str())
        .env("JOB_TS", job_ts.as_os_str())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node must start");
    child
        .stdin
        .take()
        .expect("Node's standard input must be piped")
        .write_all(input.as_bytes())
        .expect("the JSON input must be written");
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    return serde_json::from_str(stdout.as_str()).expect("Node answers JSON");
}

/// The reason word today's program writes for one reason of this folder.
fn reason_word(reason: &SizeChoiceReason) -> &'static str {
    return match reason {
        SizeChoiceReason::NoHistory => "no-history",
        SizeChoiceReason::CheapestRecord => "cheapest-record",
        SizeChoiceReason::SmallerNeighbour => "smaller-neighbour",
        SizeChoiceReason::LargerNeighbour => "larger-neighbour",
    };
}

/// Every case here must answer as today's program answers it:
/// the same size,
/// the same reason,
/// the same line,
/// for the choice
/// and for the arguments a run-commit call reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('chooses the same size as the TypeScript choice', () => { ... });
/// ```
#[test]
fn the_same_size_is_chosen_as_the_typescript_program() {
    let cases = made_up_cases();
    let answers = typescript_answers(cases.as_slice());
    let answer_list = answers.as_array().expect("Node answers a list");
    assert_eq!(answer_list.len(), cases.len());
    for (case, answer) in cases.iter().zip(answer_list.iter()) {
        // The records as this folder reads them, in their given order.
        let raw_records = case
            .records
            .as_array()
            .expect("every case holds a record list");
        let converted: Vec<Option<RecordForSizeChoice>> =
            raw_records.iter().map(record_from_json).collect();
        let records: Vec<RecordForSizeChoice> = converted
            .iter()
            .filter_map(|record| return record.clone())
            .collect();
        let provider_sizes = provider_sizes_from_json(&case.provider_sizes);
        // The pure choice from the same records, sizes and currency.
        let choice = choose_size_from_records(
            records.as_slice(),
            provider_sizes.as_slice(),
            case.currency.as_deref(),
        );
        let expected_choice = &answer["choice"];
        assert_eq!(
            choice.vcpus,
            expected_choice["vcpus"]
                .as_f64()
                .expect("Node answers a number"),
            "{}: vcpus",
            case.name
        );
        assert_eq!(
            choice.memory_gib,
            expected_choice["memoryGiB"]
                .as_f64()
                .expect("Node answers a number"),
            "{}: memoryGiB",
            case.name
        );
        assert_eq!(
            reason_word(&choice.reason),
            expected_choice["reason"]
                .as_str()
                .expect("Node answers a word"),
            "{}: reason",
            case.name
        );
        assert_eq!(
            choice.line.as_str(),
            expected_choice["line"]
                .as_str()
                .expect("Node answers a line"),
            "{}: line",
            case.name
        );
        // Whether each record counts, answered record by record.
        let expected_usable = answer["usable"]
            .as_array()
            .expect("Node answers per record");
        for (index, (raw, typed)) in raw_records.iter().zip(converted.iter()).enumerate() {
            let usable = typed.as_ref().is_some_and(is_usable_record);
            assert_eq!(
                usable,
                expected_usable[index]
                    .as_bool()
                    .expect("Node answers a boolean"),
                "{}: record {} usable ({})",
                case.name,
                index,
                raw
            );
        }
        // The arguments a run-commit call reads after the recorded size.
        // A caller that named no job hands over no records of the job,
        // and a refused catalogue arrives as none.
        let job_records: &[RecordForSizeChoice] = if case.args.no_job {
            &[]
        } else {
            records.as_slice()
        };
        let catalogue: &[ProviderSize] = if case.args.provider_throws {
            &[]
        } else {
            provider_sizes.as_slice()
        };
        // The TypeScript args wrapper passes no currency,
        // so neither does this folder's call wrapper:
        // the newest usable record's currency stands there.
        let sized = recorded_size_for_call(
            case.args.named_vcpus,
            case.args.named_memory_gib,
            case.args.rents_vm,
            job_records,
            catalogue,
            None,
        );
        let expected_args = &answer["args"];
        let expected_vcpus = match &sized {
            None => case.args.named_vcpus,
            Some(taken) => Some(taken.vcpus),
        };
        let expected_memory = match &sized {
            None => case.args.named_memory_gib,
            Some(taken) => Some(taken.memory_gib),
        };
        assert_eq!(
            expected_vcpus,
            expected_args["vcpus"].as_f64(),
            "{}: args vcpus",
            case.name
        );
        assert_eq!(
            expected_memory,
            expected_args["memoryGiB"].as_f64(),
            "{}: args memoryGiB",
            case.name
        );
        let expected_line = sized
            .as_ref()
            .map(|taken| return format!("{}\n", taken.line));
        assert_eq!(
            expected_line.as_deref(),
            answer["line"].as_str(),
            "{}: args line",
            case.name
        );
    }
}
