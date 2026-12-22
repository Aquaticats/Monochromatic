//! What:
//!  An inert recording stand-in for the fixture campaign's Podman calls.
//! Why:
//!  The captured runtime corpus drove the TypeScript runner against these same recorded calls
//!  and evidence files without starting a container or mutation campaign.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fake-programs.ts
//! ```

pub use super::campaign_runtime_fake_simulation::FakePodmanState;
use super::campaign_runtime_fake_simulation::TESTED_IMAGE_ID;
/// Import the case state and simulated report writer.
use super::campaign_runtime_fake_simulation::{
    CAMPAIGN_IMAGE_ID,
    CONTAINER_ID,
    simulate_cargo_mutants,
};
/// Import ordered JSON rendering for the created command answer.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import Node-compatible path joining.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// Import the runtime program runner trait.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_environment::ProgramRunner;
/// Import the captured result and command call records.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::{
    CapturedResult,
    CommandCall,
};
/// Import the failure carrier.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
/// Import shared state and filesystem calls.
use std::collections::BTreeMap;
use std::fs;
/// Import the boxed future type of the runner trait.
use std::future::Future;
use std::pin::Pin;
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  `FakePodmanRunner` implements `ProgramRunner` over one recorded case state.
/// Why:
///  The Rust runner exercises the real campaign path while every program call stays inert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { run: (call) => handleFakePodman(call) };
/// ```
pub struct FakePodmanRunner {
    /// Shared case state read by the replay test after each run.
    pub state: Arc<Mutex<FakePodmanState>>,
    /// Case environment that drives simulated outcomes.
    pub environment: BTreeMap<String, String>,
}

/// What:
///  `result_of` builds one captured result from status and captured output.
/// Why:
///  The stand-in writes captured output only for inspection calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status, signal: '', stdout, stderr }
/// ```
fn result_of(
    status: i32,
    stdout: String,
    stderr: String,
) -> CapturedResult {
    // What: Build the captured result shape with no signal.
    // Why:  The stand-in exits with statuses and never signals itself.
    return CapturedResult {
        status,
        signal: String::new(),
        stdout,
        stderr,
    };
}

/// What:
///  `fail_if` reports the scripted failure for one named operation.
/// Why:
///  The fixture environment names one failing fake Podman call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.FAKE_FAIL === name) { process.stderr.write('fake podman failure: ' + name + '\n'); process.exit(status); }
/// ```
fn fail_if(
    environment: &BTreeMap<String, String>,
    name: &str,
    status: i32,
) -> Option<CapturedResult> {
    // What: Check whether the case names this failure.
    // Why:  The exact stderr text and status are captured.
    let failing: Option<&String> = environment.get("FAKE_FAIL");
    if failing.map(String::as_str) == Some(name) {
        return Some(result_of(
            status,
            String::new(),
            format!("fake podman failure: {name}\n"),
        ));
    }
    return None;
}

/// What:
///  `handle_call` executes one inert Podman call and returns its captured result.
/// Why:
///  Every recorded call and evidence side effect matches the TypeScript stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handleFakePodman(args);
/// ```
fn handle_call(
    state: &mut FakePodmanState,
    environment: &BTreeMap<String, String>,
    call: &CommandCall,
) -> CapturedResult {
    // What: Record the argument list before handling the call.
    // Why:  Tests compare every call in order.
    state.calls.push(call.args.clone());
    let args: &[String] = call.args.as_slice();
    let first: &str = args.first().map(String::as_str).unwrap_or("");
    let second: &str = args.get(1).map(String::as_str).unwrap_or("");
    // What: Handle image inspection for both the tested and campaign images.
    // Why:  The format flag distinguishes the ID call from the user call.
    if first == "image" && second == "inspect" {
        if let Some(failure) = fail_if(environment, "inspect-image", 125) {
            return failure;
        }
        if args
            .iter()
            .any(|argument| return argument == "{{.Config.User}}")
        {
            let user: String = environment
                .get("FAKE_IMAGE_USER")
                .cloned()
                .unwrap_or_else(|| return String::from("1000:1000"));
            return result_of(0, format!("{user}\n"), String::new());
        }
        let plain: &str =
            if environment.get("FAKE_FAIL").map(String::as_str) == Some("short-image-id") {
                "abc"
            } else {
                TESTED_IMAGE_ID
            };
        return result_of(0, format!("{plain}\n"), String::new());
    }
    // What: Handle the campaign image build.
    // Why:  The build copies the Containerfile and writes the image ID file.
    if first == "build" {
        if let Some(failure) = fail_if(environment, "build", 1) {
            return failure;
        }
        let context: &String = args.last().expect("build context argument");
        let containerfile_path: String = join_path(context.as_str(), "Containerfile");
        let content: String =
            fs::read_to_string(containerfile_path.as_str()).expect("Containerfile readable");
        state.containerfiles.push(content);
        if let Some(at) = args
            .iter()
            .position(|argument| return argument == "--iidfile")
        {
            let short: bool =
                environment.get("FAKE_FAIL").map(String::as_str) == Some("short-campaign-id");
            let digest: &str = if short { "abc" } else { CAMPAIGN_IMAGE_ID };
            fs::write(args[at + 1].as_str(), format!("sha256:{digest}\n"))
                .expect("image id written");
        }
        return result_of(0, String::new(), String::new());
    }
    // What: Handle container creation and remember its arguments.
    // Why:  Container inspection and simulated start read them back.
    if first == "create" {
        state.created_args = Some(args.to_vec());
        let short: bool =
            environment.get("FAKE_FAIL").map(String::as_str) == Some("short-container-id");
        let id: &str = if short { "abc" } else { CONTAINER_ID };
        return result_of(0, format!("{id}\n"), String::new());
    }
    // What: Handle container command inspection.
    // Why:  The wrong-command case answers a different command.
    if first == "container" && second == "inspect" {
        if environment.get("FAKE_FAIL").map(String::as_str) == Some("wrong-command") {
            return result_of(0, String::from("[\"other\"]\n"), String::new());
        }
        let created: Vec<String> = state
            .created_args
            .clone()
            .expect("created container exists before inspect");
        let image_at: usize = created
            .iter()
            .position(|argument| return argument == CAMPAIGN_IMAGE_ID)
            .expect("campaign image id argument exists");
        let command: Vec<String> = created[image_at + 1..].to_vec();
        return result_of(
            0,
            format!(
                "{}\n",
                stringify_compact(&JsValue::strings(command.as_slice()))
            ),
            String::new(),
        );
    }
    // What: Handle container removal.
    // Why:  The failure case exits seven without removing anything.
    if first == "rm" {
        if let Some(failure) = fail_if(environment, "rm", 7) {
            return failure;
        }
        return result_of(0, String::new(), String::new());
    }
    // What: Handle the attached start call.
    // Why:  A failure exits three and success simulates cargo-mutants.
    if first == "start" {
        if let Some(failure) = fail_if(environment, "start", 3) {
            return failure;
        }
        let status: i32 = simulate_cargo_mutants(state, environment);
        return result_of(status, String::new(), String::new());
    }
    return result_of(0, String::new(), String::new());
}

/// What:
///  `impl ProgramRunner for FakePodmanRunner` records and handles each call in order.
/// Why:
///  The runtime invokes the same `CommandCall` shape as production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run: async (call) => handleCall(call)
/// ```
impl ProgramRunner for FakePodmanRunner {
    /// What:
    ///  Handles one program call and returns its captured result.
    /// Why:
    ///  Every call is inert and writes only disposable fixture files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return handleFakePodman(call);
    /// ```
    fn run(
        &self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send>> {
        // What: Clone the shared state and environment for the owned future.
        // Why:  The returned future does not borrow this runner value.
        let state: Arc<Mutex<FakePodmanState>> = Arc::clone(&self.state);
        let environment: BTreeMap<String, String> = self.environment.clone();
        return Box::pin(async move {
            // What: Lock the case state while handling the call.
            // Why:  Calls share counters and recorded lists across runs.
            let mut locked = state.lock().expect("fake podman state lock");
            let mut result: CapturedResult = handle_call(&mut locked, &environment, &call);
            // What: Discard captured streams when the call did not request capture.
            // Why:  Inherited streams behave as empty captured fields in TypeScript.
            if !call.capture {
                result.stdout.clear();
                result.stderr.clear();
            }
            return Ok(result);
        });
    }
}
