//! What:
//!     Compares the Rust answers of `which_provider_meets_a_need` with today's
//!     TypeScript functions for every provider,
//!     every need,
//!     every rental kind and hostile words.
//! Why:
//!     One Node start answers the whole case list from the TypeScript files in `package/mvm/cli/src/backend`,
//!     and the Rust functions must give the same answers,
//!     refusals and order.

// What: `#![cfg(unix)]` builds this test only where Node runs as today.
// Why:  the comparison starts Node, which the hand-over uses on Unix.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the Rust answers this test compares.
use monochromatic_mvm::which_provider_meets_a_need::{
    disk_size_providers,
    machine_kind,
    memory_for_a_rented_machine,
    provider_offers::RentalKind,
    rental_kind,
    which_providers_meet_a_need,
};

/// Import the process builder that starts the one Node process and the JSON value type the cases travel as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// const input = JSON.parse(text);
/// ```
use serde_json::{
    Map,
    Value,
};
use std::io::Write as _;
use std::process::{
    Command,
    Stdio,
};

/// Every package-system need today's program knows.
const SYSTEM_NEEDS: [&str; 3] = ["desktop", "pinned-tools", "qml"];

/// Every provider word today's program knows.
const PROVIDERS: [&str; 13] = [
    "aws",
    "beam",
    "beam-container",
    "gcloud",
    "gcloud-run",
    "hetzner",
    "hyper-v",
    "libvirt",
    "auto",
    "ovh",
    "podman",
    "utm",
    "windows-sandbox",
];

/// One JSON text value.
fn text(value: &str) -> Value {
    return Value::String(String::from(value));
}

/// A JSON list of strings from borrowed words.
fn str_list(words: &[&str]) -> Value {
    return Value::Array(words.iter().map(|word| return text(word)).collect());
}

/// A JSON list of strings from owned words.
fn word_list(words: &[String]) -> Value {
    return Value::Array(words.iter().map(|word| return text(word)).collect());
}

/// A JSON list holding one word.
fn one(word: &str) -> Value {
    return Value::Array(vec![text(word)]);
}

/// A JSON object from field pairs.
fn obj(fields: &[(&str, Value)]) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (name, value) in fields {
        map.insert(String::from(*name), value.clone());
    }
    return Value::Object(map);
}

/// One case object with its kind and fields.
fn case(
    kind: &str,
    fields: Vec<(&str, Value)>,
) -> Value {
    let mut map: Map<String, Value> = Map::new();
    map.insert(String::from("kind"), text(kind));
    for (name, value) in fields {
        map.insert(String::from(name), value);
    }
    return Value::Object(map);
}

/// Words that name no provider or need,
/// hostile in shape.
fn hostile_words() -> Vec<String> {
    let mut words: Vec<String> = [
        "",
        "-",
        "--backend beam",
        "BEAM",
        " beam",
        "beam ",
        "kvm\n",
        "say \"hi\"",
        "back\\slash",
        "é🚀漢字",
        "\t",
        "nope",
    ]
    .iter()
    .map(|word| return String::from(*word))
    .collect();
    words.push("x".repeat(5000));
    return words;
}

/// Known words followed by the hostile ones.
fn all_words(known: &[&str]) -> Vec<String> {
    let mut words: Vec<String> = known
        .iter()
        .map(|word| return String::from(*word))
        .collect();
    words.extend(hostile_words());
    return words;
}

/// One rental word as the enum,
/// for cases that name a valid kind.
fn rental(word: &str) -> RentalKind {
    return match word {
        "spot" => RentalKind::Spot,
        _ => RentalKind::OnDemand,
    };
}

/// Build the whole case list the one Node start answers.
fn cases() -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let providers: Vec<String> = PROVIDERS
        .iter()
        .map(|word| return String::from(*word))
        .collect();
    let providers_value: Value = word_list(&providers);
    let mut known_needs: Vec<&str> = machine_kind::VIRTUAL_MACHINE_NEEDS.to_vec();
    known_needs.extend(SYSTEM_NEEDS);
    let needs: Vec<String> = all_words(known_needs.as_slice());
    let providers_all: Vec<String> = all_words(&PROVIDERS);
    for need in &needs {
        out.push(case(
            "providers_without_the_need",
            vec![("needs", one(need)), ("providers", providers_value.clone())],
        ));
    }
    for provider in &providers_all {
        for need in [
            "kvm",
            "graphics-card",
            "own-kernel",
            "desktop",
            "pinned-tools",
            "qml",
        ] {
            out.push(case(
                "providers_without_the_need",
                vec![("needs", one(need)), ("providers", one(provider))],
            ));
            out.push(case(
                "refuse_need",
                vec![("needs", one(need)), ("provider", text(provider))],
            ));
        }
        out.push(case(
            "refuse_need",
            vec![
                ("needs", Value::Array(Vec::new())),
                ("provider", text(provider)),
            ],
        ));
    }
    let reversed: Vec<&str> = machine_kind::VIRTUAL_MACHINE_NEEDS
        .iter()
        .rev()
        .copied()
        .collect();
    let all_needs: Vec<&str> = machine_kind::VIRTUAL_MACHINE_NEEDS.to_vec();
    for need_list in [
        vec!["kvm", "graphics-card"],
        vec!["graphics-card", "kvm"],
        all_needs,
        reversed,
        vec!["kvm", "kvm"],
        vec!["own-kernel", "kvm", "graphics-card"],
        vec!["desktop", "pinned-tools", "qml"],
        vec!["qml", "desktop"],
    ] {
        out.push(case(
            "providers_without_the_need",
            vec![
                ("needs", str_list(&need_list)),
                ("providers", providers_value.clone()),
            ],
        ));
        for provider in ["beam", "hetzner"] {
            out.push(case(
                "refuse_need",
                vec![
                    ("needs", str_list(&need_list)),
                    ("provider", text(provider)),
                ],
            ));
        }
        out.push(case("machine_kind", vec![("needs", str_list(&need_list))]));
        out.push(case(
            "validate_needs",
            vec![("needs", str_list(&need_list))],
        ));
    }
    for provider_list in [
        vec![],
        vec!["beam"],
        vec!["beam", "beam", "gcloud"],
        vec!["hetzner", "beam"],
        vec!["nope", "beam"],
    ] {
        out.push(case(
            "providers_without_the_need",
            vec![
                ("needs", str_list(&["kvm", "graphics-card"])),
                ("providers", str_list(&provider_list)),
            ],
        ));
        out.push(case(
            "providers_without_disk",
            vec![
                ("disk_gib", Value::from(100)),
                ("providers", str_list(&provider_list)),
            ],
        ));
    }
    out.push(case(
        "providers_without_the_need",
        vec![
            ("needs", Value::Array(Vec::new())),
            ("providers", providers_value.clone()),
        ],
    ));
    out.push(case(
        "machine_kind",
        vec![("needs", Value::Array(Vec::new()))],
    ));
    out.push(case("machine_kind", vec![("needs", one("nope"))]));
    out.push(case(
        "validate_needs",
        vec![("needs", Value::Array(Vec::new()))],
    ));
    for word in &needs {
        out.push(case("is_need", vec![("value", text(word))]));
        out.push(case(
            "validate_needs",
            vec![("needs", str_list(&["kvm", word]))],
        ));
        out.push(case("machine_kind", vec![("needs", one(word))]));
    }
    out.push(case("needs_list", vec![]));
    out.push(case("rental_kinds", vec![]));
    // Disk size: absent, zero, fractional and negative still count as asked.
    for disk in [
        Value::Null,
        Value::from(0),
        Value::from(100),
        Value::from(-1.5),
        Value::from(0.5),
    ] {
        out.push(case(
            "providers_without_disk",
            vec![
                ("disk_gib", disk.clone()),
                ("providers", providers_value.clone()),
            ],
        ));
        for provider in &providers_all {
            out.push(case(
                "refuse_disk",
                vec![("disk_gib", disk.clone()), ("provider", text(provider))],
            ));
        }
    }
    // Rental words from the command line.
    for no_spot in [false, true] {
        for asked in [
            Value::Null,
            text("spot"),
            text("on-demand"),
            text("preemptible"),
            text(""),
            text("SPOT"),
        ] {
            out.push(case(
                "rental_of_cli",
                vec![("no_spot", Value::Bool(no_spot)), ("rental", asked.clone())],
            ));
        }
    }
    for provider in &providers_all {
        for word in ["spot", "on-demand"] {
            out.push(case(
                "sells_rental",
                vec![("backend", text(provider)), ("rental", text(word))],
            ));
            out.push(case(
                "refuse_spot_on_demand",
                vec![("backend", text(provider)), ("rental", text(word))],
            ));
        }
        out.push(case(
            "refuse_rents_nothing",
            vec![
                ("backend", text(provider)),
                ("rental", text("spot")),
                ("runs_on", text("on this computer")),
            ],
        ));
        out.push(case(
            "refuse_rents_nothing",
            vec![
                ("backend", text(provider)),
                ("rental", text("on-demand")),
                ("runs_on", text("on the Mac")),
            ],
        ));
    }
    for word in &hostile_words() {
        out.push(case(
            "refuse_rents_nothing",
            vec![
                ("backend", text(word)),
                ("rental", text("spot")),
                ("runs_on", text(word)),
            ],
        ));
        for asked in ["spot", "on-demand"] {
            out.push(case(
                "refuse_beside_source",
                vec![("rental", text(asked)), ("source", text(word))],
            ));
        }
    }
    for model in ["SPOT", "STANDARD", "spot", "", "anything"] {
        out.push(case("rental_of_gcloud_model", vec![("model", text(model))]));
    }
    for tier in ["spot", "shared", "performance", "", "SPOT"] {
        out.push(case("rental_of_beam_tier", vec![("tier", text(tier))]));
    }
    for word in ["spot", "on-demand"] {
        out.push(case("gcloud_model_of_rental", vec![("rental", text(word))]));
        out.push(case("no_rented_place", vec![("rental", text(word))]));
    }
    // The command refusal: a source beside rental, then places that rent nothing.
    for kind in &providers_all {
        for asked in [Value::Null, text("spot"), text("on-demand")] {
            for (cmd, from) in [
                ("create", Value::Null),
                ("create", text("dev-01")),
                ("run", text("dev-01")),
            ] {
                out.push(case(
                    "refuse_for_command",
                    vec![
                        ("cmd", text(cmd)),
                        ("from", from.clone()),
                        ("rental", asked.clone()),
                        ("backend_kind", text(kind)),
                    ],
                ));
            }
        }
    }
    // Memory for processors: named memory wins, else two per processor.
    for vcpus in [0.0, 1.0, 4.0, 8.0, 2.5, -1.0, 1000.0] {
        for memory in [
            Value::Null,
            Value::from(4),
            Value::from(0),
            Value::from(0.5),
        ] {
            out.push(case(
                "memory",
                vec![
                    ("memory_gib", memory.clone()),
                    ("vcpus", Value::from(vcpus)),
                ],
            ));
        }
    }
    return out;
}

/// A memory number as JSON gives it:
/// whole numbers stay whole.
fn memory_number(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 {
        return Value::from(value as i64);
    }
    return Value::from(value);
}

/// The words of a list field.
fn words_in(
    case_value: &Value,
    name: &str,
) -> Vec<String> {
    let Some(value) = case_value.get(name) else {
        return Vec::new();
    };
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    return items
        .iter()
        .map(|item| return String::from(item.as_str().unwrap_or("")))
        .collect();
}

/// The text of a text field.
fn text_in(
    case_value: &Value,
    name: &str,
) -> String {
    return String::from(case_value.get(name).and_then(Value::as_str).unwrap_or(""));
}

/// The optional number of a field.
fn number_in(
    case_value: &Value,
    name: &str,
) -> Option<f64> {
    return case_value.get(name).and_then(Value::as_f64);
}

/// A successful answer in Node's shape.
fn ok(value: Value) -> Value {
    return obj(&[("ok", Value::Bool(true)), ("value", value)]);
}

/// A failed answer in Node's shape.
fn fail(error: String) -> Value {
    return obj(&[("ok", Value::Bool(false)), ("error", text(&error))]);
}

/// A refusal outcome in Node's shape.
fn outcome(result: Result<(), String>) -> Value {
    return match result {
        Ok(()) => ok(Value::Null),
        Err(error) => fail(error),
    };
}

/// Provider-and-sentence pairs as JSON arrays.
fn pairs(rows: Vec<(String, String)>) -> Value {
    return Value::Array(
        rows.iter()
            .map(|row| return Value::Array(vec![text(&row.0), text(&row.1)]))
            .collect(),
    );
}

/// The Rust answer to one case,
/// in the shape the Node script answers.
fn rust_answer(case_value: &Value) -> Value {
    let need_words: Vec<String> = words_in(case_value, "needs");
    let need_slice: Vec<&str> = need_words.iter().map(String::as_str).collect();
    let provider_words: Vec<String> = words_in(case_value, "providers");
    let provider_slice: Vec<&str> = provider_words.iter().map(String::as_str).collect();
    let kind: &str = case_value.get("kind").and_then(Value::as_str).unwrap_or("");
    // What: the answer of the one Rust function the case kind names.
    // Why:  the Node script answers the same kind from today's function.
    return match kind {
        "providers_without_the_need" => ok(pairs(
            which_providers_meet_a_need::providers_without_the_need(
                need_slice.as_slice(),
                provider_slice.as_slice(),
            ),
        )),
        "refuse_need" => outcome(
            which_providers_meet_a_need::refuse_a_need_the_provider_lacks(
                need_slice.as_slice(),
                text_in(case_value, "provider").as_str(),
            ),
        ),
        "refuse_disk" => outcome(disk_size_providers::refuse_disk_size_on_provider(
            number_in(case_value, "disk_gib"),
            text_in(case_value, "provider").as_str(),
        )),
        "providers_without_disk" => ok(pairs(disk_size_providers::providers_without_disk_size(
            number_in(case_value, "disk_gib"),
            provider_slice.as_slice(),
        ))),
        "is_need" => ok(Value::Bool(machine_kind::is_virtual_machine_need(
            text_in(case_value, "value").as_str(),
        ))),
        "validate_needs" => {
            match machine_kind::validate_virtual_machine_needs(need_slice.as_slice()) {
                Ok(valid) => ok(word_list(&valid)),
                Err(error) => fail(error),
            }
        }
        "machine_kind" => ok(text(
            machine_kind::machine_kind_for_needs(need_slice.as_slice()).as_str(),
        )),
        "needs_list" => ok(str_list(machine_kind::VIRTUAL_MACHINE_NEEDS)),
        "rental_kinds" => ok(str_list(rental_kind::RENTAL_KINDS)),
        "rental_of_cli" => {
            let no_spot: bool = case_value
                .get("no_spot")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            match rental_kind::rental_of_cli_options(
                no_spot,
                case_value.get("rental").and_then(Value::as_str),
            ) {
                Ok(Some(word)) => ok(text(word.as_str())),
                Ok(None) => ok(Value::Null),
                Err(error) => fail(error),
            }
        }
        "sells_rental" => ok(Value::Bool(rental_kind::backend_sells_rental(
            text_in(case_value, "backend").as_str(),
            rental(text_in(case_value, "rental").as_str()),
        ))),
        "rental_of_gcloud_model" => ok(text(
            rental_kind::rental_of_gcloud_model(text_in(case_value, "model").as_str()).as_str(),
        )),
        "gcloud_model_of_rental" => ok(text(rental_kind::gcloud_model_of_rental(rental(
            text_in(case_value, "rental").as_str(),
        )))),
        "rental_of_beam_tier" => ok(text(
            rental_kind::rental_of_beam_tier(text_in(case_value, "tier").as_str()).as_str(),
        )),
        "no_rented_place" => ok(text(&rental_kind::no_rented_place_is_left_reason(rental(
            text_in(case_value, "rental").as_str(),
        )))),
        "refuse_rents_nothing" => {
            outcome(rental_kind::refuse_rental_of_backend_that_rents_nothing(
                text_in(case_value, "backend").as_str(),
                rental(text_in(case_value, "rental").as_str()),
                text_in(case_value, "runs_on").as_str(),
            ))
        }
        "refuse_spot_on_demand" => outcome(rental_kind::refuse_spot_on_on_demand_backend(
            text_in(case_value, "backend").as_str(),
            rental(text_in(case_value, "rental").as_str()),
        )),
        "refuse_beside_source" => outcome(rental_kind::refuse_rental_beside_source(
            rental(text_in(case_value, "rental").as_str()),
            text_in(case_value, "source").as_str(),
        )),
        "refuse_for_command" => outcome(rental_kind::refuse_rental_for_the_command(
            text_in(case_value, "cmd").as_str(),
            case_value.get("from").and_then(Value::as_str),
            case_value.get("rental").and_then(Value::as_str).map(rental),
            text_in(case_value, "backend_kind").as_str(),
        )),
        "memory" => ok(memory_number(
            memory_for_a_rented_machine::memory_gib_for_processors(
                number_in(case_value, "memory_gib"),
                number_in(case_value, "vcpus").unwrap_or(0.0),
            ),
        )),
        _ => fail(format!("unknown case kind {kind}")),
    };
}

/// Start Node once and answer every case from today's TypeScript files.
fn typescript_answers(all_cases: &[Value]) -> Vec<Value> {
    let backend: std::path::PathBuf =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/backend");
    let script: &str = concat!(
        "const { readFileSync } = await import('node:fs');\n",
        "const { pathToFileURL } = await import('node:url');\n",
        "const load = async (path) => await import(pathToFileURL(path).href);\n",
        "const which = await load(process.env.WP_NEED_TS);\n",
        "const disk = await load(process.env.WP_DISK_TS);\n",
        "const machine = await load(process.env.WP_MACHINE_TS);\n",
        "const rentalMod = await load(process.env.WP_RENTAL_TS);\n",
        "const memory = await load(process.env.WP_MEMORY_TS);\n",
        "const input = JSON.parse(readFileSync(0, 'utf8'));\n",
        "const attempt = (fn) => { try { return { ok: true, value: fn() }; } catch (error) { return { ok: false, error: error.message }; } };\n",
        "const answers = input.map((c) => { switch (c.kind) {\n",
        "case 'providers_without_the_need': return attempt(() => [...which.providersWithoutTheNeed({ needs: c.needs, providers: c.providers })]);\n",
        "case 'refuse_need': return attempt(() => { which.refuseANeedTheProviderLacks({ needs: c.needs, provider: c.provider }); return null; });\n",
        "case 'refuse_disk': return attempt(() => { disk.refuseDiskSizeOnProvider({ diskGiB: c.disk_gib ?? undefined, provider: c.provider }); return null; });\n",
        "case 'providers_without_disk': return attempt(() => [...disk.providersWithoutDiskSize({ diskGiB: c.disk_gib ?? undefined, providers: c.providers })]);\n",
        "case 'is_need': return attempt(() => machine.isVirtualMachineNeed(c.value));\n",
        "case 'validate_needs': return attempt(() => [...machine.validateVirtualMachineNeeds(c.needs)]);\n",
        "case 'machine_kind': return attempt(() => machine.machineKindForNeeds(c.needs));\n",
        "case 'needs_list': return attempt(() => [...machine.VIRTUAL_MACHINE_NEEDS]);\n",
        "case 'rental_kinds': return attempt(() => [...rentalMod.RENTAL_KINDS]);\n",
        "case 'rental_of_cli': return attempt(() => { const value = rentalMod.rentalOfCliOptions({ noSpot: c.no_spot, rental: c.rental ?? undefined }); return value === rentalMod.NO_RENTAL_KIND ? null : value; });\n",
        "case 'sells_rental': return attempt(() => rentalMod.backendSellsRental({ backend: c.backend, rental: c.rental }));\n",
        "case 'rental_of_gcloud_model': return attempt(() => rentalMod.rentalOfGcloudModel(c.model));\n",
        "case 'gcloud_model_of_rental': return attempt(() => rentalMod.gcloudModelOfRental(c.rental));\n",
        "case 'rental_of_beam_tier': return attempt(() => rentalMod.rentalOfBeamTier(c.tier));\n",
        "case 'no_rented_place': return attempt(() => rentalMod.noRentedPlaceIsLeftReason(c.rental));\n",
        "case 'refuse_rents_nothing': return attempt(() => { rentalMod.refuseRentalOfBackendThatRentsNothing({ backend: c.backend, rental: c.rental, runsOn: c.runs_on }); return null; });\n",
        "case 'refuse_spot_on_demand': return attempt(() => { rentalMod.refuseSpotOnOnDemandBackend({ backend: c.backend, rental: c.rental }); return null; });\n",
        "case 'refuse_beside_source': return attempt(() => { rentalMod.refuseRentalBesideSource({ rental: c.rental, source: c.source }); return null; });\n",
        "case 'refuse_for_command': return attempt(() => { rentalMod.refuseRentalForTheCommand({ args: { cmd: c.cmd, from: c.from ?? undefined, rental: c.rental ?? undefined }, kind: c.backend_kind }); return null; });\n",
        "case 'memory': return attempt(() => memory.memoryGiBForProcessors({ memoryGiB: c.memory_gib ?? undefined, vcpus: c.vcpus }));\n",
        "default: throw new Error('unknown case kind ' + c.kind);\n",
        "} });\n",
        "process.stdout.write(JSON.stringify(answers));\n",
    );
    let input: String = serde_json::to_string(&Value::Array(all_cases.to_vec()))
        .expect("cases must encode as JSON");
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env("WP_NEED_TS", backend.join("which-providers-meet-a-need.ts"))
        .env("WP_DISK_TS", backend.join("disk-size-providers.ts"))
        .env("WP_MACHINE_TS", backend.join("machine-kind.ts"))
        .env("WP_RENTAL_TS", backend.join("rental-kind.ts"))
        .env(
            "WP_MEMORY_TS",
            backend.join("memory-for-a-rented-machine.ts"),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node must start");
    child
        .stdin
        .take()
        .expect("Node standard input must be piped")
        .write_all(input.as_bytes())
        .expect("the JSON input must be written");
    let output = child.wait_with_output().expect("Node must finish");
    assert!(
        output.status.success(),
        "Node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return serde_json::from_slice(output.stdout.as_slice()).expect("Node answers must be JSON");
}

/// What:
///     The Rust answers equal today's TypeScript answers for the whole list.
/// Why:
///     A provider,
///     need or rental word gained or lost must turn this test red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('names the same providers as the TypeScript program', () => { ... });
/// ```
#[test]
fn the_same_providers_are_named_as_todays_program() {
    let all_cases: Vec<Value> = cases();
    let expected: Vec<Value> = typescript_answers(all_cases.as_slice());
    assert_eq!(
        expected.len(),
        all_cases.len(),
        "Node must answer every case"
    );
    for (index, case_value) in all_cases.iter().enumerate() {
        let wanted: &Value = &expected[index];
        let got: Value = rust_answer(case_value);
        assert_eq!(
            got,
            *wanted,
            "case {index}: {}",
            serde_json::to_string(case_value).unwrap_or_default()
        );
    }
}
