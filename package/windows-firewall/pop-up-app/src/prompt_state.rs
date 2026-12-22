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

/// Import the waiting-count text helper so the state owns every displayed string.
/// What:
///     `crate::display_text::waiting_text` turns the waiting number into "2 more" or an empty string.
/// Why:
///     The window layer only copies strings this state returns into Slint properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitingText } from './display_text';
/// ```
use crate::display_text::waiting_text;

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
    ///     `fn available_scopes(&self) -> &'static [ScopeChoice]` returns the scope choices the question allows,
    ///     in list order.
    /// Why:
    ///     A visitor has no remote address,
    ///     so the address choice is omitted for incoming questions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function availableScopes(): ScopeChoice[]
    /// ```
    pub fn available_scopes(&self) -> &'static [ScopeChoice] {
        // What: Ask the shared helper for the scopes of this connection.
        // Why: Tests and the window use the same available list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return scopesFor(this.question.connection);
        // ```
        return scopes_for(&self.question.connection);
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
    ///     `fn scope_label(&self) -> &'static str` returns the words shown on the
    ///     scope choice button for the selected scope.
    /// Why:
    ///     The owner fixed all three wordings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scopeLabel(): string
    /// ```
    pub fn scope_label(&self) -> &'static str {
        // What: Map the selected scope to its fixed label.
        // Why: The window shows the choice button from this text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return scopeLabelOf(this.scope);
        // ```
        return scope_label_of(self.scope);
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
    ///     including the countdown number.
    /// Why:
    ///     The owner requires the label to read "Block (30)" and count down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function blockLabel(): string
    /// ```
    pub fn block_label(&self) -> String {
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
    ///     `fn waiting_label(&self) -> String` returns the "2 more" note for the question's waiting count.
    /// Why:
    ///     The right side of the action row shows how many programs wait behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitingLabel(): string
    /// ```
    pub fn waiting_label(&self) -> String {
        // What: Delegate the count-to-words rule to the text helper.
        // Why: Zero hides the note while any count adds "more".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return waitingText(this.question.waiting);
        // ```
        return waiting_text(self.question.waiting);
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
///     `const OUTGOING` lists the three scope choices an outgoing connection allows,
///     in display order.
/// Why:
///     Outgoing questions carry both a port and a remote address,
///     so the scope list can offer all three choices.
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
///     `const INCOMING` lists the two scope choices an incoming connection allows,
///     in display order.
/// Why:
///     A visitor has no remote address the question can name,
///     so no address choice is offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const incoming = ['program', 'program-port'];
/// ```
const INCOMING: [ScopeChoice; 2] = [ScopeChoice::Program, ScopeChoice::ProgramPort];

/// What:
///     `fn scopes_for(connection: &Connection) -> &'static [ScopeChoice]` lists the
///     scope choices a connection allows in display order.
/// Why:
///     Both the state and tests need the same list,
///     including the visitor case without an address choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopesFor(connection: Connection): ScopeChoice[]
/// ```
fn scopes_for(connection: &Connection) -> &'static [ScopeChoice] {
    // What: Pick the list that fits the connection direction.
    // Why: The scope menu must not offer a choice the answer cannot express.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return connection.direction === 'outgoing' ? outgoing : incoming;
    // ```
    match connection {
        // What: An outgoing connection gets the three-choice list.
        // Why: Both narrower choices are available.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'outgoing': return outgoing;
        // ```
        Connection::Outgoing {
            ..
        } => return &OUTGOING,
        // What: An incoming connection gets the two-choice list.
        // Why: There is no address to narrow to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'incoming': return incoming;
        // ```
        Connection::Incoming {
            ..
        } => return &INCOMING,
    }
}

/// What:
///     `fn scope_choice_label(scope: ScopeChoice) -> &'static str` turns one scope
///     choice into the words a list row or button shows.
/// Why:
///     The list window builds its rows from the available choices,
///     so the label mapping must be reachable from the window layer too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeChoiceLabel(scope: ScopeChoice): string
/// ```
pub fn scope_choice_label(scope: ScopeChoice) -> &'static str {
    // What: Delegate to the private label mapping.
    // Why: One match owns all three fixed phrases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return scopeLabelOf(scope);
    // ```
    return scope_label_of(scope);
}

/// What:
///     `fn scope_label_of(scope: ScopeChoice) -> &'static str` turns a scope choice
///     into the exact words on its list row and button.
/// Why:
///     The owner fixed the three phrases,
///     and every screen must show them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeLabelOf(scope: ScopeChoice): string
/// ```
fn scope_label_of(scope: ScopeChoice) -> &'static str {
    // What: Map each scope choice to its owner-fixed words.
    // Why: The scope button and list rows share this one mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (scope) { ... }
    // ```
    let text = match scope {
        ScopeChoice::Program => "this program",
        ScopeChoice::ProgramPort => "this program to this port",
        ScopeChoice::ProgramAddress => "this program to this address",
    };
    // What: Return the matched static label.
    // Why: The caller copies it into the shown button or row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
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
///     The service needs the exact port or address,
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
    // What: Match the menu choice and the connection together.
    // Why: The port or address is copied from the connection the service sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (scope) { ... }
    // ```
    match (scope, connection) {
        // What: The program choice covers the whole program.
        // Why: It is the default and needs no extra detail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case ['program', _]: return { kind: 'program' };
        // ```
        (ScopeChoice::Program, _) => return Scope::Program,
        // What: The port choice copies the outgoing port into the scope.
        // Why: The answer's rule is limited to the port that was refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case ['program-port', { port }]: return { kind: 'program-port', port };
        // ```
        (
            ScopeChoice::ProgramPort,
            Connection::Outgoing {
                port,
                ..
            },
        ) => {
            // What: Build the port scope with the question's port.
            // Why: The service narrows the rule to that port.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'program-port', port };
            // ```
            return Scope::ProgramPort {
                port: *port,
            };
        }
        // What: The port choice on a visitor copies the local port.
        // Why: Incoming questions also name the port the visitor tried.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case ['program-port', { port }]: return { kind: 'program-port', port };
        // ```
        (
            ScopeChoice::ProgramPort,
            Connection::Incoming {
                port,
            },
        ) => {
            // What: Build the port scope with the local port.
            // Why: An allow or block for visitors covers that one port.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'program-port', port };
            // ```
            return Scope::ProgramPort {
                port: *port,
            };
        }
        // What: The address choice copies the outgoing remote address.
        // Why: The question offered this choice only because it carried an address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case ['program-address', { address }]: return { kind: 'program-address', address };
        // ```
        (
            ScopeChoice::ProgramAddress,
            Connection::Outgoing {
                address,
                ..
            },
        ) => {
            // What: Build the address scope with an owned copy of the address.
            // Why: The answer outlives the borrow of the question.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'program-address', address };
            // ```
            return Scope::ProgramAddress {
                address: address.clone(),
            };
        }
        // What: Abort on the impossible address choice for an incoming visitor.
        // Why: The scope menu never offers this pair, so reaching it is a bug.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('address scope is only offered for outgoing connections');
        // ```
        (
            ScopeChoice::ProgramAddress,
            Connection::Incoming {
                ..
            },
        ) => {
            // What: Panic with the invariant violation message.
            // Why: Silently producing a wrong scope would apply a wrong rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('address scope is only offered for outgoing connections');
            // ```
            unreachable!("address scope is only offered for outgoing connections");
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
