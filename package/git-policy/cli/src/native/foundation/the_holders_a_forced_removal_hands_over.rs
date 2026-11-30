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
//!  the one method is answered by the arm,
//!  and the arm this build has makes no ending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface TheHoldersAForceEnds { endTheHolders(request: TheHoldersAForceAsksAbout): TheEndingsItMade; }
//! ```

/// What:
///  One holder the removal's own scan named,
///  as the scan wrote it and as the kernel names its task.
/// Why:
///  The removal has the scan's line and the task's own folder,
///  and the arm has the reads that tell a kind,
///  so the two facts travel together and neither side re-reads the other's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheScanNamed = { at: string; task: string };
/// ```
pub struct AHolderTheScanNamed {
    /// The scan's own line about it:
    /// the namespace,
    /// and where that namespace holds the clone.
    pub at: String,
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

impl TheEndingsItMade {
    /// Nothing was ended,
    /// which is every holder the arm met and no longer found.
    ///
    /// Why:
    ///  A holder's task can go between the scan and this read,
    ///  and a table asked about a task that has gone would name an ending that ends nothing.
    pub(crate) fn nothing() -> TheEndingsItMade {
        return TheEndingsItMade::default();
    }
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
    /// End the holders a two-force removal met,
    /// or say why this build made no ending.
    ///
    /// # Throws
    /// A holder whose kind this build cannot name,
    /// or a table with no ending for the kind it named,
    /// each carried as the sentence a person reads.
    fn end_the_holders(
        &self,
        request: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd>;

    /// The bound on the destroy's re-ask and the pause between two asks,
    /// which is this build's own two numbers.
    ///
    /// # Throws
    /// A build that leaves one of them unset,
    /// naming the constant and admitting no default.
    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String>;
}
