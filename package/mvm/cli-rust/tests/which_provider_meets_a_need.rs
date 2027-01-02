//! What:
//!     Compares the Rust answers of `which_provider_meets_a_need` with today's
//!     TypeScript functions for every provider,
//!     every need,
//!     every rental kind and hostile words.
//! Why:
//!     One Node start answers the whole case list from the TypeScript files in
//!     `package/mvm/cli/src/backend`,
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

/// Import the process builder that starts the one Node process.
use std::io::Write as _;
use std::process::{
    Command,
    Stdio,
};
/// Import the JSON value type the cases travel as.
use serde_json::{
    Value,
    json,
};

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

/// Words that name no provider or need,
/// hostile in shape.
fn hostile_words() -> Vec<String> {
    let mut words: Vec<String> = [
        "", "-", "--backend beam", "BEAM", " beam", "beam ", "kvm\n", "say \"hi\"", "back\\slash",
        "é🚀漢字", "\t", "nope",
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

/// Text list as a JSON array.
fn json_words(words: &[String]) -> Value {
    return Value::Array(words.iter().map(|word| return json!(word)).collect());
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
    let needs: Vec<String> = all_words(machine_kind::VIRTUAL_MACHINE_NEEDS);
    let providers_all: Vec<String> = all_words(&PROVIDERS);
    for need in needs.iter() {
        out.push(json!({"kind":"providers_without_the_need","needs":[need],"providers":providers}));
    }
    for provider in providers_all.iter() {
        for need in ["kvm", "graphics-card", "own-kernel"] {
            out.push(json!({"kind":"providers_without_the_need","needs":[need],"providers":[provider]}));
            out.push(json!({"kind":"refuse_need","needs":[need],"provider":provider}));
        }
        out.push(json!({"kind":"refuse_need","needs":[],"provider":provider}));
    }
    let mut reversed_needs: Vec<&str> = machine_kind::VIRTUAL_MACHINE_NEEDS.to_vec();
    reversed_needs.reverse();
    for need_list in [
        vec!["kvm", "graphics-card"],
        vec!["graphics-card", "kvm"],
        machine_kind::VIRTUAL_MACHINE_NEEDS.to_vec(),
        reversed_needs,
        vec!["kvm", "kvm"],
        vec!["own-kernel", "kvm", "graphics-card"],
    ] {
        out.push(json!({"kind":"providers_without_the_need","needs":need_list,"providers":providers}));
        out.push(json!({"kind":"refuse_need","needs":need_list,"provider":"beam"}));
        out.push(json!({"kind":"refuse_need","needs":need_list,"provider":"hetzner"}));
        out.push(json!({"kind":"machine_kind","needs":need_list}));
        out.push(json!({"kind":"validate_needs","needs":need_list}));
    }
    for provider_list in [
        vec![],
        vec!["beam"],
        vec!["beam", "beam", "gcloud"],
        vec!["hetzner", "beam"],
        vec!["nope", "beam"],
    ] {
        out.push(json!({"kind":"providers_without_the_need","needs":["kvm","graphics-card"],"providers":provider_list}));
        out.push(json!({"kind":"providers_without_disk","disk_gib":100,"providers":provider_list}));
    }
    out.push(json!({"kind":"providers_without_the_need","needs":[],"providers":providers}));
    out.push(json!({"kind":"machine_kind","needs":[]}));
    out.push(json!({"kind":"machine_kind","needs":["nope"]}));
    out.push(json!({"kind":"validate_needs","needs":[]}));
    for word in needs.iter() {
        out.push(json!({"kind":"is_need","value":word}));
        out.push(json!({"kind":"validate_needs","needs":["kvm",word]}));
        out.push(json!({"kind":"machine_kind","needs":[word]}));
    }
    out.push(json!({"kind":"needs_list"}));
    out.push(json!({"kind":"rental_kinds"}));
    // Disk size: absent, zero, fractional and negative still count as asked.
    for disk in [json!(null), json!(0), json!(100), json!(-1.5), json!(0.5)] {
        out.push(json!({"kind":"providers_without_disk","disk_gib":disk,"providers":providers}));
        for provider in providers_all.iter() {
            out.push(json!({"kind":"refuse_disk","disk_gib":disk,"provider":provider}));
        }
    }
    // Rental words from the command line.
    for no_spot in [false, true] {
        for asked in [json!(null), json!("spot"), json!("on-demand"), json!("preemptible"), json!(""), json!("SPOT")] {
            out.push(json!({"kind":"rental_of_cli","no_spot":no_spot,"rental":asked}));
        }
    }
    for provider in providers_all.iter() {
        for word in ["spot", "on-demand"] {
            out.push(json!({"kind":"sells_rental","backend":provider,"rental":word}));
            out.push(json!({"kind":"refuse_spot_on_demand","backend":provider,"rental":word}));
        }
        out.push(json!({"kind":"refuse_rents_nothing","backend":provider,"rental":"spot","runs_on":"on this computer"}));
        out.push(json!({"kind":"refuse_rents_nothing","backend":provider,"rental":"on-demand","runs_on":"on the Mac"}));
    }
    for word in hostile_words().iter() {
        out.push(json!({"kind":"refuse_rents_nothing","backend":word,"rental":"spot","runs_on":word}));
        out.push(json!({"kind":"refuse_beside_source","rental":"spot","source":word}));
        out.push(json!({"kind":"refuse_beside_source","rental":"on-demand","source":word}));
    }
    for model in ["SPOT", "STANDARD", "spot", "", "anything"] {
        out.push(json!({"kind":"rental_of_gcloud_model","model":model}));
    }
    for tier in ["spot", "shared", "performance", "", "SPOT"] {
        out.push(json!({"kind":"rental_of_beam_tier","tier":tier}));
    }
    for word in ["spot", "on-demand"] {
        out.push(json!({"kind":"gcloud_model_of_rental","rental":word}));
        out.push(json!({"kind":"no_rented_place","rental":word}));
    }
    // The command refusal: a source beside rental, then places that rent nothing.
    for kind in providers_all.iter() {
        for asked in [json!(null), json!("spot"), json!("on-demand")] {
            out.push(json!({"kind":"refuse_for_command","cmd":"create","from":null,"rental":asked,"backend_kind":kind}));
            out.push(json!({"kind":"refuse_for_command","cmd":"create","from":"dev-01","rental":asked,"backend_kind":kind}));
            out.push(json!({"kind":"refuse_for_command","cmd":"run","from":"dev-01","rental":asked,"backend_kind":kind}));
        }
    }
    // Memory for processors: named memory wins, else two per processor.
    for vcpus in [0.0, 1.0, 4.0, 8.0, 2.5, -1.0, 1000.0] {
        out.push(json!({"kind":"memory","memory_gib":null,"vcpus":vcpus}));
        out.push(json!({"kind":"memory","memory_gib":4,"vcpus":vcpus}));
        out.push(json!({"kind":"memory","memory_gib":0,"vcpus":vcpus}));
        out.push(json!({"kind":"memory","memory_gib":0.5,"vcpus":vcpus}));
    }
    return out;
}

/// The Rust answer to one case,
/// in the shape the Node script answers.
fn rust_answer(case: &Value) -> Value {
    let kind: &str = case["kind"].as_str().unwrap_or("");
    let words = |value: &Value| -> Vec<String> {
        return value.as_array().map(|items| {
            return items.iter().map(|item| return item.as_str().unwrap_or("").to_string()).collect();
        }).unwrap_or_default();
    };
    let text = |field: &str| -> String { return String::from(case[field].as_str().unwrap_or("")); };
    let pairs = |rows: Vec<(String, String)>| -> Value {
        return json!(rows.iter().map(|row| return json!([row.0, row.1])).collect::<Vec<Value>>());
    };
    let outcome = |result: Result<(), String>| -> Value {
        return match result {
            Ok(()) => json!({"ok": true, "value": null}),
            Err(error) => json!({"ok": false, "error": error}),
        };
    };
    // What: the answer of the one Rust function the case kind names.
    // Why:  the Node script answers the same kind from today's function.
    return match kind {
        "providers_without_the_need" => json!({"ok": true, "value": pairs(which_providers_meet_a_need::providers_without_the_need(words(&case["needs"]).iter().map(String::as_str).collect::<Vec<&str>>().as_slice(), words(&case["providers"]).iter().map(String::as_str).collect::<Vec<&str>>().as_slice()))}),
        "refuse_need" => outcome(which_providers_meet_a_need::refuse_a_need_the_provider_lacks(words(&case["needs"]).iter().map(String::as_str).collect::<Vec<&str>>().as_slice(), text("provider").as_str())),
        "refuse_disk" => outcome(disk_size_providers::refuse_disk_size_on_provider(case["disk_gib"].as_f64(), text("provider").as_str())),
        "providers_without_disk" => json!({"ok": true, "value": pairs(disk_size_providers::providers_without_disk_size(case["disk_gib"].as_f64(), words(&case["providers"]).iter().map(String::as_str).collect::<Vec<&str>>().as_slice()))}),
        "is_need" => json!({"ok": true, "value": machine_kind::is_virtual_machine_need(text("value").as_str())}),
        "validate_needs" => match machine_kind::validate_virtual_machine_needs(words(&case["needs"]).iter().map(String::as_str).collect::<Vec<&str>>().as_slice()) {
            Ok(valid) => json!({"ok": true, "value": valid}),
            Err(error) => json!({"ok": false, "error": error}),
        },
        "machine_kind" => json!({"ok": true, "value": machine_kind::machine_kind_for_needs(words(&case["needs"]).iter().map(String::as_str).collect::<Vec<&str>>().as_slice()).as_str()}),
        "needs_list" => json!({"ok": true, "value": machine_kind::VIRTUAL_MACHINE_NEEDS.to_vec()}),
        "rental_kinds" => json!({"ok": true, "value": rental_kind::RENTAL_KINDS.to_vec()}),
        "rental_of_cli" => match rental_kind::rental_of_cli_options(case["no_spot"].as_bool().unwrap_or(false), case["rental"].as_str()) {
            Ok(Some(word)) => json!({"ok": true, "value": word.as_str()}),
            Ok(None) => json!({"ok": true, "value": null}),
            Err(error) => json!({"ok": false, "error": error}),
        },
        "sells_rental" => json!({"ok": true, "value": rental_kind::backend_sells_rental(text("backend").as_str(), rental(text("rental").as_str()))}),
        "rental_of_gcloud_model" => json!({"ok": true, "value": rental_kind::rental_of_gcloud_model(text("model").as_str()).as_str()}),
        "gcloud_model_of_rental" => json!({"ok": true, "value": rental_kind::gcloud_model_of_rental(rental(text("rental").as_str()))}),
        "rental_of_beam_tier" => json!({"ok": true, "value": rental_kind::rental_of_beam_tier(text("tier").as_str()).as_str()}),
        "no_rented_place" => json!({"ok": true, "value": rental_kind::no_rented_place_is_left_reason(rental(text("rental").as_str()))}),
        "refuse_rents_nothing" => outcome(rental_kind::refuse_rental_of_backend_that_rents_nothing(text("backend").as_str(), rental(text("rental").as_str()), text("runs_on").as_str())),
        "refuse_spot_on_demand" => outcome(rental_kind::refuse_spot_on_on_demand_backend(text("backend").as_str(), rental(text("rental").as_str()))),
        "refuse_beside_source" => outcome(rental_kind::refuse_rental_beside_source(rental(text("rental").as_str()), text("source").as_str())),
        "refuse_for_command" => outcome(rental_kind::refuse_rental_for_the_command(text("cmd").as_str(), case["from"].as_str(), case["rental"].as_str().map(rental), text("backend_kind").as_str())),
        "memory" => json!({"ok": true, "value": memory_for_a_rented_machine::memory_gib_for_processors(case["memory_gib"].as_f64(), case["vcpus"].as_f64().unwrap_or(0.0))}),
        _ => json!({"ok": false, "error": format!("unknown case kind {kind}")}),
    };
}

/// Start Node once and answer every case from today's TypeScript files.
fn typescript_answers(all_cases: &[Value]) -> Vec<Value> {
    let backend: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/backend");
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
    let mut child = Command::new("node")
        .arg("--input-type=module-typescript")
        .arg("--eval")
        .arg(script)
        .env("WP_NEED_TS", backend.join("which-providers-meet-a-need.ts"))
        .env("WP_DISK_TS", backend.join("disk-size-providers.ts"))
        .env("WP_MACHINE_TS", backend.join("machine-kind.ts"))
        .env("WP_RENTAL_TS", backend.join("rental-kind.ts"))
        .env("WP_MEMORY_TS", backend.join("memory-for-a-rented-machine.ts"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node must start");
    child.stdin.take().expect("Node standard input must be piped").write_all(serde_json::to_string(&Value::Array(all_cases.to_vec())).expect("cases must encode as JSON").as_bytes()).expect("the JSON input must be written");
    let output = child.wait_with_output().expect("Node must finish");
    assert!(output.status.success(), "Node failed: {}", String::from_utf8_lossy(output.stderr.as_slice()));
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
    assert_eq!(expected.len(), all_cases.len(), "Node must answer every case");
    for (index, case) in all_cases.iter().enumerate() {
        let wanted: &Value = &expected[index];
        let got: Value = rust_answer(case);
        assert_eq!(got, *wanted, "case {index}: {}", serde_json::to_string(case).unwrap_or_default());
    }
}
