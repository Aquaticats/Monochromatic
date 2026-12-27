//! The askers that read folders ahead of the walk:
//! what they share,
//! when to ask,
//! and how each answer is kept.

/// Import the parent module's names,
/// shared state and folder question types.
use super::*;

/// Looking into and changing what is shared.
impl Shared {
    /// Lock the states;
    /// the guard unlocks when it goes out of scope.
    pub(super) fn lock(&self) -> MutexGuard<'_, Questions> {
        // A poisoned lock still holds usable states.
        return self
            .questions
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
    }

    /// Whether the walk is over,
    /// its folder closed,
    /// or the player is quitting.
    pub(super) fn is_over(
        &self,
        questions: &Questions,
    ) -> bool {
        // `.load(Ordering::Acquire)` reads the flag.
        // What: including the quit sign makes every asker and waiting walk end without another folder.
        // Why: the next folder of a walk must not start a listing after the quit was asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return questions.over || how.abandoned || SweepGate.shared().isQuitting();
        // ```
        return questions.over;
    }

    /// Whether another question may be asked now.
    pub(super) fn may_ask(
        &self,
        questions: &Questions,
    ) -> bool {
        if questions.waiting.is_empty() {
            return false;
        }
        if questions.in_flight.values().any(|asked| asked.elapsed() > self.how.silent_after) {
            return false;
        }
        // The folder the walk waits for is asked at once, whatever else is in flight.
        if wanted_is_waiting(questions) {
            return true;
        }
        // While a click waits for its sound, or what plays is being read, nothing is read ahead:
        // the walk goes on one folder at a time, as it would without this file.
        // It does not stop, because a file that never sounds would then leave the list unfinished.
        if false && self.how.heard.is_raised() {
            return false;
        }
        // A song file stays open on the drive until the whole file is in memory:
        // more than two folders asked meanwhile would make its next read wait behind all of them.
        if false && questions.count.allowed() > 2 && crate::files_on_the_drive::a_file_is_open() {
            return false;
        }
        // A silent question holds up its own folder and no other.
        let mut counted: usize = 0;
        // `.values()` walks the map's values.
        for asked in questions.in_flight.values() {
            if asked.elapsed() <= self.how.silent_after {
                counted += 1;
            }
        }
        return counted < questions.count.allowed();
    }

    /// Start as many askers as there is work and room for.
    /// `self: &Arc<Shared>` says this is called on the shared pointer,
    /// so each thread can own a share.
    pub(super) fn start_askers(
        self: &Arc<Shared>,
        questions: &mut Questions,
    ) {
        let mut silent: usize = 0;
        // `.values()` walks the map's values.
        for asked in questions.in_flight.values() {
            if asked.elapsed() > self.how.silent_after {
                silent += 1;
            }
        }
        // One for each silent question, which its thread cannot leave, and as many as are allowed beside them.
        let wanted: usize =
            (questions.count.allowed() + silent + usize::from(wanted_is_waiting(questions)))
                .min(questions.in_flight.len() + questions.waiting.len())
                .min(MOST_FOLDERS_AT_ONCE);
        while questions.askers < wanted {
            // `Arc::clone` hands the new thread its own share.
            let shared: Arc<Shared> = Arc::clone(self);
            // `Builder::spawn` starts a thread and says when the system refuses one;
            // `move ||` gives the closure its share.
            let started = std::thread::Builder::new()
                .name("folder-asker".to_string())
                .spawn(move || return shared.ask_folders());
            if let Err(error) = started {
                tracing::warn!(%error, "no thread to read a folder ahead");
                return;
            }
            questions.askers += 1;
        }
    }

    /// The loop of one asker:
    /// take a waiting folder,
    /// ask,
    /// keep the answer.
    pub(super) fn ask_folders(&self) {
        // What:     `lock()` gives the guard: the one turn at the questions, until it is dropped.
        // Why:      The turn is kept from one question to the next while a folder waits.
        let mut questions = self.lock();
        loop {
            if self.is_over(&questions) {
                return;
            }
            if !self.may_ask(&questions) {
                // `wait_timeout` unlocks, sleeps until rung or the time passed, and locks again.
                // `.0` is the guard again, the first of the pair the wait returns.
                questions = self
                    .work
                    .wait_timeout(questions, LOOK_FOR_SILENCE)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
                continue;
            }
            // The drive of the walk is leaving: nothing of it is opened until it stays or is gone.
            let Some(open) = OpenOnTheDrive::unless_held_still(&self.opened) else {
                questions = self
                    .work
                    .wait_timeout(questions, LOOK_WHETHER_CLOSED)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
                continue;
            };
            let Some((folder, place)) = take_next(&mut questions) else {
                // Give the others a turn before looking again.
                drop(questions);
                questions = self.lock();
                continue;
            };
            questions.in_flight.insert(folder.clone(), Instant::now());
            // `drop` unlocks before the drive is asked.
            drop(questions);
            // Tells the walk if this thread dies in the question.
            let mut leaving = LeftUnanswered {
                shared: self,
                folder: Some(folder),
            };
            let Some(asked) = leaving.folder.as_deref() else {
                return;
            };
            let read: FolderRead = self.how.drive.ask(asked, &self.opened);
            // What: `drop` ends the count now: the listing is closed.
            drop(open);
            // What:     `match` used as a value: both arms give a guard.
            // Why:      The answer is kept and the next folder taken in one turn.
            //           Between two turns, others see this asker idle while folders wait,
            //           and `judge_rate` throws its window away: the count then stays small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answered !== undefined) this.keepAnswer(answered, place, read);
            // ```
            questions = match leaving.folder.take() {
                Some(answered) => self.keep_answer(answered, place, read),
                None => self.lock(),
            };
        }
    }

    /// Keep one answer,
    /// note its subfolders as waiting and judge the rate.
    /// The returned guard is the caller's turn,
    /// still held;
    /// `'_` says it lives no longer than `self`.
    pub(super) fn keep_answer(
        &self,
        folder: PathBuf,
        place: Vec<u32>,
        read: FolderRead,
    ) -> MutexGuard<'_, Questions> {
        let mut questions = self.lock();
        let allowed: usize = questions.count.allowed();
        let was_full: bool = questions.in_flight.len() >= allowed;
        questions.in_flight.remove(&folder);
        // `if let Some(..) = &read.folder` looks into an answer that could list the folder.
        if let Some(listing) = &read.folder {
            // `.iter().enumerate()` gives each subfolder with its number.
            for (number, subdir) in listing.subdirs.iter().enumerate() {
                if questions.folders.contains_key(subdir) {
                    continue;
                }
                let mut below: Vec<u32> = place.clone();
                // `u32::try_from` narrows the number; a folder cannot hold more.
                below.push(u32::try_from(number).unwrap_or(u32::MAX));
                questions
                    .folders
                    .insert(subdir.clone(), Folder::Waiting(below.clone()));
                questions.waiting.insert((below, subdir.clone()));
            }
        }
        questions.folders.insert(folder, Folder::Answered(read));
        self.judge_rate(&mut questions, was_full);
        self.work.notify_all();
        self.news.notify_all();
        // The last expression is what the function returns.
        return questions;
    }

    /// Begin a new rate.
    pub(super) fn new_window(
        &self,
        questions: &mut Questions,
    ) {
        questions.window_start = Instant::now();
        questions.answers = 0;
        questions.raised_before = self.how.heard.times_raised();
    }

    /// Count one answer and,
    /// when enough came with all askers busy,
    /// let the search take the rate.
    pub(super) fn judge_rate(
        &self,
        questions: &mut Questions,
        was_full: bool,
    ) {
        // A rate with idle askers says nothing about the drive.
        if !was_full {
            self.new_window(questions);
            return;
        }
        questions.answers += 1;
        let elapsed: Duration = questions.window_start.elapsed();
        let needed: usize = questions.count.allowed() * ANSWERS_FOR_A_RATE;
        if elapsed < WINDOW || questions.answers < needed {
            return;
        }
        let undisturbed: bool =
            !self.how.heard.is_raised() && self.how.heard.times_raised() == questions.raised_before;
        if undisturbed {
            // `as f64` turns the whole number into a floating one.
            let rate: f64 = questions.answers as f64 / elapsed.as_secs_f64();
            let next: usize = questions.count.next(rate);
            tracing::debug!(at_once = next, rate, "folders asked at once");
        }
        self.new_window(questions);
    }
}

/// Whether the walk waits for a folder that is not yet asked.
fn wanted_is_waiting(questions: &Questions) -> bool {
    // `match` looks at the wanted folder, if there is one; `Some(..)` is "a value".
    let Some(wanted) = &questions.wanted else {
        return false;
    };
    return matches!(questions.folders.get(wanted), Some(Folder::Waiting(_)));
}

/// The next folder to ask:
/// the one the walk waits for,
/// or else the first in walk order.
/// `Option` is "a value or nothing".
fn take_next(questions: &mut Questions) -> Option<(PathBuf, Vec<u32>)> {
    // `let mut` makes the entry changeable; it is filled when the wanted folder is waiting.
    let mut wanted_entry: Option<(Vec<u32>, PathBuf)> = None;
    if let Some(wanted) = &questions.wanted
        && let Some(Folder::Waiting(place)) = questions.folders.get(wanted)
    {
        // `.clone()` copies the place and the path, so the states can be changed.
        wanted_entry = Some((place.clone(), wanted.clone()));
    }
    // `match` picks the wanted folder's entry or the set's first one.
    let (place, folder): (Vec<u32>, PathBuf) = match wanted_entry {
        Some(entry) => questions.waiting.take(&entry)?,
        None => questions.waiting.pop_first()?,
    };
    questions.folders.insert(folder.clone(), Folder::Asked);
    return Some((folder, place));
}
