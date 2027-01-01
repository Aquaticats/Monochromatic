//! What:
//!  The seams a whole-removal control answers:
//!  a scripted head device,
//!  a scripted all-namespace scan,
//!  a scripted Git settle,
//!  a clock and an unmount,
//!  and one call that runs the completion over the removal fixture.
//! Why:
//!  No control on a person's machine may destroy a dataset,
//!  read every process's namespace or remove a real registration,
//!  so each is a value a control scripts and the release answers differently.
//!  The pool,
//! the check and the snapshot device are the ones the destruction step's controls already script,
//!  so a whole-removal control differs from them in exactly the seams this file adds.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const completion = theCompletion(fixture, pool, check, device, head, holders, settle);
//! const done = completeTheRemoval(completion);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::WhoKeepsItBusy;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::{
    HolderScan,
    MAXIMUM_REFUSED_LINKS_LISTED,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    TheActToMake,
    TheBoundsOnTheDestroysReAsk,
    TheEndingsItMade,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
    WhatTheRemovalChangedBeforeTheRefusal,
    WhereTheActWasMade,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_inventory::EntryKind;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::the_state_the_sentence_names;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::{
    the_callers_property,
    the_force_property,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusals_before_the_clone_leaves_its_slot::the_refusal_before_the_unmount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::{
    DatasetReader,
    ListedChild,
    ReadFailure,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountIntent;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::FreshHolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_clock::RemovalClock;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_compare_clone_cleanup::{
    CompareCloneCleanup,
    NoCompareCloneCleanup,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_entry::RemovalEntry;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_CREATETXG,
    CLONE_GUID,
    ORIGIN_CREATETXG,
    ORIGIN_DATASET,
    ORIGIN_DATASET_GUID,
    ORIGIN_SNAPSHOT_GUID,
    OWN_CREATETXG,
    OWN_GUID,
    OWN_SNAPSHOT,
    POOL,
    POOL_GUID,
    RemovalFixture,
    SANOID_CREATETXG,
    SANOID_GUID,
    SANOID_SNAPSHOT,
    guid,
    the_stats,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::DatasetDestroyDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_inventory::LiveObject;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::{
    RegistrationSettle,
    SettleAnswer,
    SettleRequest,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::RemovalStagingFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::{
    RemovalUnmount,
    UnmountAnswer,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::request_budget::RequestBudget;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_destroy_request::encoded_request_bytes;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::fixtures::{
    Answer,
    Pool,
    origin_properties,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::origin_mark::{
    MARK_OFF,
    MARK_ON,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DeviceError,
    Error,
    NvList,
    Operation,
};
use std::cell::{
    Cell,
    RefCell,
};
use std::path::PathBuf;
use std::rc::Rc;

/// The run nonce every control's plan carries.
pub const RUN_NONCE: &str = "00112233445566778899aabbccddeeff";

/// The moment every control's records and attempts carry.
pub const NOW: &str = "2026-11-25T09:12:44-05:00";

/// What:
///  The clock a control answers,
///  so the plan's process facts are the control's and not the runner's.
/// Why:
///  The owner and the moment are facts about the writing process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clock = { run: () => RUN_NONCE, owner: () => '48213:linux:9481733', started: () => NOW };
/// ```
pub struct ScriptedClock;

impl RemovalClock for ScriptedClock {
    fn run(&self) -> Result<RequestNonce, RemovalStop> {
        return Ok(RequestNonce::parse(RUN_NONCE).expect("the control's nonce is canonical"));
    }

    fn owner(&self) -> Result<String, RemovalStop> {
        return Ok(String::from("48213:linux:9481733"));
    }

    fn started(&self) -> String {
        return String::from(NOW);
    }
}

/// What:
///  The unmount answer a control gives:
///  the intent's own nonce and the GUID the control states.
/// Why:
///  The control's own subject is another step,
///  so it answers a GUID it names and the removal verifies the answer against the GUID it named itself;
///  the control that asserts which GUID a removal names is `removal_staging_folder_over_a_reused_name_tests`.
pub struct ADoneUnmount {
    /// The GUID the answer carries.
    pub clone_guid: DatasetGuid,
}

impl RemovalUnmount for ADoneUnmount {
    fn request_the_unmount(
        &self,
        intent: &MountIntent,
        // What: the clone-local values a forced removal writes beside its intent, which this control states as none.
        // Why:  a stand-in files nothing on a clone, and the one call's shape is the release's.
        _the_values: &NvList,
        _the_pools_answer: DatasetGuid,
    ) -> Result<UnmountAnswer, RemovalStop> {
        return Ok(UnmountAnswer {
            dataset: self.clone_guid,
            operation: intent.operation,
            nonce: intent.nonce.clone(),
            outcome: ReceiptOutcome::Done,
            mount_id: None,
            failed_step: None,
            errno: None,
            said: None,
        });
    }
}

/// What:
///  The head device a control answers,
///  keeping every request and the plan the moment before each one.
/// Why:
///  A control's claim that the plan said `requested` before the request is a claim about this seam,
///  so the seam reads the plan's own file where the release wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = { sent: [], failNext: false };
/// ```
pub struct ScriptedHead {
    /// Every dataset the device was asked to destroy,
    /// in order.
    pub sent: RefCell<Vec<String>>,
    /// The plan's own header word when each request arrived.
    pub words: RefCell<Vec<String>>,
    /// The plan folder the request reads.
    pub plan_folder: PathBuf,
    /// The clone's GUID,
    /// whose file name the plan is filed under.
    pub clone_guid: DatasetGuid,
    /// Whether the one request is refused.
    pub refuses: bool,
    /// Whether the clone vanishes from the absence proof,
    /// which a successful request makes true.
    pub hidden: Option<Rc<Cell<bool>>>,
    /// How many requests refuse a holder before the pool takes the destroy,
    /// nothing for a device that answers the same way every time.
    pub refuses_this_many_first: Option<usize>,
    /// Whether writing the clone's owed property is refused.
    pub refuses_the_owed_mark: bool,
}

/// What:
///  The head device a control answers,
///  keeping every request and the plan the moment before each one.
/// Why:
///  A control's claim that the plan said `requested` before the request is a claim about this seam,
///  so the seam reads the plan's own file where the release wrote it,
///  and a successful request hides the clone from the probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = ScriptedHead.succeeding(planFolder, cloneGuid, hidden);
/// ```
impl ScriptedHead {
    /// A device that answers success,
    /// reads the plan before its request,
    /// and hides the clone from the absence proof afterwards.
    pub fn succeeding(
        plan_folder: PathBuf,
        clone_guid: DatasetGuid,
        hidden: Rc<Cell<bool>>,
    ) -> ScriptedHead {
        return ScriptedHead {
            sent: RefCell::new(Vec::new()),
            words: RefCell::new(Vec::new()),
            plan_folder,
            clone_guid,
            refuses: false,
            hidden: Some(hidden),
            refuses_this_many_first: None,
            refuses_the_owed_mark: false,
        };
    }

    /// What:
    ///  The same device,
    ///  refusing a holder this many times and taking the destroy after them,
    ///  which is a release the kernel deferred past the first ask.
    /// Why:
    ///  The act's re-ask is the subject of the controls that use this,
    ///  and a device that refused forever would prove only the bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const head = ScriptedHead.succeeding(...).afterRefusing(3);
    /// ```
    pub fn after_refusing(
        mut self,
        times: usize,
    ) -> ScriptedHead {
        self.refuses_this_many_first = Some(times);
        return self;
    }

    /// The same device,
    /// refusing its one request and leaving the clone answering.
    pub fn refusing(
        plan_folder: PathBuf,
        clone_guid: DatasetGuid,
        hidden: Rc<Cell<bool>>,
    ) -> ScriptedHead {
        return ScriptedHead {
            sent: RefCell::new(Vec::new()),
            words: RefCell::new(Vec::new()),
            plan_folder,
            clone_guid,
            refuses: true,
            hidden: Some(hidden),
            refuses_this_many_first: None,
            refuses_the_owed_mark: false,
        };
    }
}

impl DatasetDestroyDevice for ScriptedHead {
    fn mark_destruction_owed(
        &self,
        _name: &str,
        _nonce: &str,
    ) -> Result<(), DeviceError> {
        if self.refuses_the_owed_mark {
            return Err(DeviceError::Request {
                source: Error::Call {
                    operation: Operation::SetProp,
                    target: String::from(CLONE),
                    errno: libc::EACCES,
                },
            });
        }
        return Ok(());
    }

    fn destroy_the_dataset(
        &self,
        name: &str,
    ) -> Result<Option<NvList>, DeviceError> {
        self.sent.borrow_mut().push(String::from(name));
        let path: PathBuf = self.plan_folder.join(self.clone_guid.file_name());
        let word: String = std::fs::read_to_string(path.as_path())
            .ok()
            .and_then(|text| {
                return text
                    .lines()
                    .find(|line| return line.starts_with("head="))
                    .map(|line| return String::from(line));
            })
            .unwrap_or_default();
        self.words.borrow_mut().push(word);
        // What: a device that refuses a holder a stated number of times is the release the kernel deferred.
        // Why:  the act's re-ask is proved by the ask that finally answers, and not by a bound alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = refuses || sent.length <= refusesThisManyFirst;
        // ```
        let held: bool = match self.refuses_this_many_first {
            Some(times) => self.sent.borrow().len() <= times,
            None => self.refuses,
        };
        if held {
            return Err(DeviceError::Request {
                source: Error::Call {
                    operation: Operation::Destroy,
                    target: String::from(CLONE),
                    errno: libc::EBUSY,
                },
            });
        }
        if self.refuses {
            return Err(DeviceError::Request {
                source: Error::Call {
                    operation: Operation::Destroy,
                    target: String::from(CLONE),
                    errno: libc::EBUSY,
                },
            });
        }
        if let Some(hidden) = &self.hidden {
            hidden.set(true);
        }
        return Ok(None);
    }
}

/// What:
///  The all-namespace scan a control answers:
///  the scans it gave,
///  in order,
///  and the names the release asked about.
/// Why:
///  The holder check's place is what the design fixes,
///  so a control scripts which scan sees a holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holders = { scans: [clear, holding], asked: [] };
/// ```
pub struct ScriptedHolders {
    /// Read a real service record when the test supplies a result directory.
    pub unmount_report: Option<ScanFile>,
    /// One answer per call,
    /// the last repeated when the calls run out.
    pub answers: Vec<HolderScan>,
    /// Every dataset the release asked about.
    pub asked: RefCell<Vec<String>>,
    /// How many calls were made.
    pub calls: Cell<usize>,
    /// The holder namespaces a control declares are shown to use the clone.
    pub using: Vec<String>,
    /// Whether the scan's holders have only the mount and do not use the clone.
    pub mount_only: bool,
    /// What the search for who keeps a refused dataset busy answers.
    pub keeping: WhoKeepsItBusy,
    /// How many times that search was asked.
    pub searched: Cell<usize>,
}

impl ScriptedHolders {
    /// A scan that answers the same value every time.
    pub fn always(answer: HolderScan) -> ScriptedHolders {
        return ScriptedHolders {
            unmount_report: None,
            answers: vec![answer],
            asked: RefCell::new(Vec::new()),
            calls: Cell::new(0),
            using: Vec::new(),
            mount_only: false,
            keeping: WhoKeepsItBusy::default(),
            searched: Cell::new(0),
        };
    }

    /// One answer per call,
    /// then the last one again.
    pub fn in_order(answers: Vec<HolderScan>) -> ScriptedHolders {
        return ScriptedHolders {
            unmount_report: None,
            answers,
            asked: RefCell::new(Vec::new()),
            calls: Cell::new(0),
            using: Vec::new(),
            mount_only: false,
            keeping: WhoKeepsItBusy::default(),
            searched: Cell::new(0),
        };
    }
}

impl FreshHolderScan for ScriptedHolders {
    fn who_keeps_it_busy(
        &self,
        _dataset: &str,
        _worktree: &std::path::Path,
    ) -> WhoKeepsItBusy {
        self.searched.set(self.searched.get() + 1);
        return self.keeping.clone();
    }

    fn check_the_unmount_scan(
        &self,
        dataset: DatasetGuid,
        nonce: &RequestNonce,
        source: &str,
    ) -> Result<(), String> {
        let Some(files) = &self.unmount_report else {
            return Ok(());
        };
        return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::check_the_root_scan_before_a_delete(
            files, dataset, nonce, source,
        );
    }

    fn unmount_scan_holders(
        &self,
        dataset: DatasetGuid,
        nonce: &RequestNonce,
        source: &str,
    ) -> Result<Vec<String>, String> {
        let Some(files) = &self.unmount_report else {
            return Ok(Vec::new());
        };
        return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::the_root_scan_holders_before_a_delete(
            files, dataset, nonce, source,
        );
    }

    fn holders_that_use_the_clone(
        &self,
        scan: &HolderScan,
    ) -> Result<Vec<String>, RemovalStop> {
        if self.mount_only {
            return Ok(Vec::new());
        }
        if !self.using.is_empty() {
            return Ok(self.using.clone());
        }
        return Ok(crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_holder_lines_a_scan_prints::the_holder_lines(scan));
    }

    fn holders_of(
        &self,
        dataset: &str,
        _dataset_guid: DatasetGuid,
    ) -> Result<HolderScan, RemovalStop> {
        self.asked.borrow_mut().push(String::from(dataset));
        let seen: usize = self.calls.get();
        self.calls.set(seen + 1);
        let at: usize = seen.min(self.answers.len() - 1);
        return Ok(self.answers[at].clone());
    }
}

/// A scan that found nothing and read everything.
pub fn a_clear_scan() -> HolderScan {
    return a_scan(Vec::new(), Vec::new());
}

/// A scan that found one holder in another namespace.
pub fn a_scan_with_a_holder() -> HolderScan {
    let holder: NamespaceHolder = NamespaceHolder {
        namespace: String::from("mnt:[4026532001]"),
        task: PathBuf::from("/proc/1234"),
        mounts: vec![HeldMount {
            mount_id: 41,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from("/srv/holder"),
        }],
    };
    return a_scan(vec![holder], Vec::new());
}

/// A scan whose refused links were more than one result names,
/// built the way the scan builds it:
/// the bound's worth of named links and one line that counts them all.
pub fn a_scan_with_more_refused_links_than_a_result_names() -> HolderScan {
    let mut incomplete: Vec<IncompleteRead> = Vec::with_capacity(MAXIMUM_REFUSED_LINKS_LISTED + 1);
    for number in 0..MAXIMUM_REFUSED_LINKS_LISTED {
        incomplete.push(IncompleteRead::NamespaceLinkUnreadable {
            thread: PathBuf::from(format!("/proc/{}/task/{}", 2000 + number, 2000 + number)),
            reason: String::from("Permission denied (os error 13)"),
        });
    }
    incomplete.push(IncompleteRead::RefusedLinksPastTheBound {
        counted: MAXIMUM_REFUSED_LINKS_LISTED + 63,
        bound: MAXIMUM_REFUSED_LINKS_LISTED,
    });
    return a_scan(Vec::new(), incomplete);
}

/// A scan that read everything it met except one namespace's link.
pub fn a_scan_with_an_incomplete_read() -> HolderScan {
    let unfinished: IncompleteRead = IncompleteRead::NamespaceLinkUnreadable {
        thread: PathBuf::from("/proc/999/task/999"),
        reason: String::from("permission denied"),
    };
    return a_scan(Vec::new(), vec![unfinished]);
}

/// One scan of `CLONE` with the holders and reads a control names.
pub fn a_scan(
    holders: Vec<NamespaceHolder>,
    incomplete: Vec<IncompleteRead>,
) -> HolderScan {
    return HolderScan {
        dataset: DatasetGuid::parse(CLONE_GUID.to_string().as_str())
            .expect("the fixture's GUID is canonical"),
        source: String::from(CLONE),
        nonce: RequestNonce::parse(RUN_NONCE).expect("the control's nonce is canonical"),
        own_namespace: Some(String::from("mnt:[4026532000]")),
        namespaces_scanned: 2,
        own_mounts: Vec::new(),
        holders,
        incomplete,
        time: String::from(NOW),
    };
}

/// What:
///  The Git settle a control answers,
///  keeping every request it was handed.
/// Why:
///  The settle runs only after a destruction proof,
///  so a control asserts the request's proof names the slot and the clone the plan does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settle = { asked: [], refuse: false };
/// ```
pub struct ScriptedSettle {
    /// The refusal every call answers,
    /// when a control plants one.
    pub refuses: Option<String>,
    /// How many calls were made.
    pub calls: Cell<usize>,
}

impl ScriptedSettle {
    /// A settle that answers what it did.
    pub fn succeeding() -> ScriptedSettle {
        return ScriptedSettle {
            refuses: None,
            calls: Cell::new(0),
        };
    }

    /// A settle that refuses with one sentence.
    pub fn refusing(said: String) -> ScriptedSettle {
        return ScriptedSettle {
            refuses: Some(said),
            calls: Cell::new(0),
        };
    }
}

impl RegistrationSettle for ScriptedSettle {
    fn settle_the_registration(
        &self,
        request: &SettleRequest<'_>,
    ) -> Result<SettleAnswer, RemovalStop> {
        self.calls.set(self.calls.get() + 1);
        if request.proof.slot() != request.slot {
            return Err(RemovalStop::TheSettleRefused {
                step: String::from("the proof"),
                said: String::from("the proof names another slot"),
            });
        }
        if let Some(said) = &self.refuses {
            return Err(RemovalStop::TheSettleRefused {
                step: String::from("the registration"),
                said: said.clone(),
            });
        }
        return Ok(SettleAnswer {
            wrote_the_lost_lock: false,
            released_the_lock: true,
            removed_the_registration: true,
            removed_the_underlay: true,
            lines: Vec::new(),
        });
    }
}

/// What:
///  The staging folder a control that is not about the folder answers:
///  it makes nothing and counts the calls it was asked.
/// Why:
///  The order makes that folder before it asks for an unmount,
///  and a control about another step says here that the folder is not what it is about,
///  so nothing it does reads this machine's account or its pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staging = { asked: 0, makeTheFolder() { this.asked += 1 } };
/// ```
pub struct AStagingFolderAControlAnswers {
    /// How many times the order asked for the folder.
    pub asked: Cell<usize>,
}

impl AStagingFolderAControlAnswers {
    /// An answer that makes nothing and counts its calls.
    pub fn making_nothing() -> AStagingFolderAControlAnswers {
        return AStagingFolderAControlAnswers {
            asked: Cell::new(0),
        };
    }
}

impl RemovalStagingFolder for AStagingFolderAControlAnswers {
    fn make_the_folder(
        &self,
        _clone_guid: DatasetGuid,
        _common_dir: &std::path::Path,
        _nonce: &str,
    ) -> Result<(), RemovalStop> {
        self.asked.set(self.asked.get() + 1);
        // What: `Ok(())` is the success variant of `Result`, saying this step owes nothing further.
        // Why: the control says the folder stands, and the order goes on to ask for the unmount.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}

/// What:
///  One whole-removal call over the fixture,
///  with every seam a control scripts.
/// Why:
///  Fourteen arguments at each control would hide which one the control changed,
///  so one value carries them and each control replaces the seam it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const completion = theCompletion({ fixture, pool, check, device, head, holders, settle, budget });
/// ```
pub struct TheCompletion<'a> {
    /// The throwaway repository and its records.
    pub fixture: &'a RemovalFixture,
    /// The pool the proofs read.
    pub pool: &'a dyn RemovalPoolReads,
    /// The reader the deferred-origin checks read.
    pub check: &'a dyn DatasetReader,
    /// The reader the absence proofs and the live intent read.
    pub probe: &'a dyn DatasetReader,
    /// The device the snapshot requests go to.
    pub device: &'a dyn SnapshotDestroyDevice,
    /// The device the head destroy goes to.
    pub head: &'a dyn DatasetDestroyDevice,
    /// The fresh all-namespace scans.
    pub holders: &'a dyn FreshHolderScan,
    /// The Git settle.
    pub settle: &'a dyn RegistrationSettle,
    /// The answer a stop point asks,
    /// and nothing for a control that is not about one.
    pub cancelling: Option<&'a dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_self_cancelling_seam::TheRemovalCancelling>,
    /// The bytes one request may carry.
    pub budget: RequestBudget,
}

/// What:
///  Run the completion over one fixture.
/// Why:
///  Every control differs in one seam,
///  so one call keeps the rest of the arrangement out of each control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(theCompletion({...}));
/// ```
pub fn complete(
    the: &TheCompletion<'_>
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    return complete_with_the_moment(the, NOW);
}

/// What:
///  The same call over the moment a control hands the records,
///  which is the removal's command-path clock in the release.
/// Why:
///  The origin cleanup record's own reader decides which spellings of a moment it accepts,
///  so a control that is about that record's words hands in the moment it is about
///  rather than this file's healthy one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(theCompletion({...}), '2026-11-25T09:12:44-05:00');
/// ```
pub fn complete_with_the_moment(
    the: &TheCompletion<'_>,
    moment: &str,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    let recorded = the.fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    return complete_with(
        the,
        moment,
        &staging,
        &unmount,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce::none(),
    );
}

/// What:
///  The same call over the folder seam,
///  the unmount seam and the force count a control states.
/// Why:
///  The order makes the folder before it asks for an unmount,
///  and a forced removal passes refusals a plain one meets,
///  so a control that is about either hands in both answers and reads them after the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(theCompletion({...}, staging, unmount, force));
/// ```
pub fn complete_with(
    the: &TheCompletion<'_>,
    moment: &str,
    staging: &dyn RemovalStagingFolder,
    unmount: &dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount,
    force: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    return complete_with_the_arm(
        the,
        moment,
        staging,
        unmount,
        force,
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
}

/// What:
///  The same call over the arm a control answers.
/// Why:
///  A control whose subject is what two forces hand the forced arm replaces it with a spy,
///  so the count's path is what is proved without any ending being made,
///  and every other control reaches the do-nothing arm through the call above.
///
/// # Throws
/// The stop the removal takes,
/// or the arm's own refusal carried as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(theCompletion({...}, staging, unmount, force, arm));
/// ```
pub fn complete_with_the_arm(
    the: &TheCompletion<'_>,
    moment: &str,
    staging: &dyn RemovalStagingFolder,
    unmount: &dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount,
    force: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce,
    arm: &dyn TheHoldersAForceEnds,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    return complete_with_the_cleanup_and_arm(
        the,
        moment,
        staging,
        unmount,
        force,
        arm,
        &NoCompareCloneCleanup,
    );
}

/// What:
///  The same call over a cleanup seam a control answers.
/// Why:
///  A control of the comparison clone's own clearing hands in its seam,
///  and every other control keeps the no-op cleanup through the call above.
///
/// # Throws
/// The stop the removal takes,
/// the cleanup's own refusal,
/// or the arm's own refusal carried as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(theCompletion({...}, cleanup));
/// ```
pub fn complete_with_the_compare_clone_cleanup(
    the: &TheCompletion<'_>,
    compare_clone_cleanup: &dyn CompareCloneCleanup,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    return complete_with_the_compare_clone_cleanup_and_force(
        the,
        compare_clone_cleanup,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce::none(),
    );
}

/// What:
///  The same call over a cleanup seam and a force count a control states.
/// Why:
///  A control proves the removal clears the comparison clone both without a force and with one,
///  and every other control keeps the unforced call above.
///
/// # Throws
/// The stop the removal takes,
/// the cleanup's own refusal,
/// or the arm's own refusal carried as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(theCompletion({...}, cleanup, force));
/// ```
pub fn complete_with_the_compare_clone_cleanup_and_force(
    the: &TheCompletion<'_>,
    compare_clone_cleanup: &dyn CompareCloneCleanup,
    force: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    let recorded = the.fixture.recorded();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    return complete_with_the_cleanup_and_arm(
        the,
        NOW,
        &staging,
        &unmount,
        force,
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        compare_clone_cleanup,
    );
}

/// What:
///  The same call over every seam including the comparison clone's cleanup.
/// Why:
///  One body keeps each control's arrangement identical but for the seams it names,
///  so no control passes for a difference another seam made.
///
/// # Throws
/// The stop the removal takes,
/// the cleanup's own refusal,
/// or the arm's own refusal carried as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = completeTheRemoval(theCompletion({...}, staging, unmount, force, arm, cleanup));
/// ```
pub fn complete_with_the_cleanup_and_arm(
    the: &TheCompletion<'_>,
    moment: &str,
    staging: &dyn RemovalStagingFolder,
    unmount: &dyn crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount,
    force: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce,
    arm: &dyn TheHoldersAForceEnds,
    compare_clone_cleanup: &dyn CompareCloneCleanup,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    let recorded = the.fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: the.fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &at,
        reads: the.pool,
        unmount,
        staging,
        clock: &ScriptedClock,
        check: the.check,
        probe: the.probe,
        snapshots: the.device,
        head: the.head,
        holders: the.holders,
        compare_clone_cleanup,
        settle: the.settle,
        cancelling: the.cancelling,
        budget: the.budget,
        now: moment,
        force,
        forced_arm: arm,
        after_a_wait: None,
    };
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_the_removal(
        &input,
    );
}

/// The same call with the wait a control hands for a claim holder.
/// Why:
///  A control of the typed command's claim wait needs the scripted ZFS seams
///  and a bound of its own,
/// so it never spends the command's measured bound.
///
pub fn complete_in_a_claim_holder_wait(
    the: &TheCompletion<'_>,
    wait: Option<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave>,
) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::TheRemovalDone, RemovalStop>
{
    let recorded = the.fixture.recorded();
    let at: RemovalEntry<'_> = RemovalEntry {
        common_dir: the.fixture.common(),
        slot: recorded.slot.as_str(),
    };
    let staging: AStagingFolderAControlAnswers = AStagingFolderAControlAnswers::making_nothing();
    let unmount: ADoneUnmount = ADoneUnmount {
        clone_guid: recorded.clone_guid,
    };
    let input: RemovalCompletion<'_> = RemovalCompletion {
        entry: &at,
        reads: the.pool,
        unmount: &unmount,
        staging: &staging,
        clock: &ScriptedClock,
        check: the.check,
        probe: the.probe,
        snapshots: the.device,
        head: the.head,
        holders: the.holders,
        compare_clone_cleanup: &NoCompareCloneCleanup,
        after_a_wait: None,
        settle: the.settle,
        cancelling: the.cancelling,
        budget: the.budget,
        now: NOW,
        force: crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_force::RemovalForce::none(),
        forced_arm: &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    };
    return crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion::complete_the_removal_waiting_for_a_claim_holder(
        &input,
        wait,
    );
}

/// One holder a spy arm was handed:
///  the scan's line and the task the scan read the namespace through.
/// Why:
///  A control asserts what the removal told the arm rather than what the arm read,
///  so the scan's own two facts travel into the spy unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHoldersAnswer = { at: string; task: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AHoldersAnswer {
    /// The scan's own line about the holder.
    pub at: String,
    /// The live task the scan read that namespace through.
    pub task: PathBuf,
}

/// What:
///  One request a spy arm kept,
///  owned so the control can read it after the removal returned.
/// Why:
///  The seam borrows the text it is handed,
///  and a control asserts on it once the removal has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersAForceAsksAboutOwned = { slot: string; dataset: string; holders: AHoldersAnswer[]; nonce: string; receipt: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheHoldersAForceAsksAboutOwned {
    /// The slot the removal was about.
    pub slot: String,
    /// The clone's dataset name.
    pub dataset: String,
    /// The holders the scan named.
    pub holders: Vec<AHoldersAnswer>,
    /// What:
    ///  The request the act was handed to answer,
    ///  which is the plan's own unmount nonce.
    /// Why:
    ///  The next command matches the act's answer against the plan's nonce,
    ///  so a control reads here whether the order handed the act that one or one of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nonce: string;
    /// ```
    pub nonce: String,
    /// What:
    ///  The two files the act was told to file its answer and its lines in.
    /// Why:
    ///  An account without privilege cannot write the handler's folder,
    ///  so a control reads whether the order named the account's own record home.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receipt: string;
    /// ```
    pub receipt: std::path::PathBuf,
}

/// What:
///  One ask the removal made before the unmount,
///  owned so the control can read it after the removal returned.
/// Why:
///  The early refuse carries no plan and so no nonce or receipt,
///  and a control reads which holders the removal weighed before it changed anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersAskedBeforeTheUnmount = { slot: string; dataset: string; holders: AHoldersAnswer[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheHoldersAskedBeforeTheUnmount {
    /// The slot the removal was about.
    pub slot: String,
    /// The clone's dataset name.
    pub dataset: String,
    /// The holders the scan named.
    pub holders: Vec<AHoldersAnswer>,
}

/// What:
///  The arm a control answers,
///  keeping every holder the removal handed it.
/// Why:
///  The removal's count is what a control proves reaches the forced arm,
///  and a spy shows that without a signal,
///  a unit stopped or a mount changed,
///  which no control on this machine may reach.
///  It answers nothing ended unless a control plants a refusal,
///  so the removal goes on over the scripted pool and the control reads the
///  rest of the run as it does for any other seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = ScriptedForcedArm.endingNothing(); arm.timesAsked();
/// ```
/// What:
///  The bound and the pause this build sets,
///  for a control that is not about the numbers.
/// Why:
///  A removal a control drives still reaches the destroy,
///  and every control that plants no bound of its own answers with the release's,
///  so one place reads the two constants and a build that leaves the bound unset fails there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReleasesOwnBounds(): TheBoundsOnTheDestroysReAsk;
/// ```
fn the_release_s_own_bounds() -> TheBoundsOnTheDestroysReAsk {
    return TheBoundsOnTheDestroysReAsk {
        wait: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::RELEASE_WAIT
            .expect("the release sets its own bound"),
        pause: crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::RELEASE_ASK_PAUSE,
    };
}

pub struct ScriptedForcedArm {
    /// Every request the removal handed it,
    /// in order.
    pub requests: std::cell::RefCell<Vec<TheHoldersAForceAsksAboutOwned>>,
    /// Every ask the removal made before the unmount,
    /// in order,
    /// which the two positions both record,
    /// because each of them reads the holders before the unmount.
    pub early_asks: std::cell::RefCell<Vec<TheHoldersAskedBeforeTheUnmount>>,
    /// How many times the position that ends the holders was asked,
    /// which is what tells the second position from the first.
    pub endings_asks: std::cell::Cell<usize>,
    /// The refusal every call answers,
    /// when a control plants one.
    pub refuses: Option<String>,
    /// The refusal the read before the unmount answers,
    /// when a control plants one,
    /// which is a sentence the forced folder builds and this arm only carries.
    pub refuses_at_the_read: Option<String>,
    /// What the removal had already changed at each ask before the unmount,
    /// in the order it asked,
    /// which is the state a refusal's sentence is built over and a control of the entry reads.
    pub early_changes: std::cell::RefCell<Vec<WhatTheRemovalChangedBeforeTheRefusal>>,
    /// What the arm answers when its read passes and its endings run,
    /// in the lines the removal's report prints,
    /// which a control states and the release's own arm builds from its endings.
    pub ends_with: Vec<String>,
    /// The wait the removal's destroy may be asked again under,
    /// and the pause between two asks,
    /// which a control that plants a refusal sizes to its own subject.
    pub bounds: TheBoundsOnTheDestroysReAsk,
    /// The sentence an arm answers when its build left the bound unset,
    /// which is what `T_release` unset makes a release answer.
    pub refuses_the_bound: Option<String>,
    /// Whether the order's act goes to a child of its own session,
    /// which is the fifth answer a two-force removal makes
    /// and a control of another subject leaves false.
    pub detaches: bool,
}

impl ScriptedForcedArm {
    /// An arm that answers every holder with no ending,
    /// so the removal goes on.
    pub fn ending_nothing() -> ScriptedForcedArm {
        return ScriptedForcedArm {
            requests: std::cell::RefCell::new(Vec::new()),
            early_asks: std::cell::RefCell::new(Vec::new()),
            endings_asks: std::cell::Cell::new(0),
            refuses: None,
            refuses_at_the_read: None,
            early_changes: std::cell::RefCell::new(Vec::new()),
            ends_with: Vec::new(),
            bounds: the_release_s_own_bounds(),
            refuses_the_bound: None,
            detaches: false,
        };
    }

    /// What:
    ///  An arm whose read passes and whose endings answer the lines a control states.
    /// Why:
    ///  A control that proves the endings' lines reach the removal's report states the lines itself,
    ///  because the release's own arm builds them from a holder and a signal stage a control must not run here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const arm = ScriptedForcedArm.endingWith(['one line', 'another line']);
    /// ```
    pub fn ending_with(lines: Vec<String>) -> ScriptedForcedArm {
        let mut arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
        arm.ends_with = lines;
        return arm;
    }

    /// An arm that refuses with one sentence.
    pub fn refusing(said: String) -> ScriptedForcedArm {
        return ScriptedForcedArm {
            requests: std::cell::RefCell::new(Vec::new()),
            early_asks: std::cell::RefCell::new(Vec::new()),
            endings_asks: std::cell::Cell::new(0),
            refuses: Some(said),
            refuses_at_the_read: None,
            early_changes: std::cell::RefCell::new(Vec::new()),
            ends_with: Vec::new(),
            bounds: the_release_s_own_bounds(),
            refuses_the_bound: None,
            detaches: false,
        };
    }

    /// An arm whose act goes to a child of its own session,
    /// so a control can read what the order does with that answer.
    pub fn detaching() -> ScriptedForcedArm {
        return ScriptedForcedArm {
            requests: std::cell::RefCell::new(Vec::new()),
            early_asks: std::cell::RefCell::new(Vec::new()),
            endings_asks: std::cell::Cell::new(0),
            refuses: None,
            refuses_at_the_read: None,
            early_changes: std::cell::RefCell::new(Vec::new()),
            ends_with: Vec::new(),
            bounds: the_release_s_own_bounds(),
            refuses_the_bound: None,
            detaches: true,
        };
    }

    pub fn times_asked(&self) -> usize {
        return self.requests.borrow().len();
    }

    /// An arm that refuses before the unmount with one sentence,
    /// and answers the act after the plan with no ending,
    /// which is the shape a control of the order's first refusals states.
    pub fn refusing_at_the_read(said: String) -> ScriptedForcedArm {
        let mut arm: ScriptedForcedArm = ScriptedForcedArm::ending_nothing();
        arm.refuses_at_the_read = Some(said);
        return arm;
    }

    /// How many times the removal asked before the unmount,
    /// at either of the two positions it asks at.
    pub fn times_asked_before_the_unmount(&self) -> usize {
        return self.early_asks.borrow().len();
    }

    /// How many times the removal asked the position that ends the holders,
    /// which is one when a removal's read passed and its endings ran.
    pub fn times_asked_to_end_the_holders(&self) -> usize {
        return self.endings_asks.get();
    }

    /// What:
    ///  Record one ask before the unmount,
    ///  with the rows the removal handed it.
    /// Why:
    ///  The two positions are handed the same rows of one scan,
    ///  and a control that asserted either ask alone could not tell which position read them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.earlyAsks.push({ slot, dataset, holders });
    /// ```
    fn record_the_ask(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) {
        let mut kept: Vec<AHoldersAnswer> = Vec::with_capacity(over.holders.len());
        for holder in over.holders {
            kept.push(AHoldersAnswer {
                at: holder.at.clone(),
                task: holder.task.clone(),
            });
        }
        self.early_asks
            .borrow_mut()
            .push(TheHoldersAskedBeforeTheUnmount {
                slot: String::from(over.slot),
                dataset: String::from(over.dataset),
                holders: kept,
            });
        self.early_changes.borrow_mut().push(over.changed);
    }
}

impl TheHoldersAForceEnds for ScriptedForcedArm {
    fn the_read_and_its_refusals_before_the_locks_answer(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd> {
        self.record_the_ask(over);
        return match &self.refuses_at_the_read {
            Some(said) => Err(AHolderItCannotEnd {
                said: said.clone(),
            }),
            None => Ok(()),
        };
    }

    fn end_the_holders_the_read_passed(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
        self.record_the_ask(over);
        self.endings_asks.set(self.endings_asks.get() + 1);
        return match &self.refuses_at_the_read {
            Some(said) => Err(AHolderItCannotEnd {
                said: said.clone(),
            }),
            None => Ok(TheEndingsItMade {
                lines: self.ends_with.clone(),
            }),
        };
    }

    fn before_the_removal_acts(
        &self,
        over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade {
        let mut kept: Vec<AHoldersAnswer> = Vec::with_capacity(over.holders.len());
        for holder in over.holders {
            kept.push(AHoldersAnswer {
                at: holder.at.clone(),
                task: holder.task.clone(),
            });
        }
        self.requests
            .borrow_mut()
            .push(TheHoldersAForceAsksAboutOwned {
                slot: String::from(over.slot),
                dataset: String::from(over.dataset),
                holders: kept,
                nonce: String::from(over.trace.nonce),
                receipt: over.trace.receipt.to_path_buf(),
            });
        if self.detaches {
            return WhereTheActWasMade::InAChildOfItsOwnSession {
                number: 4321,
                session: 4321,
                group: 4321,
                receipt: PathBuf::from("/run/a-receipt"),
                said: String::from(
                    "two forces were given, so the act went to a child of its own session",
                ),
            };
        }
        return match &self.refuses {
            Some(said) => WhereTheActWasMade::Refused {
                said: said.clone(),
            },
            None => WhereTheActWasMade::InThisCommand {
                lines: Vec::new(),
            },
        };
    }

    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String> {
        return match &self.refuses_the_bound {
            Some(said) => Err(said.clone()),
            None => Ok(self.bounds),
        };
    }

    /// What:
    ///  The caller property one intent travels with,
    ///  which this spy answers the release's own way,
    ///  because no control of this spy is about it.
    /// Why:
    ///  A forced removal still writes its caller property,
    ///  and a spy that answered none would make the removal under test a different one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return theCallersProperty(nonce);   // the release's own places
    /// ```
    fn the_callers_property(
        &self,
        nonce: &str,
    ) -> Result<NvList, String> {
        return the_callers_property(nonce);
    }

    /// What:
    ///  The force property one intent travels with,
    ///  answered the release's own way for the same reason.
    /// Why:
    ///  A removal of two forces writes this word,
    ///  and a spy of another subject must still reach its end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return theForceProperty(nonce);
    /// ```
    fn the_force_property(
        &self,
        nonce: &str,
    ) -> Result<NvList, String> {
        return the_force_property(nonce);
    }
}

/// What:
///  Which of the removal's two positions answers a control's refusal.
/// Why:
///  A control of what a refusal says after the last refusal a read can make needs the second position to refuse
///  while the first passes,
///  and one of what it says before a person's lock is answered needs the opposite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhichPositionRefuses = 'the-read' | 'the-endings';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhichPositionRefuses {
    /// The read and its refusals,
    /// which stand before a person's lock is answered.
    TheRead,
    /// The endings,
    /// which stand after the last refusal a read can make and before the unmount.
    TheEndings,
}

/// What:
///  An arm that refuses at one of the two positions with the sentence the forced folder builds for the state
///  the removal handed it,
///  keeping that state for a control to read.
/// Why:
///  The state a refusal prints is the removal's own decision,
///  and a control that stated its own sentence could pass while the removal handed the arm a state that means
///  something else.
///  So the sentence comes from the release's own builder over the state the removal handed,
///  and the subject the control states is only the read that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = AnArmThatRefusesOverTheStateItWasHanded.atTheRead('the holder could not be weighed');
/// expect(stop.message).toContain(whatTheRemovalHasChanged(slot, arm.changes[0]));
/// ```
pub struct AnArmThatRefusesOverTheStateItWasHanded {
    /// The sentence of the read that refused,
    /// which the control states.
    pub refusal: String,
    /// Which position answers it.
    pub at: WhichPositionRefuses,
    /// What the removal had already changed at each ask,
    /// in the order it asked.
    pub changes: std::cell::RefCell<Vec<WhatTheRemovalChangedBeforeTheRefusal>>,
}

impl AnArmThatRefusesOverTheStateItWasHanded {
    /// What:
    ///  An arm whose read refuses with one sentence,
    ///  and whose endings are never reached.
    /// Why:
    ///  The first position is the one a refusal over a plan that stands is made at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const arm = AnArmThatRefusesOverTheStateItWasHanded.atTheRead(said);
    /// ```
    pub fn at_the_read(refusal: String) -> AnArmThatRefusesOverTheStateItWasHanded {
        return AnArmThatRefusesOverTheStateItWasHanded {
            refusal,
            at: WhichPositionRefuses::TheRead,
            changes: std::cell::RefCell::new(Vec::new()),
        };
    }

    /// What:
    ///  An arm whose read passes and whose endings refuse with one sentence.
    /// Why:
    ///  A refusal after a person's lock was answered is the one whose state must not say nothing was changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const arm = AnArmThatRefusesOverTheStateItWasHanded.atTheEndings(said);
    /// ```
    pub fn at_the_endings(refusal: String) -> AnArmThatRefusesOverTheStateItWasHanded {
        return AnArmThatRefusesOverTheStateItWasHanded {
            refusal,
            at: WhichPositionRefuses::TheEndings,
            changes: std::cell::RefCell::new(Vec::new()),
        };
    }

    /// What:
    ///  The sentence this arm answers at one position,
    ///  with the state the removal handed it.
    /// Why:
    ///  The clause is the release's and the read that refused is the control's,
    ///  so no assertion here rests on words this file wrote about a state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const said = theRefusalBeforeTheUnmount(slot, { said: refusal }, theStateTheSentenceNames(changed));
    /// ```
    fn the_sentence(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> AHolderItCannotEnd {
        self.changes.borrow_mut().push(over.changed);
        return the_refusal_before_the_unmount(
            over.slot,
            AHolderItCannotEnd {
                said: self.refusal.clone(),
            },
            the_state_the_sentence_names(over.changed),
        );
    }
}

impl TheHoldersAForceEnds for AnArmThatRefusesOverTheStateItWasHanded {
    fn the_read_and_its_refusals_before_the_locks_answer(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd> {
        if self.at != WhichPositionRefuses::TheRead {
            self.changes.borrow_mut().push(over.changed);
            return Ok(());
        }
        return Err(self.the_sentence(over));
    }

    fn end_the_holders_the_read_passed(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
        if self.at != WhichPositionRefuses::TheEndings {
            self.changes.borrow_mut().push(over.changed);
            return Ok(TheEndingsItMade::default());
        }
        return Err(self.the_sentence(over));
    }

    fn before_the_removal_acts(
        &self,
        _over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade {
        return WhereTheActWasMade::InThisCommand {
            lines: Vec::new(),
        };
    }

    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String> {
        return Ok(the_release_s_own_bounds());
    }

    /// What:
    ///  The caller property one intent travels with,
    ///  which this arm answers the release's own way,
    ///  because its subject is a refusal and never a value.
    /// Why:
    ///  The removal under test still writes its caller property,
    ///  and a refusal at a holder's read is what this arm is about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return theCallersProperty(nonce);   // the release's own places
    /// ```
    fn the_callers_property(
        &self,
        nonce: &str,
    ) -> Result<NvList, String> {
        return the_callers_property(nonce);
    }

    /// What:
    ///  The force property one intent travels with,
    ///  answered the release's own way for the same reason.
    /// Why:
    ///  A removal of two forces writes this word before its holder read refuses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return theForceProperty(nonce);
    /// ```
    fn the_force_property(
        &self,
        nonce: &str,
    ) -> Result<NvList, String> {
        return the_force_property(nonce);
    }
}

/// What:
///  A pool whose lists change when a request destroys a name,
///  which is what a real batch leaves behind and a fixed list cannot.
/// Why:
///  The completion settles every name by a fresh read,
///  so a pool that kept listing a destroyed snapshot would make every removal stop as if the kernel had done nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = LivePool.of(lists); const device = ClearingDevice.over(pool);
/// ```
pub struct LivePool {
    /// One identity reply per name,
    /// in the order the control wrote them.
    pub identities: Vec<(String, DatasetIdentity)>,
    /// One snapshot list per dataset,
    /// which a destroy removes from.
    pub lists: Rc<RefCell<Vec<(String, Vec<LiveObject>)>>>,
    /// The clone's bookmarks,
    /// which no destroy of this route removes.
    pub bookmarks: Rc<RefCell<Vec<LiveObject>>>,
}

impl LivePool {
    /// What:
    ///  One pool over the fixture's own tuple,
    ///  with the origin snapshot an origin cleanup record can name.
    /// Why:
    ///  The clone's two own snapshots and the checkout's one origin snapshot are the design's healthy state,
    ///  and the origin snapshot's own name is the record's key.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pool = LivePool.healthy(originOwnName);
    /// ```
    pub fn healthy(origin_own_name: &str) -> LivePool {
        let clone_list: Vec<LiveObject> = vec![
            LiveObject {
                kind: EntryKind::Snapshot,
                name: String::from(OWN_SNAPSHOT),
                guid: guid(OWN_GUID),
                createtxg: OWN_CREATETXG,
                owning_dataset: String::from(CLONE),
                owning_dataset_guid: guid(CLONE_GUID),
            },
            LiveObject {
                kind: EntryKind::Snapshot,
                name: String::from(SANOID_SNAPSHOT),
                guid: guid(SANOID_GUID),
                createtxg: SANOID_CREATETXG,
                owning_dataset: String::from(CLONE),
                owning_dataset_guid: guid(CLONE_GUID),
            },
        ];
        let origin_list: Vec<LiveObject> = vec![LiveObject {
            kind: EntryKind::Snapshot,
            name: String::from(origin_own_name),
            guid: guid(ORIGIN_SNAPSHOT_GUID),
            createtxg: ORIGIN_CREATETXG,
            owning_dataset: String::from(ORIGIN_DATASET),
            owning_dataset_guid: guid(ORIGIN_DATASET_GUID),
        }];
        let identities: Vec<(String, DatasetIdentity)> = vec![
            (
                String::from(POOL),
                DatasetIdentity {
                    stats: the_stats(POOL_GUID, false, 1, 0, ""),
                    properties: NvList::new(),
                },
            ),
            (
                String::from(CLONE),
                DatasetIdentity {
                    stats: the_stats(
                        CLONE_GUID,
                        false,
                        CLONE_CREATETXG,
                        0,
                        format!("{ORIGIN_DATASET}@{origin_own_name}").as_str(),
                    ),
                    properties: NvList::new(),
                },
            ),
            (
                String::from(ORIGIN_DATASET),
                DatasetIdentity {
                    stats: the_stats(ORIGIN_DATASET_GUID, false, 2, 1, ""),
                    properties: NvList::new(),
                },
            ),
            (
                format!("{ORIGIN_DATASET}@{origin_own_name}"),
                DatasetIdentity {
                    stats: the_stats(ORIGIN_SNAPSHOT_GUID, true, ORIGIN_CREATETXG, 0, ""),
                    properties: origin_properties(Some(MARK_OFF), Some(0)),
                },
            ),
        ];
        return LivePool {
            identities,
            lists: Rc::new(RefCell::new(vec![
                (String::from(CLONE), clone_list),
                (String::from(ORIGIN_DATASET), origin_list),
            ])),
            bookmarks: Rc::new(RefCell::new(Vec::new())),
        };
    }
}

impl RemovalPoolReads for LivePool {
    fn pool_guid(
        &self,
        pool: &str,
    ) -> Result<DatasetGuid, String> {
        for (name, answer) in &self.identities {
            if name == pool {
                return DatasetGuid::parse(&answer.stats.dds_guid.to_string())
                    .map_err(|error| return format!("the pool GUID is invalid ({error:?})"));
            }
        }
        return Err(format!("no scripted storage pool named `{pool}`"));
    }

    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, String> {
        for (scripted, identity) in &self.identities {
            if scripted == name {
                return Ok(DatasetIdentity {
                    stats: identity.stats,
                    properties: identity.properties.clone(),
                });
            }
        }
        return Err(format!("`{name}` does not answer this scripted pool"));
    }

    fn snapshots_of(
        &self,
        dataset: &str,
        _dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        for (scripted, objects) in self.lists.borrow().iter() {
            if scripted == dataset {
                return Ok(objects.clone());
            }
        }
        return Ok(Vec::new());
    }

    fn bookmarks_of(
        &self,
        _dataset: &str,
        _dataset_guid: DatasetGuid,
    ) -> Result<Vec<LiveObject>, String> {
        return Ok(self.bookmarks.borrow().clone());
    }
}

/// What:
///  The snapshot device a whole-removal control answers:
///  every request's names,
///  and the pool list it empties,
///  so the next read sees what the kernel did.
/// Why:
///  A device that answered success and left the list whole would make the completion stop where
///  a real removal goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const device = ClearingDevice.over(pool);
/// ```
pub struct ClearingDevice {
    /// The pool's lists,
    /// which this device empties by name.
    pub lists: Rc<RefCell<Vec<(String, Vec<LiveObject>)>>>,
    /// Every request's names,
    /// in order.
    pub sent: RefCell<Vec<Vec<String>>>,
    /// The names the device refuses,
    /// when a control plants a refusal.
    pub refuses: Vec<String>,
}

impl ClearingDevice {
    /// A device that destroys what it is asked for,
    /// over one pool's own lists.
    pub fn over(pool: &LivePool) -> ClearingDevice {
        return ClearingDevice {
            lists: Rc::clone(&pool.lists),
            sent: RefCell::new(Vec::new()),
            refuses: Vec::new(),
        };
    }
}

/// What:
///  A pool reader that loses the clone once the head's request has run,
///  which is what a real destroy leaves and a fixed pool cannot.
/// Why:
///  The head's word is decided by the absence proof,
///  so a probe that kept answering the clone would make every successful head read `refused`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const probe = EpochProbe.over(pool, hidden);
/// ```
pub struct EpochProbe {
    /// The pool the reads answer from until the clone is hidden.
    pub pool: Pool,
    /// Whether the clone has been destroyed.
    pub hidden: Rc<Cell<bool>>,
}

/// What:
///  The checks reader of a removal whose origin is marked once the batch has gone:
///  the pool a check reads before the batch's request,
///  and the pool it reads after it.
/// Why:
///  The deferred-origin check runs before each snapshot request and again before the head,
///  so a mark set between the two is the fact the head's own check must refuse
///  (`SPEC.md`,
///  "The same check runs again before the head destroy").
///  A pool that stayed unmarked would let the head through,
///  and a control could not tell the head's check from the batch's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const check = { identity: (name) => device.sent.length === 0 ? before.identity(name) : after.identity(name) };
/// ```
pub struct MarkedAfterTheBatch<'a> {
    /// The pool the check reads while the batch has sent nothing.
    pub before: &'a Pool,
    /// The pool the check reads once the batch's request has gone.
    pub after: &'a Pool,
    /// The device whose own request is the moment the mark appears.
    pub device: &'a ClearingDevice,
}

impl DatasetReader for MarkedAfterTheBatch<'_> {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if self.device.sent.borrow().is_empty() {
            return self.before.identity(dataset);
        }
        return self.after.identity(dataset);
    }

    fn next_child(
        &self,
        parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        return self.before.next_child(parent, cursor);
    }
}

impl DatasetReader for EpochProbe {
    fn identity(
        &self,
        dataset: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        if self.hidden.get() && dataset == CLONE {
            return Err(ReadFailure {
                said: String::from("no such dataset"),
                errno: Some(libc::ENOENT),
            });
        }
        return self.pool.identity(dataset);
    }

    fn next_child(
        &self,
        parent: &str,
        cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        if self.hidden.get() {
            return Ok(None);
        }
        return self.pool.next_child(parent, cursor);
    }
}

impl SnapshotDestroyDevice for ClearingDevice {
    fn destroy_snaps(
        &self,
        _pool: &str,
        names: &[&str],
    ) -> Result<Option<NvList>, DeviceError> {
        self.sent.borrow_mut().push(
            names
                .iter()
                .map(|name| return String::from(*name))
                .collect(),
        );
        for refused in &self.refuses {
            if names.contains(&refused.as_str()) {
                return Err(DeviceError::Request {
                    source: Error::Elements {
                        operation: Operation::DestroySnaps,
                        target: String::from(POOL),
                        errno: libc::EBUSY,
                        elements: Vec::new(),
                    },
                });
            }
        }
        let mut lists = self.lists.borrow_mut();
        for pair in lists.iter_mut() {
            pair.1
                .retain(|object| return !names.contains(&object.full_name().as_str()));
        }
        return Ok(None);
    }
}

/// The origin snapshot's own name,
/// which begins with the add's prefix and its nonce.
pub const ORIGIN_OWN_NAME: &str = "git-worktree-clone-origin-445566778899aabbccddeeff00112233";

/// The origin snapshot's full name.
pub fn the_origin_full_name() -> String {
    return format!("{ORIGIN_DATASET}@{ORIGIN_OWN_NAME}");
}

/// What:
///  One healthy removal fixture whose origin snapshot a record can name.
/// Why:
///  The step 14 fixture names its origin snapshot `origin`,
///  which the cleanup record's grammar refuses,
///  so every control that reaches the origin record starts from the same tuple with the add's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aFixture('x');
/// ```
pub fn a_fixture(name: &str) -> RemovalFixture {
    return RemovalFixture::healthy(name).with_origin_snapshot(the_origin_full_name().as_str());
}

/// The check's pool,
/// keyed by the origin snapshot's full name.
pub fn the_checks_pool() -> Pool {
    return the_checks_pool_with(MARK_OFF);
}

/// The same pool with the origin snapshot's `defer_destroy` mark as a control names it,
/// which is the one field a mark control changes.
pub fn the_checks_pool_with(mark: u64) -> Pool {
    return the_checks_pool_of(mark, NvList::new());
}

/// The same pool with the clone's own properties as a control names them,
/// which is where a live mount intent stands.
pub fn the_checks_pool_of(
    mark: u64,
    clone_properties: NvList,
) -> Pool {
    let full: String = the_origin_full_name();
    return Pool::new(vec![
        (
            CLONE,
            Answer::of(
                the_stats(CLONE_GUID, false, CLONE_CREATETXG, 0, full.as_str()),
                clone_properties,
            ),
        ),
        (
            ORIGIN_DATASET,
            Answer::of(
                the_stats(ORIGIN_DATASET_GUID, false, 2, 1, ""),
                NvList::new(),
            ),
        ),
        (
            full.as_str(),
            Answer::of(
                the_stats(ORIGIN_SNAPSHOT_GUID, true, ORIGIN_CREATETXG, 1, ""),
                origin_properties(Some(mark), Some(0)),
            ),
        ),
    ]);
}

/// The clone's own mount intent,
/// in the shape OpenZFS answers for a local property:
/// the pair of `value` and `source`,
/// whose source is the clone's own name.
/// Why:
///  A plan the head-present path adopts needs a live intent,
///  because nothing else proves the unmount it claims
///  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
///  "The removal intent").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const properties = anIntentProperty('unmount');
/// ```
pub fn an_intent_property(operation: &str) -> NvList {
    let mut inner: NvList = NvList::new();
    inner.add_str("value", format!("v1:{RUN_NONCE}:{operation}").as_str());
    inner.add_str("source", CLONE);
    let mut properties: NvList = NvList::new();
    properties.add_nvlist(
        crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY,
        inner,
    );
    return properties;
}

/// The check's pool whose origin snapshot is marked for deferred destroy,
/// which is the state a second removal's act leaves.
pub fn a_marked_checks_pool() -> Pool {
    return the_checks_pool_with(MARK_ON);
}

/// The budget both of the clone's own snapshots need,
/// measured from the exact request they become.
pub fn the_budget() -> RequestBudget {
    let names: Vec<String> = vec![
        format!("{CLONE}@{OWN_SNAPSHOT}"),
        format!("{CLONE}@{SANOID_SNAPSHOT}"),
    ];
    let bytes: usize =
        encoded_request_bytes(POOL, names.as_slice()).expect("both names pack into a request");
    return RequestBudget::of_input_bytes(bytes);
}

/// Whether one record file stands in the wrapper's home,
/// by the name it is filed under.
pub fn a_record_stands(
    fixture: &RemovalFixture,
    name: &str,
) -> bool {
    return std::fs::symlink_metadata(home_folder(fixture.common()).join(name).as_path()).is_ok();
}
