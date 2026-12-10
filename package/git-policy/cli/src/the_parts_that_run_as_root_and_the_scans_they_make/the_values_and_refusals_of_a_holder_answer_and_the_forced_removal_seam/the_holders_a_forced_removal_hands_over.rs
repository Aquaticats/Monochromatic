//! What:
//!  The seam a forced removal hands the holders its own scan saw over:
//!  one holder as the scan named it,
//!  the whole question one scan asks,
//!  what the arm did with them,
//!  the refusal a person reads,
//!  and the trait the removal and the arm meet at.
//! Why:
//!  Two forces are the count that ends a holder,
//!  and a holder is named by the removal's own fresh all-namespace scan,
//!  so the folder that scans and the folder that ends what the scan saw need one vocabulary neither of them owns.
//!  The removal's folder may not name the forced folder:
//!  the forced folder already uses the removal's folder for its plan's shapes,
//!  so the two sit in one loop the crate's `rust/folder-uses-links` rule
//!  tolerates and lets a round remove a use and never add one,
//!  and the design's second round took the other way past that loop
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "The rounds that would build the forced act").
//!  The shapes therefore live here,
//!  in the one folder every frame between the crate root and the removal's completion already names,
//!  and the value is threaded down from the crate root that builds the arm.
//!  Nothing here ends anything:
//!  the methods are answered by the arm,
//!  and the arm this build has answers `the_read_and_its_refusals_before_the_locks_answer`
//!  with every refusal a read can make,
//!  `end_the_holders_the_read_passed` with the endings of the holders that command may end,
//!  `before_the_removal_acts` with the act's own caller
//!  and answers the destroy's re-ask bound with its own two numbers.
//!  The read and its refusals stand at one position and the endings at another,
//!  because the owner's answers of 2026-11-30 and the session's placements of them put the read
//!  before the deletion of a person's lock and the endings after the last refusal a read can make,
//!  so the arm is asked twice for what used to be one question
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)",
//!  and "Points of the unmount question's draft taken by the session,
//!  with the owner's veto open").
//!  The lines the endings leave travel back through this seam as `TheEndingsItMade`,
//!  because the removal's folder may not read the forced folder's own shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface TheHoldersAForceEnds { beforeTheCloneLeavesItsSlot(request: TheHoldersAForceAsksAbout): TheEndingsItMade; endTheHolders(request: TheActToMake): TheEndingsItMade; }
//! ```

/// What:
///  One mount of the clone as one holder namespace holds it.
/// Why:
///  The act's line names where a holder keeps the copy,
///  and the removal's folder may not name the scan's own folder,
///  so the kernel's mount number and the path the namespace shows it at
///  travel as this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHeldMount = { mountId: number; mountPoint: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AHeldMount {
    /// The kernel's mount number.
    pub(crate) mount_id: u64,
    /// The path the namespace shows the mount at.
    pub(crate) mount_point: std::path::PathBuf,
}

/// What:
///  One holder the removal's own scan named,
///  as the scan wrote it and as the kernel names its task.
/// Why:
///  The removal has the scan's line and the task's own folder,
///  and the arm has the reads that tell a kind,
///  so the two facts travel together and neither side re-reads the other's.
///  The namespace's identity and the mounts it holds travel too,
///  because the act reads the tasks of that namespace and checks each one
///  against it,
///  and a line that named only the sentence could not do either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheScanNamed = { at; namespace; mounts; task };
/// ```
pub struct AHolderTheScanNamed {
    /// The scan's own line about it:
    /// the namespace,
    /// and where that namespace holds the clone.
    pub at: String,
    /// The namespace's kernel identity,
    /// such as `mnt:[4026532001]`,
    /// which every task the act reads is checked against.
    pub(crate) namespace: String,
    /// Every mount of the clone that namespace holds.
    pub(crate) mounts: Vec<AHeldMount>,
    /// The live task whose mount table of the namespace the scan read,
    /// as the folder `/proc` keeps that task under.
    pub task: std::path::PathBuf,
}

/// What:
///  Everything one two-force removal tells the arm about the holders it met
///  before the clone leaves its slot.
/// Why:
///  The slot and the dataset are what the sentence names,
///  and the holders are what the table is asked about,
///  so one value carries the whole question and a caller cannot hand a sentence one clone and the table another.
///  The command's own mount namespace and the mounts the clone has in it travel too,
///  because the holders that keep this clone from unmounting are the processes of that namespace
///  that reach those mounts through a path,
///  and a scan of the other namespaces names none of them:
///  the mount point is the one path a person recognizes,
///  and the namespace is what tells a copy in another
///  namespace from this command's own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersAForceAsksAbout = { slot: string; dataset: string; holders: AHolderTheScanNamed[]; ownNamespace?: string; ownMounts: AHeldMount[]; changed: WhatTheRemovalChangedBeforeTheRefusal };
/// ```
pub struct TheHoldersAForceAsksAbout<'a> {
    /// The slot the removal is about.
    pub slot: &'a str,
    /// The clone's dataset name,
    /// as the plan holds it.
    pub dataset: &'a str,
    /// One entry per holder namespace the scan found.
    pub holders: &'a [AHolderTheScanNamed],
    /// The mount namespace this command runs in,
    /// as the removal's own scan read it,
    /// or nothing when that read could not be made.
    /// Why a crate's reach rather than a published one:
    ///  the removal's folder is the one caller that builds this question,
    ///  and a caller outside this crate never names a mount namespace of this machine's own.
    pub(crate) own_namespace: Option<&'a str>,
    /// Every mount of the clone in that namespace,
    /// which is what a holder of it reaches through a path.
    /// Why a crate's reach rather than a published one:
    ///  a mount is the removal's own shape,
    ///  and no caller outside this crate builds this question:
    ///  the removal's folder and the forced folder both sit inside it,
    ///  so the field is not published with the struct.
    pub(crate) own_mounts: &'a [AHeldMount],
    /// What this removal had already changed when it asked,
    /// which decides what a refusal's sentence may say was changed.
    /// Why a crate's reach rather than a published one:
    ///  the removal's folder is the one caller that builds this question,
    ///  and a state of one removal's own order is no vocabulary of another crate's.
    pub(crate) changed: WhatTheRemovalChangedBeforeTheRefusal,
}

/// What:
///  What one removal had already changed when it asked the arm to refuse a holder.
/// Why:
///  A refusal's sentence says what stands at the moment it is printed,
///  and the entry that asks the arm knows the one fact the arm cannot read:
///  whether a destruction plan an earlier run left stands,
///  and whether this removal has already made an act of force its sentence names before the refusal.
///  The forced folder keeps the sentence and its own richer state
///  (`the_refusal_sentences.rs`,
///  `WhatTheRemovalHasChanged`),
///  and the removal's folder may not name that one,
///  so the two meet at this shape and the arm answers with the sentence.
///  The third state the forced folder keeps is that folder's alone:
///  it is the state of a removal that has already unmounted the clone and written its plan,
///  which no entry that asks this question has reached.
///  Neither state says whether the clone is mounted:
///  a removal that stopped after its own unmount leaves the same plan standing that a cancellation leaves while it
///  mounts the clone again (`the_refusal_sentences.rs`,
///  `the_state_of_the_slot_and_the_records`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheRemovalChangedBeforeTheRefusal = 'nothing-yet' | { kind: 'the-clone-stands-at-its-slot'; anEarlierRunsPlanStands: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WhatTheRemovalChangedBeforeTheRefusal {
    /// Nothing was unmounted,
    /// no plan was written and no process was ended,
    /// this removal made no act of force,
    /// and it read no mount of the slot.
    NothingYet,
    /// This removal wrote no destruction plan and unmounted nothing:
    /// either one an earlier run left stands at the clone's plan file,
    /// or this removal made the acts of force its sentence names above,
    /// so a sentence may not claim that nothing was changed.
    /// It claims no mount and no untouched registration either:
    /// a plan an earlier run left stands for a mounted clone and for an unmounted one,
    /// and an act of force may have deleted a lock under the Git registration.
    TheCloneStandsAtItsSlot {
        /// Whether a destruction plan an earlier run left stands at the clone's plan file,
        /// which this removal did not rewrite.
        an_earlier_runs_plan_stands: bool,
    },
}

/// What:
///  What the arm did,
///  in the lines the report prints.
/// Why:
///  A removal that ended something says so in its report,
///  and a removal that ended nothing answers with no line,
///  so the two are told apart by the value rather than by a caller's guess.
///  Both placements of the act answer with this value:
///  the endings before the plan through `end_the_holders_the_read_passed`,
///  and the ones after it through `before_the_removal_acts`,
///  so one list of lines reaches the report whichever side of the plan they fell on.
///  The lines of a read the arm could not make stand before the lines of its endings,
///  because such a read may be of the process that still holds the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEndingsItMade = { lines: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TheEndingsItMade {
    /// One line per act the arm made,
    /// in the order it made them.
    pub lines: Vec<String>,
}

/// What:
///  Why the arm made no ending,
///  in the sentence the person reads.
/// Why:
///  A removal stops on this and prints it,
///  and the sentence is built by the arm because it names the arm's own table,
///  so the refusal carries text rather than an enum the removal would have to spell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AHolderItCannotEnd { constructor(readonly said: string) {} }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AHolderItCannotEnd {
    /// The whole sentence,
    /// naming every holder,
    /// the kind each was named by,
    /// the ending the table gives it and what this build did.
    pub said: String,
}

/// What:
///  The two numbers the removal's order keeps asking the pool's destroy by:
///  how long it may keep asking,
///  and how long it waits between two asks.
/// Why:
///  The bound is the forced act's,
///  so it is set beside the act's other three
///  (`removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers`),
///  and the removal's folder may not name that one;
///  the arm the crate root builds is already handed to the removal's order,
///  so it answers these two rather than a second seam being threaded down.
///  A value a control reads and a release ships is the same value here:
///  a control that needs another one passes an arm of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheBoundsOnTheDestroysReAsk = { wait: number; pause: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TheBoundsOnTheDestroysReAsk {
    /// How long the act keeps asking after the last holder has left.
    pub wait: std::time::Duration,
    /// How long it waits between two asks.
    pub pause: std::time::Duration,
}

/// What:
///  What the removal asks when two forces reach the forced arm.
/// Why:
///  The removal's order and the arm's own act are one seam,
///  so a control answers it with a spy and a host control proves the count arrives without ending anything,
///  while a real run answers with the arm this crate builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheHoldersAForceEnds { theReadAndItsRefusals(request: TheHoldersAForceAsksAbout): void; endTheHoldersThatReadPassed(request: TheHoldersAForceAsksAbout): TheEndingsItMade; }
/// ```
pub trait TheHoldersAForceEnds {
    /// What:
    ///  Make every refusal the account's own reads can make,
    ///  and end nothing.
    /// Why:
    ///  The read and its refusals stand before the deletion of a person's lock,
    ///  so a refusal here leaves that lock where the person wrote it,
    ///  with the worktree still mounted at its slot,
    ///  no destruction plan written and no process ended:
    ///  the state a person can walk away from.
    ///  This is the first of the two positions the order asks,
    ///  and it answers nothing because nothing it decided may be carried into the ending:
    ///  the second position reads the same rows again and weighs them again,
    ///  so a holder that changed in between is met as it stands then.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.theReadAndItsRefusals({ slot, dataset, holders, ownNamespace, ownMounts });   // throws AHolderItCannotEnd
    /// ```
    fn the_read_and_its_refusals_before_the_locks_answer(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd>;

    /// What:
    ///  End in place the holders of the command's own mount namespace that force may end,
    ///  answering the lines the removal's report prints for them,
    ///  and refuse what this read proves it cannot finish with.
    /// Why:
    ///  This is the second of the two positions the order asks:
    ///  it stands after the last refusal the removal can make from a read and before the unmount,
    ///  because a shell standing in the clone keeps its unmount refused,
    ///  so the removal ends that process before it asks for the unmount.
    ///  It is handed the same rows the first position read,
    ///  and it weighs them again from their own records,
    ///  so it never ends a holder the first position refused by name
    ///  and a holder that went in between is left alone.
    ///  A holder the command may not end does not travel to a program of its own:
    ///  the owner's answer of 2026-12-02 makes that a refusal naming the holder and the line to run again,
    ///  which is one a person's terminal answers with the status of an unfinished removal.
    ///  The act is asked again after the plan,
    ///  so a holder that appears in between is still met.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const made = arm.endTheHoldersThatReadPassed({ slot, dataset, holders, ownNamespace, ownMounts });   // throws AHolderItCannotEnd
    /// made.lines;   // one line per ending, and one per read that could not be made
    /// ```
    fn end_the_holders_the_read_passed(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd>;

    fn before_the_removal_acts(
        &self,
        over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade;

    /// What:
    ///  The caller property one `unmount` intent travels with,
    ///  built under the nonce the intent is written with.
    /// Why:
    ///  The handler proves the named process is alive before every signal and every unmount,
    ///  so the value must name the process that carries the request,
    ///  and the removal's folder may not name the folder that reads a process's identity.
    ///  One method answers the caller's value alone,
    ///  so a removal of one force takes it without the force word a forced act alone reads.
    ///
    /// # Throws
    /// This process's own identity could not be read,
    /// in the sentence a person reads,
    /// and then nothing is written at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const properties: NvList = arm.theCallersProperty(nonce);   // throws
    /// ```
    fn the_callers_property(
        &self,
        nonce: &str,
    ) -> Result<monochromatic_zfs_request_to_openzfs_kernel_device::NvList, String>;

    /// What:
    ///  The force property one `unmount` intent travels with,
    ///  which is the version word and the nonce alone.
    /// Why:
    ///  Only a removal of two forces writes this word,
    ///  because the forced act is its only reader,
    ///  and a removal of one force or none asks for it not at all.
    ///
    /// # Throws
    /// The nonce is not the grammar's,
    /// in the sentence a person reads,
    /// and then nothing is written at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const properties: NvList = arm.theForceProperty(nonce);   // throws
    /// ```
    fn the_force_property(
        &self,
        nonce: &str,
    ) -> Result<monochromatic_zfs_request_to_openzfs_kernel_device::NvList, String>;

    /// The bound on the destroy's re-ask and the pause between two asks,
    /// which is this build's own two numbers.
    ///
    /// # Throws
    /// A build that leaves one of them unset,
    /// naming the constant and admitting no default.
    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String>;
}

/// What:
///  What the removal's order hands the act once,
///  after the clone has left its slot and the plan stands.
/// Why:
///  The order has the plan it wrote and the plan's file,
///  the clone it is about,
///  and the holders one fresh scan saw,
///  and the arm has the reads that tell a protected holder from one it may end,
///  so the two facts travel together and neither side re-reads the other's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheActToMake = { slot; dataset; commonDir; datasetGuid; planPath; holders };
/// ```
pub struct TheActToMake<'a> {
    /// The slot the removal is about.
    pub slot: &'a str,
    /// The clone's dataset name.
    pub dataset: &'a str,
    /// The checkout whose plans folder holds the plan the child rereads.
    pub common_dir: &'a std::path::Path,
    /// The clone's GUID,
    /// which names the plan's file and the receipt's.
    pub dataset_guid: u64,
    /// The file the plan was published at.
    pub plan_path: std::path::PathBuf,
    /// One entry per holder namespace the scan found.
    pub holders: &'a [AHolderTheScanNamed],
    /// The removal's own reader of the plan the detached child rereads,
    /// which the order supplies because only its folder knows the plan's grammar.
    pub reread: &'a dyn Fn(&ThePlanToReread<'_>) -> Result<(), String>,
    /// The rest of this removal,
    /// which the detached child makes and the command never makes once it has forked.
    pub rest: &'a dyn TheRestOfTheRemoval,
    /// The tree the kernel's process records are read under,
    /// which a release names as `/proc` and a control states.
    pub records_root: &'a std::path::Path,
    /// The claim the command holds on the slot,
    /// which the child takes over before it acts.
    pub(crate) claim: TheClaimTheChildTakesOver,
    /// The two files the child files its answer and its own lines in,
    /// and the request its answer names.
    pub(crate) trace: TheForcedActsTrace<'a>,
}

/// What:
///  The two files a forced removal's detached child leaves for a person,
///  and the request its answer names.
/// Why:
///  The receipt's folder the mount handler writes is root's,
///  so an account without privilege cannot file there,
///  and the child's answer and the lines its own steps made live in the wrapper's own record
///  home instead.
///  The request the answer names is the plan's own unmount nonce,
///  which is what the next command matches the answer against:
///  a nonce the act made for itself would answer no plan and print nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheForcedActsTrace = { receipt: string; lines: string; nonce: string };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct TheForcedActsTrace<'a> {
    /// The file the act's answer is filed in.
    pub(crate) receipt: &'a std::path::Path,
    /// The file the act's own lines are filed in.
    pub(crate) lines: &'a std::path::Path,
    /// The request the answer names,
    /// which is the plan's own unmount nonce.
    pub(crate) nonce: &'a str,
}

/// What:
///  The claim file a command holds on the slot,
///  and the prefix its generations are named under.
/// Why:
///  The command ends before the act does,
///  so a claim that named it would say the slot is free while the child still destroys,
///  and the child needs both facts to write its own record over that one file and to see whether
///  another command has taken the slot since the fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheClaimTheChildTakesOver = { file: string; prefix: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TheClaimTheChildTakesOver {
    /// The claim file the command created.
    pub(crate) file: std::path::PathBuf,
    /// The prefix that file's generation number follows.
    pub(crate) prefix: std::ffi::OsString,
}

/// What:
///  The place one plan the child rereads stands at.
/// Why:
///  The child proves the plan is still the one the order wrote before it ends anything,
///  and the order's own reader is the only reader of the plan's grammar,
///  so the place travels in this seam's own words and the reader is the order's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlanToReread = { commonDir; datasetGuid };
/// ```
pub struct ThePlanToReread<'a> {
    /// The checkout whose plans folder holds the file.
    pub common_dir: &'a std::path::Path,
    ///  The clone's GUID,
    ///  which names the plan's file.
    pub dataset_guid: u64,
}

/// What:
///  The rest of one removal,
///  as the detached child's act reaches it.
/// Why:
///  The child is the process the fifth answer makes the act's own caller,
///  and the unmount and the destroy are the removal's own folder's work,
///  so the order hands the child a value that makes them in the child
///  and the command makes them only when no detach happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const came_to = rest.makeTheRest();
/// ```
pub trait TheRestOfTheRemoval {
    /// What:
    ///  Make the removal's remaining steps in this process,
    ///  and say what they came to.
    /// Why:
    ///  A step that refuses is the receipt's failed answer,
    ///  and a step that finished is the receipt's done answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const cameTo: TheRestOfTheAct = { kind: 'done' };
    /// ```
    fn make_the_rest(&self) -> TheRestOfTheAct;

    /// What:
    ///  The report a rest that finished left,
    ///  in the lines a removal prints for what it destroyed and what it left behind.
    /// Why:
    ///  The report is the only trace of a destruction that outlives the removal beyond its records,
    ///  and a child of the removal's own session ends the terminal a report is printed into,
    ///  so the child files it beside the lines of the act's own endings
    ///  (finding M1 of the second-pass read of 0.6.1-alpha.59).
    ///  A rest that did not finish answers nothing filled,
    ///  and a stand-in a control or another round states answers nothing without saying so,
    ///  which is why this method carries the default rather than a field of the value above.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const report: string[] = rest.theReportOfTheRest();
    /// ```
    fn the_report_of_the_rest(&self) -> Vec<String> {
        // What: a `Vec` of owned `String`s and nothing filled, so the child files no report line.
        // Why:  a stand-in's rest destroys nothing, so it has no report, and no line says otherwise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Vec::new();
    }
}

/// What:
///  What the rest of one removal came to,
///  in the two answers a receipt carries.
/// Why:
///  The receipt's grammar names a done answer and a failed one with a word,
///  and the child files one of the two whatever the rest came to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRestOfTheAct = { kind: 'done' } | { kind: 'stopped'; said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TheRestOfTheAct {
    /// Every step the child had left finished.
    Done,
    /// A step refused,
    /// with the sentence its stop carries.
    Stopped {
        /// The sentence the removal stopped on.
        said: String,
    },
}

/// What:
///  Where one two-force removal's act is made,
///  and what the order does with that answer.
/// Why:
///  The act runs in the command itself when no holder is one the command may not end,
///  and in a child of its own session when one is;
///  a refusal is the arm's own sentence and stops the removal with the clone's own unmount made
///  and its destruction plan standing,
///  because the act is asked after both.
///  A child that was made and never said which session it started is a third place:
///  the act may be running in it,
///  so the order leaves the slot's claim to that child exactly as it does for a child that did say
///  (issue 6899).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhereTheActWasMade = 'in-this-command' | { kind: 'in-a-child-of-its-own-session'; child } | { kind: 'the-child-may-be-running'; said } | { kind: 'refused'; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WhereTheActWasMade {
    ///  In this command,
    ///  and the removal's order goes on with it.
    InThisCommand {
        /// One line per holder this command ended,
        /// which the removal's report prints.
        lines: Vec<String>,
    },
    /// In a child of its own session,
    /// which ended the processes this command may not end in place.
    InAChildOfItsOwnSession {
        /// The child's process number,
        /// which is the number of the session and of the group it led.
        number: i32,
        /// The session it started.
        session: i32,
        /// The group it led.
        group: i32,
        /// The receipt the child filed its answer in,
        /// for a person who reads what happened once the terminal is gone.
        receipt: std::path::PathBuf,
        /// What the child answered,
        /// in the line a person reads.
        said: String,
    },
    /// In a child of its own session that did not say which session it started,
    /// so the act may be running there and nothing proves it was not made:
    /// the removal stops as it does for a child that said,
    /// and the slot's claim is left to the child.
    TheChildMayBeRunning {
        /// The whole sentence,
        /// which says the act may be running and where the record of what the child ended is.
        said: String,
    },
    /// The act refused whole,
    /// with the sentence a person reads.
    Refused {
        /// The whole sentence.
        said: String,
    },
}
