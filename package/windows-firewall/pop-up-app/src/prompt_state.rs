//! What:
//!     The decision logic of one pop-up:
//!     selected scope,
//!     selected time,
//!     the thirty-second countdown,
//!     open choice lists and the answer it produces.
//! Why:
//!     This pure logic runs under Linux tests without a window,
//!     while the Windows layer only paints it and turns hardware clicks into calls here.
//! 
//! In TS you'd write (pseudocode):
//! ```ts
//! class PromptState { ... }
//! ```

/// Import the answer types this state builds.
/// What:
///     `crate::answer` holds `Answer`,
/// `Decision`,
/// `DurationOption`,
/// `Scope` and `AnsweredBy`,
/// the plain values printed on standard output.
/// Why:
///     The state machine's whole job is to pick these values,
/// so it names them directly.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer, Decision, DurationOption, Scope, AnsweredBy } from './answer';
/// ```
use crate::answer::{
    Answer,
    AnsweredBy,
    Decision,
    DurationOption,
    Scope,
};

/// Import the question and connection types this state reads.
/// What:
///     `crate::question` holds `Question` and `Connection`,
/// the parsed JSON input.
/// Why:
///     Scope choices and the answer's port or address come from the question.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question, Connection } from './question';
/// ```
use crate::question::{
    Connection,
    Protocol,
    Question,
};

/// Import the click source classification.
/// What:
///     `crate::input_source::ClickSource` says whether Windows called a click HARDWARE or something else.
/// Why:
///     Only a hardware click may count as the person's answer.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource } from './input_source';
/// ```
use crate::input_source::ClickSource;

/// What:
///     `const COUNTDOWN_SECONDS: u32` is the length of the Block countdown fixed by the owner at thirty seconds.
/// Why:
///     The button starts as "Block (30)" and the countdown answers when it reaches zero,
///     so the starting number and the tick count share one constant.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTDOWN_SECONDS = 30;
/// ```
pub const COUNTDOWN_SECONDS: u32 = 30;

/// What:
///     `enum ScopeChoice` is the three possible "what the answer covers" choices.
/// Why:
///     The list shows them by label and the answer's `Scope` is derived from the
///     selected choice plus the question's port or address.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeChoice = 'program' | 'program-port' | 'program-address';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeChoice {
    /// What:
    ///     `ScopeChoice::Program` answers for the whole program and is the default.
    /// Why:
    ///     OpenSnitch starts at this program,
    ///     and the owner asked for that start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'program'
    /// ```
    Program,
    /// The program narrowed to the question's port.
    ProgramPort,
    /// The program narrowed to the question's outgoing address.
    ProgramAddress,
}

/// What:
///     `enum ListKind` names which of the two choice lists is open,
///     if any.
/// Why:
///     Opening either list stops the countdown for good,
///     and clicking the same choice again closes it.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListKind = 'scope' | 'time';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    /// What:
    ///     `ListKind::Scope` is the list of what the answer covers.
    /// Why:
    ///     The window positions this list above the scope choice button.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'scope'
    /// ```
    Scope,
    /// The list of how long the answer lasts.
    Time,
}

/// What:
///     `struct PromptState` holds the question,
///     current choices and the countdown counter of one open pop-up.
/// Why:
///     All transitions happen in methods here so Linux tests can prove the countdown,
///     closing and click rules without painting a window.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// type PromptState = { question: Question; scope: ScopeChoice; duration: DurationOption; secondsLeft: number; countdownStopped: boolean; openList: ListKind | null };
/// ```
pub struct PromptState {
    /// What:
    ///     `question: Question` is the parsed question this pop-up answers.
    /// Why:
    ///     Labels,
    ///     message text and the answer's port or address all read it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // question: Question
    /// ```
    question: Question,
    /// The selected coverage choice;
    /// starts at `ScopeChoice::Program`.
    scope: ScopeChoice,
    /// The selected lifetime;
    /// starts at `DurationOption::UntilRestart`.
    duration: DurationOption,
    /// How many ticks remain before the countdown answers Block.
    seconds_left: u32,
    /// Whether opening a choice has stopped the countdown permanently.
    countdown_stopped: bool,
    /// Which choice list is open,
    /// or `None` when both are closed.
    open_list: Option<ListKind>,
}

/// What:
///     `impl PromptState` contains the whole pop-up state machine.
/// Why:
///     Keeping every transition here lets tests assert answers directly.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// class PromptState { ... }
/// ```
impl PromptState {
    /// What:
    ///     `fn new(question: Question) -> PromptState` starts a question at the owner's defaults:
    ///     this program,
    ///     until the PC restarts,
    ///     thirty seconds.
    /// Why:
    ///     OpenSnitch's starting choices and the thirty-second countdown are the accepted design,
    ///     so the initial state lives in one constructor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function new(question: Question): PromptState
    /// ```
    pub fn new(question: Question) -> PromptState {
        // What: Return the state with all defaults filled in.
        // Why: The window only needs to paint the values this state exposes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { question, scope: 'program', duration: 'until-restart', secondsLeft: 30, countdownStopped: false, openList: null };
        // ```
        return PromptState {
            question,
            scope: ScopeChoice::Program,
            duration: DurationOption::UntilRestart,
            seconds_left: COUNTDOWN_SECONDS,
            countdown_stopped: false,
            open_list: None,
        };
    }

    /// What:
    ///     `fn question(&self) -> &Question` lends the question back to callers.
    /// Why:
    ///     The window layer needs the raw fields to build its display strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function question(): Question
    /// ```
    pub fn question(&self) -> &Question {
        // What: Borrow the stored question without copying its strings.
        // Why: The window only reads it for the lifetime of one call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.question;
        // ```
        return &self.question;
    }

    /// What:
    ///     `fn available_scopes(&self) -> &'static [ScopeChoice]` returns the three scope choices in list order.
    /// Why:
    ///     Every refused outgoing connection has a port and an address,
    ///     so all three narrow choices are always offered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function availableScopes(): ScopeChoice[]
    /// ```
    pub fn available_scopes(&self) -> &'static [ScopeChoice] {
        // What: Return the fixed three-choice list.
        // Why: Tests and the window use the same available list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ['program', 'program-port', 'program-address'];
        // ```
        return &OUTGOING;
    }

    /// What:
    ///     `fn scope_choice(&self) -> ScopeChoice` returns the selected coverage.
    /// Why:
    ///     The window highlights the matching list row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scopeChoice(): ScopeChoice
    /// ```
    pub fn scope_choice(&self) -> ScopeChoice {
        // What: Copy the small enum value out of the state.
        // Why: ScopeChoice is Copy, so no ownership moves out of the state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.scope;
        // ```
        return self.scope;
    }

    /// What:
    ///     `fn duration(&self) -> DurationOption` returns the selected lifetime.
    /// Why:
    ///     The time list highlights this entry and the answer carries it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function duration(): DurationOption
    /// ```
    pub fn duration(&self) -> DurationOption {
        // What: Copy the selected duration enum value out of the state.
        // Why: DurationOption is Copy and the window needs it for the label.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.duration;
        // ```
        return self.duration;
    }

    /// What:
    ///     `fn seconds_left(&self) -> u32` returns the number shown in the Block button's parentheses.
    /// Why:
    ///     Tests check the countdown's progress through this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function secondsLeft(): number
    /// ```
    pub fn seconds_left(&self) -> u32 {
        // What: Copy the remaining tick count.
        // Why: A plain number lets tests and the label formatter read it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.secondsLeft;
        // ```
        return self.seconds_left;
    }

    /// What:
    ///     `fn open_list(&self) -> Option<ListKind>` reports which choice list is currently open.
    /// Why:
    ///     The window layer shows,
    ///     hides or repositions the list window from this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function openList(): ListKind | undefined
    /// ```
    pub fn open_list(&self) -> Option<ListKind> {
        // What: Copy the optional list kind out of the state.
        // Why: The window needs the value after borrowing the state ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.openList;
        // ```
        return self.open_list;
    }

    /// What:
    ///     `fn scope_label(&self) -> String` returns the words shown on the
    ///     scope choice button for the selected scope,
    ///     naming the concrete port or address.
    /// Why:
    ///     The person cannot choose between two unnamed narrower rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scopeLabel(): string
    /// ```
    pub fn scope_label(&self) -> String {
        // What: Build the label from the selected scope and the question connection.
        // Why: The window shows the choice button from this text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return scopeChoiceLabel(this.scope, this.question.connection);
        // ```
        return scope_choice_label(self.scope, &self.question.connection);
    }

    /// What:
    ///     `fn duration_label(&self) -> &'static str` returns the words shown on the
    ///     time choice button for the selected lifetime.
    /// Why:
    ///     The button starts at "until the PC restarts" and changes after a pick.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function durationLabel(): string
    /// ```
    pub fn duration_label(&self) -> &'static str {
        // What: Ask the duration enum for its display label.
        // Why: Labels live with the enum so they cannot drift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.duration.label();
        // ```
        return self.duration.label();
    }

    /// What:
    ///     `fn block_label(&self) -> String` builds the words on the Block button,
    ///     including the countdown number only while the countdown runs.
    /// Why:
    ///     The owner requires "Block (30)" while counting and plain "Block" once a choice stopped it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function blockLabel(): string
    /// ```
    pub fn block_label(&self) -> String {
        // What: Check whether a choice stopped the countdown.
        // Why: A stopped countdown shows only "Block" rather than a frozen number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.countdownStopped) return 'Block';
        // ```
        if self.countdown_stopped {
            // What: Return the plain Block label.
            // Why: The timer is no longer running, so a number would mislead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'Block';
            // ```
            return "Block".to_string();
        }
        // What: Read the remaining seconds through the state accessor.
        // Why: Every tick updates the visible Block button through this string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remaining = this.secondsLeft();
        // ```
        let remaining = self.seconds_left();
        // What: Format the label with the remaining number.
        // Why: The shown text starts as "Block (30)" and counts down.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `Block (${remaining})`;
        // ```
        return format!("Block ({remaining})");
    }

    /// What:
    ///     `fn open_scope_list(&mut self)` toggles the scope list and stops the countdown for good.
    /// Why:
    ///     Opening either choice must give the person time to read without the countdown answering behind their back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function openScopeList(): void
    /// ```
    pub fn open_scope_list(&mut self) {
        // What: Stop the countdown permanently.
        // Why: Opening a choice is the owner's rule for cancelling the timer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.countdownStopped = true;
        // ```
        self.countdown_stopped = true;
        // What: Toggle or switch the open list to the scope list.
        // Why: Clicking the same choice again closes it and the other choice
        //      switches to its own list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.openList = this.openList === 'scope' ? null : 'scope';
        // ```
        self.open_list = toggle_list(self.open_list, ListKind::Scope);
    }

    /// What:
    ///     `fn open_time_list(&mut self)` toggles the time list and stops the countdown for good.
    /// Why:
    ///     The time choice is the second list and behaves like the first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function openTimeList(): void
    /// ```
    pub fn open_time_list(&mut self) {
        // What: Stop the countdown permanently.
        // Why: Even a list left open must not let the timer answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.countdownStopped = true;
        // ```
        self.countdown_stopped = true;
        // What: Toggle or switch the open list to the time list.
        // Why: The window uses the result to show the correct list contents.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.openList = this.openList === 'time' ? null : 'time';
        // ```
        self.open_list = toggle_list(self.open_list, ListKind::Time);
    }

    /// What:
    ///     `fn close_list(&mut self)` closes whichever choice list is open.
    /// Why:
    ///     Picking an entry or clicking outside the list leaves no list shown,
    ///     while the countdown stays stopped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function closeList(): void
    /// ```
    pub fn close_list(&mut self) {
        // What: Clear the open-list marker.
        // Why: The list window must hide after a pick or a toggle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.openList = null;
        // ```
        self.open_list = None;
    }

    /// What:
    ///     `fn pick_scope(&mut self, index: usize)` selects one of the available scope choices and closes the list.
    /// Why:
    ///     The list reports a row number;
    ///     the state maps it to a real choice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function pickScope(index: number): void
    /// ```
    pub fn pick_scope(
        &mut self,
        index: usize,
    ) {
        // What: Read the available scopes for this question.
        // Why: The picked index must be checked against what the list offers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const choices = this.availableScopes();
        // ```
        let choices = self.available_scopes();
        // What: Look up the picked row, if it exists.
        // Why: A stale or out-of-range index must not change the selection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const picked = choices[index];
        // ```
        let picked = choices.get(index);
        // What: Apply a valid pick.
        // Why: The chosen scope becomes the answer's coverage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (picked !== undefined) this.scope = picked;
        // ```
        if let Some(choice) = picked {
            // What: Store the copied choice value.
            // Why: The choice enum is Copy and small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.scope = choice;
            // ```
            self.scope = *choice;
        }
        // What: Close the list after the pick.
        // Why: Choosing an entry finishes the list interaction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.openList = null;
        // ```
        self.close_list();
    }

    /// What:
    ///     `fn pick_duration(&mut self, index: usize)` selects one of the eight lifetimes and closes the list.
    /// Why:
    ///     The time list reports a row number in display order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function pickDuration(index: number): void
    /// ```
    pub fn pick_duration(
        &mut self,
        index: usize,
    ) {
        // What: Look up the picked row in the fixed duration order.
        // Why: The displayed list and this lookup share DurationOption::ALL.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const picked = DurationOption.ALL[index];
        // ```
        let picked = DurationOption::ALL.get(index);
        // What: Apply a valid pick to the selected lifetime.
        // Why: An out-of-range index leaves the old selection alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (picked !== undefined) this.duration = picked;
        // ```
        if let Some(option) = picked {
            // What: Store the copied duration value.
            // Why: DurationOption is Copy and the answer needs it later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.duration = option;
            // ```
            self.duration = *option;
        }
        // What: Close the list after the pick.
        // Why: Choosing a lifetime finishes the list interaction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.openList = null;
        // ```
        self.close_list();
    }

    /// What:
    ///     `fn tick(&mut self) -> Option<Answer>` advances the countdown by one second and answers Block at zero.
    /// Why:
    ///     A one-second timer calls this;
    ///     the option says whether the window is finished.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function tick(): Answer | undefined
    /// ```
    pub fn tick(&mut self) -> Option<Answer> {
        // What: Do nothing when a choice list stopped the countdown.
        // Why: The owner requires the stop to last for good.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.countdownStopped) return undefined;
        // ```
        if self.countdown_stopped {
            // What: Return no answer for a stopped countdown.
            // Why: A tick after a choice was opened must not finish the question.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What: Do nothing when the countdown already reached zero.
        // Why: The zero tick already produced the countdown's answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.secondsLeft === 0) return undefined;
        // ```
        if self.seconds_left == 0 {
            // What: Return no second answer at zero.
            // Why: One question has exactly one answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What: Take one second off the remaining count.
        // Why: The Block button's number counts down once per timer tick.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.secondsLeft -= 1;
        // ```
        self.seconds_left -= 1;
        // What: Check whether this tick reached zero.
        // Why: Zero is the moment the countdown answers Block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.secondsLeft === 0) return this.answer('block', 'countdown');
        // ```
        if self.seconds_left == 0 {
            // What: Return the countdown's Block answer.
            // Why: The owner requires Block for the time shown when time runs out.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return this.answer('block', 'countdown');
            // ```
            return Some(self.answer(Decision::Block, AnsweredBy::Countdown));
        }
        // What: Return no answer while time remains.
        // Why: The window keeps waiting for a click or more ticks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    /// What:
    ///     `fn allow(&self, source: ClickSource) -> Answer` builds Allow's answer,
    ///     marking non-hardware clicks as needing permission.
    /// Why:
    ///     Only a hardware click may count as the person's answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function allow(source: ClickSource): Answer
    /// ```
    pub fn allow(
        &self,
        source: ClickSource,
    ) -> Answer {
        // What: Pick the author mark from where the click came from.
        // Why: A remote or injected click must ask Windows' permission window
        //      instead of becoming a person's answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const by = source === 'hardware' ? 'person' : 'needs_permission';
        // ```
        let by = author_for(source);
        // What: Build and return the Allow answer with current choices.
        // Why: Duration and scope come from the buttons the person sees.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.answer('allow', by);
        // ```
        return self.answer(Decision::Allow, by);
    }

    /// What:
    ///     `fn block(&self, source: ClickSource) -> Answer` builds Block's answer
    ///     with the same hardware rule as Allow.
    /// Why:
    ///     An injected Block click is no more the person's answer than Allow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function block(source: ClickSource): Answer
    /// ```
    pub fn block(
        &self,
        source: ClickSource,
    ) -> Answer {
        // What: Pick the author mark from the click source.
        // Why: Both buttons share the hardware-only person rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const by = source === 'hardware' ? 'person' : 'needs_permission';
        // ```
        let by = author_for(source);
        // What: Build and return the Block answer with current choices.
        // Why: The countdown's number is irrelevant to the chosen lifetime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.answer('block', by);
        // ```
        return self.answer(Decision::Block, by);
    }

    /// What:
    ///     `fn close(&self) -> Answer` turns closing the window into the countdown's end:
    ///     Block for the time and scope shown.
    /// Why:
    ///     The owner requires closing to count as the countdown's end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function close(): Answer
    /// ```
    pub fn close(&self) -> Answer {
        // What: Return a Block answer attributed to the countdown.
        // Why: Closing is not a person's button choice; it is the countdown ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.answer('block', 'countdown');
        // ```
        return self.answer(Decision::Block, AnsweredBy::Countdown);
    }

    /// What:
    ///     `fn answer(&self, decision: Decision, answered_by: AnsweredBy) -> Answer`
    ///     builds an answer from the current scope and duration.
    /// Why:
    ///     Every path that finishes the question needs the same scope mapping.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function answer(decision: Decision, answeredBy: AnsweredBy): Answer
    /// ```
    fn answer(
        &self,
        decision: Decision,
        answered_by: AnsweredBy,
    ) -> Answer {
        // What: Convert the selected scope choice into the answer's scope value.
        // Why: The answer carries the concrete port or address, not a menu index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scope = scopeValue(this.scope, this.question.connection);
        // ```
        let scope = scope_value(self.scope, &self.question.connection);
        // What: Assemble and return the answer value.
        // Why: The JSON writer serializes this exact record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { decision, duration: this.duration, scope, answered_by: answeredBy };
        // ```
        return Answer {
            decision,
            duration: self.duration,
            scope,
            answered_by,
        };
    }
}

/// What:
///     `const OUTGOING` lists the three scope choices a question allows,
///     in display order.
/// Why:
///     Every refused outgoing attempt has a port and a remote address,
///     so the scope list always offers all three choices.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// const outgoing = ['program', 'program-port', 'program-address'];
/// ```
const OUTGOING: [ScopeChoice; 3] = [
    ScopeChoice::Program,
    ScopeChoice::ProgramPort,
    ScopeChoice::ProgramAddress,
];

/// What:
///     `fn scope_choice_label(scope: ScopeChoice, connection: &Connection) -> String`
///     turns one scope choice into the words a list row or button shows,
///     naming the concrete port or address.
/// Why:
///     The list window and the button need the same words,
///     and the person needs to know which port or address a choice covers.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeChoiceLabel(scope: ScopeChoice, connection: Connection): string
/// ```
pub fn scope_choice_label(
    scope: ScopeChoice,
    connection: &Connection,
) -> String {
    // What: Choose the wording for the chosen scope.
    // Why: Each scope names the field it narrows to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (scope) { ... }
    // ```
    match scope {
        // What: The program scope covers the whole program.
        // Why: It needs no port or address words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'program': return 'this program';
        // ```
        ScopeChoice::Program => return "this program".to_string(),
        // What: The port scope names the port and, for UDP, the protocol.
        // Why: The person can tell the rule apart and UDP is worth saying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'program-port': return connection.protocol === 'udp' ? `this program, only UDP port ${connection.port}` : `this program, only port ${connection.port}`;
        // ```
        ScopeChoice::ProgramPort => {
            // What: Read the port number into the label.
            // Why: The port identifies the narrowed rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const port = connection.port;
            // ```
            let port = connection.port;
            // What: Add UDP where the protocol changes the rule.
            // Why: TCP needs no protocol words in the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (connection.protocol === 'udp') return `this program, only UDP port ${port}`;
            // ```
            if connection.protocol == Protocol::Udp {
                // What: Return the UDP port wording.
                // Why: The person sees which protocol the port rule uses.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return `this program, only UDP port ${port}`;
                // ```
                return format!("this program, only UDP port {port}");
            }
            // What: Return the plain TCP port wording.
            // Why: TCP is the common case and needs no extra words.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `this program, only port ${port}`;
            // ```
            return format!("this program, only port {port}");
        }
        // What: The address scope names the remote address.
        // Why: The person can tell which address the answer covers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'program-address': return `this program, only ${connection.address}`;
        // ```
        ScopeChoice::ProgramAddress => {
            // What: Return the address wording with the address text.
            // Why: The address identifies the narrowed rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `this program, only ${connection.address}`;
            // ```
            return format!("this program, only {}", connection.address);
        }
    }
}

/// What:
///     `fn toggle_list(current: Option<ListKind>, wanted: ListKind) -> Option<ListKind>`
///     opens the wanted list or closes it when it is already open.
/// Why:
///     Both choice buttons use the same open-and-close rule,
///     so it lives in one small function.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function toggleList(current: ListKind | undefined, wanted: ListKind): ListKind | undefined
/// ```
fn toggle_list(
    current: Option<ListKind>,
    wanted: ListKind,
) -> Option<ListKind> {
    // What: Match the currently open list against the one just clicked.
    // Why: Clicking the same choice closes its list; any other state opens it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return current === wanted ? undefined : wanted;
    // ```
    match current {
        // What: Clicking the already open choice closes it.
        // Why: The button toggles its own list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case wanted: return undefined;
        // ```
        Some(kind) if kind == wanted => return None,
        // What: Any other state opens the clicked list, replacing the other one.
        // Why: Only one choice list is shown at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return wanted;
        // ```
        _ => return Some(wanted),
    }
}

/// What:
///     `fn author_for(source: ClickSource) -> AnsweredBy` turns the click source into the answer's author mark.
/// Why:
///     The hardware-only person rule is the security core of the pop-up.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function authorFor(source: ClickSource): AnsweredBy
/// ```
fn author_for(source: ClickSource) -> AnsweredBy {
    // What: Check whether Windows called this click HARDWARE.
    // Why: Only that source is a real person's click on the local machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source === 'hardware') return 'person';
    // ```
    if source == ClickSource::Hardware {
        // What: Return the person author mark for a hardware click.
        // Why: The service may apply this answer without asking Windows again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'person';
        // ```
        return AnsweredBy::Person;
    }
    // What: Return the needs-permission mark for any other click.
    // Why: The service must route it through Windows' own permission window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'needs_permission';
    // ```
    return AnsweredBy::NeedsPermission;
}

/// What:
///     `fn scope_value(scope: ScopeChoice, connection: &Connection) -> Scope` turns
///     the menu choice plus the question into the answer's concrete scope.
/// Why:
///     The service needs the exact port,
///     protocol or address,
///     not the menu row.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeValue(scope: ScopeChoice, connection: Connection): Scope
/// ```
fn scope_value(
    scope: ScopeChoice,
    connection: &Connection,
) -> Scope {
    // What: Match the menu choice against the question connection.
    // Why: The port, protocol or address is copied from the connection the service sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (scope) { ... }
    // ```
    match scope {
        // What: The program choice covers the whole program.
        // Why: It is the default and needs no extra detail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'program': return { kind: 'program' };
        // ```
        ScopeChoice::Program => return Scope::Program,
        // What: The port choice copies the question's port and protocol into the scope.
        // Why: A port rule needs both values to be meaningful.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'program-port': return { kind: 'program-port', port: connection.port, protocol: connection.protocol };
        // ```
        ScopeChoice::ProgramPort => {
            // What: Build the port scope with the question's port and protocol.
            // Why: The service narrows the rule to that port and transport.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'program-port', port: connection.port, protocol: connection.protocol };
            // ```
            return Scope::ProgramPort {
                port: connection.port,
                protocol: connection.protocol,
            };
        }
        // What: The address choice copies the remote address.
        // Why: The answer's rule is limited to that address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'program-address': return { kind: 'program-address', address: connection.address };
        // ```
        ScopeChoice::ProgramAddress => {
            // What: Build the address scope with an owned copy of the address.
            // Why: The answer outlives the borrow of the question.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'program-address', address: connection.address };
            // ```
            return Scope::ProgramAddress {
                address: connection.address.clone(),
            };
        }
    }
}

/// What:
///     `mod tests;` pulls in the sidecar tests for the state machine.
/// Why:
///     The repository keeps unit tests in `*_tests.rs` records beside the code.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './prompt_state.test';
/// ```
#[cfg(test)]
#[path = "prompt_state_tests.rs"]
mod tests;
