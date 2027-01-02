//! What:
//!     Runs made-up guest metrics texts,
//!     usages,
//!     jobs and records through the TypeScript functions under Node
//!     and through this crate,
//!     and compares the answers each gives.
//! Why:
//!     The crate replaces those TypeScript files,
//!     so the summary lines,
//!     the size advice and the record as JSON must stay the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-report.unit.test.ts, comparing buildRunSummaryLine and friends
//! ```

// Node is started as a child process, which this test writes through Unix pipes.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the public functions this test calls.
use monochromatic_mvm_run_commit::what_a_run_used_and_cost::{
    CreatedMachineFacts,
    GuestMetricsReading,
    HourlyPrice,
    RecordSize,
    RunJob,
    RunMachineSize,
    RunRecord,
    RunUsage,
    anonymous_remote_url_of,
    build_run_report,
    build_run_report_from_usage,
    build_run_size_advice_line,
    build_run_summary_line,
    busy_tick_seconds_of,
    command_spans_of,
    format_cost,
    job_key_of,
    job_of_run,
    memory_kill_counts_from_metrics,
    memory_kill_line_if_any,
    memory_kills_of,
    normalised_command,
    parse_guest_metrics,
    records_from_text,
    run_record_file_name,
    run_usage_from_guest_metrics,
    seconds_from_milliseconds,
    updated_record_file_text,
};
/// Import the pipe writer used to send the JSON input to Node.
use std::io::Write as _;
/// Import the process builder and the pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// One made-up input for the Node script and for the Rust functions.
struct Case {
    // The question kind, as the Node script spells it.
    kind: &'static str,
    // The JSON object carrying this case's inputs.
    json: String,
}

/// Quote a text as a JSON string literal.
fn json_text(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => {
                out.push_str(format!("\\u{:04x}", other as u32).as_str());
            }
            other => out.push(other),
        }
    }
    out.push('"');
    return out;
}

/// One case from a kind and its raw JSON fields.
fn case(
    kind: &'static str,
    fields: &[(&str, String)],
) -> Case {
    let joined = fields
        .iter()
        .map(|(name, value)| return format!("{}:{}", json_text(name), value))
        .collect::<Vec<String>>()
        .join(",");
    return Case {
        kind,
        json: format!("{{{joined}}}"),
    };
}

/// The Node script that answers a whole list of cases in one start.
const SCRIPT: &str = r##"
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { join } from 'node:path';
const base = process.env.RUN_REPORT_TS;
const usageMod = await import(base + 'run-usage.ts');
const summaryMod = await import(base + 'run-summary-lines.ts');
const killLineMod = await import(base + 'memory-kill-line.ts');
const killCountsMod = await import(base + 'memory-kill-counts.ts');
const spansMod = await import(base + 'command-spans.ts');
const ticksMod = await import(base + 'guest-processor-ticks.ts');
const jobMod = await import(base + 'job.ts');
const reportMod = await import(base + 'run-report.ts');
const storeMod = await import(base + 'run-record-store.ts');
const remoteMod = await import(new URL(base).origin && base.replace('/run-report/', '/run-commit/') + 'commit-remote.ts');
const input = JSON.parse(readFileSync(0, 'utf8'));
const out = [];
for (const c of input.cases) {
  let result;
  if (c.kind === 'parse') {
    result = usageMod.parseGuestMetrics(c.text);
    if (typeof result === 'symbol') result = { noGuestMetrics: true };
  } else if (c.kind === 'usage') {
    const reading = usageMod.parseGuestMetrics(c.text);
    result = (typeof reading === 'symbol')
      ? { noGuestMetrics: true }
      : usageMod.runUsageFromGuestMetrics({ machineCreateSeconds: c.machineCreateSeconds, reading });
  } else if (c.kind === 'memoryKillCounts') {
    result = killCountsMod.memoryKillCountsFromMetrics(c.text);
  } else if (c.kind === 'memoryKills') {
    result = killCountsMod.memoryKillsOf({
      ...(c.start === undefined ? {} : { memoryKillCountStart: c.start }),
      ...(c.end === undefined ? {} : { memoryKillCountEnd: c.end }),
    });
  } else if (c.kind === 'commandSpans') {
    result = spansMod.commandSpansOf({
      ...(c.commandEnd === undefined ? {} : { commandEndUptimeSeconds: c.commandEnd }),
      endUptimeSeconds: c.end,
      markUptimeSeconds: c.mark,
      ...(c.syncEnd === undefined ? {} : { syncEndUptimeSeconds: c.syncEnd }),
    });
  } else if (c.kind === 'secondsFromMilliseconds') {
    result = spansMod.secondsFromMilliseconds(c.milliseconds);
  } else if (c.kind === 'busyTickSeconds') {
    result = ticksMod.busyTickSecondsOf(c);
  } else if (c.kind === 'formatCost') {
    result = summaryMod.formatCost(c.cost);
  } else if (c.kind === 'summaryLine') {
    result = summaryMod.buildRunSummaryLine({
      ...(c.cost === undefined ? {} : { cost: c.cost }),
      created: c.created, provider: c.provider, usage: c.usage,
    });
  } else if (c.kind === 'sizeAdvice') {
    result = summaryMod.buildRunSizeAdviceLine({
      ...(c.size === undefined ? {} : { size: c.size }), usage: c.usage,
    });
  } else if (c.kind === 'memoryKillLine') {
    result = killLineMod.memoryKillLineIfAny({
      ...(c.memoryGiB === undefined ? {} : { memoryGiB: c.memoryGiB }),
      memoryKills: c.memoryKills,
    });
    if (result === killLineMod.NO_MEMORY_KILL_LINE) result = { noLine: true };
  } else if (c.kind === 'normalisedCommand') {
    result = jobMod.normalisedCommand({
      ...(c.commit === undefined ? {} : { commit: c.commit }),
      temporaryNames: c.temporaryNames ?? [],
      words: c.words,
    });
  } else if (c.kind === 'jobKey') {
    result = jobMod.jobKeyOf(c.job);
  } else if (c.kind === 'jobOfRun') {
    result = await jobMod.jobOfRun({
      cwd: c.cwd,
      ...(c.commit === undefined ? {} : { commit: c.commit }),
      knownRemoteUrl: c.knownRemoteUrl,
      temporaryNames: c.temporaryNames ?? [],
      words: c.words,
    });
  } else if (c.kind === 'anonymousUrl') {
    const answer = remoteMod.anonymousRemoteUrlOf(c.text);
    result = (answer.kind === 'anonymous') ? { kind: 'anonymous', url: answer.url } : { kind: 'refused' };
  } else if (c.kind === 'buildFromUsage') {
    result = reportMod.buildRunReportFromUsage({
      created: c.created,
      ...(c.date === undefined ? {} : { date: c.date }),
      job: c.job, provider: c.provider, status: c.status, usage: c.usage,
    });
  } else if (c.kind === 'buildRunReport') {
    const built = reportMod.buildRunReport({
      created: c.created,
      ...(c.date === undefined ? {} : { date: c.date }),
      job: c.job,
      machineCreateMilliseconds: c.machineCreateMilliseconds,
      metricsText: c.text, provider: c.provider, status: c.status,
    });
    result = (built.report === undefined) ? { noReport: true } : built.report;
  } else if (c.kind === 'recordFile') {
    const dir = mkdtempSync(join(input.scratchDir, 'case-'));
    const name = `${jobMod.jobKeyOf(c.record.job)}.json`;
    if (c.existingText !== undefined) writeFileSync(join(dir, name), c.existingText);
    await storeMod.saveRunRecord({ dir, record: c.record });
    result = { name, text: readFileSync(join(dir, name), 'utf8') };
  } else {
    throw new Error(`unknown case kind ${c.kind}`);
  }
  out.push(result);
}
process.stdout.write(JSON.stringify(out));
"##;

/// Run every case through the TypeScript functions in one Node start.
fn typescript_values(cases: &[Case]) -> Vec<serde_json::Value> {
    // The folder this crate stands in.
    let manifest_folder = env!("CARGO_MANIFEST_DIR");
    // The crate folder as a path.
    let crate_folder = std::path::Path::new(manifest_folder);
    // The repository root above the crate's package.
    let repository_root = crate_folder
        .join("..")
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root must resolve");
    // The TypeScript folder the Node script loads from.
    let report_folder = repository_root.join("package/mvm/cli/src/backend/run-report/");
    // A scratch folder for the record-file cases, under the empty home's temporary folder.
    let scratch = std::env::var("TMPDIR").unwrap_or_default();
    std::fs::create_dir_all(scratch.as_str()).expect("the scratch folder must be made");
    // The JSON cases array.
    let cases_json = cases
        .iter()
        .map(|one| return format!("{{\"kind\":{},{}", json_text(one.kind), &one.json[1..]))
        .collect::<Vec<String>>()
        .join(",");
    // The whole JSON request.
    let input = format!(
        "{{\"scratchDir\":{},\"cases\":[{cases_json}]}}",
        json_text(scratch.as_str())
    );
    // The Node child process.
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(SCRIPT)
        .env(
            "RUN_REPORT_TS",
            format!("file://{}/", report_folder.display()),
        )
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
    // The Node child's finished output.
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    // Everything Node wrote to standard output, as JSON values.
    let stdout = String::from_utf8(output.stdout).expect("Node writes UTF-8");
    return serde_json::from_str(stdout.as_str()).expect("Node answers JSON");
}

/// One number field of a JSON object,
/// or zero when absent or not a number.
fn num_field(
    object: &serde_json::Value,
    name: &str,
) -> f64 {
    return object
        .get(name)
        .and_then(|value| return value.as_f64())
        .unwrap_or(0.0);
}

/// One optional number field of a JSON object.
fn opt_num_field(
    object: &serde_json::Value,
    name: &str,
) -> Option<f64> {
    return object.get(name).and_then(|value| return value.as_f64());
}

/// One string field of a JSON object,
/// or empty text when absent.
fn str_field(
    object: &serde_json::Value,
    name: &str,
) -> String {
    return object
        .get(name)
        .and_then(|value| return value.as_str())
        .map(String::from)
        .unwrap_or_default();
}

/// One optional string field of a JSON object.
fn opt_str_field(
    object: &serde_json::Value,
    name: &str,
) -> Option<String> {
    return object
        .get(name)
        .and_then(|value| return value.as_str())
        .map(String::from);
}

/// A number as a JSON value JavaScript's `JSON.stringify` would write it:
/// a non-finite number becomes `null`,
/// and the rest compare by their bits.
fn canonical(value: &serde_json::Value) -> serde_json::Value {
    return match value {
        serde_json::Value::Number(number) => match number.as_f64() {
            Some(number_value) if number_value.is_finite() => {
                // `-0` prints as `0` in JavaScript,
                // so both zeroes share one canonical spelling here.
                let bits = if number_value == 0.0 {
                    String::from("0")
                } else {
                    format!("n{}", number_value.to_bits())
                };
                serde_json::Value::String(bits)
            }
            _other => serde_json::Value::Null,
        },
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(canonical).collect())
        }
        serde_json::Value::Object(fields) => serde_json::Value::Object(
            fields
                .iter()
                .map(|(name, field)| return (name.clone(), canonical(field)))
                .collect(),
        ),
        other => other.clone(),
    };
}

/// A JSON object from its fields.
fn object_value(fields: Vec<(&str, serde_json::Value)>) -> serde_json::Value {
    return serde_json::Value::Object(
        fields
            .into_iter()
            .map(|(name, value)| return (String::from(name), value))
            .collect(),
    );
}

/// A JSON number from a Rust number,
/// or `null` when JavaScript would write `null` for it.
fn number_value(value: f64) -> serde_json::Value {
    return serde_json::Number::from_f64(value)
        .map(serde_json::Value::Number)
        .unwrap_or(serde_json::Value::Null);
}

/// A JSON string from a Rust text.
fn string_value(text: &str) -> serde_json::Value {
    return serde_json::Value::String(String::from(text));
}

/// The job a JSON object names.
fn job_from(object: &serde_json::Value) -> RunJob {
    return RunJob {
        repository: str_field(object, "repository"),
        package_folder: str_field(object, "packageFolder"),
        command: str_field(object, "command"),
    };
}

/// The job as a JSON object,
/// in the order the TypeScript job stands in.
fn job_value(job: &RunJob) -> serde_json::Value {
    return object_value(vec![
        ("command", string_value(job.command.as_str())),
        ("packageFolder", string_value(job.package_folder.as_str())),
        ("repository", string_value(job.repository.as_str())),
    ]);
}

/// The size a JSON object names,
/// when present.
fn size_from(object: &serde_json::Value) -> Option<RunMachineSize> {
    let size = object.get("size")?;
    return Some(RunMachineSize {
        vcpus: opt_num_field(size, "vcpus"),
        memory_gib: opt_num_field(size, "memoryGiB"),
        name: opt_str_field(size, "name"),
        hourly_price: size.get("hourlyPrice").map(|price| {
            return HourlyPrice {
                amount: num_field(price, "amount"),
                currency: str_field(price, "currency"),
            };
        }),
    });
}

/// The machine facts a JSON object names.
fn created_from(object: &serde_json::Value) -> CreatedMachineFacts {
    return CreatedMachineFacts {
        machine_kind: opt_str_field(object, "machineKind"),
        rental: opt_str_field(object, "rental"),
        size: size_from(object),
    };
}

/// The usage a JSON object names.
fn usage_from(object: &serde_json::Value) -> RunUsage {
    return RunUsage {
        setup_seconds: num_field(object, "setupSeconds"),
        command_seconds: num_field(object, "commandSeconds"),
        after_command_seconds: opt_num_field(object, "afterCommandSeconds"),
        sync_seconds: opt_num_field(object, "syncSeconds"),
        cpu_seconds: num_field(object, "cpuSeconds"),
        average_processors: num_field(object, "averageProcessors"),
        highest_processors: num_field(object, "highestProcessors"),
        machine_create_seconds: num_field(object, "machineCreateSeconds"),
        checkout_seconds: opt_num_field(object, "checkoutSeconds"),
        tools_seconds: opt_num_field(object, "toolsSeconds"),
        peak_memory_bytes: num_field(object, "peakMemoryBytes"),
        memory_kills: num_field(object, "memoryKills"),
    };
}

/// The usage as a JSON object,
/// in the order the TypeScript usage stands in.
fn usage_value(usage: &RunUsage) -> serde_json::Value {
    let mut fields: Vec<(&str, serde_json::Value)> = Vec::new();
    if let Some(after) = usage.after_command_seconds {
        fields.push(("afterCommandSeconds", number_value(after)));
    }
    if let Some(sync) = usage.sync_seconds {
        fields.push(("syncSeconds", number_value(sync)));
    }
    fields.push(("averageProcessors", number_value(usage.average_processors)));
    if let Some(checkout) = usage.checkout_seconds {
        fields.push(("checkoutSeconds", number_value(checkout)));
    }
    fields.push(("commandSeconds", number_value(usage.command_seconds)));
    fields.push(("cpuSeconds", number_value(usage.cpu_seconds)));
    fields.push(("highestProcessors", number_value(usage.highest_processors)));
    fields.push((
        "machineCreateSeconds",
        number_value(usage.machine_create_seconds),
    ));
    fields.push(("memoryKills", number_value(usage.memory_kills)));
    fields.push(("peakMemoryBytes", number_value(usage.peak_memory_bytes)));
    fields.push(("setupSeconds", number_value(usage.setup_seconds)));
    if let Some(tools) = usage.tools_seconds {
        fields.push(("toolsSeconds", number_value(tools)));
    }
    return object_value(fields);
}

/// The reading as a JSON object,
/// in the order the TypeScript reading stands in.
fn reading_value(reading: &GuestMetricsReading) -> serde_json::Value {
    let mut fields: Vec<(&str, serde_json::Value)> = Vec::new();
    if let Some(value) = reading.busy_start {
        fields.push(("busyStart", number_value(value)));
    }
    if let Some(value) = reading.busy_end {
        fields.push(("busyEnd", number_value(value)));
    }
    if let Some(value) = reading.checkout_uptime_seconds {
        fields.push(("checkoutUptimeSeconds", number_value(value)));
    }
    if let Some(value) = reading.command_end_uptime_seconds {
        fields.push(("commandEndUptimeSeconds", number_value(value)));
    }
    if let Some(value) = reading.sync_end_uptime_seconds {
        fields.push(("syncEndUptimeSeconds", number_value(value)));
    }
    if let Some(value) = reading.cpu_seconds {
        fields.push(("cpuSeconds", number_value(value)));
    }
    fields.push(("endUptimeSeconds", number_value(reading.end_uptime_seconds)));
    if let Some(value) = reading.guest_cpu_count {
        fields.push(("guestCpuCount", number_value(value)));
    }
    if let Some(value) = reading.highest_processors_centi {
        fields.push(("highestProcessorsCenti", number_value(value)));
    }
    if let Some(value) = reading.memory_kill_count_end {
        fields.push(("memoryKillCountEnd", number_value(value)));
    }
    if let Some(value) = reading.memory_kill_count_start {
        fields.push(("memoryKillCountStart", number_value(value)));
    }
    if let Some(value) = reading.mark_uptime_seconds {
        fields.push(("markUptimeSeconds", number_value(value)));
    }
    if let Some(value) = reading.peak_memory_bytes {
        fields.push(("peakMemoryBytes", number_value(value)));
    }
    fields.push((
        "startUptimeSeconds",
        number_value(reading.start_uptime_seconds),
    ));
    if let Some(value) = reading.total_end {
        fields.push(("totalEnd", number_value(value)));
    }
    if let Some(value) = reading.total_start {
        fields.push(("totalStart", number_value(value)));
    }
    return object_value(fields);
}

/// The record a JSON object names.
fn record_from(object: &serde_json::Value) -> RunRecord {
    return RunRecord {
        command_seconds: num_field(object, "commandSeconds"),
        cost: object.get("cost").map(|cost| {
            return HourlyPrice {
                amount: num_field(cost, "amount"),
                currency: str_field(cost, "currency"),
            };
        }),
        date: str_field(object, "date"),
        job: object.get("job").map_or_else(
            || {
                return RunJob {
                    repository: String::new(),
                    package_folder: String::new(),
                    command: String::new(),
                };
            },
            job_from,
        ),
        kind: str_field(object, "kind"),
        provider: str_field(object, "provider"),
        rental: opt_str_field(object, "rental"),
        size: object.get("size").map(|size| {
            return RecordSize {
                vcpus: opt_num_field(size, "vcpus"),
                memory_gib: opt_num_field(size, "memoryGiB"),
                name: opt_str_field(size, "name"),
            };
        }),
        setup_seconds: num_field(object, "setupSeconds"),
        status: num_field(object, "status"),
        usage: object.get("usage").map_or_else(
            || {
                return RunUsage {
                    setup_seconds: 0.0,
                    command_seconds: 0.0,
                    after_command_seconds: None,
                    sync_seconds: None,
                    cpu_seconds: 0.0,
                    average_processors: 0.0,
                    highest_processors: 0.0,
                    machine_create_seconds: 0.0,
                    checkout_seconds: None,
                    tools_seconds: None,
                    peak_memory_bytes: 0.0,
                    memory_kills: 0.0,
                };
            },
            usage_from,
        ),
        version: num_field(object, "version") as u64,
    };
}

/// The record as a JSON object,
/// in the order the TypeScript record stands in.
fn record_value(record: &RunRecord) -> serde_json::Value {
    let mut fields: Vec<(&str, serde_json::Value)> = Vec::new();
    fields.push(("commandSeconds", number_value(record.command_seconds)));
    if let Some(cost) = &record.cost {
        fields.push((
            "cost",
            object_value(vec![
                ("amount", number_value(cost.amount)),
                ("currency", string_value(cost.currency.as_str())),
            ]),
        ));
    }
    fields.push(("date", string_value(record.date.as_str())));
    fields.push(("job", job_value(&record.job)));
    fields.push(("kind", string_value(record.kind.as_str())));
    fields.push(("provider", string_value(record.provider.as_str())));
    if let Some(rental) = &record.rental {
        fields.push(("rental", string_value(rental.as_str())));
    }
    if let Some(size) = &record.size {
        let mut size_fields: Vec<(&str, serde_json::Value)> = Vec::new();
        if let Some(vcpus) = size.vcpus {
            size_fields.push(("vcpus", number_value(vcpus)));
        }
        if let Some(memory) = size.memory_gib {
            size_fields.push(("memoryGiB", number_value(memory)));
        }
        if let Some(name) = &size.name {
            size_fields.push(("name", string_value(name.as_str())));
        }
        fields.push(("size", object_value(size_fields)));
    }
    fields.push(("setupSeconds", number_value(record.setup_seconds)));
    fields.push(("status", number_value(record.status)));
    fields.push(("usage", usage_value(&record.usage)));
    fields.push(("version", number_value(record.version as f64)));
    return object_value(fields);
}

/// A made-up usage,
/// standing for no real run:
/// the defaults of the TypeScript unit test's `syntheticUsage`,
/// labelled as boundary data made up for the arithmetic.
/// The comment beside the TypeScript fixture says the same of its own copy.
fn synthetic_usage() -> RunUsage {
    return RunUsage {
        setup_seconds: 5.0,
        command_seconds: 30.0,
        after_command_seconds: None,
        sync_seconds: None,
        cpu_seconds: 60.0,
        average_processors: 2.0,
        highest_processors: 3.5,
        machine_create_seconds: 5.0,
        checkout_seconds: None,
        tools_seconds: None,
        peak_memory_bytes: 536_870_912.0,
        memory_kills: 0.0,
    };
}

/// The container provider words both sides are handed for these cases.
/// The crate names no provider itself,
/// so the list the provider's side hands in stands here as test data.
fn container_providers(input: &serde_json::Value) -> Vec<String> {
    return input
        .get("containerProviders")
        .and_then(|value| return value.as_array())
        .map(|items| {
            return items
                .iter()
                .filter_map(|item| return item.as_str().map(String::from))
                .collect();
        })
        .unwrap_or_default();
}

/// The Rust answer to one case,
/// as the JSON value the TypeScript side answers.
fn rust_value(
    kind: &str,
    input: &serde_json::Value,
) -> serde_json::Value {
    let containers = container_providers(input);
    let container_refs: Vec<&str> = containers.iter().map(|word| return word.as_str()).collect();
    return match kind {
        "parse" => match parse_guest_metrics(str_field(input, "text").as_str()) {
            Some(reading) => reading_value(&reading),
            None => object_value(vec![("noGuestMetrics", serde_json::Value::Bool(true))]),
        },
        "usage" => match parse_guest_metrics(str_field(input, "text").as_str()) {
            Some(reading) => usage_value(&run_usage_from_guest_metrics(
                &reading,
                num_field(input, "machineCreateSeconds"),
            )),
            None => object_value(vec![("noGuestMetrics", serde_json::Value::Bool(true))]),
        },
        "memoryKillCounts" => {
            let counts = memory_kill_counts_from_metrics(str_field(input, "text").as_str());
            let mut fields: Vec<(&str, serde_json::Value)> = Vec::new();
            if let Some(end) = counts.memory_kill_count_end {
                fields.push(("memoryKillCountEnd", number_value(end)));
            }
            if let Some(start) = counts.memory_kill_count_start {
                fields.push(("memoryKillCountStart", number_value(start)));
            }
            object_value(fields)
        }
        "memoryKills" => number_value(memory_kills_of(
            opt_num_field(input, "start"),
            opt_num_field(input, "end"),
        )),
        "commandSpans" => {
            let spans = command_spans_of(
                opt_num_field(input, "commandEnd"),
                num_field(input, "end"),
                num_field(input, "mark"),
                opt_num_field(input, "syncEnd"),
            );
            let mut fields: Vec<(&str, serde_json::Value)> = Vec::new();
            if let Some(after) = spans.after_command_seconds {
                fields.push(("afterCommandSeconds", number_value(after)));
            }
            fields.push(("commandSeconds", number_value(spans.command_seconds)));
            if let Some(sync) = spans.sync_seconds {
                fields.push(("syncSeconds", number_value(sync)));
            }
            object_value(fields)
        }
        "secondsFromMilliseconds" => {
            number_value(seconds_from_milliseconds(num_field(input, "milliseconds")))
        }
        "busyTickSeconds" => number_value(busy_tick_seconds_of(
            num_field(input, "busyStart"),
            num_field(input, "busyEnd"),
            num_field(input, "guestCpuCount"),
            num_field(input, "guestSeconds"),
            num_field(input, "totalStart"),
            num_field(input, "totalEnd"),
        )),
        "formatCost" => {
            let cost = input.get("cost").expect("the case carries a cost");
            string_value(
                format_cost(
                    num_field(cost, "amount"),
                    str_field(cost, "currency").as_str(),
                )
                .as_str(),
            )
        }
        "summaryLine" => {
            let cost = input.get("cost").map(|value| {
                return HourlyPrice {
                    amount: num_field(value, "amount"),
                    currency: str_field(value, "currency"),
                };
            });
            string_value(
                build_run_summary_line(
                    cost.as_ref(),
                    &created_from(
                        input
                            .get("created")
                            .expect("the case carries a created machine"),
                    ),
                    str_field(input, "provider").as_str(),
                    &usage_from(input.get("usage").expect("the case carries a usage")),
                    container_refs.as_slice(),
                )
                .as_str(),
            )
        }
        "sizeAdvice" => {
            let size = input.get("size").map(|value| {
                return RunMachineSize {
                    vcpus: opt_num_field(value, "vcpus"),
                    memory_gib: opt_num_field(value, "memoryGiB"),
                    name: opt_str_field(value, "name"),
                    hourly_price: None,
                };
            });
            match build_run_size_advice_line(
                size.as_ref(),
                &usage_from(input.get("usage").expect("the case carries a usage")),
            ) {
                Some(line) => object_value(vec![("line", string_value(line.as_str()))]),
                None => object_value(vec![]),
            }
        }
        "memoryKillLine" => match memory_kill_line_if_any(
            opt_num_field(input, "memoryGiB"),
            num_field(input, "memoryKills"),
        ) {
            Some(line) => string_value(line.as_str()),
            None => object_value(vec![("noLine", serde_json::Value::Bool(true))]),
        },
        "normalisedCommand" => {
            let temp_names: Vec<String> = input
                .get("temporaryNames")
                .and_then(|value| return value.as_array())
                .map(|items| {
                    return items
                        .iter()
                        .filter_map(|item| return item.as_str().map(String::from))
                        .collect();
                })
                .unwrap_or_default();
            let temp_refs: Vec<&str> = temp_names.iter().map(|word| return word.as_str()).collect();
            let words: Vec<String> = input
                .get("words")
                .and_then(|value| return value.as_array())
                .map(|items| {
                    return items
                        .iter()
                        .filter_map(|item| return item.as_str().map(String::from))
                        .collect();
                })
                .unwrap_or_default();
            let word_refs: Vec<&str> = words.iter().map(|word| return word.as_str()).collect();
            string_value(
                normalised_command(
                    word_refs.as_slice(),
                    opt_str_field(input, "commit").as_deref(),
                    temp_refs.as_slice(),
                )
                .as_str(),
            )
        }
        "jobKey" => string_value(
            job_key_of(&job_from(input.get("job").expect("the case carries a job"))).as_str(),
        ),
        "jobOfRun" => {
            let temp_names: Vec<String> = input
                .get("temporaryNames")
                .and_then(|value| return value.as_array())
                .map(|items| {
                    return items
                        .iter()
                        .filter_map(|items_item| return items_item.as_str().map(String::from))
                        .collect();
                })
                .unwrap_or_default();
            let temp_refs: Vec<&str> = temp_names.iter().map(|word| return word.as_str()).collect();
            let words: Vec<String> = input
                .get("words")
                .and_then(|value| return value.as_array())
                .map(|items| {
                    return items
                        .iter()
                        .filter_map(|item| return item.as_str().map(String::from))
                        .collect();
                })
                .unwrap_or_default();
            let word_refs: Vec<&str> = words.iter().map(|word| return word.as_str()).collect();
            // The caller walks to the checkout top and runs Git;
            // this case hands both answers in.
            let job = job_of_run(
                str_field(input, "cwd").as_str(),
                str_field(input, "checkoutTop").as_str(),
                word_refs.as_slice(),
                opt_str_field(input, "commit").as_deref(),
                temp_refs.as_slice(),
                opt_str_field(input, "knownRemoteUrl").as_deref(),
                None,
            );
            job_value(&job)
        }
        "anonymousUrl" => match anonymous_remote_url_of(str_field(input, "text").as_str()) {
            Some(url) => object_value(vec![
                ("kind", string_value("anonymous")),
                ("url", string_value(url.as_str())),
            ]),
            None => object_value(vec![("kind", string_value("refused"))]),
        },
        "buildFromUsage" => {
            let created = created_from(
                input
                    .get("created")
                    .expect("the case carries a created machine"),
            );
            let usage = usage_from(input.get("usage").expect("the case carries a usage"));
            let built = build_run_report_from_usage(
                &created,
                &job_from(input.get("job").expect("the case carries a job")),
                str_field(input, "provider").as_str(),
                num_field(input, "status"),
                &usage,
                str_field(input, "date").as_str(),
                container_refs.as_slice(),
            );
            built_value(&built)
        }
        "buildRunReport" => {
            let created = created_from(
                input
                    .get("created")
                    .expect("the case carries a created machine"),
            );
            match build_run_report(
                &created,
                &job_from(input.get("job").expect("the case carries a job")),
                str_field(input, "provider").as_str(),
                num_field(input, "status"),
                num_field(input, "machineCreateMilliseconds"),
                str_field(input, "text").as_str(),
                str_field(input, "date").as_str(),
                container_refs.as_slice(),
            ) {
                Some(built) => built_value(&built),
                None => object_value(vec![("noReport", serde_json::Value::Bool(true))]),
            }
        }
        "recordFile" => {
            let record = record_from(input.get("record").expect("the case carries a record"));
            let existing = input
                .get("existingText")
                .and_then(|value| return value.as_str())
                .unwrap_or("");
            let text = updated_record_file_text(existing, &record.job, &record);
            object_value(vec![
                (
                    "name",
                    string_value(run_record_file_name(&record.job).as_str()),
                ),
                ("text", string_value(text.as_str())),
            ])
        }
        other => panic!("unknown case kind {other}"),
    };
}

/// The built report as a JSON object,
/// in the order the TypeScript report stands in.
fn built_value(
    built: &monochromatic_mvm_run_commit::what_a_run_used_and_cost::BuiltRunReport
) -> serde_json::Value {
    let mut fields: Vec<(&str, serde_json::Value)> = Vec::new();
    if let Some(advice) = &built.advice_line {
        fields.push(("adviceLine", string_value(advice.as_str())));
    }
    fields.push(("record", record_value(&built.record)));
    fields.push(("summaryLine", string_value(built.summary_line.as_str())));
    return object_value(fields);
}

/// Compare the Rust answers with the TypeScript answers for one list of cases.
fn compare(cases: &[Case]) {
    // The TypeScript answers, in case order.
    let from_typescript = typescript_values(cases);
    assert_eq!(from_typescript.len(), cases.len());
    for (index, case) in cases.iter().enumerate() {
        // The case's inputs, as the Rust side reads them.
        let input: serde_json::Value =
            serde_json::from_str(case.json.as_str()).expect("the case JSON must parse");
        // The Rust answer to this case.
        let from_rust = rust_value(case.kind, &input);
        assert_eq!(
            canonical(&from_rust),
            canonical(&from_typescript[index]),
            "case {index} kind {} input {}",
            case.kind,
            case.json
        );
    }
}

/// The synthetic metrics text of the TypeScript unit test,
/// standing for a guest reading and labelled there as made up;
/// this copy keeps that label.
fn synthetic_metrics() -> String {
    return [
        "version=1",
        "start_uptime=100.00",
        "mark_uptime=105.00",
        "end_uptime=135.00",
        "cpu_usage_usec_start=1000000",
        "cpu_usage_usec_end=61000000",
        "proc_busy_start=1000",
        "proc_busy_end=61000",
        "proc_total_start=2000",
        "proc_total_end=122000",
        "proc_cpus=4",
        "highest_processors_centi=350",
        "peak_memory_bytes=536870912",
    ]
    .join("\n");
}

/// What:
///     The guest metrics text is read as the TypeScript reads it,
///     and the memory-kill counts grow as it grows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('parses the synthetic reading and rejects other text', () => { ... });
/// ```
#[test]
fn guest_metrics_text_is_read_as_the_typescript_reads_it() {
    let long_unknown = format!("unknown={}", "x".repeat(200_000));
    let texts = vec![
        synthetic_metrics(),
        String::from("version=2\nstart_uptime=1\nend_uptime=2\n"),
        String::new(),
        String::from("-"),
        String::from("version=1\nstart_uptime=100.00\nend_uptime=105.00\n"),
        String::from("version=1\nstart_uptime=105.00\nend_uptime=100.00\n"),
        String::from("version=2\nversion=1\nstart_uptime=1\nend_uptime=2\n"),
        String::from("version=1\nversion=2\nstart_uptime=1\nend_uptime=2\n"),
        String::from("version=1\nstart_uptime=1\nstart_uptime=3\nend_uptime=2\nend_uptime=4\n"),
        String::from("version=0x1\nstart_uptime=1\nend_uptime=2\n"),
        String::from("version=01\nstart_uptime=1\nend_uptime=2\n"),
        String::from("version=1.0\nstart_uptime=1\nend_uptime=2\n"),
        String::from("version=1.5\nstart_uptime=1\nend_uptime=2\n"),
        String::from(" version = 1 \n start_uptime = 100.00 \n end_uptime = 135.00 \n"),
        String::from("version=1\r\nstart_uptime=100.00\r\nend_uptime=105.00\r\n"),
        String::from("version=1\nstart_uptime=100.00\nend_uptime=105.00\nnote=café ☃ \"quoted\"\n"),
        String::from("version=1\nstart_uptime=10\nend_upt"),
        String::from("no equals here\n-\n=value\nversion\n"),
        String::from("version=1\nstart_uptime=1e999\nend_uptime=2\n"),
        String::from(
            "version=1\nstart_uptime=1\nend_uptime=2\ncpu_usage_usec_start=5000\ncpu_usage_usec_end=4000\n",
        ),
        String::from(
            "version=1\nstart_uptime=1\nend_uptime=2\nhighest_processors_centi=350.5\npeak_memory_bytes=99999999999999999999999\n",
        ),
        String::from(
            "version=1\nstart_uptime=1\nend_uptime=2\nmemory_kill_count_start=bad\nmemory_kill_count_start=3\nmemory_kill_count_end=5\n",
        ),
        String::from(
            "version=1\nstart_uptime=1\nend_uptime=2\nmemory_kill_count_start=3\nmemory_kill_count_start=9\nmemory_kill_count_end=5\n",
        ),
        String::from(
            "version=1\nstart_uptime=1\nend_uptime=2\nmemory_kill_count_start=-3\nmemory_kill_count_end=5.5\n",
        ),
        format!("version=1\n{long_unknown}\nstart_uptime=1\nend_uptime=2\n"),
        String::from("version=1\nstart_uptime=\u{feff}100.00\u{feff}\nend_uptime=105.00\n"),
        String::from(
            "version=1\nstart_uptime=100\nend_uptime=105\nproc_busy_start=1.5\nproc_busy_end=2.5\nproc_total_start=10\nproc_total_end=20\nproc_cpus=2.5\n",
        ),
    ];
    let mut cases: Vec<Case> = Vec::new();
    for text in texts.iter() {
        cases.push(case("parse", &[("text", json_text(text.as_str()))]));
        cases.push(case(
            "memoryKillCounts",
            &[("text", json_text(text.as_str()))],
        ));
    }
    cases.push(case(
        "memoryKills",
        &[("start", String::from("2")), ("end", String::from("3"))],
    ));
    cases.push(case(
        "memoryKills",
        &[("start", String::from("3")), ("end", String::from("3"))],
    ));
    cases.push(case("memoryKills", &[("end", String::from("3"))]));
    cases.push(case(
        "memoryKills",
        &[("start", String::from("1.5")), ("end", String::from("4.5"))],
    ));
    compare(cases.as_slice());
}

/// What:
///     The usage arithmetic,
///     the spans and the tick conversion
///     match the TypeScript arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('computes setup, command, average and highest processors and falls back to proc ticks', () => { ... });
/// ```
#[test]
fn usage_arithmetic_matches_the_typescript_arithmetic() {
    let synthetic = synthetic_metrics();
    let without_cgroup = synthetic
        .lines()
        .filter(|line| return !line.starts_with("cpu_usage_usec_"))
        .collect::<Vec<&str>>()
        .join("\n");
    let marked = [
        "version=1",
        "start_uptime=100.00",
        "checkout_uptime=110.00",
        "mark_uptime=115.00",
        "command_end_uptime=145.00",
        "sync_end_uptime=149.00",
        "end_uptime=149.05",
        "cpu_usage_usec_start=0",
        "cpu_usage_usec_end=30000000",
        "highest_processors_centi=200",
        "peak_memory_bytes=1073741824",
    ]
    .join("\n");
    let zero_span = String::from("version=1\nstart_uptime=50\nend_uptime=50\n");
    let mut cases = vec![
        case(
            "usage",
            &[
                ("text", json_text(synthetic.as_str())),
                ("machineCreateSeconds", String::from("5")),
            ],
        ),
        case(
            "usage",
            &[
                ("text", json_text(without_cgroup.as_str())),
                ("machineCreateSeconds", String::from("0")),
            ],
        ),
        case(
            "usage",
            &[
                ("text", json_text(marked.as_str())),
                ("machineCreateSeconds", String::from("2.5")),
            ],
        ),
        case(
            "usage",
            &[
                ("text", json_text(zero_span.as_str())),
                ("machineCreateSeconds", String::from("-3")),
            ],
        ),
        case(
            "usage",
            &[
                ("text", json_text(String::new().as_str())),
                ("machineCreateSeconds", String::from("5")),
            ],
        ),
    ];
    for (command_end, sync_end, end, mark) in [
        (None, None, 137.0, 105.0),
        (Some(135.0), None, 137.0, 105.0),
        (Some(135.0), Some(139.0), 139.05, 105.0),
        (Some(90.0), Some(95.0), 100.0, 105.0),
        (None, Some(120.0), 137.0, 105.0),
    ] {
        let mut fields = vec![("end", format!("{end}")), ("mark", format!("{mark}"))];
        if let Some(command_end_value) = command_end {
            fields.push(("commandEnd", format!("{command_end_value}")));
        }
        if let Some(sync_end_value) = sync_end {
            fields.push(("syncEnd", format!("{sync_end_value}")));
        }
        cases.push(case(
            "commandSpans",
            fields
                .iter()
                .map(|(name, value)| return (*name, value.clone()))
                .collect::<Vec<(&str, String)>>()
                .as_slice(),
        ));
    }
    cases.push(case(
        "secondsFromMilliseconds",
        &[("milliseconds", String::from("1500"))],
    ));
    cases.push(case(
        "secondsFromMilliseconds",
        &[("milliseconds", String::from("-250"))],
    ));
    cases.push(case(
        "busyTickSeconds",
        &[
            ("busyStart", String::from("1000")),
            ("busyEnd", String::from("61000")),
            ("guestCpuCount", String::from("4")),
            ("guestSeconds", String::from("35")),
            ("totalStart", String::from("2000")),
            ("totalEnd", String::from("122000")),
        ],
    ));
    cases.push(case(
        "busyTickSeconds",
        &[
            ("busyStart", String::from("1000")),
            ("busyEnd", String::from("61000")),
            ("guestCpuCount", String::from("4")),
            ("guestSeconds", String::from("0")),
            ("totalStart", String::from("2000")),
            ("totalEnd", String::from("122000")),
        ],
    ));
    cases.push(case(
        "busyTickSeconds",
        &[
            ("busyStart", String::from("5000")),
            ("busyEnd", String::from("1000")),
            ("guestCpuCount", String::from("2")),
            ("guestSeconds", String::from("10")),
            ("totalStart", String::from("9000")),
            ("totalEnd", String::from("1000")),
        ],
    ));
    compare(cases.as_slice());
}

/// A usage JSON fragment from the synthetic defaults with fields replaced.
/// The replacements are raw JSON numbers or absent (a removed field).
fn usage_fragment(replacements: &[(&str, Option<String>)]) -> String {
    let mut fields: Vec<(&str, String)> = vec![
        ("setupSeconds", String::from("5")),
        ("commandSeconds", String::from("30")),
        ("cpuSeconds", String::from("60")),
        ("averageProcessors", String::from("2")),
        ("highestProcessors", String::from("3.5")),
        ("machineCreateSeconds", String::from("5")),
        ("peakMemoryBytes", String::from("536870912")),
        ("memoryKills", String::from("0")),
    ];
    for (name, value) in replacements.iter() {
        fields.retain(|(field_name, _value)| return field_name != name);
        if let Some(value_text) = value {
            fields.push((name, value_text.clone()));
        }
    }
    return format!(
        "{{{}}}",
        fields
            .iter()
            .map(|(name, value)| return format!("\"{name}\":{value}"))
            .collect::<Vec<String>>()
            .join(",")
    );
}

/// What:
///     The summary line,
///     the cost clause,
///     the size advice and the
///     memory-kill line match the TypeScript lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names kind, size, times, cost and processors on one line', () => { ... });
/// ```
#[test]
fn summary_cost_and_advice_lines_match_the_typescript_lines() {
    let containers = json_texts(&["beam-container", "gcloud-run", "podman"]);
    let full_created = String::from(
        "{\"machineKind\":\"virtual-machine\",\"size\":{\"hourlyPrice\":{\"amount\":0.036,\"currency\":\"USD\"},\"memoryGiB\":8,\"name\":\"spot\",\"vcpus\":4}}",
    );
    let mut cases: Vec<Case> = Vec::new();
    // Summary lines.
    let summary_inputs: Vec<(&str, String, &str)> = vec![
        ("cost", usage_fragment(&[]), full_created.as_str()),
        (
            "unknownCost",
            usage_fragment(&[]),
            "{\"machineKind\":\"container\",\"size\":{\"vcpus\":2}}",
        ),
        ("noSizeNoKindContainerProvider", usage_fragment(&[]), "{}"),
        (
            "roundingTieSecondsAndMemory",
            usage_fragment(&[
                ("setupSeconds", Some(String::from("0.125"))),
                ("commandSeconds", Some(String::from("0.005"))),
                ("peakMemoryBytes", Some(String::from("134217728"))),
            ]),
            "{\"size\":{\"vcpus\":1e21,\"memoryGiB\":2.5}}",
        ),
        (
            "syncNotableWinsOverAfter",
            usage_fragment(&[
                ("afterCommandSeconds", Some(String::from("3"))),
                ("syncSeconds", Some(String::from("4"))),
            ]),
            "{\"machineKind\":\"virtual-machine\",\"size\":{\"vcpus\":2}}",
        ),
        (
            "afterNotableWhenSyncShort",
            usage_fragment(&[
                ("afterCommandSeconds", Some(String::from("2"))),
                ("syncSeconds", Some(String::from("0.5"))),
            ]),
            "{\"machineKind\":\"virtual-machine\",\"size\":{\"vcpus\":2}}",
        ),
        (
            "afterBelowNotable",
            usage_fragment(&[("afterCommandSeconds", Some(String::from("0.999")))]),
            "{\"machineKind\":\"virtual-machine\",\"rental\":\"spot\",\"size\":{\"name\":\"only-name\"}}",
        ),
        (
            "longestSetupTools",
            usage_fragment(&[
                ("machineCreateSeconds", Some(String::from("20"))),
                ("checkoutSeconds", Some(String::from("10"))),
                ("setupSeconds", Some(String::from("330"))),
                ("toolsSeconds", Some(String::from("300"))),
            ]),
            "{\"machineKind\":\"virtual-machine\",\"size\":{\"vcpus\":8}}",
        ),
        (
            "longestSetupNoneWhenSetupEqualsCommand",
            usage_fragment(&[
                ("setupSeconds", Some(String::from("30"))),
                ("commandSeconds", Some(String::from("30"))),
                ("toolsSeconds", Some(String::from("300"))),
            ]),
            "{\"machineKind\":\"virtual-machine\",\"size\":{\"vcpus\":8}}",
        ),
        (
            "longestSetupZeroPart",
            usage_fragment(&[
                ("setupSeconds", Some(String::from("10"))),
                ("commandSeconds", Some(String::from("5"))),
                ("machineCreateSeconds", Some(String::from("0"))),
            ]),
            "{\"machineKind\":\"virtual-machine\"}",
        ),
        (
            "fractionalVcpus",
            usage_fragment(&[]),
            "{\"size\":{\"vcpus\":2.5,\"memoryGiB\":8}}",
        ),
    ];
    for (_label, usage, created) in summary_inputs.iter() {
        cases.push(case(
            "summaryLine",
            &[
                (
                    "cost",
                    String::from("{\"amount\":0.0042,\"currency\":\"USD\"}"),
                ),
                ("created", String::from(*created)),
                ("provider", json_text("beam")),
                ("usage", usage.clone()),
                ("containerProviders", containers.clone()),
            ],
        ));
    }
    // The same summary without a cost, and with the provider deciding the kind.
    cases.push(case(
        "summaryLine",
        &[
            ("created", String::from("{}")),
            ("provider", json_text("podman")),
            ("usage", usage_fragment(&[])),
            ("containerProviders", containers.clone()),
        ],
    ));
    cases.push(case(
        "summaryLine",
        &[
            ("created", String::from("{}")),
            ("provider", json_text("custom-x")),
            ("usage", usage_fragment(&[])),
            ("containerProviders", containers.clone()),
        ],
    ));
    cases.push(case(
        "summaryLine",
        &[
            ("created", String::from("{}")),
            ("provider", json_text("custom-x")),
            ("usage", usage_fragment(&[])),
            ("containerProviders", String::from("[]")),
        ],
    ));
    // Costs.
    for amount in [
        "0.0042",
        "0.01",
        "0.0099999",
        "1.005",
        "0",
        "-1.5",
        "123456.7891",
    ] {
        cases.push(case(
            "formatCost",
            &[(
                "cost",
                format!("{{\"amount\":{amount},\"currency\":\"USD\"}}"),
            )],
        ));
    }
    cases.push(case(
        "formatCost",
        &[("cost", String::from("{\"amount\":0.5,\"currency\":\"€\"}"))],
    ));
    // Size advice.
    for (size, usage) in [
        (
            String::from("{\"vcpus\":4}"),
            usage_fragment(&[
                ("averageProcessors", Some(String::from("3.2"))),
                ("highestProcessors", Some(String::from("4"))),
            ]),
        ),
        (
            String::from("{\"vcpus\":4}"),
            usage_fragment(&[
                ("averageProcessors", Some(String::from("3.19"))),
                ("highestProcessors", Some(String::from("3"))),
            ]),
        ),
        (
            String::from("{\"vcpus\":4}"),
            usage_fragment(&[
                ("averageProcessors", Some(String::from("0.5"))),
                ("highestProcessors", Some(String::from("2"))),
            ]),
        ),
        (
            String::from("{\"vcpus\":1}"),
            usage_fragment(&[
                ("averageProcessors", Some(String::from("0.1"))),
                ("highestProcessors", Some(String::from("0.2"))),
            ]),
        ),
        (
            String::from("{\"vcpus\":3}"),
            usage_fragment(&[
                ("averageProcessors", Some(String::from("0.1"))),
                ("highestProcessors", Some(String::from("1"))),
            ]),
        ),
        (String::from("{\"vcpus\":0.5}"), usage_fragment(&[])),
        (
            String::from("{\"vcpus\":4}"),
            usage_fragment(&[
                ("averageProcessors", Some(String::from("3.5"))),
                ("highestProcessors", Some(String::from("1"))),
            ]),
        ),
    ] {
        cases.push(case("sizeAdvice", &[("size", size), ("usage", usage)]));
    }
    cases.push(case("sizeAdvice", &[("usage", usage_fragment(&[]))]));
    // Memory-kill lines.
    cases.push(case(
        "memoryKillLine",
        &[
            ("memoryGiB", String::from("2")),
            ("memoryKills", String::from("1")),
        ],
    ));
    cases.push(case(
        "memoryKillLine",
        &[
            ("memoryGiB", String::from("2.5")),
            ("memoryKills", String::from("3")),
        ],
    ));
    cases.push(case(
        "memoryKillLine",
        &[("memoryKills", String::from("1"))],
    ));
    cases.push(case(
        "memoryKillLine",
        &[
            ("memoryGiB", String::from("0")),
            ("memoryKills", String::from("2")),
        ],
    ));
    cases.push(case(
        "memoryKillLine",
        &[
            ("memoryGiB", String::from("2")),
            ("memoryKills", String::from("0")),
        ],
    ));
    compare(cases.as_slice());
}

/// A JSON array of quoted texts.
fn json_texts(texts: &[&str]) -> String {
    return format!(
        "[{}]",
        texts
            .iter()
            .map(|text| return json_text(text))
            .collect::<Vec<String>>()
            .join(",")
    );
}

/// Build the checkout fixture the job cases stand in:
/// a top folder holding a `.git` file,
/// and a nested package folder below it.
fn checkout_fixture() -> (String, String) {
    // The fresh root for this test, under the empty home's temporary folder.
    let scratch = std::env::var("TMPDIR").unwrap_or_default();
    // This case's own folder.
    let root = format!("{scratch}/job-fixture-{}", std::process::id());
    // The nested package folder of the fixture.
    let nested = format!("{root}/package/mvm/cli");
    std::fs::create_dir_all(nested.as_str()).expect("the fixture folders must be made");
    std::fs::write(format!("{root}/.git"), "gitdir: elsewhere\n")
        .expect("the fixture marker must be written");
    return (root, nested);
}

/// What:
///     Jobs are named as the TypeScript names them:
///     commands normalized,
///     keys derived,
///     remotes anonymized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('removes full and short commit hashes and temporary machine names', () => { ... });
/// ```
#[test]
fn jobs_are_named_as_the_typescript_names_them() {
    let commit40 = "a".repeat(40);
    let mut cases: Vec<Case> = Vec::new();
    let normalised_inputs: Vec<(&str, String)> = vec![
        (
            "commitAndMachine",
            format!(
                "{{\"commit\":{},\"temporaryNames\":{},\"words\":{}}}",
                json_text(commit40.as_str()),
                json_texts(&["wt-e1a2b3c4"]),
                json_texts(&[
                    "git",
                    "show",
                    commit40.as_str(),
                    "and",
                    &commit40[..7],
                    "in",
                    "mvm-wt-e1a2b3c4",
                ])
            ),
        ),
        (
            "unknownFullHash",
            format!(
                "{{\"words\":{}}}",
                json_texts(&["show", &"b".repeat(40), &"c".repeat(64)])
            ),
        ),
        (
            "overlongHashRunKept",
            format!(
                "{{\"words\":{}}}",
                json_texts(&[&"d".repeat(65), &"e".repeat(39)])
            ),
        ),
        (
            "uppercaseHashKept",
            format!("{{\"words\":{}}}", json_texts(&["show", &"A".repeat(40)])),
        ),
        (
            "hashInsideWordKept",
            format!(
                "{{\"words\":{}}}",
                json_texts(&[&format!("x{}y", "f".repeat(40))])
            ),
        ),
        (
            "shortCommitAlone",
            format!(
                "{{\"commit\":{},\"words\":{}}}",
                json_text("abc1234"),
                json_texts(&["show", "abc123", "abc1234", "abc12345"])
            ),
        ),
        (
            "tinyCommitKept",
            format!(
                "{{\"commit\":{},\"words\":{}}}",
                json_text("abc"),
                json_texts(&["show", "abc"])
            ),
        ),
        (
            "temporaryNameWithDot",
            format!(
                "{{\"temporaryNames\":{},\"words\":{}}}",
                json_texts(&["wt-a.b"]),
                json_texts(&["run", "wt-a.b", "wt-aXb", "mvm-wt-a.b"])
            ),
        ),
        (
            "generatedMachineNames",
            format!(
                "{{\"words\":{}}}",
                json_texts(&[
                    "run",
                    "ephemeral-0123abcd",
                    "mvm-ephemeral-0123abcd",
                    "wt-deadbeef",
                    "wt-DEADBEEF",
                    "wt-0123abcde",
                    "xwt-deadbeef",
                    "-",
                    "café",
                ])
            ),
        ),
        ("emptyWords", String::from("{\"words\":[]}")),
        ("loneDash", format!("{{\"words\":{}}}", json_texts(&["-"]))),
        (
            "newlineInWord",
            format!("{{\"words\":{}}}", format!("[\"one\\ntwo\"]")),
        ),
    ];
    for (_label, input) in normalised_inputs.iter() {
        cases.push(Case {
            kind: "normalisedCommand",
            json: input.clone(),
        });
    }
    // Job keys.
    for job in [
        String::from(
            "{\"repository\":\"https://example.invalid/owner/repo.git\",\"packageFolder\":\".\",\"command\":\"uname\"}",
        ),
        "{\"repository\":\"café \\\"quoted\\\"\",\"packageFolder\":\"pkg\\\\x\",\"command\":\"line1\\nline2 ☃\"}".to_string(),
        String::from("{\"repository\":\"\",\"packageFolder\":\"\",\"command\":\"\"}"),
    ] {
        cases.push(case("jobKey", &[("job", job)]));
    }
    // Jobs from a fixture checkout, with the remote handed in.
    let (top, nested) = checkout_fixture();
    cases.push(case(
        "jobOfRun",
        &[
            ("cwd", json_text(nested.as_str())),
            ("checkoutTop", json_text(top.as_str())),
            (
                "knownRemoteUrl",
                json_text("https://example.invalid/owner/repo.git"),
            ),
            ("words", json_texts(&["git", "show", &"b".repeat(40)])),
        ],
    ));
    cases.push(case(
        "jobOfRun",
        &[
            ("cwd", json_text(top.as_str())),
            ("checkoutTop", json_text(top.as_str())),
            (
                "knownRemoteUrl",
                json_text("https://example.invalid/owner/repo.git"),
            ),
            ("words", json_texts(&["true"])),
        ],
    ));
    // Anonymous remote URLs, read from a real Node run of the TypeScript reader.
    for url in [
        "git@example.invalid:owner/repo.git",
        "https://user:pass@example.invalid:8443/owner/repo.git?x=1#frag",
        "http://user@example.invalid:80/owner/repo.git",
        "http://example.invalid:8080/owner/repo.git",
        "ssh://git@example.invalid:2222/owner/repo.git",
        "git://example.invalid/owner/repo.git",
        "HTTPS://EXAMPLE.INVALID/Owner/Repo.git",
        "file:///owner/repo.git",
        "/owner/repo.git",
        "../repo.git",
        "",
        "   ",
        "https://example.invalid/",
        "https://example.invalid",
        "example.invalid:owner/repo.git",
        "user@host:/abs/path.git",
        "host:path",
        "host:",
        "https://example.invalid/owner/repo.git\n",
    ] {
        cases.push(case("anonymousUrl", &[("text", json_text(url))]));
    }
    compare(cases.as_slice());
    // The fallback a caller reaches by handing in Git's answer,
    // which the TypeScript reaches by starting Git itself,
    // so it stands here as a direct Rust check and not a comparison.
    let (top, nested) = checkout_fixture();
    let from_git_answer = job_of_run(
        nested.as_str(),
        top.as_str(),
        &["true"],
        None,
        &[],
        None,
        Some((0, "git@fallback.invalid:owner/repo.git\n")),
    );
    assert_eq!(
        from_git_answer.repository,
        "https://fallback.invalid/owner/repo.git"
    );
    assert_eq!(from_git_answer.package_folder, "package/mvm/cli");
    let from_failed_git = job_of_run(
        nested.as_str(),
        top.as_str(),
        &["true"],
        None,
        &[],
        Some(""),
        Some((128, "fatal: not a git repository\n")),
    );
    assert_eq!(
        from_failed_git.repository,
        top.rsplit('/').next().unwrap_or_default()
    );
    let from_known = job_of_run(
        top.as_str(),
        top.as_str(),
        &["true"],
        None,
        &[],
        Some("https://known.invalid/r.git"),
        Some((0, "git@ignored.invalid:o/r.git\n")),
    );
    assert_eq!(from_known.repository, "https://known.invalid/r.git");
    assert_eq!(from_known.package_folder, ".");
}

/// What:
///     The built report and the record file
///     match the TypeScript report and record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps only the newest records of each job and publishes a whole JSON file', () => { ... });
/// ```
#[test]
fn reports_and_records_match_the_typescript_reports_and_records() {
    let containers = json_texts(&["beam-container", "gcloud-run", "podman"]);
    let date = "2026-01-01T00:00:00.000Z";
    let job_json = String::from(
        "{\"command\":\"true\",\"packageFolder\":\".\",\"repository\":\"https://example.invalid/owner/repo.git\"}",
    );
    let usage = usage_fragment(&[("afterCommandSeconds", Some(String::from("0.2")))]);
    let mut cases: Vec<Case> = Vec::new();
    // Built from usage, with a price, a rental and no kind of its own.
    cases.push(case(
        "buildFromUsage",
        &[
            (
                "created",
                String::from("{\"rental\":\"spot\",\"size\":{\"hourlyPrice\":{\"amount\":0.036,\"currency\":\"USD\"},\"memoryGiB\":8,\"name\":\"spot\",\"vcpus\":4}}"),
            ),
            ("date", json_text(date)),
            ("job", job_json.clone()),
            ("provider", json_text("custom-x")),
            ("status", String::from("0")),
            ("usage", usage.clone()),
            ("containerProviders", containers.clone()),
        ],
    ));
    // Built from usage, with no size at all and no price.
    cases.push(case(
        "buildFromUsage",
        &[
            ("created", String::from("{\"machineKind\":\"container\"}")),
            ("date", json_text(date)),
            ("job", job_json.clone()),
            ("provider", json_text("podman")),
            ("status", String::from("7")),
            ("usage", usage.clone()),
            ("containerProviders", containers.clone()),
        ],
    ));
    // Built from usage, with an empty size object.
    cases.push(case(
        "buildFromUsage",
        &[
            (
                "created",
                String::from("{\"machineKind\":\"virtual-machine\",\"size\":{}}"),
            ),
            ("date", json_text(date)),
            ("job", job_json.clone()),
            ("provider", json_text("beam")),
            ("status", String::from("0")),
            ("usage", usage.clone()),
            ("containerProviders", containers.clone()),
        ],
    ));
    // Built from metrics text, readable and unreadable.
    cases.push(case(
        "buildRunReport",
        &[
            (
                "created",
                String::from("{\"machineKind\":\"virtual-machine\",\"size\":{\"vcpus\":4}}"),
            ),
            ("date", json_text(date)),
            ("job", job_json.clone()),
            ("machineCreateMilliseconds", String::from("5000")),
            ("provider", json_text("beam")),
            ("status", String::from("0")),
            ("text", json_text(synthetic_metrics().as_str())),
            ("containerProviders", containers.clone()),
        ],
    ));
    cases.push(case(
        "buildRunReport",
        &[
            (
                "created",
                String::from("{\"machineKind\":\"virtual-machine\",\"size\":{\"vcpus\":4}}"),
            ),
            ("date", json_text(date)),
            ("job", job_json.clone()),
            ("machineCreateMilliseconds", String::from("5000")),
            ("provider", json_text("beam")),
            ("status", String::from("0")),
            ("text", json_text("-")),
            ("containerProviders", containers.clone()),
        ],
    ));
    // One record to save, in the shape a finished run saved.
    let record = RunRecord {
        command_seconds: 1.0,
        cost: Some(HourlyPrice {
            amount: 0.0001,
            currency: String::from("USD"),
        }),
        date: String::from(date),
        job: RunJob {
            repository: String::from("https://example.invalid/owner/repo.git"),
            package_folder: String::from("."),
            command: String::from("true"),
        },
        kind: String::from("virtual-machine"),
        provider: String::from("beam"),
        rental: None,
        size: Some(RecordSize {
            vcpus: Some(2.0),
            memory_gib: Some(4.0),
            name: Some(String::from("spot")),
        }),
        setup_seconds: 1.0,
        status: 0.0,
        usage: synthetic_usage(),
        version: 1,
    };
    let record_json = record_value(&record).to_string();
    let existing_one = format!(
        "{{\"version\":1,\"job\":{},\"records\":[{}]}}\n",
        job_json,
        record_value(&{
            let mut older = RunRecord {
                status: 3.0,
                ..record.clone()
            };
            older.date = String::from("2025-12-31T00:00:00.000Z");
            older
        })
        .to_string()
    );
    let existing_foreign = format!(
        "{{\"version\":1,\"job\":{{\"command\":\"other\",\"packageFolder\":\".\",\"repository\":\"https://example.invalid/owner/repo.git\"}},\"records\":[{}]}}\n",
        record_value(&record).to_string()
    );
    let mixed_records = format!(
        "{{\"version\":1,\"records\":[{recordless},{},{},42,{same}]}}\n",
        record_value(&record).to_string(),
        format!("{{\"command\":1,\"packageFolder\":\".\",\"repository\":\"x\"}}"),
        recordless = "{\"commandSeconds\":9,\"date\":\"d\"}",
        same = record_value(&record).to_string(),
    );
    let mut twenty = String::from("{\"version\":1,\"job\":");
    twenty.push_str(job_json.as_str());
    twenty.push_str(",\"records\":[");
    for index in 0..20 {
        let mut one = record.clone();
        one.status = f64::from(index);
        if index > 0 {
            twenty.push(',');
        }
        twenty.push_str(record_value(&one).to_string().as_str());
    }
    twenty.push_str("]}\n");
    for (label, existing) in [
        ("absent", None),
        ("empty", Some(String::new())),
        ("oneSameJob", Some(existing_one.clone())),
        ("foreignJob", Some(existing_foreign)),
        ("malformed", Some(String::from("{"))),
        ("mixedRecords", Some(mixed_records)),
        ("twentyKept", Some(twenty.clone())),
        ("recordsNotArray", Some(String::from("{\"records\":{}}"))),
        ("topArray", Some(String::from("[]"))),
    ] {
        let _ = label;
        let mut fields = vec![("record", record_json.clone())];
        if let Some(existing_text) = existing {
            fields.push(("existingText", json_text(existing_text.as_str())));
        }
        cases.push(case("recordFile", fields.as_slice()));
    }
    compare(cases.as_slice());
    // The typed reader over the same file texts, checked directly:
    // the TypeScript reader answers raw records,
    // and only the records of the asked job stand in them.
    let job = record.job.clone();
    let kept = records_from_text(&job, existing_one.as_str());
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].status, 3.0);
    let custom = build_run_summary_line(
        None,
        &CreatedMachineFacts {
            machine_kind: None,
            rental: None,
            size: None,
        },
        "custom-x",
        &synthetic_usage(),
        &["custom-x"],
    );
    assert!(custom.contains(": container;"));
    assert!(records_from_text(&job, "{").is_empty());
    assert_eq!(
        run_record_file_name(&job),
        format!("{}.json", job_key_of(&job))
    );
}
