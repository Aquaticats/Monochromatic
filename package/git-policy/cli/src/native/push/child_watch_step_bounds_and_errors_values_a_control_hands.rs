//! What:
//!  The values a control of the watcher hands it:
//!  looks a control states,
//!  decisions a control states,
//!  and the words a control writes.
//! Why:
//!   The watcher's controls are files of the library,
//!  and a library's tests that name the program keep it from standing alone as surely as its code did
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "The stand-alone test").
//!  So every value a control hands the watcher is the control's own,
//!  made here:
//!  a look that says the kernel holds a process the control names,
//!  a look that cannot be made once,
//!  a decision nothing has been decided about,
//!  a decision that already stood aside,
//!  and a line the control wrote itself.
//!  These are the same four things the commit hands over at its one call site,
//!  and a control that needs the commit's own sentences,
//!  its own look at `/proc` or its own decision,
//!  is a control of the commit and stands beside the commit's code instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const look = ALookAControlStates.holding(pid, 'git'); const decision = new ADecisionNothingIsDecidedAbout(); const words = TheWordsAControlWrites.of('a line of mine');
//! ```

/// The three answers a look gives,
/// the process the kernel holds,
/// what a decision stands in,
/// a stand-aside,
/// the facts a line is built from,
/// and the three traits a control implements here.
use crate::push::child_watch_step_bounds_and_errors::{
    ALookAtTheStep,
    TheLinesAboutAStep,
    TheOneDecisionTwoEnforcersMake,
    TheProgramTheKernelHolds,
    TheStall,
    TheStallItWaitsThrough,
    TheStallTheWordsName,
    TheStepTheKernelHolds,
    WhatTheLookSays,
};
/// The last process a control's words were told about,
/// kept where a control reads it once the wait has said its line.
use std::sync::Mutex;
/// The count of looks a control made,
/// which shows the watcher asked the look it was handed.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};

/// What:
///  `ALookAControlStates` is a look a control states:
///  it answers the same thing every time,
///  and counts the looks it was asked.
/// Why:
///   No process this host can start stays in an uninterruptible call,
///  so a control states the kernel's answer about a process,
///  and the count is what shows the watcher asked the look it was handed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ALookAControlStates implements ALookAtTheStep { answer: WhatTheLookSays; asked = 0; whatItSays() { this.asked += 1; return this.answer; } }
/// ```
pub(crate) struct ALookAControlStates {
    /// What every look answers.
    pub(crate) answer: WhatTheLookSays,
    /// How many looks were made.
    pub(crate) asked: AtomicU32,
}

impl ALookAControlStates {
    /// What:
    ///  A look that says the kernel holds the process `number`,
    ///  whose name is `name`.
    /// Why:
    ///   A step that is slow for the disk is a step a ceiling waits for,
    ///  and no process this host starts is really in that state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ALookAControlStates.holding(pid, 'git');
    /// ```
    pub(crate) fn holding(
        number: i32,
        name: &str,
    ) -> Self {
        return Self {
            answer: WhatTheLookSays::TheKernelHoldsIt(TheProgramTheKernelHolds {
                number,
                name: String::from(name),
            }),
            asked: AtomicU32::new(0),
        };
    }

    /// What:
    ///  A look that says no process of the step is in an uninterruptible call.
    /// Why:
    ///   The usual ceiling ends such a step,
    ///  and a control hands this over when it wants exactly that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ALookAControlStates.notHeld();
    /// ```
    pub(crate) fn not_held() -> Self {
        return Self {
            answer: WhatTheLookSays::NotHeld,
            asked: AtomicU32::new(0),
        };
    }

    /// How many looks this control's look was asked.
    pub(crate) fn asked(&self) -> u32 {
        return self.asked.load(Ordering::SeqCst);
    }
}

impl ALookAtTheStep for ALookAControlStates {
    /// What one look at the step says about the kernel holding it.
    fn what_it_says(
        &self,
        _step: u32,
    ) -> WhatTheLookSays {
        let _counted: u32 = self.asked.fetch_add(1, Ordering::SeqCst);
        return self.answer.clone();
    }
}

/// What:
///  `ALookWhoseFirstLookFails` is a look a control states whose first look could not be made
///  and whose looks after it answer one thing.
/// Why:
///   `/proc` can refuse a read for a moment,
///  and a wait that read that as "the kernel let go" lost the whole explanation for a wait that then lasted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ALookWhoseFirstLookFails implements ALookAtTheStep { then: WhatTheLookSays; asked = 0; whatItSays() { return this.asked++ === 0 ? 'could-not-look' : this.then; } }
/// ```
pub(crate) struct ALookWhoseFirstLookFails {
    /// What every look after the first answers.
    pub(crate) then: WhatTheLookSays,
    /// How many looks were made.
    pub(crate) asked: AtomicU32,
}

impl ALookWhoseFirstLookFails {
    /// What:
    ///  A look that cannot be made once,
    ///  and then says the kernel holds the process `number`.
    /// Why:
    ///   The control of a failed look needs the second look to find what the first could not.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ALookWhoseFirstLookFails({ then: { held: { number: pid, name: 'git' } } });
    /// ```
    pub(crate) fn then_holding(
        number: i32,
        name: &str,
    ) -> Self {
        return Self {
            then: WhatTheLookSays::TheKernelHoldsIt(TheProgramTheKernelHolds {
                number,
                name: String::from(name),
            }),
            asked: AtomicU32::new(0),
        };
    }
}

impl ALookAtTheStep for ALookWhoseFirstLookFails {
    /// What one look at the step says about the kernel holding it.
    fn what_it_says(
        &self,
        _step: u32,
    ) -> WhatTheLookSays {
        // What: The first look of this control fails and every later one answers what it was given.
        // Why:  A look that failed must decide nothing and be made again, and the control shows that it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.asked++ === 0 ? 'could-not-look' : this.then;
        // ```
        if self.asked.fetch_add(1, Ordering::SeqCst) == 0 {
            return WhatTheLookSays::CouldNotLook;
        }
        return self.then.clone();
    }
}

/// What:
///  `ADecisionNothingIsDecidedAbout` is a decision a control states that no enforcer has decided anything about:
///  it stands aside when asked,
///  and the usual ceiling ends the step.
/// Why:
///   A control's ceiling is the only enforcer of its own bound,
///  so it needs no shared state:
///  what it needs is a decision that answers the three calls the watcher makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ADecisionNothingIsDecidedAbout implements TheOneDecisionTwoEnforcersMake { whatIsDecided() { return 'undecided'; } standAside(stall) { return { stoodAside: stall }; } theUsualCeilingEndsIt() { return true; } }
/// ```
pub(crate) struct ADecisionNothingIsDecidedAbout;

impl TheOneDecisionTwoEnforcersMake for ADecisionNothingIsDecidedAbout {
    /// The decision as it stands:
    /// nothing has been decided,
    /// every time a control's ceiling asks.
    fn what_is_decided(&self) -> TheStall {
        return TheStall::Undecided;
    }

    /// Stand aside for the step for as long as the control's ceiling asks.
    fn stand_aside(
        &self,
        stall: TheStallItWaitsThrough,
    ) -> TheStall {
        return TheStall::StoodAside(stall);
    }

    /// Have the usual ceiling end the step,
    /// which this control's decision always does.
    fn the_usual_ceiling_ends_it(&self) -> bool {
        return true;
    }
}

/// What:
///  `ADecisionAlreadyStoodAside` is a decision a control states as already stood aside,
///  with the bound and the reason a control chose.
/// Why:
///   The one decision is shared with a notice thread,
///  so a control shows the watcher reading the bound that decision named
///  rather than counting the usual ceiling from its own look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ADecisionAlreadyStoodAside implements TheOneDecisionTwoEnforcersMake { whatIsDecided() { return { stoodAside: this.stall }; } standAside() { return { stoodAside: this.stall }; } theUsualCeilingEndsIt() { return false; } }
/// ```
pub(crate) struct ADecisionAlreadyStoodAside {
    /// The stand-aside this decision was made with.
    pub(crate) stall: TheStallItWaitsThrough,
}

impl TheOneDecisionTwoEnforcersMake for ADecisionAlreadyStoodAside {
    /// The stand-aside this control's decision was made with.
    fn what_is_decided(&self) -> TheStall {
        return TheStall::StoodAside(self.stall.clone());
    }

    /// The same stand-aside,
    /// whoever asks and however often.
    fn stand_aside(
        &self,
        _stall: TheStallItWaitsThrough,
    ) -> TheStall {
        return TheStall::StoodAside(self.stall.clone());
    }

    /// A ceiling that already stood aside never has the usual ceiling end the step.
    fn the_usual_ceiling_ends_it(&self) -> bool {
        return false;
    }
}

/// What:
///  `TheWordsAControlWrites` is the lines a control writes:
///  one for a step the kernel holds,
///  one for a stall,
///  and the last process the first of them was told about.
/// Why:
///   A line a person reads is the commit's,
///  so a control hands its own over and shows the wait said that one,
///  and the process it recorded is what shows the wait handed it the process its look found,
///  never the step itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheWordsAControlWrites implements TheLinesAboutAStep { heldStep: string; stall: string; told?: { number: number; name: string }; theKernelHoldsTheStep(h) { this.told = h.held; return this.heldStep; } theStallIsWaitedFor() { return this.stall; } }
/// ```
pub(crate) struct TheWordsAControlWrites {
    /// The whole line the wait is to say about a step the kernel holds.
    pub(crate) held_step: String,
    /// The whole line the wait is to say about a ceiling that stood aside.
    pub(crate) stall: String,
    /// The process the last line about a held step was built from,
    /// and nothing before any line was built.
    pub(crate) told_the_held: Mutex<Option<(i32, String)>>,
}

impl TheWordsAControlWrites {
    /// What:
    ///  Words of a control's own:
    ///  one line for a step the kernel holds,
    ///  one for a stall of the ceiling,
    ///  and room to record the process the first was built from.
    /// Why:
    ///   A control that counts the held line must not count the stall line by accident,
    ///  and the two are said at different moments of one wait,
    ///  so each is a text of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// TheWordsAControlWrites.of('a held line', 'a stall line');
    /// ```
    pub(crate) fn of(
        held_step: &str,
        stall: &str,
    ) -> Self {
        return Self {
            held_step: String::from(held_step),
            stall: String::from(stall),
            told_the_held: Mutex::new(None),
        };
    }

    /// What:
    ///  The process the last held-step line was built from,
    ///  which is what the wait's look found,
    ///  and nothing before such a line was built.
    /// Why:
    ///   A control reads this to show the wait named the process its look found and never the step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// words.theHeldProcessItWasTold(); // { number, name } | undefined
    /// ```
    pub(crate) fn the_held_process_it_was_told(&self) -> Option<(i32, String)> {
        return self
            .told_the_held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
    }
}

impl TheLinesAboutAStep for TheWordsAControlWrites {
    /// The line this control wrote for a stall of the step.
    fn the_stall_is_waited_for(
        &self,
        _stall: TheStallTheWordsName<'_>,
    ) -> String {
        return self.stall.clone();
    }

    /// The line this control wrote for a step the kernel holds,
    /// after recording the process it was told about.
    fn the_kernel_holds_the_step(
        &self,
        held: TheStepTheKernelHolds<'_>,
    ) -> String {
        // What: The process this line was built from is kept, and the line the control wrote is answered.
        // Why:  A control reads the process back to show the wait handed it the process its look found.
        {
            let mut kept = self
                .told_the_held
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            *kept = Some((held.held.number, held.held.name.clone()));
        }
        return self.held_step.clone();
    }
}

/// What:
///  `NoWordsAControlReads` is a value of the words that says nothing,
///  for a control that reads no line at all.
/// Why:
///   A ceiling is always told its words,
///  and a control of what the ceiling ends or waits for reads none of them,
///  so one zero-sized value stands there instead of a line nobody looks at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_WORDS: TheLinesAboutAStep = { theKernelHoldsTheStep: () => '', theStallIsWaitedFor: () => '' };
/// ```
pub(crate) struct NoWordsAControlReads;

impl TheLinesAboutAStep for NoWordsAControlReads {
    /// The line for a stall of the step,
    /// which this control never reads.
    fn the_stall_is_waited_for(
        &self,
        _stall: TheStallTheWordsName<'_>,
    ) -> String {
        return String::new();
    }

    /// The line for a step the kernel holds,
    /// which this control never reads.
    fn the_kernel_holds_the_step(
        &self,
        _held: TheStepTheKernelHolds<'_>,
    ) -> String {
        return String::new();
    }
}

/// What:
///  `NO_WORDS` is the one value of the words that says nothing.
/// Why:
///   The type holds nothing,
///  so one static serves every call and the reference it gives outlives the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_WORDS: TheLinesAboutAStep = new NoWordsAControlReads();
/// ```
pub(crate) static NO_WORDS: NoWordsAControlReads = NoWordsAControlReads;
