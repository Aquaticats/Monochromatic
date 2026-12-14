//! Unit tests of one `update`'s first pass over independent registries:
//! the three package registries answer at the same time,
//! one service takes its lookups in plan order and one at a time,
//! each answer locks under the tool that asked for it,
//! and no lookup is made for a request that asks no registry.
//! Why:
//! `update` reads `registry.npmjs.org`,
//! `pypi.org` and `crates.io` (the hosts `src/toolchain/update_registry.rs` names),
//! and a plan holding tools from all three waits for the sum of those answers
//! when the run asks them one after another.
//! The owner asked on 2026-12-13 for the packages to move at the same time as the work,
//! with one outstanding lookup per service.
//! These controls hand `run_update` a client that shares itself through `HttpGet::for_parallel_lookups`:
//! each lookup parks until every service it must meet has been seen,
//! so a first pass that asks them one after another never fills that gate,
//! fails on the record the fake wrote rather than on how fast the machine is,
//! and still ends,
//! because every wait is bounded.
//! The requests are the plan's own (`npm:` and `pipx:` ask their registry for `latest`,
//! and an exact `npm:` or `cargo:` version asks none,
//! as `README.md` states under "Updating named tools"),
//! so nothing here reaches a registry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const http = new OverlappingRegistries(answers, { services: ['npm', 'pypi', 'crates'] });
//! const report = runUpdate(scope, env, new FakeRunner(), http, linux(), false);
//! expect(http.gateOutcomes).toEqual([true, true, true]);   // every lookup met the others
//! expect(lockedVersions(scope)).toEqual([['npm:wrangler', '4.156.0'], ...]);
//! ```

use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Condvar,
    Mutex,
    MutexGuard,
};
use std::time::{
    Duration,
    Instant,
};

use super::fakes::FakeRunner;
use super::fixtures::sample_scope_on_disk;
use super::http::{
    HttpError,
    HttpGet,
    HttpResponse,
};
use super::lock::Lock;
use super::scope::{
    EnvMap,
    Scope,
};
use super::update::{
    OutcomeKind,
    UpdateReport,
    run_update,
    run_update_for,
};
use super::update_named_tests::VITE_URL;
use super::update_tests::{
    CRATES_URL,
    NPM_URL,
    PYPI_URL,
    linux,
    outcome_of,
    read_lock,
};

//region the three services and the gated fake

/// What:
/// One of the three package registries a first pass asks for a version.
/// Why:
/// The controls count,
/// order and gate lookups by the service their URL names.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Service {
    /// `registry.npmjs.org`.
    Npm,
    /// `pypi.org`.
    Pypi,
    /// `crates.io`.
    Crates,
}

/// The methods of `Service`.
impl Service {
    /// What:
    /// The service a URL belongs to,
    /// or `None` for a URL that names no registry.
    /// Why:
    /// A request this fake cannot count is one these controls cannot judge,
    /// so `get` refuses it instead of answering it.
    fn of(url: &str) -> Option<Service> {
        if url.starts_with("https://registry.npmjs.org/") {
            return Some(Service::Npm);
        }
        if url.starts_with("https://pypi.org/") {
            return Some(Service::Pypi);
        }
        if url.starts_with("https://crates.io/") {
            return Some(Service::Crates);
        }
        return None;
    }
}

/// What:
/// What the fake recorded about the lookups it has answered so far.
/// Why:
/// The controls read one record for both proofs:
/// which services were inside the client at the same time,
/// and which order one service asked its URLs in.
#[derive(Default)]
struct Trace {
    /// Every URL asked for,
    /// in the order the fake saw it.
    requests: Vec<String>,
    /// Every URL one service asked for,
    /// in that service's own order.
    asked: BTreeMap<Service, Vec<String>>,
    /// The services seen at least once,
    /// which the gate latches on.
    seen: BTreeSet<Service>,
    /// How many lookups of one service are inside the fake now.
    in_flight: BTreeMap<Service, usize>,
    /// The most lookups of one service the fake ever held at once.
    most_in_flight: BTreeMap<Service, usize>,
    /// For each gated lookup,
    /// whether every service it had to meet had been seen before it answered.
    gate_outcomes: Vec<bool>,
    /// For each lookup of a fake watching the lock file,
    /// whether the lock existed when that lookup answered.
    lock_existed_at_answer: Vec<bool>,
    /// How many gated lookups have handed their answer back.
    released: usize,
    /// Whether a bounded wait expired,
    /// which is how a serial first pass fails rather than hangs.
    gave_up: bool,
}

/// The methods of `Trace`.
impl Trace {
    /// What:
    /// Records that one lookup has started and is inside `get`.
    /// Why:
    /// The service's arrival order and its peak concurrency are what the order and one-at-a-time controls assert.
    fn enter(
        &mut self,
        service: Service,
        url: &str,
    ) {
        self.requests.push(url.to_string());
        self.asked.entry(service).or_default().push(url.to_string());
        self.seen.insert(service);
        let in_flight: &mut usize = self.in_flight.entry(service).or_insert(0);
        *in_flight += 1;
        let most: &mut usize = self.most_in_flight.entry(service).or_insert(0);
        if *in_flight > *most {
            *most = *in_flight;
        }
    }

    /// Records that one lookup has left `get`.
    fn leave(
        &mut self,
        service: Service,
    ) {
        let in_flight: &mut usize = self.in_flight.entry(service).or_insert(0);
        *in_flight -= 1;
    }
}

/// What:
/// Which services a first pass must show at the same time,
/// and the order its answers may come back in.
/// Why:
/// A lookup may answer only once every service it must meet has started,
/// so the record proves the first pass overlapped without measuring wall-clock time,
/// and the release order proves an answer is not filed by the order it arrived in.
struct Gate {
    /// The services that must all have been seen before a gated lookup answers.
    services: Vec<Service>,
    /// The order gated lookups hand their answers back;
    /// empty means any order.
    release_order: Vec<Service>,
}

/// What:
/// An `HttpGet` that shares itself with independent lookups,
/// answers a table of registry documents,
/// and records what each lookup saw.
/// Why:
/// A first pass allowed to overlap is proven only by a client that waits for its peers,
/// and the ordinary `FakeHttp` answers through a `RefCell`,
/// which cannot be shared and so keeps the serial path.
struct OverlappingRegistries {
    /// URL to the body the fake answers with.
    answers: Vec<(String, Vec<u8>)>,
    /// The gate,
    /// when a control wants the first pass to meet itself.
    gate: Option<Gate>,
    /// The lock file a control watches,
    /// so a write made before the first pass ended is recorded.
    lock_file: Option<PathBuf>,
    /// The record every lookup writes and every waiting lookup reads.
    state: Mutex<Trace>,
    /// Wakes the lookups whose next step another lookup made possible.
    wake: Condvar,
}

/// The methods of `OverlappingRegistries`.
impl OverlappingRegistries {
    /// A fake that answers `answers` and lets every lookup through at once.
    fn answering(answers: &[(&str, String)]) -> OverlappingRegistries {
        let mut served: Vec<(String, Vec<u8>)> = Vec::new();
        for (url, body) in answers {
            served.push(((*url).to_string(), body.as_bytes().to_vec()));
        }
        return OverlappingRegistries {
            answers: served,
            gate: None,
            lock_file: None,
            state: Mutex::new(Trace::default()),
            wake: Condvar::new(),
        };
    }

    /// The same fake,
    /// recording whether the lock file `lock_file` existed each time a lookup answered.
    fn watching_lock_file(
        mut self,
        lock_file: PathBuf,
    ) -> OverlappingRegistries {
        self.lock_file = Some(lock_file);
        return self;
    }

    /// The same fake,
    /// with lookups that wait for the services `gate` names.
    fn gated_by(
        mut self,
        gate: Gate,
    ) -> OverlappingRegistries {
        self.gate = Some(gate);
        return self;
    }

    /// Every URL asked for,
    /// in the order the fake saw it.
    fn requests(&self) -> Vec<String> {
        let trace: MutexGuard<'_, Trace> = self.state.lock().expect("the fake network's record");
        return trace.requests.clone();
    }

    /// Every URL one service asked for,
    /// in that service's own order.
    fn asked_of(
        &self,
        service: Service,
    ) -> Vec<String> {
        let trace: MutexGuard<'_, Trace> = self.state.lock().expect("the fake network's record");
        return trace.asked.get(&service).cloned().unwrap_or_default();
    }

    /// The most lookups of one service the fake ever held inside `get` at once.
    fn most_in_flight(
        &self,
        service: Service,
    ) -> usize {
        let trace: MutexGuard<'_, Trace> = self.state.lock().expect("the fake network's record");
        return trace.most_in_flight.get(&service).copied().unwrap_or(0);
    }

    /// For each gated lookup,
    /// whether it met every service it waited for before it answered.
    fn gate_outcomes(&self) -> Vec<bool> {
        let trace: MutexGuard<'_, Trace> = self.state.lock().expect("the fake network's record");
        return trace.gate_outcomes.clone();
    }

    /// For each lookup,
    /// whether the lock file this fake watches existed when that lookup answered.
    fn lock_existed_at_answer(&self) -> Vec<bool> {
        let trace: MutexGuard<'_, Trace> = self.state.lock().expect("the fake network's record");
        return trace.lock_existed_at_answer.clone();
    }

    /// Waits on the record until another lookup wakes this one,
    /// and marks a wait that ended at its deadline.
    fn wait_bounded<'a>(
        &self,
        trace: MutexGuard<'a, Trace>,
        deadline: Instant,
    ) -> MutexGuard<'a, Trace> {
        let left: Duration = deadline.saturating_duration_since(Instant::now());
        let (mut woken, expired) = self
            .wake
            .wait_timeout(trace, left)
            .expect("the fake network's bounded wait");
        if expired.timed_out() {
            woken.gave_up = true;
        }
        return woken;
    }

    /// The answer for one URL,
    /// or the 404 an unserved URL gets,
    /// the way `FakeHttp` answers.
    fn answer(
        &self,
        url: &str,
    ) -> Result<HttpResponse, HttpError> {
        for (served, body) in &self.answers {
            if served == url {
                return Ok(HttpResponse {
                    status: 200,
                    body: body.clone(),
                });
            }
        }
        return Ok(HttpResponse {
            status: 404,
            body: b"not served by the fake".to_vec(),
        });
    }
}

/// Implements `HttpGet` for the gated fake.
impl HttpGet for OverlappingRegistries {
    /// The fake can be borrowed by independent lookups:
    /// its record is a mutex and its answers are read-only.
    fn for_parallel_lookups(&self) -> Option<&(dyn HttpGet + Sync)> {
        return Some(self);
    }

    /// What:
    /// Records the lookup,
    /// waits for the services the gate names,
    /// and answers from the table.
    /// Why:
    /// The wait is the control:
    /// a lookup that answers before having seen its peers is recorded as one that did not meet them,
    /// and the record is what the test asserts.
    fn get(
        &self,
        url: &str,
        _headers: &[(String, String)],
        _max_bytes: usize,
    ) -> Result<HttpResponse, HttpError> {
        let service: Service =
            Service::of(url).expect("a first pass asks only the three package registries");
        let deadline: Instant = Instant::now() + GATE_WAIT;
        let mut trace: MutexGuard<'_, Trace> =
            self.state.lock().expect("the fake network's record");
        trace.enter(service, url);
        self.wake.notify_all();
        if let Some(gate) = &self.gate {
            while !every_service_seen(&trace, &gate.services) && !trace.gave_up {
                trace = self.wait_bounded(trace, deadline);
            }
            let met: bool = every_service_seen(&trace, &gate.services);
            trace.gate_outcomes.push(met);
            if met && !gate.release_order.is_empty() {
                let turn: usize = gate
                    .release_order
                    .iter()
                    .position(|ordered| return *ordered == service)
                    .expect("every gated service has a place in the release order");
                while !trace.gave_up && trace.released < turn {
                    trace = self.wait_bounded(trace, deadline);
                }
            }
            trace.released += 1;
        }
        if let Some(lock_file) = &self.lock_file {
            trace.lock_existed_at_answer.push(lock_file.exists());
        }
        trace.leave(service);
        self.wake.notify_all();
        drop(trace);
        return self.answer(url);
    }

    /// The fake serves no download,
    /// so a control that needs one is refused rather than answered.
    fn download(
        &self,
        url: &str,
        _target: &Path,
        _max_bytes: u64,
    ) -> Result<String, HttpError> {
        return Err(HttpError {
            url: url.to_string(),
            message: "the fake serves no download".to_string(),
        });
    }
}

/// Whether every service in `services` has been seen by a lookup already.
fn every_service_seen(
    trace: &Trace,
    services: &[Service],
) -> bool {
    for service in services {
        if !trace.seen.contains(service) {
            return false;
        }
    }
    return true;
}

/// What:
/// How long one gated lookup waits for the services it must meet.
/// Why:
/// The wait has to end for a first pass that reads the services one after another,
/// so that control fails on the record the fake wrote rather than by hanging.
/// Twenty seconds is far longer than starting three scoped workers takes on a loaded machine,
/// and a serial run pays it once per test,
/// not once per lookup,
/// because the first expiry stops every later wait,
/// while nextest runs the three controls in parallel.
const GATE_WAIT: Duration = Duration::from_secs(20);

/// The npm document a registry answers for a `latest` dist-tag.
fn dist_tags(version: &str) -> String {
    return format!("{{\"dist-tags\": {{\"latest\": \"{version}\"}}}}");
}

/// The PyPI document a registry answers for its newest version.
fn pypi_release(version: &str) -> String {
    return format!("{{\"info\": {{\"version\": \"{version}\"}}}}");
}

/// The crates.io document a registry answers for its newest stable version.
fn crate_release(version: &str) -> String {
    return format!("{{\"crate\": {{\"max_stable_version\": \"{version}\"}}}}");
}

//endregion

//region the plans and what a run leaves

/// What:
/// A plan whose three tools come from the three package registries,
/// in the order npm,
/// PyPI,
/// crate.
/// Why:
/// One entry per service is the shape the overlap control reads:
/// three lookups,
/// three services,
/// one gate.
const ONE_TOOL_PER_SERVICE_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "npm:wrangler": { "request": "npm:wrangler@latest", "route": "mpm-pnpm", "manager": "pnpm", "packageId": "wrangler", "bins": ["wrangler"] },
    "pipx:slopo": { "request": "pipx:slopo@latest", "route": "mpm-uvx", "manager": "uvx", "packageId": "slopo", "bins": ["slopo"] },
    "cargo:fd-find": { "request": "cargo:fd-find@latest", "route": "cargo-binstall", "manager": "cargo", "packageId": "fd-find", "bins": ["fd"] },
  },
}
"#;

/// What:
/// A plan whose two npm tools come before its PyPI tool.
/// Why:
/// Two lookups of one service are what the order control reads,
/// and the PyPI lookup gives the first of them a peer to meet on the gate.
const TWO_NPM_TOOLS_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "npm:wrangler": { "request": "npm:wrangler@latest", "route": "mpm-pnpm", "manager": "pnpm", "packageId": "wrangler", "bins": ["wrangler"] },
    "npm:vite": { "request": "npm:vite@latest", "route": "mpm-pnpm", "manager": "pnpm", "packageId": "vite", "bins": ["vite"] },
    "pipx:slopo": { "request": "pipx:slopo@latest", "route": "mpm-uvx", "manager": "uvx", "packageId": "slopo", "bins": ["slopo"] },
  },
}
"#;

/// What:
/// A plan with two exact requests and two `latest` requests.
/// Why:
/// An exact npm or crate version needs no lookup,
/// so these four entries ask only the npm and PyPI services,
/// and each of those once.
const EXACT_REQUESTS_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "npm:wrangler": { "request": "npm:wrangler@latest", "route": "mpm-pnpm", "manager": "pnpm", "packageId": "wrangler", "bins": ["wrangler"] },
    "npm:vite": { "request": "npm:vite@7.0.0", "route": "mpm-pnpm", "manager": "pnpm", "packageId": "vite", "bins": ["vite"] },
    "cargo:fastmod": { "request": "cargo:fastmod@2.0.0", "route": "cargo-binstall", "manager": "cargo", "packageId": "fastmod", "bins": ["fastmod"] },
    "pipx:slopo": { "request": "pipx:slopo@latest", "route": "mpm-uvx", "manager": "uvx", "packageId": "slopo", "bins": ["slopo"] },
  },
}
"#;

/// What:
/// A scope holding `plan` and no lock,
/// so the run resolves every entry.
/// Why:
/// A lock row from an earlier run would keep an exact request out of the first pass these controls count.
fn scope_with(plan: &str) -> (tempfile::TempDir, Scope, EnvMap) {
    let (directory, scope, env) = sample_scope_on_disk();
    fs::write(&scope.plan_file, plan).expect("write the plan");
    fs::remove_file(&scope.lock_file).expect("start without a lock");
    return (directory, scope, env);
}

/// What:
/// The lock's rows as tool id and version,
/// in the order the file holds them.
/// Why:
/// One list proves both pairings at once:
/// each version sits under its own tool,
/// and the rows keep the plan's order.
fn locked_versions(scope: &Scope) -> Vec<(String, String)> {
    let lock: Lock = read_lock(scope);
    let mut rows: Vec<(String, String)> = Vec::new();
    for tool in &lock.tools {
        rows.push((tool.declaration.id.clone(), tool.version.clone()));
    }
    return rows;
}

/// The tool ids the report named,
/// in the order it named them.
fn reported_ids(report: &UpdateReport) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for outcome in &report.outcomes {
        ids.push(outcome.id.clone());
    }
    return ids;
}

/// The rows the three-service plan's answers imply,
/// in plan order.
fn one_tool_per_service_rows() -> Vec<(String, String)> {
    return vec![
        ("npm:wrangler".to_string(), "4.156.0".to_string()),
        ("pipx:slopo".to_string(), "0.9.0".to_string()),
        ("cargo:fd-find".to_string(), "10.5.0".to_string()),
    ];
}

/// The rows the exact-requests plan's answers imply,
/// in plan order,
/// with the named npm tool at the version `wrangler` moved to.
fn exact_request_rows(wrangler: &str) -> Vec<(String, String)> {
    return vec![
        ("npm:wrangler".to_string(), wrangler.to_string()),
        ("npm:vite".to_string(), "7.0.0".to_string()),
        ("cargo:fastmod".to_string(), "2.0.0".to_string()),
        ("pipx:slopo".to_string(), "0.9.0".to_string()),
    ];
}

//endregion

//region the controls

#[test]
fn the_three_services_answer_the_first_pass_at_the_same_time() {
    let (_directory, scope, env) = scope_with(ONE_TOOL_PER_SERVICE_PLAN);
    let http: OverlappingRegistries = OverlappingRegistries::answering(&[
        (NPM_URL, dist_tags("4.156.0")),
        (PYPI_URL, pypi_release("0.9.0")),
        (CRATES_URL, crate_release("10.5.0")),
    ])
    .gated_by(Gate {
        services: vec![Service::Npm, Service::Pypi, Service::Crates],
        release_order: Vec::new(),
    })
    .watching_lock_file(scope.lock_file.clone());
    let report: UpdateReport =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("updated");
    assert!(report.wrote);
    let lock_at_answers: Vec<bool> = http.lock_existed_at_answer();
    assert!(
        lock_at_answers.iter().all(|seen| return !*seen),
        "the lock was written while a first-pass lookup was still outstanding: {lock_at_answers:?}"
    );
    let mut asked: Vec<String> = http.requests();
    asked.sort();
    let mut expected: Vec<String> = vec![
        NPM_URL.to_string(),
        PYPI_URL.to_string(),
        CRATES_URL.to_string(),
    ];
    expected.sort();
    assert_eq!(
        asked, expected,
        "each service answered exactly one lookup, and no lookup was made twice"
    );
    let outcomes: Vec<bool> = http.gate_outcomes();
    assert_eq!(
        outcomes.len(),
        http.requests().len(),
        "every lookup the fake answered came through the gate"
    );
    assert!(
        outcomes.iter().all(|met| return *met),
        "a lookup answered before the other services had started: {outcomes:?}"
    );
    assert_eq!(locked_versions(&scope), one_tool_per_service_rows());
}

#[test]
fn answers_released_in_reverse_order_still_lock_under_the_tool_that_asked() {
    let (_directory, scope, env) = scope_with(ONE_TOOL_PER_SERVICE_PLAN);
    let http: OverlappingRegistries = OverlappingRegistries::answering(&[
        (NPM_URL, dist_tags("4.156.0")),
        (PYPI_URL, pypi_release("0.9.0")),
        (CRATES_URL, crate_release("10.5.0")),
    ])
    .gated_by(Gate {
        services: vec![Service::Npm, Service::Pypi, Service::Crates],
        release_order: vec![Service::Crates, Service::Npm, Service::Pypi],
    });
    let report: UpdateReport =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("updated");
    let outcomes: Vec<bool> = http.gate_outcomes();
    assert!(
        outcomes.iter().all(|met| return *met),
        "a lookup answered before the other services had started: {outcomes:?}"
    );
    assert_eq!(
        reported_ids(&report),
        vec![
            "npm:wrangler".to_string(),
            "pipx:slopo".to_string(),
            "cargo:fd-find".to_string(),
        ],
        "the report keeps the plan's order"
    );
    assert_eq!(
        locked_versions(&scope),
        one_tool_per_service_rows(),
        "filing this run's answers by the order they arrived would put the crate's version under the npm tool"
    );
}

#[test]
fn one_service_takes_its_lookups_in_plan_order_one_at_a_time() {
    let (_directory, scope, env) = scope_with(TWO_NPM_TOOLS_PLAN);
    let http: OverlappingRegistries = OverlappingRegistries::answering(&[
        (NPM_URL, dist_tags("4.156.0")),
        (VITE_URL, dist_tags("7.1.0")),
        (PYPI_URL, pypi_release("0.9.0")),
    ])
    .gated_by(Gate {
        services: vec![Service::Npm, Service::Pypi],
        release_order: Vec::new(),
    });
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("updated");
    assert_eq!(
        http.asked_of(Service::Npm),
        vec![NPM_URL.to_string(), VITE_URL.to_string()],
        "the npm service asked the plan's npm tools in plan order"
    );
    assert_eq!(
        http.most_in_flight(Service::Npm),
        1,
        "a second npm lookup was inside the client while the first still was"
    );
    let outcomes: Vec<bool> = http.gate_outcomes();
    assert_eq!(
        outcomes.len(),
        http.requests().len(),
        "every lookup came through the gate"
    );
    assert!(
        outcomes.iter().all(|met| return *met),
        "an npm lookup answered before the PyPI lookup had started: {outcomes:?}"
    );
    assert_eq!(
        locked_versions(&scope),
        vec![
            ("npm:wrangler".to_string(), "4.156.0".to_string()),
            ("npm:vite".to_string(), "7.1.0".to_string()),
            ("pipx:slopo".to_string(), "0.9.0".to_string()),
        ]
    );
}

#[test]
fn a_first_pass_asks_no_registry_for_an_exact_request_and_asks_each_service_once() {
    let (_directory, scope, env) = scope_with(EXACT_REQUESTS_PLAN);
    let http: OverlappingRegistries = OverlappingRegistries::answering(&[
        (NPM_URL, dist_tags("4.156.0")),
        (PYPI_URL, pypi_release("0.9.0")),
    ]);
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("updated");
    let mut asked: Vec<String> = http.requests();
    asked.sort();
    let mut expected: Vec<String> = vec![NPM_URL.to_string(), PYPI_URL.to_string()];
    expected.sort();
    assert_eq!(
        asked, expected,
        "the exact npm and crate requests asked no registry, and no lookup was made twice"
    );
    assert_eq!(locked_versions(&scope), exact_request_rows("4.156.0"));
}

#[test]
fn a_named_update_asks_only_the_service_of_the_tool_it_names() {
    let (_directory, scope, env) = scope_with(EXACT_REQUESTS_PLAN);
    let first: OverlappingRegistries = OverlappingRegistries::answering(&[
        (NPM_URL, dist_tags("4.156.0")),
        (PYPI_URL, pypi_release("0.9.0")),
    ]);
    run_update(&scope, &env, &FakeRunner::new(), &first, &linux(), false)
        .expect("the first update");
    let second: OverlappingRegistries =
        OverlappingRegistries::answering(&[(NPM_URL, dist_tags("4.157.0"))]);
    let report: UpdateReport = run_update_for(
        &scope,
        &env,
        &FakeRunner::new(),
        &second,
        &linux(),
        false,
        &["npm:wrangler".to_string()],
    )
    .expect("the named update");
    assert_eq!(
        second.requests(),
        vec![NPM_URL.to_string()],
        "only the named npm tool's registry was asked"
    );
    assert_eq!(
        *outcome_of(&report, "npm:wrangler"),
        OutcomeKind::Updated {
            old_version: "4.156.0".to_string(),
            new_version: "4.157.0".to_string(),
        }
    );
    for kept in ["npm:vite", "cargo:fastmod", "pipx:slopo"] {
        assert_eq!(
            *outcome_of(&report, kept),
            OutcomeKind::Kept,
            "{kept} was kept, so its row is the lock's own"
        );
    }
    assert_eq!(locked_versions(&scope), exact_request_rows("4.157.0"));
}

//endregion
