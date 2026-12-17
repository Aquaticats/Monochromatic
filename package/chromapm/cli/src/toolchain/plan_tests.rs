//! Unit tests of the plan reader and the model decoding behind it.

use super::error::ErrorKind;
use super::fixtures::{
    SAMPLE_PLAN,
    sample_plan,
};
use super::model::{
    Postinstall,
    Request,
    Route,
};
use super::plan::{
    parse_plan,
    read_plan,
};
use super::scope::ScopeKind;
use crate::test_scratch::scratch;

#[test]
fn every_route_has_a_name_that_parses_back() {
    let routes = [
        Route::BinSourced,
        Route::Archive,
        Route::CargoBinstall,
        Route::CargoGit,
        Route::Pnpm,
        Route::Uv,
        Route::GoInstall,
        Route::RustupToolchain,
        Route::RustupComponents,
        Route::AndroidSdk,
    ];
    for route in routes {
        assert_eq!(Route::parse(route.as_str()), Some(route));
        assert_ne!(route.as_str(), "unknown");
    }
}

#[test]
fn the_sample_plan_keeps_the_written_order_and_decodes_every_field() {
    let plan = sample_plan();
    let ids: Vec<&str> = plan
        .tools
        .iter()
        .map(|tool| return tool.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "bin",
            "uv",
            "pnpm",
            "node",
            "rust",
            "cargo-binstall",
            "cargo:fd-find",
            "cargo:monochromatic-chromapm",
            "npm:wrangler",
            "pipx:slopo",
            "android-sdk"
        ]
    );
    assert_eq!(
        plan.tools[0].request,
        Request::parse("github:marcosnils/bin@0.29.4").expect("parses")
    );
    let rust = &plan.tools[4];
    assert_eq!(
        rust.request,
        Request::parse("rust@nightly").expect("parses")
    );
    assert_eq!(rust.route, Route::RustupToolchain);
    assert_eq!(rust.package_id.as_deref(), Some("nightly-2026-10-30"));
    assert_eq!(
        rust.env,
        vec![(
            "RUSTUP_TOOLCHAIN".to_string(),
            "nightly-2026-10-30".to_string()
        )]
    );
    assert_eq!(
        rust.options.rust_components,
        Some(vec!["clippy".to_string(), "rust-src".to_string()])
    );
    let shadow = &plan.tools[7];
    assert!(shadow.os.is_some());
    let Some(Postinstall::Link(link)) = &shadow.options.postinstall else {
        panic!("the shadow entry carries a postinstall link");
    };
    assert_eq!(link.link_name, "alternate-tool");
    assert_eq!(link.link_dir.as_deref(), Some(".cache/fixture-alias-bin"));
}

#[test]
fn comments_and_trailing_commas_parse_but_strict_json_is_not_required() {
    let source = "{ \"schemaVersion\": 1, \"tools\": { /* c */ \"a\": { \"request\": \"node@latest\", \"route\": \"archive\", }, }, }";
    let plan = parse_plan(ScopeKind::Repo, source, "inline").expect("JSONC parses");
    assert_eq!(plan.tools.len(), 1);
}

#[test]
fn an_unknown_tool_field_is_rejected_with_its_path() {
    let source = SAMPLE_PLAN.replace(
        "\"route\": \"archive\",\n      \"bins\": [\"uv\"",
        "\"route\": \"archive\",\n      \"colour\": 1,\n      \"bins\": [\"uv\"",
    );
    let error = parse_plan(ScopeKind::Repo, &source, "plan.jsonc")
        .expect_err("an unknown field is rejected");
    assert_eq!(error.kind, ErrorKind::Config);
    assert!(error.text().contains("plan.jsonc"), "{error}");
    assert!(error.text().contains("tools.uv.colour"), "{error}");
}

#[test]
fn a_resolved_field_in_the_plan_is_rejected_because_update_owns_it() {
    let source = SAMPLE_PLAN.replace(
        "\"bins\": [\"node\", \"npm\", \"npx\"],",
        "\"bins\": [\"node\", \"npm\", \"npx\"], \"version\": \"26.0.0\",",
    );
    let error = parse_plan(ScopeKind::Repo, &source, "plan.jsonc")
        .expect_err("version is not a plan field");
    assert!(error.text().contains("tools.node.version"), "{error}");
}

#[test]
fn an_os_list_with_no_family_is_rejected() {
    let source = "{ \"schemaVersion\": 1, \"tools\": { \"a\": { \"request\": \"node@latest\", \"route\": \"archive\", \"os\": [] } } }";
    let error = parse_plan(ScopeKind::Repo, source, "plan.jsonc")
        .expect_err("an empty os list is rejected");
    assert_eq!(error.kind, ErrorKind::Config);
    assert!(error.text().contains("tools.a.os"), "{error}");
    assert!(error.text().contains("linux"), "{error}");
}

#[test]
fn a_tool_id_written_twice_is_rejected() {
    let source = "{ \"schemaVersion\": 1, \"tools\": { \"a\": { \"request\": \"node@latest\", \"route\": \"archive\" }, \"a\": { \"request\": \"node@latest\", \"route\": \"archive\" } } }";
    let error =
        parse_plan(ScopeKind::Repo, source, "plan.jsonc").expect_err("duplicate ids are rejected");
    assert!(error.text().contains("twice"), "{error}");
}

#[test]
fn a_binary_name_declared_by_two_tools_is_rejected() {
    let source = SAMPLE_PLAN.replace("\"bins\": [\"fd\"]", "\"bins\": [\"cargo\"]");
    let error = parse_plan(ScopeKind::Repo, &source, "plan.jsonc")
        .expect_err("duplicate bin names are rejected");
    assert!(error.text().contains("\"cargo\""), "{error}");
    assert!(error.text().contains("rust"), "{error}");
}

#[test]
fn an_unknown_route_names_the_valid_routes() {
    let source = SAMPLE_PLAN.replace(
        "\"route\": \"android-sdk\"",
        "\"route\": \"carrier-pigeon\"",
    );
    let error = parse_plan(ScopeKind::Repo, &source, "plan.jsonc")
        .expect_err("an unknown route is rejected");
    assert!(error.text().contains("carrier-pigeon"), "{error}");
    assert!(error.text().contains("bin-sourced"), "{error}");
}

#[test]
fn a_wrong_typed_field_names_the_path_and_what_was_found() {
    let source = SAMPLE_PLAN.replace("\"bins\": [\"adb\", \"sdkmanager\"]", "\"bins\": \"adb\"");
    let error =
        parse_plan(ScopeKind::Repo, &source, "plan.jsonc").expect_err("bins must be an array");
    assert!(
        error
            .text()
            .contains("tools.android-sdk.bins must be an array of strings, found a string"),
        "{error}"
    );
}

#[test]
fn text_that_is_not_jsonc_names_the_file() {
    let error = parse_plan(ScopeKind::Repo, "{ \"tools\": ", "chromapm.plan.jsonc")
        .expect_err("truncated input is rejected");
    assert_eq!(error.kind, ErrorKind::Config);
    assert!(
        error
            .text()
            .starts_with("chromapm.plan.jsonc is not valid JSONC"),
        "{error}"
    );
}

#[test]
fn a_wrong_schema_version_is_rejected() {
    let error = parse_plan(
        ScopeKind::Repo,
        "{ \"schemaVersion\": 2, \"tools\": {} }",
        "plan.jsonc",
    )
    .expect_err("only version 1 exists");
    assert!(error.text().contains("schemaVersion must be 1"), "{error}");
}

#[test]
fn reading_a_missing_plan_file_names_the_path() {
    let directory = scratch();
    let path = directory.path().join("chromapm.plan.jsonc");
    let error = read_plan(ScopeKind::Repo, &path).expect_err("the file does not exist");
    assert_eq!(error.kind, ErrorKind::Config);
    assert!(error.text().contains("chromapm.plan.jsonc"), "{error}");
}

#[test]
fn reading_a_plan_file_decodes_it() {
    let directory = scratch();
    let path = directory.path().join("chromapm.plan.jsonc");
    std::fs::write(&path, SAMPLE_PLAN).expect("write the plan");
    let plan = read_plan(ScopeKind::Repo, &path).expect("the written plan reads");
    assert_eq!(plan, sample_plan());
}

/// A `cargo-binstall` row may switch the compiler's default features off with `cargoNoDefaultFeatures`,
/// and a row that leaves the field out keeps them on:
/// a crate whose default features link a library the machine no longer exports builds only with them off.
/// The field is a switch,
/// so a text is refused where it is written.
#[test]
fn a_cargo_row_reads_the_default_features_switch_and_a_row_without_it_keeps_them() {
    // What: one plan holding two `cargo-binstall` rows, the first with the switch set and the second without it.
    // Why: the two rows together show that absent means "default features on" and not "no compile".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = `{"schemaVersion": 1, "tools": {
    //   "cargo:off": {"request": "cargo:off@latest", "route": "cargo-binstall", "bins": ["off"], "options": {"cargoNoDefaultFeatures": true}},
    //   "cargo:on": {"request": "cargo:on@latest", "route": "cargo-binstall", "bins": ["on"]}}}`;
    // ```
    let source: &str = "{\"schemaVersion\": 1, \"tools\": {\n\
        \"cargo:off\": {\"request\": \"cargo:off@latest\", \"route\": \"cargo-binstall\", \"bins\": [\"off\"], \
        \"options\": {\"cargoNoDefaultFeatures\": true}},\n\
        \"cargo:on\": {\"request\": \"cargo:on@latest\", \"route\": \"cargo-binstall\", \"bins\": [\"on\"]}\n\
        }}";
    let plan =
        parse_plan(ScopeKind::Repo, source, "chromapm.plan.jsonc").expect("both cargo rows decode");
    assert!(plan.tools[0].options.cargo_no_default_features);
    assert!(!plan.tools[1].options.cargo_no_default_features);
}

/// The switch takes `true` or `false` and nothing else,
/// so a row that writes the text `"true"` fails where a person can see it instead of installing with the
/// default features on.
#[test]
fn a_text_in_the_default_features_switch_is_refused_with_its_path() {
    let source = "{\"schemaVersion\": 1, \"tools\": {\"cargo:off\": {\"request\": \"cargo:off@latest\", \"route\": \"cargo-binstall\", \"bins\": [\"off\"], \"options\": {\"cargoNoDefaultFeatures\": \"true\"}}}}";
    let error = parse_plan(ScopeKind::Repo, source, "chromapm.plan.jsonc")
        .expect_err("a text is not a switch");
    assert_eq!(error.kind, ErrorKind::Config);
    assert!(
        error
            .text()
            .contains("tools.cargo:off.options.cargoNoDefaultFeatures must be a boolean"),
        "{error}"
    );
}

/// The machine-global plan keeps the id `cargo:monochromatic-git-policy-cli` for an entry that moved to the `archive` route
/// and reads its releases through `options.tagPrefix`;
/// a binary that reported `tools.cargo:monochromatic-git-policy-cli.options.tagPrefix is not a known field` predated the option
/// (`monochromatic-chromapm` 0.2.0),
/// not this decoder.
#[test]
fn an_entry_with_a_cargo_id_on_the_archive_route_takes_a_tag_prefix_and_a_postinstall_link() {
    let source = "{ \"schemaVersion\": 1, \"tools\": { \"cargo:monochromatic-git-policy-cli\": {\n\
        \"request\": \"github:Aquaticats/Monochromatic@latest\", \"route\": \"archive\",\n\
        \"bins\": [\"monochromatic-git-policy-cli\"], \"os\": [\"linux\"],\n\
        \"options\": { \"tagPrefix\": \"monochromatic-git-policy-cli-v\",\n\
        \"postinstall\": { \"when\": \"always\", \"link\": { \"sourceBin\": \"monochromatic-git-policy-cli\", \"linkName\": \"git\" } } }\n\
        } } }";
    let plan = parse_plan(ScopeKind::Repo, source, "global-plan.jsonc")
        .expect("the global plan's entry decodes");
    let wrapper = &plan.tools[0];
    assert_eq!(wrapper.route, Route::Archive);
    assert_eq!(
        wrapper.options.tag_prefix.as_deref(),
        Some("monochromatic-git-policy-cli-v")
    );
    assert!(matches!(
        wrapper.options.postinstall,
        Some(Postinstall::Link(_))
    ));
}

/// A postinstall holding both a link and a run is refused,
/// with both fields named:
/// the model carries one step,
/// and silently keeping the link would drop the run.
#[test]
fn a_postinstall_holding_both_a_link_and_a_run_is_refused_with_both_fields_named() {
    let source = "{\"schemaVersion\": 1, \"tools\": {\"x\": {\"request\": \"node@latest\", \"route\": \"archive\", \"bins\": [\"x\"], \"options\": {\"postinstall\": {\"when\": \"always\", \"link\": {\"sourceBin\": \"x\", \"linkName\": \"x\"}, \"run\": {\"sourceBin\": \"x\", \"args\": []}}}}}}";
    let error = parse_plan(ScopeKind::Repo, source, "chromapm.plan.jsonc")
        .expect_err("both steps cannot be kept");
    assert!(error.text().contains("link"), "{error}");
    assert!(error.text().contains("run"), "{error}");
}

/// A `cargo-git` entry names a git source,
/// not a crate,
/// so the crate comes from `packageId`;
/// without it the plan key was passed to `cargo install --git` as the crate name and failed there.
#[test]
fn a_cargo_git_plan_entry_without_a_package_id_is_refused_at_decode_time() {
    let source = "{\"schemaVersion\": 1, \"tools\": {\"tools-ok\": {\"request\": \"git:https://github.com/o/r@main\", \"route\": \"cargo-git\", \"bins\": [\"x\"]}}}";
    let error = parse_plan(ScopeKind::Repo, source, "chromapm.plan.jsonc")
        .expect_err("the crate name is unknown");
    assert!(
        error.text().contains("packageId"),
        "the field is named: {error}"
    );
}
