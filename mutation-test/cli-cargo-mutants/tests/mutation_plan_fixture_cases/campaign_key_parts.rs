//! Replay of the captured campaign key part and identity cases.

use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_error::CampaignRecordError;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_passes::CampaignPasses;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_scored_names::ScoredNames;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_key_parts::{
    CampaignLockGuard,
    OpenCampaignInput,
    campaign_evidence_for,
    open_campaign,
    prepare_attempt,
};
use serde_json::Value;
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use super::replay_support::{
    assert_error,
    cases_of,
    disposable_root,
    normalize_text,
    normalize_value,
    object,
    setup_case,
    strings,
    text,
};

struct StandInGuard {
    evidence: String,
    releases: Rc<RefCell<Vec<String>>>,
}

impl CampaignLockGuard for StandInGuard {
    fn release(&mut self) -> Result<(), CampaignRecordError> {
        self.releases.borrow_mut().push(self.evidence.clone());
        return Ok(());
    }
}

fn scored_before_value(
    names: &ScoredNames,
    root: &Path,
) -> Value {
    return object(vec![
        (
            "caught",
            Value::Array(
                names
                    .caught
                    .iter()
                    .map(|item| return Value::String(normalize_text(item, root)))
                    .collect(),
            ),
        ),
        (
            "missed",
            Value::Array(
                names
                    .missed
                    .iter()
                    .map(|item| return Value::String(normalize_text(item, root)))
                    .collect(),
            ),
        ),
        (
            "timeout",
            Value::Array(
                names
                    .timeout
                    .iter()
                    .map(|item| return Value::String(normalize_text(item, root)))
                    .collect(),
            ),
        ),
        (
            "unviable",
            Value::Array(
                names
                    .unviable
                    .iter()
                    .map(|item| return Value::String(normalize_text(item, root)))
                    .collect(),
            ),
        ),
    ]);
}

fn read_optional(path: &str) -> Option<String> {
    return match fs::read_to_string(path) {
        Ok(text_value) => Some(text_value),
        Err(_) => None,
    };
}

pub fn replay() {
    let cases: Vec<Value> = cases_of(include_str!(
        "../../fixtures/mutation-plan/campaign-key-parts.json"
    ));
    for case in &cases {
        let id: &str = text(case, "id");
        let operation: &str = text(case, "operation");
        let directory = disposable_root();
        let root: &Path = directory.path();
        setup_case(root, case);
        let input: &Value = &case["input"];
        let evidence_root: String = normalize_text(text(input, "evidenceRoot"), root)
            .replace("<root>", &root.to_string_lossy());
        let command: Vec<String> = strings(&input["command"]);
        let key_parts: Vec<String> = match input.get("keyParts") {
            Some(items) => strings(items),
            None => Vec::new(),
        };
        let passes: CampaignPasses = if input.get("passes").and_then(Value::as_u64) == Some(2) {
            CampaignPasses::Two
        } else {
            CampaignPasses::One
        };
        let open_input: OpenCampaignInput<'_> = OpenCampaignInput {
            evidence_root: &evidence_root,
            evidence_prefix: text(input, "evidencePrefix"),
            base_image: text(input, "baseImage"),
            command: &command,
            key_parts: &key_parts,
            passes,
        };
        let acquired: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let releases: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let acquired_clone = Rc::clone(&acquired);
        let releases_clone = Rc::clone(&releases);
        let acquire = |evidence: &str| -> Result<Box<dyn CampaignLockGuard>, CampaignRecordError> {
            acquired_clone.borrow_mut().push(String::from(evidence));
            return Ok(Box::new(StandInGuard {
                evidence: String::from(evidence),
                releases: Rc::clone(&releases_clone),
            }));
        };
        let location = campaign_evidence_for(&open_input);
        if operation == "openCampaign" {
            match open_campaign(&open_input, acquire) {
                Ok(opened) => {
                    let identity_path = join_path(&opened.evidence, "campaign.json");
                    let identity = fs::read_to_string(identity_path).expect("identity exists");
                    let value = object(vec![
                        ("key", Value::String(opened.key.clone())),
                        ("evidence", Value::String(opened.evidence.clone())),
                        ("identity", Value::String(identity)),
                    ]);
                    assert_eq!(
                        normalize_value(&value, root),
                        case["expected"]["value"],
                        "value differs in {id}"
                    );
                    drop(opened);
                    assert_eq!(releases.borrow().len(), 1, "lock released in {id}");
                }
                Err(error) => {
                    assert_error(
                        id,
                        error.name(),
                        error.code(),
                        &error.to_string(),
                        &case["expected"],
                        Some(root),
                    );
                    if let Some(expected_identity) = case["expected"].get("identityAfter") {
                        let identity_path = join_path(&location.evidence, "campaign.json");
                        let identity =
                            fs::read_to_string(identity_path).expect("identity stays readable");
                        assert_eq!(
                            Value::String(normalize_text(&identity, root)),
                            *expected_identity,
                            "identity after refusal in {id}"
                        );
                    }
                    assert_eq!(releases.borrow().len(), 1, "refused lock released in {id}");
                }
            }
            assert_eq!(acquired.borrow().len(), 1, "lock acquired once in {id}");
            continue;
        }
        let prepared = prepare_attempt(&open_input, acquire).expect("prepared attempt opens");
        let identity_path = join_path(&prepared.evidence, "campaign.json");
        let identity = fs::read_to_string(identity_path).expect("identity exists");
        let protocol_path = join_path(&prepared.report_directory, "attempt-protocol.json");
        let protocol = fs::read_to_string(protocol_path).expect("protocol exists");
        let value = object(vec![
            ("key", Value::String(prepared.key.clone())),
            ("evidence", Value::String(prepared.evidence.clone())),
            ("number", Value::from(prepared.number)),
            (
                "reportDirectory",
                Value::String(prepared.report_directory.clone()),
            ),
            (
                "scoredBefore",
                scored_before_value(&prepared.scored_before, root),
            ),
            ("seededMutants", Value::from(prepared.seeded_mutants)),
            ("identity", Value::String(identity)),
        ]);
        assert_eq!(
            normalize_value(&value, root),
            case["expected"]["value"],
            "value differs in {id}"
        );
        assert_eq!(
            Value::String(normalize_text(&protocol, root)),
            case["expected"]["attemptProtocol"],
            "protocol differs in {id}"
        );
        drop(prepared);
        assert_eq!(releases.borrow().len(), 1, "lock released in {id}");
        assert_eq!(acquired.borrow().len(), 1, "lock acquired once in {id}");
        assert!(
            read_optional(&location.evidence).is_none(),
            "evidence is a directory"
        );
    }
}
