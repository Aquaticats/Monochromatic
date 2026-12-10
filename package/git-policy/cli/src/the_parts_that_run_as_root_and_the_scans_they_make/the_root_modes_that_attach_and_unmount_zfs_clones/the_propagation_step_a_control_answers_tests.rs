//! What:
//!  The checkout's propagation step a control hands to the two modes that
//!  decide about attaches:
//!  a fixture record place this account owns,
//!  a boot identifier the control states,
//!  and the step's acts answered from a script,
//!  with every act it was asked for and every refusal it was told to give.
//! Why:
//!  No control on this machine may change a mount,
//!  so a mode's call is proved by the acts the double was asked for rather than
//!  by a kernel's answer,
//!  and the record a run files lands in the control's own folder
//!  (`doc/planning/cli-git-zfs-private-propagation-after-replacement-mount-design.md`,
//!  "The tests a build must have",
//!  whose every test states which answer its double gives).
//!  The controls of both modes share this one double rather than copying it,
//!  and the step's own controls keep theirs beside the step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const step = new TheStepAControlAnswers('label'); step.answersASharedMount();
//! const said = mode(step.theStep()); // the step's line, or the refusal's sentence
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::mount_descriptor_read::DescriptorMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::mount_propagation_set::MountPropagation;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_calls::{
    CallFailure,
    PropagationCalls,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_record_file::PropagationFile;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_names::PropagationPlaces;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::propagation_step_before_a_sweep::ThePropagationStep;
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};

/// The boot identifier a control's record names,
/// which is made up and is no machine's own.
/// It wears no identifier's shape on purpose:
/// the branch scan reads any group of hexadecimal digits in the 8-4-4-4-12 shape
/// on an added line as a machine's identifier,
/// and its list of test files holds the TypeScript suffixes only,
/// so a Rust control's made-up value has to be one no such shape matches.
const A_BOOT_A_CONTROL_STATES: &str = "the-boot-this-control-states";

/// What:
///  One control's step:
///  the checkout and dataset its configuration names,
///  the record place its step files into,
///  and the acts its step is answered with.
/// Why:
///  A control states the state it is about and nothing else moves,
///  and the mode is handed the step rather than a path,
///  so the checkout a run resolves and the instance a step reads cannot
///  disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStepAControlAnswers = { checkout: string; dataset: string; places: PropagationPlaces; calls: Scripted };
/// ```
pub(crate) struct TheStepAControlAnswers {
    /// The checkout path the configuration this control writes names.
    pub(crate) checkout: PathBuf,
    /// The checkout dataset that configuration names.
    pub(crate) dataset: String,
    /// Where the step files its record,
    /// and which boot that record names.
    pub(crate) places: PropagationPlaces,
    /// The acts the step is answered with.
    calls: Scripted,
}

impl TheStepAControlAnswers {
    /// What:
    ///  A step with a fixture place of its own and a script that answers
    ///  nothing yet.
    /// Why:
    ///  Each control states the acts its state needs,
    ///  and a fixture of its own keeps two controls that run at once apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const step = new TheStepAControlAnswers('sweep-shared-checkout');
    /// ```
    pub(crate) fn new(label: &str) -> Self {
        // What: `fixture` makes a folder this control removes however it ends, and `PropagationFile::at` files the record in that folder rather than under `/run`.
        // Why: the release place is root's, and a control writes only below its own fixture root.
        let directory: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(label);
        // SAFETY: `getuid` reads the calling process's own number and touches no memory.
        let owner: u32 = unsafe { libc::getuid() };
        return TheStepAControlAnswers {
            checkout: directory.join("checkout"),
            dataset: String::from("pool/home/monochromatic-git-checkout"),
            places: PropagationPlaces {
                record: PropagationFile::at(directory, owner),
                boot: String::from(A_BOOT_A_CONTROL_STATES),
            },
            calls: Scripted::answering_nothing(),
        };
    }

    /// What:
    ///  Script a checkout whose mount is shared:
    ///  the first read says `shared`,
    ///  the table carries its row,
    ///  and the read after the set says `private`,
    ///  so the step reaches `applied`.
    /// Why:
    ///  The state the step exists for is a checkout that came back shared after
    ///  a replacement mount,
    ///  and a mode's control proves it runs that step before it reads any clone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step.answersASharedMount(); // reads: [shared, private]; table: [row of the shared mount]
    /// ```
    pub(crate) fn answers_a_shared_mount(&mut self) {
        let shared: MountPropagation = MountPropagation::of_the_kernel_set(libc::MS_SHARED)
            .expect("a shared set is one of the kernel's");
        // What: `private` is the set the step proves after its own call, which the double answers for the second read.
        // Why: a set that answered success and left the mount shared is a refusal, so the double must answer the state a proven set leaves.
        let private: MountPropagation = MountPropagation::of_the_kernel_set(libc::MS_PRIVATE)
            .expect("a private set is one of the kernel's");
        // What: the two reads and the table row are made before the script takes them, because each reads this control's own checkout and dataset.
        // Why: the script owns the answers, and a mode reads only what this control put there.
        let first_read: DescriptorMount = self.facts_of(shared);
        let read_after_the_set: DescriptorMount = self.facts_of(private);
        let row: MountFacts = self.the_table_row_of(shared);
        self.calls.reads = RefCell::new(vec![first_read, read_after_the_set]);
        self.calls.table = vec![row];
    }

    /// What:
    ///  Script a checkout whose mount is already private:
    ///  the one read says `private`,
    ///  the table carries its row,
    ///  and nothing is set,
    ///  so the step reaches `already-private`.
    /// Why:
    ///  A control whose subject is a check after the step needs a step that
    ///  answers,
    ///  and `already-private` is the state a step leaves a mount it found as the
    ///  route wants it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step.answersAPrivateMount(); // reads: [private]; table: [row of the private mount]
    /// ```
    pub(crate) fn answers_a_private_mount(&mut self) {
        let private: MountPropagation = MountPropagation::of_the_kernel_set(libc::MS_PRIVATE)
            .expect("a private set is one of the kernel's");
        // What: the one read and the table row are made before the script takes them, because each reads this control's own checkout and dataset.
        // Why: the step runs no set on a mount that carries no shared flag, so one read is the whole script.
        let read: DescriptorMount = self.facts_of(private);
        let row: MountFacts = self.the_table_row_of(private);
        self.calls.reads = RefCell::new(vec![read]);
        self.calls.table = vec![row];
    }

    /// What:
    ///  Script an open the kernel refuses,
    ///  so the step refuses at its first act and changes nothing.
    /// Why:
    ///  A step that refuses must stop a mode before it attaches anything and
    ///  before a boot publishes readiness,
    ///  and the open is the first act that can refuse.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// step.refusesTheOpen(2); // the step answers `Err` at `open`
    /// ```
    pub(crate) fn refuses_the_open(
        &mut self,
        errno: i32,
    ) {
        self.calls.refuse_open = Some(errno);
    }

    /// What:
    ///  The step a mode is handed,
    ///  carrying this control's record place and its scripted acts.
    /// Why:
    ///  A mode takes the step as a value,
    ///  so the control needs no environment,
    ///  no device and no mount.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const step = control.theStep();
    /// ```
    pub(crate) fn the_step(&self) -> ThePropagationStep<'_> {
        return ThePropagationStep {
            places: self.places.clone(),
            calls: &self.calls,
        };
    }

    /// What:
    ///  The acts the step asked for,
    ///  in the order it asked,
    ///  which a control compares with the order it expects.
    /// Why:
    ///  The order is the design's,
    ///  and a step that read a mount before it checked the range's instance
    ///  would prove nothing about what it changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expect(control.whatTheStepReached()).toEqual(['open', 'read', 'table', 'set', 'read']);
    /// ```
    pub(crate) fn what_the_step_reached(&self) -> Vec<&'static str> {
        return self.calls.acts.borrow().clone();
    }

    /// What:
    ///  One descriptor read's facts for a set,
    ///  with this control's checkout and dataset as its names.
    /// Why:
    ///  The step refuses a mount whose point or source is another one,
    ///  so the double answers the names the configuration resolved.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const facts = control.factsOf(shared()); // { mountId: 9001, mountIdOld: 41, ... }
    /// ```
    fn facts_of(
        &self,
        propagation: MountPropagation,
    ) -> DescriptorMount {
        return DescriptorMount {
            mount_id: 9001,
            mount_id_old: 41,
            namespace_id: Some(7),
            reports_namespace_id: true,
            propagation,
            peer_group: match propagation.carries_shared() {
                true => Some(247),
                false => None,
            },
            master: None,
            mount_point: self.checkout.clone(),
            filesystem_type: String::from("zfs"),
            source: Some(self.dataset.clone()),
        };
    }

    /// What:
    ///  This process's mount table with one row for the instance,
    ///  carrying the tags the set carries.
    /// Why:
    ///  The step finds the row whose number is the descriptor's reused one and
    ///  refuses when it is absent or describes another mount,
    ///  so the table is what proves the instance is the table's own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const row = control.theTableRowOf(shared()); // { mountId: 41, mountPoint: checkout, ... }
    /// ```
    fn the_table_row_of(
        &self,
        propagation: MountPropagation,
    ) -> MountFacts {
        let mut tags: Vec<String> = Vec::new();
        if propagation.carries_shared() {
            tags.push(String::from("shared:247"));
        }
        return MountFacts {
            mount_id: 41,
            parent_id: 1,
            root: PathBuf::from("/"),
            optional_fields: tags,
            mount_point: self.checkout.clone(),
            filesystem_type: String::from("zfs"),
            source: self.dataset.clone(),
            mount_options: vec![String::from("rw")],
            super_options: Vec::new(),
        };
    }
}

/// What:
///  The step's kernel acts,
///  answered from a script,
///  with every act it was asked for.
/// Why:
///  The step's order and its decisions are proved by the acts the double was
///  asked for,
///  and the two reads answer differently so a set is shown to have been proved
///  rather than assumed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scripted implements PropagationCalls { acts: string[] = []; reads: DescriptorMount[] = []; ... }
/// ```
struct Scripted {
    /// The acts the step asked for,
    /// in the order it asked.
    acts: RefCell<Vec<&'static str>>,
    /// What each read answers,
    /// taken from the front so the read after a set answers differently.
    reads: RefCell<Vec<DescriptorMount>>,
    /// This process's mount table.
    table: Vec<MountFacts>,
    /// The number a refused open answers,
    /// where the control wants one refused.
    refuse_open: Option<i32>,
}

impl Scripted {
    /// What:
    ///  A script that answers the open well and answers no read yet.
    /// Why:
    ///  A control that only refuses the open needs no reads,
    ///  and a control that reads states them through `answers_a_shared_mount`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const calls = new Scripted(); // no reads, no table, the open answers a stand-in descriptor
    /// ```
    fn answering_nothing() -> Self {
        return Scripted {
            acts: RefCell::new(Vec::new()),
            reads: RefCell::new(Vec::new()),
            table: Vec::new(),
            refuse_open: None,
        };
    }
}

impl PropagationCalls for Scripted {
    fn open_the_checkout(
        &self,
        _path: &Path,
    ) -> Result<std::fs::File, CallFailure> {
        self.acts.borrow_mut().push("open");
        if let Some(errno) = self.refuse_open {
            return Err(CallFailure::Open {
                errno,
            });
        }
        // What: a stand-in descriptor, because no control reads the real one and every read is answered by the double itself.
        // Why: `File::open("/dev/null")` gives the step a descriptor of this account's own without opening the checkout the fixture names.
        let opened: std::fs::File =
            std::fs::File::open("/dev/null").expect("a descriptor to hand back");
        return Ok(opened);
    }

    fn mount_of(
        &self,
        _descriptor: &std::fs::File,
    ) -> Result<DescriptorMount, CallFailure> {
        self.acts.borrow_mut().push("read");
        let mut reads = self.reads.borrow_mut();
        if reads.is_empty() {
            panic!("the step read the mount more times than this control scripted")
        }
        let answer: DescriptorMount = reads.remove(0);
        return Ok(answer);
    }

    fn make_private(
        &self,
        _descriptor: &std::fs::File,
    ) -> Result<(), CallFailure> {
        self.acts.borrow_mut().push("set");
        return Ok(());
    }

    fn read_the_table(&self) -> Result<Vec<MountFacts>, CallFailure> {
        self.acts.borrow_mut().push("table");
        return Ok(self.table.clone());
    }
}
