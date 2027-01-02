//! What:
//!     Real invocations of the built Rust `mvm` and today's TypeScript program
//!     for `--backend aws destroy <name>`,
//!     against a small HTTP stand-in for Amazon and a stand-in `aws` command,
//!     comparing both programs' streams,
//!     exit status,
//!     requests,
//!     world state and files byte for byte.
//! Why:
//!     The Rust program answers the plain Amazon destroy without starting Node,
//!     removes the schedule,
//!     records and host folder today's program removes,
//!     and sends no change for a machine whose tags do not name ours.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aws-destroy.test.ts: start a local HTTP stand-in, run both programs with one environment and compare.
//! ```

// What: `#![cfg(unix)]` builds this test binary only on Unix systems.
// Why:  the stand-in server, trap `node` and `/bin/sh` script are Unix calls.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Turns the logger's file sink off for programs this test starts.
mod file_sink_off;

/// Import the shared stand-in and comparison helpers.
#[path = "aws_destroy/support.rs"]
mod support;

/// Import the stand-in world types and helpers this file names.
use support::*;

/// Import filesystem calls some setups use directly.
use std::fs;
/// Import the shared mutex and atomic types.
use std::sync::{
    Arc,
    Mutex,
};

/// A recorded machine's destroy sends today's requests and removes its records and folder.
#[test]
fn removes_a_recorded_machine_schedule_records_and_folder() {
    let mut initial: World = world_with_machine();
    initial.schedules.push(Schedule {
        region: String::from(REGION),
        name: String::from(SCHEDULE_NAME),
    });
    initial.templates.push(Template {
        id: String::from(LEFT_TEMPLATE_ID),
        name: String::from(LEFT_TEMPLATE_NAME),
        region: String::from(REGION),
        ours: true,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-", None);
    let snapshot: Snapshot = check_both_in(
        "a recorded machine",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
            write_machine_record(inner, "keep", REGION, None);
            write_provider_record(inner, MACHINE_NAME, "aws");
            write_provider_record(inner, "keep", "aws");
            fs::write(inner.records.join(".dev.attempt.tmp").as_path(), "tmp\n")
                .expect("the temporary record must be writable");
            write_leftover_folder(inner, MACHINE_NAME);
            write_leftover_folder(inner, "keep");
        },
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(snapshot.stdout.contains("terminating mvm-dev in us-east-1"));
    assert!(
        snapshot
            .stdout
            .contains("VM dev destroyed: Amazon says terminated")
    );
    assert!(snapshot.stdout.contains("held 1 file"));
    assert_eq!(count_requests(&snapshot, "TerminateInstances"), 1);
    assert_eq!(count_requests(&snapshot, "DELETE /scheduler"), 1);
    assert_eq!(count_requests(&snapshot, "DescribeLaunchTemplates"), 0);
    assert!(
        snapshot
            .home
            .iter()
            .all(|(path, _, _)| return path != "aws-data/machines/dev.json"),
        "the AWS machine record must be gone"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == "aws-data/machines/keep.json"),
        "another AWS machine record must stay"
    );
    assert!(
        snapshot
            .home
            .iter()
            .all(|(path, _, _)| return !path.starts_with(".local/share/mvm/vms/dev")),
        "the machine folder must be gone"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path.starts_with(".local/share/mvm/vms/keep")),
        "another machine folder must stay"
    );
    assert!(
        snapshot
            .records
            .iter()
            .all(|(name, _)| return name != "dev.json"),
        "the provider record must be gone"
    );
    assert!(
        snapshot
            .records
            .iter()
            .any(|(name, _)| return name == "keep.json"),
        "another provider record must stay"
    );
    assert!(
        snapshot
            .records
            .iter()
            .all(|(name, _)| return name != ".dev.attempt.tmp"),
        "the temporary provider record must be gone"
    );
    assert!(
        snapshot.world_after.contains("template lt-made-up-left"),
        "a machine with a known schedule keeps its launch template"
    );
}

/// A machine whose name merely begins the same is left running.
#[test]
fn leaves_a_machine_whose_name_begins_the_same_way_alone() {
    let mut initial: World = empty_world();
    initial.regions = vec![String::from(REGION)];
    initial.machines.push(Machine {
        id: String::from(INSTANCE_ID),
        name: Some(String::from(FULL_NAME)),
        region: String::from(REGION),
        state: String::from("running"),
        ours: true,
    });
    initial.machines.push(Machine {
        id: String::from(INSTANCE_ID_TWO),
        name: Some(String::from("mvm-dev-02")),
        region: String::from(REGION),
        state: String::from("running"),
        ours: true,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-prefix-", Some("{\"Schedules\":[]}"));
    let snapshot: Snapshot = check_both_in(
        "a machine whose name begins the same way",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    let terminate_line: &String = snapshot
        .requests
        .iter()
        .find(|line| return line.contains("TerminateInstances"))
        .expect("the destroy must send one terminate request");
    assert!(
        terminate_line.contains(INSTANCE_ID) && !terminate_line.contains(INSTANCE_ID_TWO),
        "only the named machine may be terminated: {terminate_line}"
    );
    assert!(
        snapshot
            .world_after
            .contains("machine i-made-up-two us-east-1 running"),
        "the machine whose name merely begins the same must stay"
    );
}

/// A machine that does not carry mvm's mark is left running.
#[test]
fn leaves_a_machine_without_our_tag_alone() {
    let mut initial: World = empty_world();
    initial.regions = vec![String::from(REGION)];
    initial.machines.push(Machine {
        id: String::from(INSTANCE_ID),
        name: Some(String::from(FULL_NAME)),
        region: String::from(REGION),
        state: String::from("running"),
        ours: true,
    });
    initial.machines.push(Machine {
        id: String::from(FOREIGN_INSTANCE_ID),
        name: Some(String::from(FULL_NAME)),
        region: String::from(REGION),
        state: String::from("running"),
        ours: false,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-tag-", Some("{\"Schedules\":[]}"));
    let snapshot: Snapshot = check_both_in(
        "a machine without mvm's tag",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    let terminate_line: &String = snapshot
        .requests
        .iter()
        .find(|line| return line.contains("TerminateInstances"))
        .expect("the destroy must send one terminate request");
    assert!(
        terminate_line.contains(INSTANCE_ID) && !terminate_line.contains(FOREIGN_INSTANCE_ID),
        "only the machine carrying mvm's tag may be terminated: {terminate_line}"
    );
    assert!(
        snapshot
            .world_after
            .contains("machine i-made-up-foreign us-east-1 running"),
        "the machine without mvm's tag must stay"
    );
}

/// Two machines of one name in two regions are both ended.
#[test]
fn ends_two_machines_of_one_name_in_two_regions() {
    let mut initial: World = empty_world();
    initial.machines.push(Machine {
        id: String::from(INSTANCE_ID),
        name: Some(String::from("mvm-dup")),
        region: String::from(REGION),
        state: String::from("running"),
        ours: true,
    });
    initial.machines.push(Machine {
        id: String::from(INSTANCE_ID_TWO),
        name: Some(String::from("mvm-dup")),
        region: String::from(SECOND_REGION),
        state: String::from("running"),
        ours: true,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-two-regions-", Some("{\"Schedules\":[]}"));
    let snapshot: Snapshot = check_both_in(
        "two machines of one name in two regions",
        &["destroy", "dup"],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[("MONOCHROMATIC_WARN", "false")],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(
        snapshot
            .world_after
            .contains("machine i-made-up-one us-east-1 terminated")
            && snapshot
                .world_after
                .contains("machine i-made-up-two eu-west-1 terminated"),
        "both machines of that name must be terminated: {}",
        snapshot.world_after
    );
    assert!(
        snapshot.stdout.contains("terminating mvm-dup in us-east-1")
            && snapshot.stdout.contains("terminating mvm-dup in eu-west-1"),
        "both regions' info lines must print"
    );
}

/// The identifier reading and an invalid name are refused before any request.
#[test]
fn refuses_by_id_and_an_invalid_name_before_any_request() {
    let initial: World = empty_world();
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-refusals-", None);
    let by_id: Snapshot = check_both_in(
        "the identifier reading",
        &["destroy", "--by", "id", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(by_id.status, Some(1));
    assert!(by_id.requests.is_empty(), "no request may go out");
    assert!(
        by_id
            .stderr
            .contains("the aws backend ends a machine by the name mvm gave it")
    );
    let bad_name: Snapshot = check_both_in(
        "an invalid name",
        &["destroy", "Bad_Name"],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(bad_name.status, Some(1));
    assert!(bad_name.requests.is_empty(), "no request may go out");
    assert!(
        bad_name
            .stderr
            .contains("an AWS machine's name holds lowercase letters, digits and hyphens")
    );
}

/// What this host kept for a name is settled when no machine stands any more.
#[test]
fn removes_what_was_kept_when_no_machine_stands() {
    let initial: World = empty_world();
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-kept-", None);
    let snapshot: Snapshot = check_both_in(
        "a gone machine with kept files",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_provider_record(inner, MACHINE_NAME, "aws");
            write_leftover_folder(inner, MACHINE_NAME);
        },
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(
        snapshot.stdout.contains(
            "no AWS machine named mvm-dev stands any more; what was kept for it is removed"
        )
    );
    assert!(
        snapshot.records.is_empty(),
        "the provider record must be gone"
    );
    assert!(
        snapshot
            .home
            .iter()
            .all(|(path, _, _)| return !path.starts_with(".local/share/mvm/vms/dev")),
        "the host folder must be gone"
    );
}

/// A name nothing stands under is refused with today's sentence.
#[test]
fn refuses_a_name_nothing_stands_under() {
    let initial: World = empty_world();
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-nothing-", None);
    let snapshot: Snapshot = check_both_in(
        "a name nothing stands under",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot
            .stderr
            .contains("no mvm-managed AWS machine named dev stands in any enabled region")
    );
    assert_eq!(count_requests(&snapshot, "DescribeRegions"), 1);
    assert_eq!(count_requests(&snapshot, "DescribeInstances"), 2);
}

/// A region that did not answer leaves the records in place and says so.
#[test]
fn reports_a_region_that_did_not_answer() {
    let mut initial: World = empty_world();
    initial.machines.push(Machine {
        id: String::from(INSTANCE_ID),
        name: Some(String::from(FULL_NAME)),
        region: String::from(REGION),
        state: String::from("running"),
        ours: true,
    });
    initial.describe_refusals.insert(
        String::from(SECOND_REGION),
        String::from("InvalidRegion\nnot allowed"),
    );
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-unread-", Some("{\"Schedules\":[]}"));
    let snapshot: Snapshot = check_both_in(
        "a region that did not answer",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_provider_record(inner, MACHINE_NAME, "aws");
            write_leftover_folder(inner, MACHINE_NAME);
        },
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot
            .stderr
            .contains("may still stand and bill in a region that did not answer: eu-west-1"),
        "the refusal must name the unread region: {}",
        snapshot.stderr
    );
    assert!(
        snapshot
            .world_after
            .contains("machine i-made-up-one us-east-1 terminated"),
        "the machine found in the answering region must be ended"
    );
    assert!(
        snapshot
            .records
            .iter()
            .any(|(name, _)| return name == "dev.json"),
        "the provider record must stay when a region did not answer"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path.starts_with(".local/share/mvm/vms/dev")),
        "the host folder must stay when a region did not answer"
    );
}

/// A refused terminate is sent once and leaves the record in place.
#[test]
fn refuses_a_change_amazon_declines_and_keeps_the_record() {
    let mut initial: World = world_with_machine();
    initial.terminate = TerminateMode::Refuse {
        code: String::from("InvalidInstanceID.NotFound"),
        message: String::from("The instance ID 'i-made-up-one' does not exist"),
    };
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-refuse-", None);
    let snapshot: Snapshot = check_both_in(
        "a refused terminate",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
            write_provider_record(inner, MACHINE_NAME, "aws");
            write_leftover_folder(inner, MACHINE_NAME);
        },
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(count_requests(&snapshot, "TerminateInstances"), 1);
    assert!(
        snapshot.stderr.contains(
            "Amazon did not confirm every machine terminated, so one may still stand and bill"
        ),
        "the failure must keep today's not-confirmed sentence: {}",
        snapshot.stderr
    );
    assert!(
        snapshot.stderr.contains("InvalidInstanceID.NotFound"),
        "the failure must quote Amazon's refusal"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == "aws-data/machines/dev.json"),
        "the machine record must stay"
    );
}

/// Without a schedule in the record,
/// the schedule of this name and its left template go.
#[test]
fn removes_a_schedule_by_listing_and_left_templates_when_the_record_names_none() {
    let mut initial: World = world_with_machine();
    initial.schedules.push(Schedule {
        region: String::from(REGION),
        name: String::from(SCHEDULE_NAME),
    });
    initial.schedules.push(Schedule {
        region: String::from(REGION),
        name: String::from(OTHER_SCHEDULE_NAME),
    });
    initial.templates.push(Template {
        id: String::from(LEFT_TEMPLATE_ID),
        name: String::from(LEFT_TEMPLATE_NAME),
        region: String::from(REGION),
        ours: true,
    });
    initial.templates.push(Template {
        id: String::from(OTHER_TEMPLATE_ID),
        name: String::from(OTHER_TEMPLATE_NAME),
        region: String::from(REGION),
        ours: true,
    });
    initial.templates.push(Template {
        id: String::from("lt-made-up-untagged"),
        name: String::from("mvm-dev-zzzz9999"),
        region: String::from(REGION),
        ours: false,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let schedules_answer: String = format!(
        "{{\"Schedules\":[{{\"Name\":\"{SCHEDULE_NAME}\"}},{{\"Name\":\"{OTHER_SCHEDULE_NAME}\"}}]}}"
    );
    let sandbox: Sandbox = make_sandbox(
        "mvm-aws-destroy-templates-",
        Some(schedules_answer.as_str()),
    );
    let snapshot: Snapshot = check_both_in(
        "a record naming no schedule",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, None);
        },
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(count_requests(&snapshot, "DELETE /scheduler"), 1);
    assert!(
        snapshot
            .requests
            .iter()
            .filter(|line| return line.contains("DELETE /scheduler"))
            .all(|line| return line.contains(SCHEDULE_NAME)),
        "only this machine's schedule may be deleted"
    );
    assert_eq!(count_requests(&snapshot, "DeleteLaunchTemplate"), 1);
    assert!(
        snapshot
            .requests
            .iter()
            .filter(|line| return line.contains("DeleteLaunchTemplate"))
            .all(|line| return line.contains(LEFT_TEMPLATE_ID)),
        "only this machine's left template may be deleted"
    );
    assert!(
        snapshot.aws_calls.is_empty(),
        "the schedule list must go over HTTPS without the aws program: {:?}",
        snapshot.aws_calls
    );
    assert_eq!(
        count_requests(
            &snapshot,
            "GET /scheduler/us-east-1/schedules?NamePrefix=mvm- BODY="
        ),
        1,
        "the schedule list must be a GET with no body: {:?}",
        snapshot.requests
    );
    assert!(
        snapshot
            .world_after
            .contains(&format!("schedule us-east-1 {OTHER_SCHEDULE_NAME}")),
        "another machine's schedule must stay"
    );
    assert!(
        snapshot
            .world_after
            .contains(&format!("template {OTHER_TEMPLATE_ID}")),
        "another machine's template must stay"
    );
    assert!(
        snapshot
            .world_after
            .contains("template lt-made-up-untagged"),
        "a template without mvm's tag must stay"
    );
}

/// Launch templates are paired by entry,
/// so an entry missing an id or name deletes nothing.
#[test]
fn pairs_launch_templates_by_entry_and_deletes_only_our_left_template() {
    let mut initial: World = world_with_machine();
    initial.templates.push(Template {
        id: String::new(),
        name: String::from("mvm-dev-left"),
        region: String::from(REGION),
        ours: true,
    });
    initial.templates.push(Template {
        id: String::from("lt-made-up-foreign"),
        name: String::new(),
        region: String::from(REGION),
        ours: true,
    });
    initial.templates.push(Template {
        id: String::from(LEFT_TEMPLATE_ID),
        name: String::from(LEFT_TEMPLATE_NAME),
        region: String::from(REGION),
        ours: true,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox =
        make_sandbox("mvm-aws-destroy-template-pair-", Some("{\"Schedules\":[]}"));
    let snapshot: Snapshot = check_both_in(
        "launch templates paired by entry",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, None);
        },
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(count_requests(&snapshot, "DeleteLaunchTemplate"), 1);
    assert!(
        snapshot
            .requests
            .iter()
            .filter(|line| return line.contains("DeleteLaunchTemplate"))
            .all(|line| return line.contains(LEFT_TEMPLATE_ID)),
        "only this machine's left template may be deleted: {:?}",
        snapshot.requests
    );
    assert!(
        snapshot.world_after.contains("template lt-made-up-foreign"),
        "the template whose id belongs to an incomplete entry must stay"
    );
    assert!(
        snapshot
            .world_after
            .contains("template  us-east-1 mvm-dev-left"),
        "the incomplete entry must stay"
    );
}

/// A schedule list whose direct answer is unreadable falls back to the `aws` program.
#[test]
fn lists_schedules_through_aws_when_the_direct_answer_is_not_json() {
    let mut initial: World = world_with_machine();
    initial.schedules.push(Schedule {
        region: String::from(REGION),
        name: String::from(SCHEDULE_NAME),
    });
    initial.schedule_list_unreadable = true;
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let schedules_answer: String = format!("{{\"Schedules\":[{{\"Name\":\"{SCHEDULE_NAME}\"}}]}}");
    let sandbox: Sandbox = make_sandbox(
        "mvm-aws-destroy-schedules-fallback-",
        Some(schedules_answer.as_str()),
    );
    let snapshot: Snapshot = check_both_in(
        "a schedule list whose direct answer is not JSON",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, None);
        },
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(count_requests(&snapshot, "DELETE /scheduler"), 1);
    assert_eq!(
        snapshot.aws_calls,
        vec![String::from(
            "scheduler list-schedules --name-prefix mvm- --profile mvm --region us-east-1 --output json --no-cli-pager"
        )]
    );
    assert!(
        snapshot
            .stderr
            .contains("printed something that is not JSON"),
        "the warning must give the direct answer's failure: {}",
        snapshot.stderr
    );
}

/// A launch-template answer through the `aws` program is also paired by entry.
#[test]
fn pairs_launch_templates_through_aws_by_entry() {
    let mut initial: World = world_with_machine();
    initial.templates_unreadable = true;
    initial.templates.push(Template {
        id: String::from("lt-made-up-foreign"),
        name: String::new(),
        region: String::from(REGION),
        ours: true,
    });
    initial.templates.push(Template {
        id: String::from(LEFT_TEMPLATE_ID),
        name: String::from(LEFT_TEMPLATE_NAME),
        region: String::from(REGION),
        ours: true,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let templates_answer: String = format!(
        "{{\"LaunchTemplates\":[{{\"LaunchTemplateName\":\"mvm-dev-left\"}},{{\"LaunchTemplateId\":\"lt-made-up-foreign\"}},{{\"LaunchTemplateId\":\"{LEFT_TEMPLATE_ID}\",\"LaunchTemplateName\":\"{LEFT_TEMPLATE_NAME}\"}}]}}"
    );
    let sandbox: Sandbox = make_sandbox_with_template_answer(
        "mvm-aws-destroy-templates-fallback-",
        templates_answer.as_str(),
    );
    let snapshot: Snapshot = check_both_in(
        "a launch-template answer through aws",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, None);
        },
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(count_requests(&snapshot, "DeleteLaunchTemplate"), 1);
    assert!(
        snapshot
            .requests
            .iter()
            .filter(|line| return line.contains("DeleteLaunchTemplate"))
            .all(|line| return line.contains(LEFT_TEMPLATE_ID)),
        "only this machine's left template may be deleted: {:?}",
        snapshot.requests
    );
    assert_eq!(
        snapshot.aws_calls,
        vec![String::from(
            "ec2 describe-launch-templates --filters Name=tag:mvm,Values=true --profile mvm --region us-east-1 --output json --no-cli-pager"
        )]
    );
    assert!(
        snapshot.world_after.contains("template lt-made-up-foreign"),
        "the template whose id belongs to an incomplete entry must stay"
    );
    assert!(
        snapshot
            .stderr
            .contains("printed something that is not XML"),
        "the warning must give the direct answer's failure: {}",
        snapshot.stderr
    );
}

/// A host folder holding a local machine's records is left alone with today's refusal.
#[test]
fn refuses_a_folder_holding_local_machine_records() {
    let mut initial: World = world_with_machine();
    initial.schedules.push(Schedule {
        region: String::from(REGION),
        name: String::from(SCHEDULE_NAME),
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-local-folder-", None);
    let snapshot: Snapshot = check_both_in(
        "a folder holding local machine records",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
            write_provider_record(inner, MACHINE_NAME, "aws");
            write_local_machine_folder(inner, MACHINE_NAME);
        },
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot.stderr.contains("the aws backend leaves ")
            && snapshot
                .stderr
                .contains("it holds a local machine's records"),
        "the refusal must keep today's sentence: {}",
        snapshot.stderr
    );
    assert!(
        snapshot
            .world_after
            .contains("machine i-made-up-one us-east-1 terminated"),
        "the machine is still ended before the folder refusal"
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == ".local/share/mvm/vms/dev/disk.qcow2"),
        "the local machine's folder must stay"
    );
}

/// A refused terminate is sent again once after a 5xx and then succeeds.
#[test]
fn retries_a_change_amazon_refuses_for_a_while() {
    let mut initial: World = world_with_machine();
    initial.terminate = TerminateMode::FailOnceThenOk;
    initial.schedules.push(Schedule {
        region: String::from(REGION),
        name: String::from(SCHEDULE_NAME),
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-retry-", None);
    let snapshot: Snapshot = check_both_in(
        "a 5xx then a success",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
        },
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(count_requests(&snapshot, "TerminateInstances"), 2);
}

/// A schedule delete that is refused with a 5xx is retried once with the same token.
#[test]
fn retries_a_refused_schedule_delete() {
    let mut initial: World = world_with_machine();
    initial.schedule_delete = ScheduleDeleteMode::FailOnceThenOk;
    initial.schedules.push(Schedule {
        region: String::from(REGION),
        name: String::from(SCHEDULE_NAME),
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-sched-retry-", None);
    let snapshot: Snapshot = check_both_in(
        "a refused schedule delete",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
        },
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(count_requests(&snapshot, "DELETE /scheduler"), 2);
    let tokens: Vec<&String> = snapshot
        .requests
        .iter()
        .filter(|line| return line.contains("DELETE /scheduler"))
        .collect();
    assert_eq!(tokens.len(), 2, "both attempts must be counted");
    assert_eq!(
        tokens[0], tokens[1],
        "both attempts must carry the same normalized request line"
    );
}

/// An unreadable accepted terminate answer is retried ten times and then fails uncertain.
#[test]
fn retries_an_unreadable_accepted_terminate_answer_ten_times() {
    let mut initial: World = world_with_machine();
    initial.terminate = TerminateMode::CutOff;
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-cutoff-", None);
    let snapshot: Snapshot = check_both_in(
        "an unreadable accepted answer",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
        },
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(count_requests(&snapshot, "TerminateInstances"), 10);
    assert!(
        snapshot
            .stderr
            .contains("accepted the request and answered something mvm cannot read"),
        "the failure must keep today's uncertain sentence: {}",
        snapshot.stderr
    );
    assert!(
        snapshot
            .home
            .iter()
            .any(|(path, _, _)| return path == "aws-data/machines/dev.json"),
        "the machine record must stay"
    );
}

/// A schedule Amazon says is already gone counts as removed and the destroy goes on.
#[test]
fn treats_a_missing_schedule_as_removed() {
    let initial: World = world_with_machine();
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-gone-schedule-", None);
    let snapshot: Snapshot = check_both_in(
        "a schedule already gone",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
        },
        &[],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(0));
    assert!(
        snapshot
            .stdout
            .contains("VM dev destroyed: Amazon says terminated")
    );
    assert_eq!(count_requests(&snapshot, "DELETE /scheduler"), 1);
}

/// A refused launch-template delete is retried once after a 5xx and succeeds.
#[test]
fn retries_a_refused_launch_template_delete() {
    let mut initial: World = world_with_machine();
    initial.template_fails_once = true;
    initial.templates.push(Template {
        id: String::from(LEFT_TEMPLATE_ID),
        name: String::from(LEFT_TEMPLATE_NAME),
        region: String::from(REGION),
        ours: true,
    });
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox(
        "mvm-aws-destroy-template-retry-",
        Some("{\"Schedules\":[]}"),
    );
    let snapshot: Snapshot = check_both_in(
        "a refused template delete",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, None);
        },
        &[],
        FRESH_EXPIRATION,
        false,
    );
    assert_eq!(snapshot.status, Some(0));
    assert_eq!(count_requests(&snapshot, "DeleteLaunchTemplate"), 2);
    assert!(
        !snapshot.world_after.contains("template lt-made-up-left"),
        "the template must be gone"
    );
}

/// A machine Amazon never says is terminated ends the wait at its deadline.
#[test]
fn stops_waiting_when_amazon_never_says_terminated() {
    let mut initial: World = world_with_machine();
    initial.terminate = TerminateMode::NeverTerminates;
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-wait-", None);
    let snapshot: Snapshot = check_both_in(
        "a machine that never terminates",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
        },
        &[
            ("MVM_AWS_RETRY_MS", "600"),
            ("MVM_AWS_WAIT_DEADLINE_MS", "400"),
        ],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(1));
    assert!(
        snapshot
            .stderr
            .contains("did not see i-made-up-one terminated (it is running) before its deadline"),
        "the failure must name the machine's state and deadline: {}",
        snapshot.stderr
    );
    assert_eq!(count_requests(&snapshot, "TerminateInstances"), 1);
    assert_eq!(count_requests(&snapshot, "Name=instance-id"), 1);
}

/// How long one call to Amazon may take in the test with a call that never answers.
/// What:
///     Milliseconds,
///     as the variable `MVM_AWS_CALL_DEADLINE_MS` takes them.
/// Why:
///     The bound also holds for the calls that do answer.
///     On a full machine Node's first call once took longer than 200 milliseconds (2027-01-01).
const HANGING_CALL_DEADLINE_MS: &str = "3000";

/// A hanging terminate request ends at the call deadline and is sent once.
#[test]
fn reports_a_hanging_terminate_at_its_deadline() {
    let mut initial: World = world_with_machine();
    initial.terminate = TerminateMode::Hang;
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-hang-", None);
    let snapshot: Snapshot = check_both_in(
        "a hanging terminate",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|inner: &Sandbox| {
            write_machine_record(inner, MACHINE_NAME, REGION, Some(SCHEDULE_NAME));
        },
        &[("MVM_AWS_CALL_DEADLINE_MS", HANGING_CALL_DEADLINE_MS)],
        FRESH_EXPIRATION,
        true,
    );
    assert_eq!(snapshot.status, Some(1));
    assert_eq!(count_requests(&snapshot, "TerminateInstances"), 1);
    assert!(
        snapshot.stderr.contains(
            format!("did not finish before its {HANGING_CALL_DEADLINE_MS}ms deadline").as_str()
        ),
        "the failure must name the deadline: {}",
        snapshot.stderr
    );
    assert!(
        snapshot
            .stderr
            .contains("Amazon did not confirm every machine terminated"),
        "the deadline failure must be wrapped in the not-confirmed sentence"
    );
}

/// Forms the program does not answer are handed over before any request.
#[test]
fn hands_over_forms_the_program_does_not_answer() {
    let mut initial: World = empty_world();
    initial.regions = vec![String::from(REGION)];
    let world: Arc<Mutex<World>> = Arc::new(Mutex::new(initial.clone()));
    let server: TestServer = start_server(Arc::clone(&world));
    let sandbox: Sandbox = make_sandbox("mvm-aws-destroy-handover-", None);
    let all: Snapshot = check_hand_over_in(
        "the --all sweep",
        &["destroy", "--all"],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[],
        FRESH_EXPIRATION,
    );
    assert_eq!(all.status, Some(0));
    let verbose: Snapshot = check_hand_over_in(
        "a verbose call",
        &["destroy", "--verbose", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[("MONOCHROMATIC_LOG_CONSOLE", "off")],
        FRESH_EXPIRATION,
    );
    assert_eq!(verbose.status, Some(1));
    let stale: Snapshot = check_hand_over_in(
        "stale cached credentials",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[],
        STALE_EXPIRATION,
    );
    assert_eq!(stale.status, Some(1));
    let configured: Snapshot = check_hand_over_in(
        "a configured aws command",
        &["destroy", MACHINE_NAME],
        &sandbox,
        &server,
        &world,
        &initial,
        &|_inner: &Sandbox| {},
        &[("MVM_AWS_COMMAND", "[\"/nowhere/made-up-aws\"]")],
        FRESH_EXPIRATION,
    );
    assert_eq!(configured.status, Some(1));
}
