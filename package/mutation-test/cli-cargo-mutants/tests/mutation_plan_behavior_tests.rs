//! Direct controls for mutation plan branches outside the captured fixture cases.

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_error::CampaignRecordError;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::evidence_json;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_passes::CampaignPasses;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::ManifestFacts;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_key_parts::{
    CampaignLockGuard,
    OpenCampaignInput,
    campaign_evidence_for,
    open_campaign,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_pass_commands::{
    select_tests_arguments,
    skip_baseline_arguments,
    with_baseline,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_pass_one::{
    is_finishing_status,
    pass_one_finished,
    recorded_pass_status,
};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

fn disposable_root() -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&base).expect("target temporary directory exists");
    return tempfile::tempdir_in(base).expect("disposable root is created");
}

fn write_attempt_report(
    evidence: &str,
    caught: &[&str],
    planned: Option<usize>,
) {
    let attempt = join_path(evidence, "attempt-001");
    let out = join_path(&attempt, "mutants.out");
    fs::create_dir_all(&out).expect("attempt report exists");
    let mut caught_text: String = String::new();
    for name in caught {
        caught_text.push_str(name);
        caught_text.push('\n');
    }
    fs::write(join_path(&out, "caught.txt"), caught_text).expect("caught list written");
    if let Some(count) = planned {
        let list: Vec<String> = (0..count).map(|index| return format!("m{index}")).collect();
        let composed = join_path(evidence, "mutants.out");
        fs::create_dir_all(&composed).expect("composed report exists");
        fs::write(
            join_path(&composed, "mutants.json"),
            serde_json::to_string(&list).expect("mutants list json"),
        )
        .expect("mutants list written");
    }
}

fn write_exit(
    evidence: &str,
    status_json: &str,
) {
    fs::write(
        join_path(evidence, "exit.json"),
        format!("{{\"status\":{status_json}}}"),
    )
    .expect("exit record written");
}

struct RecordingGuard {
    releases: Rc<RefCell<Vec<String>>>,
    fail: bool,
}

impl CampaignLockGuard for RecordingGuard {
    fn release(&mut self) -> Result<(), CampaignRecordError> {
        self.releases.borrow_mut().push(String::from("released"));
        if self.fail {
            return Err(CampaignRecordError::Tooling(String::from(
                "release refused",
            )));
        }
        return Ok(());
    }
}

#[test]
fn finishing_and_recorded_status_branches_match_capture() {
    assert!(is_finishing_status(0));
    assert!(is_finishing_status(2));
    assert!(is_finishing_status(3));
    assert!(!is_finishing_status(1));
    assert!(!is_finishing_status(137));
    assert_eq!(recorded_pass_status(2, false), 1);
    assert_eq!(recorded_pass_status(0, false), 1);
    assert_eq!(recorded_pass_status(137, false), 137);
    assert_eq!(recorded_pass_status(2, true), 2);
    assert_eq!(recorded_pass_status(0, true), 0);
}

#[test]
fn pass_one_finished_handles_absent_torn_foreign_and_short_records() {
    let root = disposable_root();
    let absent = root.path().join("absent");
    fs::create_dir_all(&absent).expect("absent evidence directory");
    assert!(!pass_one_finished(&absent.to_string_lossy()).expect("absent reads"));
    let torn = root.path().join("torn");
    fs::create_dir_all(&torn).expect("torn evidence directory");
    fs::write(torn.join("exit.json"), "{").expect("torn exit written");
    assert!(!pass_one_finished(&torn.to_string_lossy()).expect("torn reads"));
    let foreign = root.path().join("foreign");
    fs::create_dir_all(&foreign).expect("foreign evidence directory");
    fs::write(foreign.join("exit.json"), "[]").expect("foreign exit written");
    assert!(!pass_one_finished(&foreign.to_string_lossy()).expect("foreign reads"));
    let missing_plan = root.path().join("missing-plan");
    fs::create_dir_all(&missing_plan).expect("missing plan directory");
    write_exit(&missing_plan.to_string_lossy(), "0");
    write_attempt_report(&missing_plan.to_string_lossy(), &["m0", "m1"], None);
    assert!(!pass_one_finished(&missing_plan.to_string_lossy()).expect("missing plan reads"));
    let short = root.path().join("short");
    fs::create_dir_all(&short).expect("short evidence directory");
    write_exit(&short.to_string_lossy(), "2");
    write_attempt_report(&short.to_string_lossy(), &["m0"], Some(2));
    assert!(!pass_one_finished(&short.to_string_lossy()).expect("short reads"));
    let caught_path = join_path(
        &join_path(
            &join_path(&short.to_string_lossy(), "attempt-001"),
            "mutants.out",
        ),
        "caught.txt",
    );
    fs::write(caught_path, "m0\nm1\n").expect("second caught name written");
    assert!(pass_one_finished(&short.to_string_lossy()).expect("complete reads"));
    let string_status = root.path().join("string-status");
    fs::create_dir_all(&string_status).expect("string status directory");
    write_exit(&string_status.to_string_lossy(), "\"2\"");
    write_attempt_report(&string_status.to_string_lossy(), &["m0", "m1"], Some(2));
    assert!(pass_one_finished(&string_status.to_string_lossy()).expect("string status reads"));
    let bool_status = root.path().join("bool-status");
    fs::create_dir_all(&bool_status).expect("bool status directory");
    write_exit(&bool_status.to_string_lossy(), "true");
    write_attempt_report(&bool_status.to_string_lossy(), &["m0", "m1"], Some(2));
    assert!(!pass_one_finished(&bool_status.to_string_lossy()).expect("bool status reads"));
    let null_status = root.path().join("null-status");
    fs::create_dir_all(&null_status).expect("null status directory");
    write_exit(&null_status.to_string_lossy(), "null");
    write_attempt_report(&null_status.to_string_lossy(), &["m0", "m1"], Some(2));
    assert!(pass_one_finished(&null_status.to_string_lossy()).expect("null status reads"));
}

#[test]
fn open_campaign_propagates_lock_failure_and_releases_on_refusal() {
    let root = disposable_root();
    let evidence_root = root.path().join("evidence").to_string_lossy().into_owned();
    let command: Vec<String> = vec![String::from("cargo"), String::from("mutants")];
    let key_parts: Vec<String> = vec![String::from("controls-a")];
    let base_image: String = "a".repeat(64);
    let input = OpenCampaignInput {
        evidence_root: &evidence_root,
        evidence_prefix: "native-mutation-",
        base_image: &base_image,
        command: &command,
        key_parts: &key_parts,
        passes: CampaignPasses::One,
    };
    let busy = open_campaign(&input, |_evidence| {
        return Err(CampaignRecordError::Tooling(String::from("busy stand-in")));
    });
    let busy_error = busy.err().expect("lock refusal returned");
    assert_eq!(busy_error.to_string(), "busy stand-in");
    let location = campaign_evidence_for(&input);
    assert!(!std::path::Path::new(&join_path(&location.evidence, "campaign.json")).exists());
    fs::create_dir_all(&location.evidence).expect("evidence directory exists");
    fs::write(
        join_path(&location.evidence, "campaign.json"),
        "{\"baseImage\":\"b\"}\n",
    )
    .expect("foreign identity written");
    let releases: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let releases_for_guard = Rc::clone(&releases);
    let refused = open_campaign(&input, |_evidence| {
        return Ok(Box::new(RecordingGuard {
            releases: Rc::clone(&releases_for_guard),
            fail: false,
        }));
    });
    let refusal = refused.err().expect("foreign identity refused");
    assert!(refusal.to_string().contains("belongs to another"));
    assert_eq!(releases.borrow().len(), 1);
    assert_eq!(
        fs::read_to_string(join_path(&location.evidence, "campaign.json"))
            .expect("identity readable"),
        "{\"baseImage\":\"b\"}\n"
    );
    fs::remove_file(join_path(&location.evidence, "campaign.json"))
        .expect("stale identity removed");
    let guard_releases = Rc::clone(&releases);
    let opened = open_campaign(&input, |_evidence| {
        return Ok(Box::new(RecordingGuard {
            releases: Rc::clone(&guard_releases),
            fail: true,
        }));
    })
    .expect("campaign opens");
    assert_eq!(opened.key.len(), 12);
    drop(opened);
    assert_eq!(releases.borrow().len(), 2);
}

#[test]
fn manifest_facts_keep_field_order_and_optional_fields() {
    let facts = ManifestFacts {
        base_image: String::from("base"),
        campaign_image: String::from("campaign"),
        tool_sha256: String::from("digest"),
        container: String::from("container"),
        command: vec![String::from("cargo"), String::from("mutants")],
        baseline_proof: None,
        pass: None,
    };
    assert_eq!(
        evidence_json(&facts.to_js_value()),
        "{\n  \"baseImage\": \"base\",\n  \"campaignImage\": \"campaign\",\n  \"toolSha256\": \"digest\",\n  \"container\": \"container\",\n  \"command\": [\n    \"cargo\",\n    \"mutants\"\n  ]\n}\n"
    );
    let with_options = ManifestFacts {
        baseline_proof: Some(String::from("gate evidence")),
        pass: Some(CampaignPasses::Two),
        ..facts
    };
    let rendered = evidence_json(&with_options.to_js_value());
    assert!(rendered.contains("\"baselineProof\": \"gate evidence\""));
    assert!(rendered.contains("\"pass\": 2"));
    let pass_one = ManifestFacts {
        baseline_proof: None,
        pass: Some(CampaignPasses::One),
        ..with_options
    };
    assert!(evidence_json(&pass_one.to_js_value()).contains("\"pass\": 1"));
}

#[test]
fn command_rewrites_cover_js_whitespace_and_baseline_copies() {
    let command: Vec<String> = vec![
        String::from("cargo"),
        String::from("mutants"),
        String::from("--baseline"),
        String::from("run"),
    ];
    assert!(select_tests_arguments(&command, "\u{feff}").is_err());
    assert!(select_tests_arguments(&command, "\u{85}").is_ok());
    let skipped = skip_baseline_arguments(&command).expect("baseline run skipped");
    assert_eq!(skipped[3], "skip");
    assert_eq!(command[3], "run");
    assert_eq!(with_baseline(&command, None).expect("copy"), command);
    assert_eq!(
        with_baseline(&command, Some("proof")).expect("skip"),
        skipped
    );
    let missing = vec![String::from("cargo"), String::from("mutants")];
    let error = skip_baseline_arguments(&missing).expect_err("missing baseline refused");
    assert_eq!(error.name(), "CargoMutantsToolingError");
}
