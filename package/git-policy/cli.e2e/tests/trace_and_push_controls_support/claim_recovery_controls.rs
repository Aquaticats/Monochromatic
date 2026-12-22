//! What:
//!  Claim recovery control for a claimed push with one try and unclaimed maintenance with zero tries.
//! Why:
//!  Recovery tries belong only to items the dead service claimed,
//!  so unclaimed maintenance with zero tries must still satisfy the expectation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // claimsRunExpectation case from push-work-records.unit.test.ts
//! ```

/// Import the captured fixture readers and disposable directory builders.
/// What:
///     `push_and_claim_fixture`,
/// `materialize_repository`,
/// `scenario_repository` and `scratch_directory`
///     supply the captured case and its live repository record.
/// Why:
///     The control replay must use the same inputs and output as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushAndClaimFixture, materializeRepository, scenarioRepository, scratchDirectory } from './fixture_cases.ts';
/// ```
use super::fixture_cases::{
    materialize_repository,
    push_and_claim_fixture,
    scenario_repository,
    scratch_directory,
};
/// Import the production claim recovery expectation function.
/// What:
///     `claims_run_expectation` returns the successor settlement expectation for one landed commit.
/// Why:
///     The control compares its expectation record with the captured TypeScript answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { claimsRunExpectation } from './scenario-claim-recovery-fixture.ts';
/// ```
use git_policy_cli_e2e::scenario_claim_settlement::claims_run_expectation;

/// What:
///  Check a claimed push with one try beside unclaimed maintenance with zero tries.
/// Why:
///  Existing cases gave maintenance at least one try whenever a claim was checked,
///  which would let a rule requiring tries on every item pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('recognizes a claimed push on the current branch and keeps its identity after recovery')
/// ```
#[test]
fn claimed_push_with_one_try_keeps_unclaimed_maintenance_settled() {
    // What: Read the captured fixture document.
    // Why: The case and expected expectation record are the durable oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(...);
    // ```
    let fixture = push_and_claim_fixture();
    // What: Find the captured claim recovery case by its TypeScript name.
    // Why: The control names the exact row it proves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCase = fixture.claimsRunExpectationCases.find((item) => item.name === name);
    // ```
    let case_name = "claimed push with one try keeps unclaimed maintenance with zero tries settled";
    let mut selected = None;
    for test_case in fixture.claims_run_expectation_cases {
        if test_case.name == case_name {
            selected = Some(test_case);
            break;
        }
    }
    let test_case = selected.expect("the claim recovery fixture has the new row");
    // What: Check the row uses the captured commit and branch metadata.
    // Why: A changed setup would no longer prove the push and maintenance pairing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(testCase.branch).toBe(fixture.branch);
    // expect(testCase.commit).toBe(fixture.commit);
    // ```
    assert_eq!(test_case.branch, fixture.branch);
    assert_eq!(test_case.commit, fixture.commit);
    // What: Check the claimed list contains only the captured push item.
    // Why: Maintenance is the unclaimed item whose zero tries must be allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(testCase.claimed).toEqual([fixture.pushRecordId]);
    // ```
    assert_eq!(test_case.claimed, vec![fixture.push_record_id.clone()]);
    // What: Check both records are done and carry the expected counts.
    // Why: The fixture row must retain push tries one and maintenance tries zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(testCase.files.map((file) => [file.state, file.name, file.content])).toEqual([...]);
    // ```
    assert_eq!(test_case.files.len(), 2);
    assert_eq!(test_case.files[0].name, fixture.push_record_id);
    assert_eq!(test_case.files[0].content, "{\"tries\":1}\n");
    assert_eq!(test_case.files[1].name, fixture.maintenance_record_id);
    assert_eq!(test_case.files[1].content, "{\"tries\":0}\n");
    // What: Create one private directory for this case.
    // Why: Claim recovery reads the disposable work files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using root = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("trace-claim-recovery-");
    // What: Materialize the captured work records under the Git directory.
    // Why: The production reader searches these state directories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const materialized = materializeRepository(root.path, testCase.branch, testCase.files);
    // ```
    let materialized = materialize_repository(
        root.path(),
        test_case.branch.as_str(),
        test_case.files.as_slice(),
    );
    // What: Build the live scenario repository record around that Git directory.
    // Why: `claims_run_expectation` accepts the production repository type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = { gitDir: materialized.gitDir, branch: materialized.branch };
    // ```
    let repository = scenario_repository(
        materialized.git_dir.clone(),
        materialized.branch.as_str(),
    );
    // What: Compute the successor expectation with the captured claimed ids.
    // Why: The output must match TypeScript holds and detail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = await claimsRunExpectation({ repository, commit: testCase.commit, claimed: testCase.claimed });
    // ```
    let actual = claims_run_expectation(
        &repository,
        test_case.commit.as_str(),
        test_case.claimed.as_slice(),
    )
    .expect("the captured claim recovery case reads");
    assert_eq!(actual, test_case.output, "{}", test_case.name);
    // What: Confirm the captured expectation holds true.
    // Why: The row proves unclaimed maintenance with zero tries does not fail recovery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(testCase.output.holds).toBe(true);
    // ```
    assert!(test_case.output.holds);
}
