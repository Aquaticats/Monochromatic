//! The walk's side of reading folders ahead:
//! asking for one folder's listing and waiting for its answer.

/// Import the parent module's names,
/// the shared state and the answer type.
use super::*;

/// The source of one walk's listings.
pub(crate) struct FoldersReadAhead {
    /// What the askers share with the walk.
    pub(super) shared: Arc<Shared>,
}

/// The walk's side.
impl FoldersReadAhead {
    /// Begin the questions of one walk below `opened`.
    pub(crate) fn new(
        how: HowFoldersAreAsked,
        opened: &Path,
    ) -> FoldersReadAhead {
        let questions = Questions {
            waiting: BTreeSet::new(),
            folders: HashMap::new(),
            wanted: None,
            in_flight: HashMap::new(),
            count: ReaderCount::for_rates_that_jump(MOST_FOLDERS_AT_ONCE),
            window_start: Instant::now(),
            answers: 0,
            raised_before: 0,
            askers: 0,
            over: false,
        };
        // `.to_path_buf()` copies the lent path, `Arc::new` shares the whole.
        return FoldersReadAhead {
            shared: Arc::new(Shared {
                how,
                opened: opened.to_path_buf(),
                questions: Mutex::new(questions),
                work: Condvar::new(),
                news: Condvar::new(),
            }),
        };
    }

    /// What `folder` holds,
    /// once the drive has said,
    /// or `Waited::Closed` when the folder was closed meanwhile.
    ///
    /// `held_due_at` is when the songs the walk holds back are to be reported,
    /// `None` when it holds none.
    /// `Option<Instant>` is TS's `number | undefined` for a point in time.
    /// A walk that is still waiting then gets `Waited::SongsDue`,
    /// reports them and asks for the same folder again.
    /// No clock of its own is needed for that:
    /// the wait already ends every `LOOK_WHETHER_CLOSED`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get(folder: string, heldDueAt: number | undefined): Waited;
    /// ```
    pub(crate) fn get(
        &mut self,
        folder: &Path,
        held_due_at: Option<Instant>,
    ) -> Waited {
        let shared: &Arc<Shared> = &self.shared;
        let mut questions = shared.lock();
        let heard_of: bool = questions.folders.contains_key(folder);
        if !heard_of && !questions.folders.is_empty() && folder.components().count() > 1 {
            return Waited::Closed;
        }
        // A folder asked for out of turn, or a second time, is put in front.
        if !heard_of || matches!(questions.folders.get(folder), Some(Folder::Taken)) {
            questions
                .folders
                .insert(folder.to_path_buf(), Folder::Waiting(Vec::new()));
            questions.waiting.insert((Vec::new(), folder.to_path_buf()));
        }
        questions.wanted = Some(folder.to_path_buf());
        loop {
            if shared.is_over(&questions) {
                return Waited::Closed;
            }
            match questions
                .folders
                .insert(folder.to_path_buf(), Folder::Taken)
            {
                Some(Folder::Answered(read)) => {
                    // The walk taking an answer is where the askers may have been told of more folders.
                    shared.start_askers(&mut questions);
                    shared.work.notify_all();
                    return Waited::Answered(read);
                }
                Some(Folder::Left) => {
                    drop(questions);
                    return how::ask_once_it_may(shared, folder, held_due_at);
                }
                // Not answered yet: put the state back.
                Some(state) => {
                    questions.folders.insert(folder.to_path_buf(), state);
                }
                None => {}
            }
            shared.start_askers(&mut questions);
            // What:     `if let Some(at) = held_due_at && ...` runs the block when there is a time,
            //           named `at` here, and the test after `&&` holds for it.
            //           `drop(questions)` gives up the lock here and now, not at the end of the block.
            // Why:      The walk holds songs that have waited long enough,
            //           and reporting them must not keep the threads that ask from their answers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (heldDueAt !== undefined && Date.now() >= heldDueAt) return { kind: 'songsDue' };
            // ```
            if let Some(at) = held_due_at
                && Instant::now() >= at
            {
                shared.work.notify_one();
                drop(questions);
                return Waited::SongsDue;
            }
            // No thread at all to ask with: the walk asks itself, as before.
            if questions.askers == 0 {
                drop(questions);
                return how::ask_once_it_may(shared, folder, held_due_at);
            }
            shared.work.notify_one();
            // `.0` takes the guard out of what `wait_timeout` answers.
            questions = shared
                .news
                .wait_timeout(questions, LOOK_WHETHER_CLOSED)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

/// The walk is over when its source is dropped:
/// idle askers end at once,
/// and one waiting for a silent drive ends when the drive answers.
impl Drop for FoldersReadAhead {
    /// Say the walk is over.
    fn drop(&mut self) {
        self.shared.lock().over = true;
        self.shared.work.notify_all();
    }
}
