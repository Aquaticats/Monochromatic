//! Unit tests of the lock file (render,
//! parse,
//! digest) and of the plan and lock agreement validator.

use serde_json::Value;

use super::agree::{
    compare,
    project,
    refusal,
};
use super::error::ErrorKind;
use super::fixtures::{
    SAMPLE_SHA256,
    sample_lock,
    sample_plan,
};
use super::lock::{
    DIGEST_PREFIX,
    LOCK_GENERATED_FROM,
    LOCK_SCHEMA_VERSION,
    Lock,
    lock_digest,
    parse_lock,
    render_lock,
};
use super::model::{
    Artifact,
    Request,
};
use super::scope::ScopeKind;

fn rendered_value() -> Value {
    return serde_json::from_str(&render_lock(&sample_lock())).expect("the rendered lock is JSON");
}

#[test]
fn the_rendered_lock_is_strict_json_with_two_space_indentation_and_a_trailing_newline() {
    let text = render_lock(&sample_lock());
    assert!(text.ends_with("}\n"));
    let header: String = format!(
        "{{\n  \"schemaVersion\": {LOCK_SCHEMA_VERSION},\n  \"generatedFrom\": {LOCK_GENERATED_FROM:?},\n  \"tools\": {{"
    );
    assert!(
        text.starts_with(&header),
        "the rendered lock starts with the fixed header: {header:?}"
    );
    assert!(serde_json::from_str::<Value>(&text).is_ok());
}

#[test]
fn the_frozen_surface_is_where_the_jq_readers_look() {
    let value = rendered_value();
    assert_eq!(value["tools"]["node"]["version"], "1.2.3");
    assert_eq!(
        value["tools"]["node"]["artifacts"]["linux-x64"]["url"],
        "https://example.invalid/node/download.tar.gz"
    );
    assert_eq!(
        value["tools"]["node"]["artifacts"]["linux-x64"]["sha256"],
        SAMPLE_SHA256
    );
    assert_eq!(
        value["tools"]["android-sdk"]["options"]["androidPackages"][1],
        "platform-tools"
    );
    assert_eq!(value["tools"]["rust"]["version"], "nightly-2026-10-30");
}

#[test]
fn a_tool_entry_writes_its_keys_in_the_documented_order_and_omits_absent_ones() {
    let value = rendered_value();
    let keys: Vec<&String> = value["tools"]["cargo:fd-find"]
        .as_object()
        .expect("an object")
        .keys()
        .collect();
    assert_eq!(
        keys,
        vec![
            "request",
            "version",
            "route",
            "manager",
            "packageId",
            "bins",
            "env",
            "options",
            "artifacts"
        ]
    );
    let node_keys: Vec<&String> = value["tools"]["node"]
        .as_object()
        .expect("an object")
        .keys()
        .collect();
    assert_eq!(
        node_keys,
        vec![
            "request",
            "version",
            "route",
            "bins",
            "env",
            "options",
            "artifacts"
        ]
    );
}

#[test]
fn the_digest_is_the_last_field() {
    let value = rendered_value();
    let last = value
        .as_object()
        .expect("an object")
        .keys()
        .next_back()
        .expect("has keys")
        .clone();
    assert_eq!(last, "digest");
    assert!(
        value["digest"]
            .as_str()
            .expect("a string")
            .starts_with(DIGEST_PREFIX)
    );
}

#[test]
fn render_then_parse_gives_the_same_lock_and_the_recorded_digest() {
    let lock = sample_lock();
    let parsed = parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json")
        .expect("the rendered lock parses");
    assert_eq!(parsed.lock, lock);
    assert_eq!(parsed.recorded_digest, Some(lock_digest(&lock)));
}

#[test]
fn rendering_twice_gives_identical_bytes() {
    assert_eq!(render_lock(&sample_lock()), render_lock(&sample_lock()));
}

#[test]
fn reformatting_the_file_keeps_the_digest_valid() {
    let lock = sample_lock();
    let value: Value = serde_json::from_str(&render_lock(&lock)).expect("JSON");
    let compact = value.to_string();
    let parsed =
        parse_lock(ScopeKind::Repo, &compact, "chromapm.lock.json").expect("compact JSON parses");
    assert!(compare(&sample_plan(), &parsed).is_empty());
}

#[test]
fn a_hand_edited_version_fails_the_digest() {
    let text =
        render_lock(&sample_lock()).replace("\"version\": \"1.2.3\"", "\"version\": \"9.9.9\"");
    let parsed = parse_lock(ScopeKind::Repo, &text, "chromapm.lock.json").expect("still parses");
    let verdict = compare(&sample_plan(), &parsed);
    let problem = verdict
        .digest_problem
        .expect("the digest no longer matches");
    assert!(problem.contains("edited by hand"), "{problem}");
}

#[test]
fn a_hand_edited_artifact_hash_fails_the_digest() {
    let other = "0".repeat(64);
    let text = render_lock(&sample_lock()).replace(SAMPLE_SHA256, &other);
    let parsed = parse_lock(ScopeKind::Repo, &text, "chromapm.lock.json").expect("still parses");
    assert!(compare(&sample_plan(), &parsed).digest_problem.is_some());
}

#[test]
fn a_lock_without_a_digest_is_reported_as_not_written_by_chromapm() {
    let mut value = rendered_value();
    value.as_object_mut().expect("an object").remove("digest");
    let parsed = parse_lock(ScopeKind::Repo, &value.to_string(), "chromapm.lock.json")
        .expect("parses without a digest");
    let problem = compare(&sample_plan(), &parsed)
        .digest_problem
        .expect("no digest is a problem");
    assert!(problem.contains("no digest"), "{problem}");
}

/// The lock records the row's default-features switch,
/// so a lock check reads the same choice the plan makes and CI installs the crate the same way the local install does.
#[test]
fn the_lock_records_the_default_features_switch_and_reads_it_back() {
    // What: the sample lock with the switch set on one `cargo-binstall` row,
    //  which stands for a plan row that asks for its default features off.
    // Why: rendering and parsing it again shows the field survives the lock,
    //  where a lock check and the CI installer both read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lock = sampleLock(); const tool = lock.tools.find(t => t.id === 'cargo:fd-find'); tool.options.cargoNoDefaultFeatures = true;
    // ```
    let mut lock = sample_lock();
    let index: usize = lock
        .tools
        .iter()
        .position(|tool| return tool.declaration.id == "cargo:fd-find")
        .expect("the sample lock holds the cargo row");
    lock.tools[index]
        .declaration
        .options
        .cargo_no_default_features = true;
    // What: the lock's own JSON, as `jq` readers in CI select fields from it.
    // Why: the key's name and its `true` are what a CI step looks for,
    //  so the test asserts them beside the model round trip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = JSON.parse(renderLock(lock));
    // ```
    let value: Value =
        serde_json::from_str(&render_lock(&lock)).expect("the rendered lock is JSON");
    assert_eq!(
        value["tools"]["cargo:fd-find"]["options"]["cargoNoDefaultFeatures"],
        Value::Bool(true)
    );
    // What: the lock parsed back from its own bytes.
    // Why: an install and a lock check both start there, so the field has to arrive in the model.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseLock('repo', renderLock(lock), 'chromapm.lock.json');
    // ```
    let parsed = parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json")
        .expect("the rendered lock parses");
    assert!(
        parsed.lock.tools[index]
            .declaration
            .options
            .cargo_no_default_features
    );
}

#[test]
fn a_current_lock_agrees_with_its_plan() {
    let parsed = parse_lock(
        ScopeKind::Repo,
        &render_lock(&sample_lock()),
        "chromapm.lock.json",
    )
    .expect("parses");
    assert!(compare(&sample_plan(), &parsed).is_empty());
}

#[test]
fn a_tool_added_to_the_plan_needs_update() {
    let mut lock = sample_lock();
    lock.tools
        .retain(|tool| return tool.declaration.id != "npm:wrangler");
    let parsed =
        parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json").expect("parses");
    let verdict = compare(&sample_plan(), &parsed);
    assert_eq!(verdict.added, vec!["npm:wrangler".to_string()]);
    assert!(verdict.needs_update());
}

#[test]
fn a_tool_dropped_from_the_plan_is_fixed_offline() {
    let mut lock = sample_lock();
    let mut extra = lock.tools[1].clone();
    extra.declaration.id = "gone".to_string();
    extra.declaration.bins = vec!["gone".to_string()];
    lock.tools.push(extra);
    let parsed =
        parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json").expect("parses");
    let verdict = compare(&sample_plan(), &parsed);
    assert_eq!(verdict.removed, vec!["gone".to_string()]);
    assert!(!verdict.needs_update());
    let projected =
        project(ScopeKind::Repo, &sample_plan(), &parsed.lock).expect("a removal projects offline");
    assert!(projected.tool("gone").is_none());
}

#[test]
fn a_changed_pin_is_a_resolution_edit_and_offline_lock_refuses_it() {
    let mut lock = sample_lock();
    lock.tools[0].declaration.request =
        Request::parse("github:marcosnils/bin@0.1.0").expect("parses");
    let parsed =
        parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json").expect("parses");
    let verdict = compare(&sample_plan(), &parsed);
    assert_eq!(verdict.resolution_edits.len(), 1);
    assert_eq!(verdict.resolution_edits[0].0, "bin");
    assert!(
        verdict.resolution_edits[0]
            .1
            .iter()
            .any(|name| return name == "request")
    );
    let error = project(ScopeKind::Repo, &sample_plan(), &parsed.lock)
        .expect_err("a pin change needs update");
    assert_eq!(error.kind, ErrorKind::Drift);
    assert!(error.text().contains("chromapm update"), "{error}");
}

#[test]
fn every_resolution_affecting_field_is_rejected_offline() {
    let plan = sample_plan();
    let edits: Vec<(&str, fn(&mut Lock))> = vec![
        ("route", |lock| {
            lock.tools[1].declaration.route = super::model::Route::BinSourced
        }),
        ("packageId", |lock| {
            lock.tools[6].declaration.package_id = Some("other".to_string())
        }),
        ("manager", |lock| {
            lock.tools[6].declaration.manager = Some("other".to_string())
        }),
        ("os", |lock| lock.tools[7].declaration.os = None),
        ("options.asset", |lock| {
            lock.tools[1].declaration.options.asset = Some("*.tgz".to_string())
        }),
        ("options.tagPrefix", |lock| {
            lock.tools[1].declaration.options.tag_prefix = Some("tool-v".to_string())
        }),
    ];
    for (field, edit) in edits {
        let mut lock = sample_lock();
        edit(&mut lock);
        let parsed =
            parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json").expect("parses");
        let verdict = compare(&plan, &parsed);
        assert_eq!(verdict.resolution_edits.len(), 1, "{field}");
        assert!(
            verdict.resolution_edits[0]
                .1
                .iter()
                .any(|name| return name == field),
            "{field}"
        );
        assert!(
            project(ScopeKind::Repo, &plan, &parsed.lock).is_err(),
            "{field}"
        );
    }
}

#[test]
fn a_changed_bin_list_is_a_projection_edit_that_offline_lock_repairs_keeping_the_resolution() {
    let mut lock = sample_lock();
    lock.tools[3].declaration.bins = vec!["node".to_string()];
    lock.tools[3].version = "26.13.0".to_string();
    lock.tools[3].artifacts.push((
        "linux-arm64".to_string(),
        Artifact {
            url: "https://example.invalid/node-arm".to_string(),
            sha256: SAMPLE_SHA256.to_string(),
        },
    ));
    let parsed =
        parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json").expect("parses");
    let verdict = compare(&sample_plan(), &parsed);
    assert_eq!(
        verdict.projection_edits,
        vec![("node".to_string(), vec!["bins".to_string()])]
    );
    assert!(!verdict.needs_update());
    let projected = project(ScopeKind::Repo, &sample_plan(), &parsed.lock)
        .expect("projection edits project offline");
    let node = projected.tool("node").expect("node is kept");
    assert_eq!(
        node.declaration.bins,
        vec!["node".to_string(), "npm".to_string(), "npx".to_string()]
    );
    assert_eq!(node.version, "26.13.0");
    assert_eq!(node.artifacts.len(), 2);
}

/// The default-features switch is a projection edit:
/// a lock written before the row asked for it is repaired offline,
/// so `install --lockfile-only` turns the switch on without a network lookup,
/// and the drift names the field.
#[test]
fn a_changed_default_features_switch_is_reported_and_repaired_by_projection() {
    // What: the row's position in the sample plan, which is the same row's position in the sample lock.
    // Why: the lock the sample builds shares the plan's order, so one index names the row in both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = samplePlan().tools.findIndex((tool) => tool.id === 'cargo:fd-find');
    // ```
    let index: usize = sample_plan()
        .tools
        .iter()
        .position(|tool| return tool.id == "cargo:fd-find")
        .expect("the sample plan holds the cargo row");
    // What: the lock parsed back from the sample lock's own bytes,
    //  whose `cargo:fd-find` row names no switch.
    // Why: that is the state a lock written before the plan asked for the switch holds,
    //  which is what `compare` has to report and `project` has to repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseLock('repo', renderLock(sampleLock()), 'chromapm.lock.json');
    // ```
    let parsed = parse_lock(
        ScopeKind::Repo,
        &render_lock(&sample_lock()),
        "chromapm.lock.json",
    )
    .expect("parses");
    // What: the plan the comparison reads: the sample plan with the switch set on that same row.
    // Why: the lock beside it was written before the plan asked for the switch,
    //  so the two differ in exactly this field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = samplePlan(); plan.tools[6].options.cargoNoDefaultFeatures = true;
    // ```
    let mut plan = sample_plan();
    plan.tools[index].options.cargo_no_default_features = true;
    let verdict = compare(&plan, &parsed);
    assert_eq!(
        verdict.projection_edits,
        vec![(
            "cargo:fd-find".to_string(),
            vec!["options.cargoNoDefaultFeatures".to_string()]
        )]
    );
    assert!(!verdict.needs_update());
    let projected =
        project(ScopeKind::Repo, &plan, &parsed.lock).expect("projection edits project offline");
    assert!(
        projected
            .tool("cargo:fd-find")
            .expect("the row is kept")
            .declaration
            .options
            .cargo_no_default_features
    );
}

#[test]
fn a_different_tool_order_is_reported_and_repaired_by_projection() {
    let mut lock = sample_lock();
    lock.tools.swap(0, 1);
    let parsed =
        parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json").expect("parses");
    let verdict = compare(&sample_plan(), &parsed);
    assert!(verdict.order_differs);
    let projected =
        project(ScopeKind::Repo, &sample_plan(), &parsed.lock).expect("order projects offline");
    assert_eq!(projected.tools[0].declaration.id, "bin");
}

#[test]
fn the_refusal_names_lock_for_offline_fixes_and_update_for_network_ones() {
    let mut lock = sample_lock();
    lock.tools[3].declaration.bins = vec!["node".to_string()];
    let parsed =
        parse_lock(ScopeKind::Repo, &render_lock(&lock), "chromapm.lock.json").expect("parses");
    let offline = refusal(ScopeKind::Repo, &compare(&sample_plan(), &parsed));
    assert_eq!(offline.kind, ErrorKind::Drift);
    assert!(
        offline
            .text()
            .contains("chromapm install --lockfile-only --offline"),
        "{offline}"
    );
    assert!(
        offline
            .text()
            .contains("node differs between the plan and the lock in: bins"),
        "{offline}"
    );

    let mut missing = sample_lock();
    missing.tools.pop();
    let parsed_missing = parse_lock(
        ScopeKind::Repo,
        &render_lock(&missing),
        "chromapm.lock.json",
    )
    .expect("parses");
    let online = refusal(ScopeKind::Repo, &compare(&sample_plan(), &parsed_missing));
    assert!(online.text().contains("chromapm update"), "{online}");
}

#[test]
fn a_digest_problem_points_at_restoring_the_file() {
    let text =
        render_lock(&sample_lock()).replace("\"version\": \"1.2.3\"", "\"version\": \"9.9.9\"");
    let parsed = parse_lock(ScopeKind::Repo, &text, "chromapm.lock.json").expect("parses");
    let error = refusal(ScopeKind::Repo, &compare(&sample_plan(), &parsed));
    assert!(
        error
            .text()
            .contains("restore chromapm.lock.json from version control"),
        "{error}"
    );
}

#[test]
fn an_unknown_lock_field_and_a_bad_hash_are_config_errors_naming_the_path() {
    let mut value = rendered_value();
    value["tools"]["node"]["artifacts"]["linux-x64"]["sha256"] = Value::String("abc".to_string());
    let error = parse_lock(ScopeKind::Repo, &value.to_string(), "chromapm.lock.json")
        .expect_err("a short hash is rejected");
    assert_eq!(error.kind, ErrorKind::Config);
    assert!(
        error
            .text()
            .contains("tools.node.artifacts.linux-x64.sha256"),
        "{error}"
    );

    let mut extra = rendered_value();
    extra
        .as_object_mut()
        .expect("an object")
        .insert("surprise".to_string(), Value::Bool(true));
    let unknown = parse_lock(ScopeKind::Repo, &extra.to_string(), "chromapm.lock.json")
        .expect_err("an unknown top-level field is rejected");
    assert!(unknown.text().contains("$.surprise"), "{unknown}");

    let truncated = parse_lock(ScopeKind::Repo, "{", "chromapm.lock.json").expect_err("not JSON");
    assert!(
        truncated.text().contains("is not valid JSON"),
        "{truncated}"
    );
}

/// An artifact row keyed by something that is not a platform id is refused at decode time,
/// with the row and the known ids named,
/// instead of surviving until `artifact_for_host` finds no row for the running machine.
#[test]
fn a_lock_artifact_row_for_an_unknown_platform_is_refused_with_the_platform_named() {
    let mut value = rendered_value();
    let artifacts = value["tools"]["node"]["artifacts"]
        .as_object_mut()
        .expect("artifact rows");
    let row = artifacts.remove("linux-x64").expect("the row under test");
    artifacts.insert("linux-64x".to_string(), row);
    let error = parse_lock(ScopeKind::Repo, &value.to_string(), "chromapm.lock.json")
        .expect_err("linux-64x is not a platform id");
    assert!(
        error.text().contains("linux-64x"),
        "the message names the row: {error}"
    );
    assert!(
        error.text().contains("linux-x64"),
        "the message lists the known ids: {error}"
    );
}

/// The lock decoder accepts the macOS arm64 row and refuses an Intel Mac platform id.
#[test]
fn a_lock_artifact_row_for_macos_arm64_is_accepted_and_macos_x64_is_refused() {
    let mut value = rendered_value();
    let artifacts = value["tools"]["node"]["artifacts"]
        .as_object_mut()
        .expect("artifact rows");
    let row = artifacts.get("linux-x64").expect("a row to copy").clone();
    artifacts.insert("macos-arm64".to_string(), row.clone());
    let parsed = parse_lock(ScopeKind::Repo, &value.to_string(), "chromapm.lock.json")
        .expect("macos-arm64 is a recorded platform");
    assert!(
        parsed.lock.tools.iter().any(|tool| return tool
            .artifacts
            .iter()
            .any(|(platform, _)| return platform == "macos-arm64")),
        "the decoded lock keeps the macOS arm64 row"
    );
    let edited_artifacts = value["tools"]["node"]["artifacts"]
        .as_object_mut()
        .expect("artifact rows");
    edited_artifacts.remove("macos-arm64");
    edited_artifacts.insert("macos-x64".to_string(), row);
    let error = parse_lock(ScopeKind::Repo, &value.to_string(), "chromapm.lock.json")
        .expect_err("macos-x64 is not a platform id");
    assert!(error.text().contains("macos-x64"), "{error}");
}

/// The plan uses native names.
/// The plan and ownership records use the same manager names.
#[test]
fn manager_routes_keep_their_native_names_in_the_lock() {
    let rendered = rendered_value();
    for plan_route in ["pnpm", "uv"] {
        let plan = sample_plan();
        let row = plan
            .tools
            .iter()
            .find(|tool| return tool.route.as_str() == plan_route)
            .expect("manager row");
        assert_eq!(rendered["tools"][&row.id]["route"], plan_route);
    }
    let parsed = parse_lock(ScopeKind::Repo, &rendered.to_string(), "v1").expect("parse lock");
    assert!(compare(&sample_plan(), &parsed).is_empty());
}

/// Concurrent writers cannot replace a lock under an active publication guard.
#[test]
fn the_lock_refuses_a_second_writer() {
    let (_folder, scope, _env) = super::fixtures::sample_scope_on_disk();
    let path = scope.root.join(".cache/chromapm.guard");
    std::fs::create_dir_all(path.parent().expect("guard folder")).expect("guard folder");
    let older = std::fs::File::create(path).expect("publication guard");
    older.lock().expect("old writer");
    assert!(
        super::publish::try_acquire_guard(&scope)
            .expect("probe")
            .is_none()
    );
}
