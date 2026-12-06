//! What:
//!  Consumer-level controls for the commit a reference lock holds in a linked worktree,
//!  through the built executable:
//!  a removal or a prune keeps that commit where it cannot reach it,
//!  and a removal stops,
//! naming what is still held,
//! when no reference can hold it.
//! Why:
//!  The wrapper hands the removal to Git and cannot look afterwards,
//!  so only a command that starts the executable over a disposable repository
//!  shows that the person's commit survives the command that deletes its last reference
//!  (the owner's rule "never discard user data").
//!  The states a person really leaves are the ones these controls build:
//!  a checkout deleted before `git worktree prune`,
//!  and a lock file standing on the reference the commit should be kept on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = runWrapped(fixture, repo, ['worktree', 'prune']); // the commit is still there after `git gc --prune=now`
//! ```

/// Import the shared fixtures and bounded process helpers.
use super::commit::wrapped_commit;
use super::support::{
    Fixture,
    Observed,
    fixture,
    git,
    observe,
    remove,
    run_direct,
    run_wrapped,
    service_log,
    stderr_of,
    work_listing,
};
use git_policy_cli::current_step_record::CurrentStepRecord;
use git_policy_cli::held_commit_record::{
    Held,
    write,
};
use git_policy_cli::service_address_of_a_worktree::socket_address_of;
use git_policy_cli::service_client::{
    Activation,
    ClientConfig,
    wake,
};
use git_policy_cli::service_instance::instance_of;
use git_policy_cli::service_messages::render;
use git_policy_cli::service_protocol::HEARTBEAT_SILENCE;
use git_policy_cli::service_work::work_directory;
use git_policy_cli::transaction_git::GitContext;
use git_policy_cli::wait_ceilings::{
    ANSWER_CEILING,
    HAND_OVER_GREETING_WAIT,
    SHORT_EXTRA_WAIT,
    WITHDRAW_CEILING,
    waiting_notice_after,
};
use git_policy_cli::work_item::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    RECOVERING,
    WorkItem,
    state_directory,
};
use git_policy_cli::worktree_added_by_the_wrapper::record;
use git_policy_cli::worktree_remove_hand_over_queue_and_wake::{
    WORKTREE_REMOVAL_REFERENCE,
    hand_over_worktree_removal,
    worktree_removal_item,
};
use std::path::{
    Path,
    PathBuf,
};

/// The branch the linked worktree has checked out.
const BRANCH: &str = "feature";

/// The file the held commit changes.
const EDITED: &str = "edited.txt";

/// The batch number of the held commit.
const SEQ: u64 = 7;

/// The file the landed branch adds,
/// which is the commit the merge brings in.
const LANDED: &str = "feature.txt";

/// The name of the linked worktree inside the repository's own registrations.
const LINKED_REGISTRATION: &str = "worktrees/linked";

/// How long a control waits for the removal a merge handed over,
/// far beyond what a healthy run needs.
const HANDOVER_PATIENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// The pause between two looks at the worktree a handed-over removal names.
const HANDOVER_STEP: std::time::Duration = std::time::Duration::from_millis(10);

/// How long the hand-over may stand still before the wait hands the removal over once more.
/// Why this figure:
///   One whole run of the executable's target on a rented machine,
/// which `doc/troubleshooting/git-policy-cli-a-landed-removals-control-reads-the-record-of-its-hand-over.md`
///  records with its log,
///  ran 1,529 controls of which 1,529 passed,
/// and left this control's record settled and the worktree
///  and its registration gone by the time the merge command returned;
///  that command took 181 ms alone and 232 ms in the whole run.
///  The hand-over of one small worktree finishes in a fifth of a second,
///  so two seconds is nearly nine times the whole measured hand-over,
///  and a record that has not moved for two seconds is one nothing will move.
///  This bounds the wait asking again and never the work,
/// which is why the 60 s bound is unchanged.
const HANDOVER_LOOK_AGAIN: std::time::Duration = std::time::Duration::from_secs(2);

/// The kind a record of this queue carries when it names a subvolume to delete,
/// which a landed removal's record and a leaving's and a snapshot-ahead hand-over's all carry.
const RECORD_KIND: &str = "subvolume-delete-";

/// Real Git's answer to a question,
/// trimmed,
/// as text.
/// Why:
///  A control compares the reference name real Git reports,
/// and the binary harness has no reader of a direct command's standard output.
fn git_said(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output: std::process::Output = git(fixture, directory, arguments);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// What one fixture holds:
///  the repository the commands run in,
/// and the linked worktree whose commit is held.
struct HeldScene {
    /// The fixture whose wrapper link every command starts.
    fixture: Fixture,
    /// The main checkout every command runs in.
    repo: PathBuf,
    /// The linked worktree the held commit belongs to.
    linked: PathBuf,
    /// The common Git directory of the repository.
    common: PathBuf,
    /// The commit no branch names.
    held: String,
}

impl HeldScene {
    /// The name the commit is kept on.
    fn kept_name(&self) -> String {
        return format!("refs/cli-git/kept/{SEQ}");
    }

    /// The name beside it,
    /// written when the first cannot be.
    fn rescue_name(&self) -> String {
        return format!("refs/cli-git/kept/{SEQ}-rescue");
    }

    /// Plant the lock file an update of `name` refused,
    /// as a killed or a concurrent Git leaves it.
    fn plant_lock(
        &self,
        name: &str,
    ) {
        let lock: PathBuf = self.common.join(format!("{name}.lock"));
        std::fs::create_dir_all(lock.parent().expect("the directory of the lock"))
            .expect("the lock's directory");
        std::fs::write(lock.as_path(), b"").expect("the lock file");
    }

    /// What real Git's own maintenance says about the commit:
    /// its type,
    /// or nothing when no object holds it any more.
    fn object_type_after_maintenance(&self) -> String {
        git(&self.fixture, self.repo.as_path(), &["gc", "--prune=now"]);
        let asked: Observed = run_direct(
            &self.fixture,
            self.repo.as_path(),
            &["cat-file", "-t", self.held.as_str()],
        );
        return String::from_utf8_lossy(asked.stdout.as_slice())
            .trim()
            .to_string();
    }

    /// Every reference of the common Git directory that names the held commit.
    fn holders(&self) -> String {
        return git_said(
            &self.fixture,
            &self.repo,
            &[
                "for-each-ref",
                "--contains",
                self.held.as_str(),
                "--format=%(refname)",
            ],
        )
        .trim()
        .to_string();
    }
}

/// A repository,
/// a linked worktree of its own branch with the file the held commit changed,
/// and the record of the hold the wrapper's own hold writes:
/// the state a commit that met a reference lock leaves in that worktree.
fn a_held_commit(label: &str) -> HeldScene {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    let linked: PathBuf = fixture.root.join("linked");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked_text: String = linked.display().to_string();
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked_text.as_str(),
            "-b",
            BRANCH,
        ],
    );
    std::fs::write(linked.join(EDITED), b"the edit\n").expect("the edit");
    git(&fixture, linked.as_path(), &["add", "--", EDITED]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=the held edit"],
    );
    let held: String = git_said(&fixture, &linked, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    // The reference lock refused the branch write, so the branch still names the commit before it, and no reflog names the
    //  commit either: it was never on the branch, so the worktree's own reference is the only thing holding it.
    git(
        &fixture,
        linked.as_path(),
        &["reset", "--hard", "--quiet", "HEAD~1"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    git(
        &fixture,
        linked.as_path(),
        &[
            "update-ref",
            "--no-deref",
            format!("refs/worktree/cli-git-service/{SEQ}").as_str(),
            held.as_str(),
        ],
    );
    let common: PathBuf = repo.join(".git");
    let worktree_git_dir: PathBuf = common.join("worktrees/linked");
    let record: Held = Held {
        seq: SEQ,
        journal: fixture.root.join("journal"),
        repository: linked.clone(),
        common_dir: common.clone(),
        git_dir: worktree_git_dir.clone(),
        reference: git_policy_cli::ref_name::RefName::from_text(
            format!("refs/heads/{BRANCH}").as_str(),
        ),
        old: git_said(&fixture, &linked, &["rev-parse", "HEAD"])
            .trim()
            .to_string(),
        new: held.clone(),
        commits: vec![held.clone()],
        index: worktree_git_dir.join("index"),
        reflog: b"commit: the held edit".to_vec(),
        locks: vec![common.join(format!("refs/heads/{BRANCH}.lock"))],
        created: String::from("2026-01-01T00:00:00+00:00"),
    };
    write(worktree_git_dir.as_path(), &record).expect("the record of the hold");
    return HeldScene {
        fixture,
        repo,
        linked,
        common,
        held,
    };
}

/// What:
///  The step a control runs before each of the queue's folders is read,
///  so that it can move a record between two reads.
/// Why:
///   The window this reading closes is one record moving between two folders while the reading walks them,
///  and only a step between the reads can move the record there
///  (`run_before_each_folder_read` in `binary_support_observation_waiting_for_the_after_commit_work.rs`
///  is the same step for the wait over the after-commit work).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeAFolderRead = (folder: string) => void
/// ```
type BeforeAFolderRead = fn(folder: &str);

thread_local! {
    /// The step the running control installed,
    /// and nothing in an ordinary run.
    static BEFORE_A_FOLDER_READ: std::cell::Cell<Option<BeforeAFolderRead>> = const { std::cell::Cell::new(None) };
}

/// What:
///  Install the step a reading runs before it reads each folder,
///  or take the step away with `None`.
/// Why:
///  A control that means to move a record between two folders of one reading has to move it between two reads,
///  and this is the only point between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beforeEachFolderRead(step);
/// ```
fn run_before_each_folder_read(step: Option<BeforeAFolderRead>) {
    BEFORE_A_FOLDER_READ.with(|installed| {
        installed.set(step);
    });
}

/// What:
///  Whether the file at `path` is the record of a whole-worktree removal,
///  which is the only kind this wait is about.
/// Why:
///   A trash's record and a leaving's carry the same kind and the same file-name prefix,
///  and a wait that counted one of those as this hand-over's would say the removal had run
///  when nothing of this worktree had been touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheRemoval = (path) => decode(readFileSync(path)).ref === WORKTREE_REMOVAL_REFERENCE
/// ```
fn is_the_removal_of_a_whole_worktree(path: &Path) -> bool {
    return std::fs::read_to_string(path)
        .ok()
        .and_then(|text| {
            return WorkItem::decode(text.as_str()).ok();
        })
        .is_some_and(|item| {
            return item.branch_ref == WORKTREE_REMOVAL_REFERENCE;
        });
}

/// What the hand-over came to at one reading of its queue.
/// Why:
///   A wait has different work for each:
///  a running hand-over is waited for,
///  and a state that will never move is what makes the wait ask again
///  and,
/// if it is asked again and still does not move,
/// stop and say why.
enum TheHandover {
    /// A removal's record stands in a folder a claim waits in or works from.
    InFlight,
    /// A removal's record settled in `done`.
    Finished,
    /// A removal's record settled in `failed`,
    /// so the service decided to keep the worktree.
    Kept,
    /// No record of a whole-worktree removal is in the queue.
    NoRecord,
}

/// What:
///  Where the queue of a repository holds the records of a whole-worktree removal at one moment,
///  with the names of those records in each folder.
/// Why:
///   The hand-over's whole progress is these five folders,
///  and a wait that ended late has to say which of them the record was in when it gave up,
///  in words that tell a record never written from one settled and a worktree left standing.
///  The folders are read in the order a record moves through them,
///  so a record a claim moves forward during the reading lands in a folder the reading has not read yet:
///  that order is why one reading can decide (`A_RECORD_IN_FLIGHT_FOLDERS`
///  in `binary_support_observation_waiting_for_the_after_commit_work.rs`).
struct WhereTheRecordStands {
    /// The records waiting for the service's claim.
    pending: Vec<String>,
    /// The records a claim is recovering.
    recovering: Vec<String>,
    /// The records a service claimed.
    claimed: Vec<String>,
    /// The removals that finished.
    done: Vec<String>,
    /// The removals that were kept.
    failed: Vec<String>,
}

impl WhereTheRecordStands {
    /// What:
    ///  Read the queue of `work`,
    ///  keeping only the records of a whole-worktree removal.
    /// Why:
    ///   The same queue holds a push's records and a maintenance's,
    ///  and a reader counting those as this hand-over's would say the removal had not run.
    fn of(work: &Path) -> WhereTheRecordStands {
        let names_in = |state: &str| -> Vec<String> {
            let installed = BEFORE_A_FOLDER_READ.with(std::cell::Cell::get);
            if let Some(step) = installed {
                step(state);
            }
            let mut names: Vec<String> = std::fs::read_dir(work.join(state))
                .map(|listing| {
                    return listing
                        .flatten()
                        .map(|entry| {
                            return entry.path();
                        })
                        .filter(|path| {
                            return path.file_name().is_some_and(|name| {
                                return name.to_string_lossy().starts_with(RECORD_KIND);
                            }) && is_the_removal_of_a_whole_worktree(path);
                        })
                        .filter_map(|path| {
                            return path.file_name().map(|name| {
                                return name.to_string_lossy().into_owned();
                            });
                        })
                        .collect();
                })
                .unwrap_or_default();
            names.sort();
            return names;
        };
        return WhereTheRecordStands {
            pending: names_in(PENDING),
            recovering: names_in(RECOVERING),
            claimed: names_in(CLAIMED),
            done: names_in(DONE),
            failed: names_in(FAILED),
        };
    }

    /// What the hand-over came to at this reading.
    /// Why:
    ///   A wait acts on three states and only these:
    ///  a record a claim is waiting for or working on,
    ///  a removal that finished,
    ///  and a removal that was kept,
    ///  and what none of them holds says the sweep wrote no record at all.
    fn came_to(&self) -> TheHandover {
        if !self.done.is_empty() {
            return TheHandover::Finished;
        }
        if !self.failed.is_empty() {
            return TheHandover::Kept;
        }
        if !self.pending.is_empty() || !self.recovering.is_empty() || !self.claimed.is_empty() {
            return TheHandover::InFlight;
        }
        return TheHandover::NoRecord;
    }

    /// Whether a removal's record reached the folder a claim settles into.
    fn settled(&self) -> bool {
        return !self.done.is_empty() || !self.failed.is_empty();
    }

    /// Whether the queue holds a removal's record at all.
    fn any(&self) -> bool {
        return !self.pending.is_empty()
            || !self.recovering.is_empty()
            || !self.claimed.is_empty()
            || self.settled();
    }

    /// The five folders with the removal's records each holds,
    /// in the order a record moves through them.
    fn said(&self) -> String {
        return format!(
            "pending={:?} recovering={:?} claimed={:?} done={:?} failed={:?}",
            self.pending, self.recovering, self.claimed, self.done, self.failed
        );
    }
}

/// What:
///  What one wait for a handed-over removal saw,
///  with the moment each step of the hand-over happened:
///  the record leaving `pending`,
///  the record settling,
///  the worktree going,
///  and its registration following.
/// Why:
///   A wait that ended near its bound,
///  or at it,
///  says which step took that time only if it measured the steps;
///  a failure that names the queue alone says where the record stood and never when it got there.
///  The line is a measurement of the control's own,
///  so it goes to the control's own error stream,
///  and every line it prints is a step that happened.
struct HandoverSteps {
    /// The moment the merge returned.
    began: std::time::Instant,
    /// How many looks the wait took.
    looks: usize,
    /// The words of the last look,
    /// so a line prints only when the state moved.
    last: String,
    /// Whether an earlier look found the record still waiting in `pending`.
    saw_pending: bool,
    /// When the removal's record left `pending`.
    left_pending: Option<u128>,
    /// When the removal's record reached `done` or `failed`.
    settled: Option<u128>,
    /// When the worktree went.
    worktree_gone: Option<u128>,
    /// When the worktree's registration went.
    registration_gone: Option<u128>,
    /// How many times the wait handed the removal over again.
    asked_again: usize,
    /// The line the merge printed when its wake failed,
    /// if it printed one.
    wake_failed: Option<String>,
}

impl HandoverSteps {
    /// What:
    ///  Begin measuring at the moment the merge returned,
    ///  keeping the merge's own warning when its wake failed.
    /// Why:
    ///   A hand-over that was recorded and not woken is the one state where nothing will ever claim the record,
    ///  and the merge's warning is the only word that says so,
    ///  so the trace keeps it beside the queue's own progress.
    fn beginning_at_the_merge(
        said: &str,
        command_took: u128,
    ) -> HandoverSteps {
        let wake_failed: Option<String> = said
            .lines()
            .find(|line| {
                return line.contains("recorded and not woken");
            })
            .map(|line| {
                return line.trim().to_string();
            });
        // What the sweep did with the candidate, which is the line that says whether there is a record to wait for at all.
        let route: Option<String> = said
            .lines()
            .find(|line| {
                return line.contains("handed the removal of the worktree")
                    || line.contains("removed the worktree")
                    || line.contains("kept the worktree");
            })
            .map(|line| {
                return line.trim().to_string();
            });
        eprintln!(
            "[handed-over-removal] the merge took {command_took} ms and {}: {}",
            match wake_failed {
                Some(_) => "its own line says the removal was recorded and not woken",
                None => "it printed no line saying the removal was not woken",
            },
            wake_failed.as_deref().unwrap_or("")
        );
        eprintln!(
            "[handed-over-removal] what the sweep said it did: {}",
            route.as_deref().unwrap_or("(no line about a worktree)")
        );
        return HandoverSteps {
            began: std::time::Instant::now(),
            looks: 0,
            last: String::new(),
            saw_pending: false,
            left_pending: None,
            settled: None,
            worktree_gone: None,
            registration_gone: None,
            asked_again: 0,
            wake_failed,
        };
    }

    /// What:
    ///  Take one reading of the queue,
    ///  the worktree and its registration,
    ///  and print the state when it differs from the last look's.
    /// Why:
    ///   The wait looks every `HANDOVER_STEP` for up to `HANDOVER_PATIENCE`,
    ///  and printing the same state six thousand times hides the one line that moved.
    fn look(
        &mut self,
        records: &WhereTheRecordStands,
        linked_there: bool,
        registration_there: bool,
    ) {
        self.looks += 1;
        let now: u128 = self.began.elapsed().as_millis();
        // A record never written leaves no moment, so a look that finds `pending` empty counts only when the queue
        // holds the record in a folder a claim moved it to, or an earlier look saw it waiting.
        if !records.pending.is_empty() {
            self.saw_pending = true;
        } else if self.left_pending.is_none() && (self.saw_pending || records.any()) {
            self.left_pending = Some(now);
        }
        if self.settled.is_none() && records.settled() {
            self.settled = Some(now);
        }
        if self.worktree_gone.is_none() && !linked_there {
            self.worktree_gone = Some(now);
        }
        if self.registration_gone.is_none() && !registration_there {
            self.registration_gone = Some(now);
        }
        let words: String = format!(
            "worktree={} registration={} {}",
            match linked_there {
                true => "still there",
                false => "gone",
            },
            match registration_there {
                true => "still stands",
                false => "gone",
            },
            records.said()
        );
        if words != self.last {
            eprintln!("[handed-over-removal] +{now} ms: {words}");
            self.last = words;
        }
    }

    /// What:
    ///  The one line that says how long the hand-over took and what each step of it took.
    /// Why:
    ///   A reader of a whole run compares this line across the controls that ran,
    ///  so the slow step is the one with the number,
    ///  never the whole.
    fn finished(&self) -> String {
        return format!(
            "[handed-over-removal] the hand-over {} after {} ms and {} looks: record left pending at {}, settled at {}, worktree gone at {}, registration gone at {}, the removal was handed over again {} times, and the wake {}",
            match self.worktree_gone.is_some() && self.registration_gone.is_some() {
                true => "finished",
                false => "did not finish",
            },
            self.began.elapsed().as_millis(),
            self.looks,
            millis_or_never(self.left_pending),
            millis_or_never(self.settled),
            millis_or_never(self.worktree_gone),
            millis_or_never(self.registration_gone),
            self.asked_again,
            match self.wake_failed.as_ref() {
                Some(line) => format!("failed and the merge said so ({line})"),
                None => String::from("landed, as the merge printed no warning"),
            }
        );
    }

    /// What:
    ///  Record that the wait handed the removal over a second time,
    ///  which is the one act it takes on a hand-over that stands still.
    /// Why:
    ///   A run's log has to say when the wait stopped only waiting,
    ///  or a green control reads as one whose hand-over finished by itself.
    fn mended(&mut self) {
        self.asked_again += 1;
        eprintln!(
            "[handed-over-removal] +{} ms: the record stood still, so the wait handed the removal over again",
            self.began.elapsed().as_millis()
        );
    }
}

/// A step's moment in the wait,
/// in milliseconds after the merge returned,
/// or that it never happened.
fn millis_or_never(moment: Option<u128>) -> String {
    return match moment {
        Some(millis) => format!("+{millis} ms"),
        None => String::from("never"),
    };
}

/// What:
///  Hand the removal of this worktree to the commit service once more,
///  with the product's own hand-over and the fixture's own service.
/// Why:
///   A record that settled without removing the worktree,
///  and one nobody was told about,
///  are the two states in which the hand-over stopped moving,
///  and a later merge of this repository writes the same record again and wakes the same service.
///  The write and the wake are `hand_over_worktree_removal`'s
///  (`worktree_remove_hand_over_queue_and_wake.rs`),
///  and everything that decides the removal is asked again by the service before it destroys anything
///  (`remove_the_worktree_of`,
///  `worktree_remove_hand_over_service_removal.rs`),
///  so asking a second time can lose nothing a person wrote.
fn hand_the_removal_over_again(scene: &HeldScene) -> Result<(), String> {
    let Some(runtime) = super::support::service_runtime(&scene.fixture) else {
        return Err(String::from(
            "the fixture holds no runtime directory to wake a service in",
        ));
    };
    let context: GitContext = GitContext {
        real_git: PathBuf::from(super::support::REAL_GIT),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let told = |_context: &GitContext, git_dir: &Path| -> Result<(), String> {
        return wake_the_service_of(runtime.as_path(), git_dir);
    };
    return hand_over_worktree_removal(
        &context,
        scene.common.as_path(),
        scene.linked.as_path(),
        registration.as_path(),
        Some(scene.repo.as_path()),
        &told,
    )
    .map(|_record: WorkItem| ());
}

/// What:
///  Tell the fixture's commit service that a record of this repository waits for it,
///  with the message the merge sends and the bounds it sends it with.
/// Why:
///   The hand-over's wake is `wake_the_service`'s
///  (`worktree_remove_hand_over_queue_and_wake.rs`),
///  and every field of its configuration and every bound is copied from there.
///  Only the address is the fixture's own:
///  a test process has no session that names the runtime directory a fixture's services listen in,
///  and a wake with no manager to ask never starts a unit on this machine
///  (`start_watch` is nothing,
///  exactly as the wrapper's own hand-over builds it).
fn wake_the_service_of(
    runtime: &Path,
    git_dir: &Path,
) -> Result<(), String> {
    let instance: String = instance_of(git_dir);
    let config: ClientConfig = ClientConfig {
        address: socket_address_of(runtime, instance.as_str()),
        activation: Activation::Managed,
        start_wait: HAND_OVER_GREETING_WAIT,
        heartbeat_silence: HEARTBEAT_SILENCE,
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: ANSWER_CEILING,
        withdraw_ceiling: WITHDRAW_CEILING,
        waiting_notice_after: waiting_notice_after(),
        extra_wait: SHORT_EXTRA_WAIT,
        start_ceiling: HAND_OVER_GREETING_WAIT,
    };
    let mut silent: std::io::Sink = std::io::sink();
    return wake(&config, git_dir, None, &[], &mut silent).map_err(|failure| {
        return render(&failure);
    });
}

/// What:
///  Wait,
/// bounded,
/// for the worktree whose landed branch a merge handed to the commit service to go,
/// and for its registration to go with it.
/// Why:
///   The merge records that removal and returns
///  (`SPEC.md`,
///  "A worktree whose branch a merge landed is removed by those same routes"),
///  so the worktree stands until the service runs Git there,
///  and the sweep's own line says as much
///  (`done` under the record means the worktree is gone).
///  Reading the worktree right after the merge is therefore reading a state the merge is allowed to leave
///  (issue 6345).
///  Git deletes the worktree's files and then its registration
///  (`builtin/worktree.c`,
/// `remove_worktree`),
///  so the worktree is gone before the registration is,
///  and a wait for the directory alone lets the next assertion read the moment between the two.
///  A worktree that stays is the product's own answer,
///  and what the queue and the repository say about it is what a failure names,
///  so a failure says whether no record was ever written,
/// whether the record settled and left the files,
///  or whether the service wrote a reason for keeping it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForTheHandedOverRemoval(scene, sweepLine); // throws with the reason when the worktree stays
/// ```
fn the_handed_over_removal_finishes(
    scene: &HeldScene,
    said: &str,
    command_took: u128,
) -> Result<(), String> {
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let work: PathBuf = work_directory(scene.common.as_path());
    let mut steps: HandoverSteps = HandoverSteps::beginning_at_the_merge(said, command_took);
    // The moment the wait last saw a record standing still, and whether it has already asked a second time.
    let mut standing_still_since: Option<std::time::Instant> = None;
    let mut read_nothing: bool = false;
    let mut asked_again: bool = false;
    while steps.began.elapsed() < HANDOVER_PATIENCE {
        if !scene.linked.exists() && !registration.exists() {
            let records: WhereTheRecordStands = WhereTheRecordStands::of(work.as_path());
            steps.look(&records, false, false);
            eprintln!("{}", steps.finished());
            return Ok(());
        }
        let records: WhereTheRecordStands = WhereTheRecordStands::of(work.as_path());
        steps.look(&records, scene.linked.exists(), registration.exists());
        // What the record says now decides whether anything will move:
        // a record a claim holds is being worked on, and one that settled, or that was never written,
        // is a state nothing changes until the removal is handed over once more.
        // A wait that already handed it over once watches the worktree alone:
        // the record it replaced is still in the queue, and reading it again would read that one.
        let standing: bool = if asked_again {
            false
        } else {
            match records.came_to() {
                TheHandover::InFlight => {
                    read_nothing = false;
                    // A record in `pending` is one nobody was told about; one a claim holds is the service's own work.
                    if records.pending.is_empty() {
                        standing_still_since = None;
                        false
                    } else {
                        let began_standing: std::time::Instant =
                            *standing_still_since.get_or_insert_with(std::time::Instant::now);
                        began_standing.elapsed() >= HANDOVER_LOOK_AGAIN
                    }
                }
                TheHandover::NoRecord => {
                    // A record moving between two folders of one reading is missed by that reading, so a second
                    // reading has to agree before the queue is called empty.
                    if read_nothing {
                        true
                    } else {
                        read_nothing = true;
                        false
                    }
                }
                // A removal that finished or was kept is a state the service has decided, and the worktree standing
                // means the decision did not remove it.
                TheHandover::Finished | TheHandover::Kept => true,
            }
        };
        if standing {
            // The mend: the act a later merge of this repository makes, with the product's own hand-over,
            // which writes the record and the two things the service compares beside the registration,
            // and wakes the service the same way the merge did.
            match hand_the_removal_over_again(scene) {
                Ok(()) => {
                    asked_again = true;
                    read_nothing = false;
                    steps.mended();
                }
                Err(reason) => {
                    eprintln!(
                        "[handed-over-removal] +{} ms: the removal could not be handed over again: {reason}",
                        steps.began.elapsed().as_millis()
                    );
                    break;
                }
            }
        }
        std::thread::sleep(HANDOVER_STEP);
    }
    let notices: Vec<String> = match std::fs::read_dir(
        git_policy_cli::worktree_kept_notices::kept_notice_directory(scene.common.as_path())
            .as_path(),
    ) {
        Ok(listing) => listing
            .flatten()
            .filter_map(|entry| {
                return std::fs::read_to_string(entry.path()).ok();
            })
            .collect(),
        Err(_unreadable) => Vec::new(),
    };
    let state: &str = match scene.linked.exists() {
        true => "still there",
        false => "gone",
    };
    eprintln!("{}", steps.finished());
    let steps_said: String = steps.finished();
    // The service's own words are the only record of what it did with the record, and a panic removes the fixture they
    // were written beside, so a failure carries them.
    let service_said: String = service_log(scene.fixture.root.as_path());
    return Err(format!(
        "the hand-over the merge made did not finish within {HANDOVER_PATIENCE:?}: the worktree {} is {state}, its registration {}, and the queue says {}; what this repository recorded about keeping it is {notices:?}. {steps_said}. {service_said}. What the merge said: {said}",
        scene.linked.display(),
        match registration.exists() {
            true => "still stands",
            false => "is gone",
        },
        what_the_queue_says(work_directory(scene.common.as_path()).as_path())
    ));
}

/// What:
///  What the repository's work queue says about the removal the merge handed over,
///  in words that tell a record never written from one that settled and left the worktree standing.
/// Why:
///   The merge's line promises that `failed` means the worktree was kept with the reason on the next command,
///  and a reader of a failed control needs to know which of those two states it met beyond the raw listing:
/// an empty queue is a hand-over that wrote nothing,
///  and `done` with the worktree standing is a removal that reported itself finished without removing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = whatTheQueueSays(workDir(scene.common));
/// ```
fn what_the_queue_says(work: &Path) -> String {
    let listing: String = work_listing(work);
    // Only a removal's record, because a queue holding a push or a maintenance record is not one of these states,
    // and the control's scene must not read the one as the other.
    let counted: usize = [PENDING, RECOVERING, CLAIMED, DONE, FAILED]
        .iter()
        .map(|state| {
            return std::fs::read_dir(work.join(state))
                .map(|entries| {
                    return entries
                        .flatten()
                        .filter(|entry| {
                            return entry.file_name().to_string_lossy().starts_with(RECORD_KIND);
                        })
                        .count();
                })
                .unwrap_or(0);
        })
        .sum();
    return match counted {
        0 => format!("no record of a removal was ever written ({listing})"),
        _ => format!("the record of the removal stands as {listing}"),
    };
}

/// What:
///  The same held state in a repository where the merge lands the linked worktree's branch,
///  which is what hands that worktree to the automatic removal after the merge.
/// Why:
///   The held commit lives in the worktree's own Git directory and on its per-worktree reference,
///  and the removal of a landed worktree deletes both,
///  so only a merge that lands the branch and a maintenance run after it show whether the commit survives
///  (the owner's rule "never discard user data").
///  The branch holds a commit of its own,
///  because a branch that has never moved is not one a merge landed,
///  and main holds one too,
///  so the merge is a merge and not a fast-forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = aHeldCommitAMergeLands('binary-removal-held-landed-sweep');
/// const ran = await wrapped(['merge', '--no-edit', BRANCH]);
/// ```
fn a_held_commit_a_merge_lands(label: &str) -> HeldScene {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    let linked: PathBuf = fixture.root.join("linked");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked_text: String = linked.display().to_string();
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked_text.as_str(),
            "-b",
            BRANCH,
        ],
    );
    // The record a `git worktree add` of this program leaves, which is what lets the sweep remove it by itself.
    record(repo.join(".git").as_path(), linked.as_path())
        .expect("the record of a worktree this program made");
    std::fs::write(linked.join(LANDED), b"the landed work\n").expect("the landed edit");
    git(&fixture, linked.as_path(), &["add", "--", LANDED]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=the landed work"],
    );
    // The held commit: a child of the branch's own commit that no branch names, held only by the per-worktree
    //  reference and by the record beside it, exactly as a commit that met a reference lock leaves it.
    let tree: String = git_said(&fixture, &linked, &["rev-parse", "HEAD^{tree}"]);
    let held: String = git_said(
        &fixture,
        &linked,
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            "HEAD",
            "-m",
            "the held edit",
        ],
    );
    git(
        &fixture,
        linked.as_path(),
        &[
            "update-ref",
            "--no-deref",
            format!("refs/worktree/cli-git-service/{SEQ}").as_str(),
            held.as_str(),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    let common: PathBuf = repo.join(".git");
    let worktree_git_dir: PathBuf = common.join(LINKED_REGISTRATION);
    let record_of_the_hold: Held = Held {
        seq: SEQ,
        journal: fixture.root.join("journal"),
        repository: linked.clone(),
        common_dir: common.clone(),
        git_dir: worktree_git_dir.clone(),
        reference: git_policy_cli::ref_name::RefName::from_text(
            format!("refs/heads/{BRANCH}").as_str(),
        ),
        old: git_said(&fixture, &linked, &["rev-parse", "HEAD"])
            .trim()
            .to_string(),
        new: held.clone(),
        commits: vec![held.clone()],
        index: worktree_git_dir.join("index"),
        reflog: b"commit: the held edit".to_vec(),
        locks: vec![common.join(format!("refs/heads/{BRANCH}.lock"))],
        created: String::from("2026-01-01T00:00:00+00:00"),
    };
    write(worktree_git_dir.as_path(), &record_of_the_hold).expect("the record of the hold");
    // Meanwhile main moves on its own, so the merge is a merge and the commit it lands is the linked worktree's.
    std::fs::write(repo.join("main.txt"), b"the main work\n").expect("the main work");
    git(&fixture, repo.as_path(), &["add", "--", "main.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=the main work"],
    );
    return HeldScene {
        fixture,
        repo,
        linked,
        common,
        held,
    };
}

/// What:
///  `git worktree prune` after a person deleted the checkout keeps the held commit,
///  which the registration and the per-worktree reference were the only holders of.
/// Why:
///  The question about the kept reference and its write ran Git in the deleted checkout,
///  which Git cannot start in,
///  so the wrapper warned and handed the prune to Git:
///  the record,
/// the per-worktree reference and,
/// with real Git's own maintenance,
/// the commit went
///  (a review of `ee545033ad`,
///  finding 1).
#[test]
fn a_prune_keeps_the_held_commit_of_a_checkout_that_is_gone() {
    let scene: HeldScene = a_held_commit("binary-removal-held-prune-checkout-gone");
    std::fs::remove_dir_all(scene.linked.as_path()).expect("the checkout a person deleted");
    let ran: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["worktree", "prune"]);
    assert_eq!(ran.code, Some(0), "the prune ran: {}", stderr_of(&ran));
    let said: String = stderr_of(&ran);
    assert!(
        said.contains(scene.kept_name().as_str()),
        "the person is told where the commit is kept: {said}"
    );
    assert!(
        said.contains(BRANCH),
        "the person is told which branch stays where it is: {said}"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.kept_name().as_str()]
        )
        .trim(),
        scene.held,
        "the kept reference names the held commit"
    );
    assert!(
        !scene.common.join("worktrees/linked").exists(),
        "the prune took the registration of the deleted checkout"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit is not lost with the registration"
    );
    remove(&scene.fixture);
}

/// What:
///  A lock standing on the batch's own kept reference keeps the commit on the reference beside it,
///  and the removal the person asked for still finishes.
/// Why:
///  The wrapper reported the failed write and handed the removal to Git,
///  which deleted the worktree's reference and,
/// with real Git's own maintenance,
/// the commit
///  (a review of `ee545033ad`,
///  finding 2).
#[test]
fn a_forced_removal_keeps_the_held_commit_beside_a_locked_kept_reference() {
    let scene: HeldScene = a_held_commit("binary-removal-held-kept-locked");
    scene.plant_lock(scene.kept_name().as_str());
    let linked_text: String = scene.linked.display().to_string();
    let ran: Observed = run_wrapped(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "remove", "--force", linked_text.as_str()],
    );
    assert_eq!(
        ran.code,
        Some(0),
        "the removal the person asked for ran: {}",
        stderr_of(&ran)
    );
    let said: String = stderr_of(&ran);
    assert!(
        said.contains(scene.rescue_name().as_str()),
        "the person is told the reference the commit is kept at: {said}"
    );
    assert!(
        !scene.linked.exists(),
        "Git removed the worktree the person asked to remove"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.rescue_name().as_str()]
        )
        .trim(),
        scene.held,
        "the reference beside the locked one names the held commit"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit is not lost with the worktree"
    );
    assert_eq!(
        scene.holders(),
        scene.rescue_name(),
        "the reference beside the locked one is the one holder left"
    );
    remove(&scene.fixture);
}

/// What:
///  When neither of the two names can be written,
///  the removal does not run:
///  it exits 2,
/// names the commit and the references it tried,
///  says nothing was removed,
///  and gives the lock that stands in the way with the command that removes it.
/// Why:
///  The wrapper reported the failed write and handed the removal to Git anyway,
///  which deleted the only reference that named the commit
///  (a review of `ee545033ad`,
///  finding 2);
///  a command that must stop names what it kept and where.
#[test]
fn a_forced_removal_stops_when_no_reference_can_hold_the_held_commit() {
    let scene: HeldScene = a_held_commit("binary-removal-held-nothing-keeps");
    scene.plant_lock(scene.kept_name().as_str());
    scene.plant_lock(scene.rescue_name().as_str());
    let linked_text: String = scene.linked.display().to_string();
    let ran: Observed = run_wrapped(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "remove", "--force", linked_text.as_str()],
    );
    let said: String = stderr_of(&ran);
    assert_eq!(
        ran.code,
        Some(2),
        "the command that must stop exits 2: {said}"
    );
    assert!(
        said.contains(scene.held.as_str()),
        "the answer names the commit: {said}"
    );
    assert!(
        said.contains(scene.kept_name().as_str()),
        "the answer names the reference tried first: {said}"
    );
    assert!(
        said.contains(scene.rescue_name().as_str()),
        "the answer names the reference tried beside it: {said}"
    );
    assert!(
        said.contains("nothing was removed"),
        "the answer says nothing changed: {said}"
    );
    assert!(
        said.contains(format!("{}.lock", scene.kept_name()).as_str()),
        "the answer names the lock that stands there: {said}"
    );
    assert!(
        said.contains("rm -- "),
        "the answer gives the command that removes a lock nothing holds: {said}"
    );
    assert!(
        scene.linked.is_dir(),
        "Git never ran, so the worktree is where it was"
    );
    assert!(
        scene.common.join("worktrees/linked").is_dir(),
        "the registration the prune would have taken is where it was"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.linked,
            &[
                "for-each-ref",
                "--contains",
                scene.held.as_str(),
                "--format=%(refname)"
            ]
        )
        .trim(),
        format!("refs/worktree/cli-git-service/{SEQ}"),
        "the worktree's own reference still names the commit the answer kept"
    );
    // The person removes the two locks nothing holds and runs the same command again, which is what the answer asks for.
    std::fs::remove_file(scene.common.join(format!("{}.lock", scene.kept_name())))
        .expect("the lock on the batch's kept name");
    std::fs::remove_file(scene.common.join(format!("{}.lock", scene.rescue_name())))
        .expect("the lock on the name beside it");
    let again: Observed = run_wrapped(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "remove", "--force", linked_text.as_str()],
    );
    assert_eq!(
        again.code,
        Some(0),
        "the same command keeps the commit once the locks are gone: {}",
        stderr_of(&again)
    );
    let said_again: String = stderr_of(&again);
    assert!(
        said_again.contains(scene.kept_name().as_str()),
        "the second answer names the reference the commit is kept at: {said_again}"
    );
    assert!(
        !scene.linked.exists(),
        "the removal the person asked for ran the second time"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.kept_name().as_str()]
        )
        .trim(),
        scene.held,
        "the kept reference names the held commit"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit survives the maintenance the answer made room for"
    );
    remove(&scene.fixture);
}

/// What:
///  A merge that lands the branch of a worktree holding a commit behind a reference lock keeps that commit
///  on a reference of this repository before the automatic removal deletes the worktree,
///  and the person reads where it is before reading that the worktree went.
/// Why:
///  The sweep the merge wakes removed the landed worktree by one of its own removal routes,
///  which skip what a person's `git worktree remove` does first:
///  the worktree's own record of the hold went,
///  its per-worktree reference went,
///  and so did the commit,
///  which real Git's own maintenance then pruned
///  (Kimi K3.1 Pro's audit of `97aeffe75b`,
///  "Landed sweep drops the only reference to an unmerged held commit").
///  The commit a reference lock holds is the one state where the wrapper's own words say it kept something,
///  so the removal that follows may not take the only reference that names it.
#[test]
fn a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-landed-sweep");
    let branch_tip: String = git_said(
        &scene.fixture,
        &scene.repo,
        &["rev-parse", format!("refs/heads/{BRANCH}").as_str()],
    )
    .trim()
    .to_string();
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", format!("{}^", scene.held).as_str()]
        )
        .trim(),
        branch_tip,
        "the held commit is the child of the commit the branch kept, so the branch did not land it"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.linked,
            &[
                "for-each-ref",
                "--contains",
                scene.held.as_str(),
                "--format=%(refname)"
            ]
        )
        .trim(),
        format!("refs/worktree/cli-git-service/{SEQ}"),
        "the worktree's own reference is the only thing that names the commit the removal would take"
    );
    let began_at_the_command: std::time::Instant = std::time::Instant::now();
    let ran: Observed = observe(
        &mut wrapped_commit(
            &scene.fixture,
            scene.repo.as_path(),
            &[
                "merge",
                "--no-edit",
                "--no-ff",
                "--message=land the feature",
                BRANCH,
            ],
        ),
        b"",
    );
    let command_took: u128 = began_at_the_command.elapsed().as_millis();
    let said: String = stderr_of(&ran);
    assert_eq!(ran.code, Some(0), "the merge ran: {said}");
    assert!(
        said.contains(scene.kept_name().as_str()),
        "the person is told where the commit is kept: {said}"
    );
    // The merge records the removal for the commit service and returns, so the worktree stands until that service has
    // run Git there: the control waits for the outcome the merge named instead of reading the state the merge may
    // leave (issue 6345), and a worktree that stays is the product's own answer, with its words below.
    the_handed_over_removal_finishes(&scene, said.as_str(), command_took)
        .expect("the removal the merge handed over finished");
    assert!(
        !scene.linked.exists(),
        "the sweep removed the worktree whose branch landed: {said}"
    );
    assert!(
        !scene.common.join(LINKED_REGISTRATION).exists(),
        "the removal took the worktree's registration: {said}"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.kept_name().as_str()]
        )
        .trim(),
        scene.held,
        "the kept reference names the held commit"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", format!("refs/heads/{BRANCH}").as_str()]
        )
        .trim(),
        branch_tip,
        "the branch the person has to move by hand stays where the lock left it"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit is not lost with the worktree the merge removed"
    );
    remove(&scene.fixture);
}

/// The Git setup a control hands the product's own hand-over,
/// with real Git and nothing of this account's configuration.
/// Why:
///  The hand-over checks the path it is given and writes the record,
///  and its wake is the closure a control gives it,
///  so the context only has to name the Git a repository around this fixture would use.
fn a_git_context() -> GitContext {
    return GitContext {
        real_git: PathBuf::from(super::support::REAL_GIT),
        overlay: Vec::new(),
        global_prefix: Vec::new(),
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
}

/// What:
///  Write the record of this worktree's removal into the folder a service has settled,
///  which is the state a gate met:
///  the queue holds the record,
///  the worktree stands,
///  and nothing will move.
/// Why:
///  The service settles a record it keeps into `failed` and one it skipped into `done`,
///  and the worktree standing beside it is the state the wait has to read
///  (`worktree_remove_hand_over_service_removal.rs`).
fn a_removal_settled_without_removing_it(scene: &HeldScene) {
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let item: WorkItem = worktree_removal_item(
        scene.common.as_path(),
        scene.linked.as_path(),
        registration.as_path(),
    );
    let work: PathBuf = work_directory(scene.common.as_path());
    let pending: PathBuf = state_directory(work.as_path(), PENDING);
    std::fs::create_dir_all(pending.as_path()).expect("the folder a record waits in");
    std::fs::write(pending.join(item.id()), item.encode()).expect("the record of the removal");
    let settled: PathBuf = state_directory(work.as_path(), FAILED);
    std::fs::create_dir_all(settled.as_path()).expect("the folder a record is settled in");
    std::fs::rename(pending.join(item.id()), settled.join(item.id()))
        .expect("the record the service settled without removing the worktree");
}

/// What:
///  A removal the merge recorded and never woke the service for is finished by the wait.
/// Why:
///   The merge writes the record first and wakes the service after it,
///  and a wake that fails is a state the product documents:
///  the record is durable,
///  the merge says so in its own words,
///  and the next `git commit` of the repository finishes it
///  (`not_woken_warning`,
///  `worktree_remove_hand_over_queue_and_wake.rs`).
///  A whole run of a gate met a removal that did not finish within the wait's 60 s,
///  so the wait may not spend its patience on a record nobody was told about:
///  it reads the record,
///  and when the record stands still it hands the removal over once more,
///  which is the act the person's next command makes (issue 6345).
#[test]
fn a_removal_that_was_recorded_and_not_woken_is_finished_by_the_wait() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-recorded-not-woken");
    let _runtime: PathBuf =
        super::support::service_runtime(&scene.fixture).expect("the fixture's service");
    let context: GitContext = a_git_context();
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let never_told = |_context: &GitContext, _git_dir: &Path| -> Result<(), String> {
        return Err(String::from(
            "this control wakes no service for the record the merge wrote",
        ));
    };
    hand_over_worktree_removal(
        &context,
        scene.common.as_path(),
        scene.linked.as_path(),
        registration.as_path(),
        Some(scene.repo.as_path()),
        &never_told,
    )
    .expect("the record of the removal, written and never woken");
    let said: &str =
        "stand-in for the merge's line: this control wrote the record itself and woke nothing";
    the_handed_over_removal_finishes(&scene, said, 0)
        .expect("the wait finished the removal the merge recorded and did not wake");
    assert!(
        !scene.linked.exists(),
        "the wait removed the worktree whose hand-over was recorded and not woken"
    );
    assert!(
        !registration.exists(),
        "the wait took the registration of that worktree"
    );
    remove(&scene.fixture);
}

/// What:
///  A removal the service settled without removing the worktree is handed over again by the wait,
///  and the worktree goes.
/// Why:
///   The state a whole gate met was a record that had settled and a worktree that stood,
///  which is what a service that kept or skipped the removal leaves:
///  nothing of the queue moves after it,
///  so a wait on the worktree alone spends its whole bound
///  and says nothing about the record.
///  The wait hands the removal over once more,
///  with the product's own writer,
///  and everything that decides the removal is asked again by the service before it destroys anything
///  (issue 6345).
#[test]
fn a_removal_that_settled_without_removing_the_worktree_is_handed_over_again() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-settled-not-removed");
    let _runtime: PathBuf =
        super::support::service_runtime(&scene.fixture).expect("the fixture's service");
    a_removal_settled_without_removing_it(&scene);
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let said: &str = "stand-in for the merge's line: this control settled the record itself and left the worktree";
    the_handed_over_removal_finishes(&scene, said, 0)
        .expect("the wait handed the settled removal over again and it finished");
    assert!(
        !scene.linked.exists(),
        "the second hand-over removed the worktree"
    );
    assert!(
        !registration.exists(),
        "the second hand-over took the worktree's registration"
    );
    remove(&scene.fixture);
}
