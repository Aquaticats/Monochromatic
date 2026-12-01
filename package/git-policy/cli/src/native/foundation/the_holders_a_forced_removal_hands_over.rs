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
//!  and the arm this build has answers `before_the_clone_leaves_its_slot` with the refusals a read can make,
//!  `before_the_removal_acts` with the act's own caller
//!  and answers the destroy's re-ask bound with its own two numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface TheHoldersAForceEnds { beforeTheCloneLeavesItsSlot(request: TheHoldersAForceAsksAbout): void; endTheHolders(request: TheActToMake): TheEndingsItMade; }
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
///  Everything one two-force removal tells the arm about the holders it met.
/// Why:
///  The slot and the dataset are what the sentence names,
///  and the holders are what the table is asked about,
///  so one value carries the whole question and a caller cannot hand a sentence one clone and the table another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHoldersAForceAsksAbout = { slot: string; dataset: string; holders: AHolderTheScanNamed[] };
/// ```
pub struct TheHoldersAForceAsksAbout<'a> {
    /// The slot the removal is about.
    pub slot: &'a str,
    /// The clone's dataset name,
    /// as the plan holds it.
    pub dataset: &'a str,
    /// One entry per holder namespace the scan found.
    pub holders: &'a [AHolderTheScanNamed],
    /// The reads a scan could not make that say it did not read every namespace
    /// it meant to,
    /// one sentence each,
    /// which refuse the removal before the clone leaves its slot.
    /// Why:
    ///  A namespace whose mounts are unknown is a state force has nothing to pass,
    ///  so the removal does not know what stands and ends nothing
    ///  (`ForcedRefusal::Blind`).
    pub blind: &'a [String],
}

/// What:
///  What the arm did,
///  in the lines the report prints.
/// Why:
///  A removal that ended something says so in its report,
///  and a removal that ended nothing answers with no line,
///  so the two are told apart by the value rather than by a caller's guess.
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
///  (`worktree_clone_forced_removal::forced_arm_numbers`),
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
/// interface TheHoldersAForceEnds { endTheHolders(request: TheHoldersAForceAsksAbout): TheEndingsItMade; }
/// ```
pub trait TheHoldersAForceEnds {
    /// What:
    ///  Make the refusals the account's own reads can make before the clone leaves its slot.
    /// Why:
    ///  A removal that reads a holder it can prove it cannot finish with refuses while the worktree
    ///  still stands mounted at its slot,
    ///  with no destruction plan written and no process ended,
    ///  and the endings stay after the plan,
    ///  where the project's answer puts them.
    ///  The act is asked again after the plan,
    ///  so a holder that appears in between is still met.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arm.beforeTheCloneLeavesItsSlot({ slot, dataset, holders, blind });   // throws AHolderItCannotEnd
    /// ```
    fn before_the_clone_leaves_its_slot(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd>;

    /// What:
    ///  Where the act of a two-force removal stands before the plan,
    ///  once every refusal its own reads can make has been made:
    ///  in this command,
    ///  or in a program of its own that the command hands the rest to.
    /// Why:
    ///  The owner's answer puts the read of this account's holders,
    ///  the endings force may make,
    ///  and the process that carries the rest past the command's own shell
    ///  before the destruction plan
    ///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    ///  "When a two-force removal looks for the processes that stop the clone's own unmount:
    ///  the owner's answer"),
    ///  and a process that ends the command's own session leader or an ancestor
    ///  cannot be one this command starts in place,
    ///  so the answer travels as the sentence a person's terminal reads
    ///  rather than as a value the command could act on itself.
    ///  The sentence is a `String` and not a word of this seam
    ///  because it names the program,
    ///  the session it started,
    ///  the status the command ends with
    ///  and where that program files its answer,
    ///  and the stop the removal makes of it is the removal's own
    ///  (`RemovalStop::TheActWentToAChildOfItsOwnSession`,
    ///  which ends the command with `REFUSED_EXIT_CODE` and not with the status of a removal that finished).
    ///  The question is asked over the same value the refusals above are asked over,
    ///  because both sit at one moment of the order:
    ///  after the claim and before the plan,
    ///  with nothing ended before the last refusal a read can make.
    ///  A default answer is here rather than a method every arm must spell,
    ///  because the live arm of this build,
    ///  and every stand-in another round's controls state,
    ///  keeps the act in the command until a round asks this question for real.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const line = arm.thePlaceOfTheActBeforeThePlan({ slot, dataset, holders, blind });
    /// // undefined: the act goes on in this command
    /// // a string: the terminal reads it, and the rest of the removal runs in the program it names
    /// ```
    fn the_place_of_the_act_before_the_plan(
        &self,
        _over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Option<String> {
        // What: the answer that the act goes on in this command, with the question left unread.
        // Why:  an arm that says nothing about the placement keeps the rest of the removal where it already runs,
        //  so the question changes nothing for it and no caller has to ask whether its arm answered at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    fn before_the_removal_acts(
        &self,
        over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade;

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
    /// The reads a scan could not make that say it did not read every
    /// namespace it meant to,
    /// one sentence each,
    /// which the act refuses rather than ending what it happened to see.
    /// Why:
    ///  A read the scan could not make is a namespace whose mounts are unknown,
    ///  so the act does not know what stands and force has nothing to pass
    ///  (`ForcedRefusal::Blind`),
    ///  while a namespace link this account may not read at all is the
    ///  destroy-anyway residual the project accepted and is not one of these.
    pub(crate) blind: &'a [String],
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhereTheActWasMade = 'in-this-command' | { kind: 'in-a-child-of-its-own-session'; child } | { kind: 'refused'; said };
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
    /// The act refused whole,
    /// with the sentence a person reads.
    Refused {
        /// The whole sentence.
        said: String,
    },
}
