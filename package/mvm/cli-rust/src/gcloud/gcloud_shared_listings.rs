//! What:
//!     Shares one listing still under way between callers asking the same thing,
//!     and never keeps a finished answer.
//! Why:
//!     A provider can change at any moment and this cut keeps no record of changes,
//!     so only a listing still under way is shared and a finished one is asked anew.

/// Import the project,
/// account and auth-setting holder of a Google Cloud caller.
/// What:
///     `GcloudCoreConfiguration` holds the account,
///     auth setting and project read from gcloud's configuration.
///     Its sibling is a plain string read from the environment.
/// Why:
///     Two callers with different accounts or auth settings never share one listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudCoreConfiguration } from './gcloud-configuration.ts';
/// ```
use crate::gcloud::gcloud_configuration::GcloudCoreConfiguration;

/// Import the answer type a listing returns to its caller.
/// What:
///     `SizesAnswer` is either the printed answer or a request to hand the command over.
///     Its sibling is a raw exit code returned by a command line program.
/// Why:
///     Every caller of one shared listing copies the same answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SizesAnswer } from '../reading-words-and-printing/answer-of-a-command.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the type holding who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
///     home folder and output width.
///     Its sibling is this process's own environment for commands not moved yet.
/// Why:
///     The listing key copies every input of who asked that changes the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhoAsked } from '@monochromatic-dev/who-asked-for-a-command';
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the hash map that maps a listing key to its slot.
/// What:
///     `HashMap` looks up a value by key in expected constant time.
///     Its sibling `BTreeMap` keeps entries sorted instead of hashed.
/// Why:
///     Each caller finds its running listing quickly without ordering the keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map<Uint8Array, ListingSlot>.
/// ```
use std::collections::HashMap;

/// Import the one-time initializer of the listing map.
/// What:
///     `OnceLock` holds a value that the first caller fills and later callers read.
///     Its sibling `LazyLock` fills it on first dereference instead of an explicit call.
/// Why:
///     The map is built once and shared by every connection thread without a global initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let listings: Map<string, ListingSlot> | undefined;
/// ```
use std::sync::OnceLock;

/// Import the shared pointer,
/// wait signal and lock of one listing slot.
/// What:
///     `Arc` shares one slot across threads,
///     `Mutex` guards its state and `Condvar` wakes waiting callers.
///     Their sibling `Rc` is single-threaded and cannot cross connection threads.
/// Why:
///     Many callers in one server wait for one listing and all read its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object with one lock and waiters.
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};

/// What one shared listing is doing now.
/// What:
///     `Running` means its first caller is still reading the provider,
///     `Done` carries the answer every waiter gets,
///     and `Abandoned` means that caller panicked and a waiter must try again.
///     Its sibling is `ListingSlot`,
/// which guards one state.
/// Why:
///     Waiting callers get one answer or become the first caller when the first one died.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingState = { kind: 'running' } | { kind: 'done'; answer: SizesAnswer } | { kind: 'abandoned' };
/// ```
enum ListingState {
    /// The first caller is still reading the provider.
    Running,
    /// The shared answer every waiter copies.
    /// What:
    ///     `Done(SizesAnswer)` holds one finished listing answer that waiters clone.
    ///     Its sibling `Running` holds no answer yet.
    /// Why:
    ///     Every waiter gets the bytes and status the first caller produced.
    Done(
        /// The answer the leader produced,
        /// cloned for each waiter.
        /// What:
        ///     This `SizesAnswer` is an owned answer view,
        /// not a borrow.
        ///     Its sibling is the raw standard output text.
        /// Why:
        ///     Waiters outlive the leader's stack frame,
        /// so the answer is owned.
        SizesAnswer,
    ),
    /// The first caller ended without an answer,
    /// so a waiter takes over.
    Abandoned,
}

/// One listing under way that callers with the same key wait on.
/// What:
///     `ListingSlot` holds the protected state and the signal waiters sleep on.
///     Its sibling `ListingState` is what it protects.
/// Why:
///     Many clients can join one provider listing and all receive its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingSlot = { state: ListingState; waiters: Condvar };
/// ```
struct ListingSlot {
    /// The state every caller reads or waits on.
    state: Mutex<ListingState>,
    /// The signal that wakes waiting callers when the state ends.
    ready: Condvar,
}

/// The process-wide map of listings under way,
/// keyed by every input of one listing.
/// What:
///     `ListingMap` guards the map from each listing key to its shared slot.
///     Its sibling is `LISTINGS`,
/// which holds the one map of this process.
/// Why:
///     A server answers many clients in one process and shares only identical listings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listings = new Map<string, ListingSlot>();
/// ```
type ListingMap = Mutex<HashMap<Vec<u8>, Arc<ListingSlot>>>;

/// The one map of listings under way in this process.
/// What:
///     `LISTINGS` holds the map built on first use.
///     Its sibling `listings` hands it out.
/// Why:
///     Every connection thread of the server finds the same listings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let listings: Map<string, ListingSlot> | undefined;
/// ```
static LISTINGS: OnceLock<ListingMap> = OnceLock::new();

/// Read the one map of listings under way.
/// What:
///     `listings` builds the empty map on first use and lends it.
///     Its sibling `shared_listing` uses it to join or start a listing.
/// Why:
///     A server's clients share a listing without a global initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listings = () => (listings ??= new Map());
/// ```
fn listings() -> &'static ListingMap {
    return LISTINGS.get_or_init(|| return Mutex::new(HashMap::new()));
}

/// Add one length-prefixed field to a listing key.
/// What:
///     `push_listing_key_field` writes the field's length in eight big-endian bytes and then the bytes.
///     Its sibling `listing_key` calls it for every input.
/// Why:
///     Length prefixes keep two different input tuples from building the same key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pushField = (key: Buffer, bytes: Buffer) => { const length = Buffer.alloc(8); length.writeBigUInt64BE(BigInt(bytes.length)); return Buffer.concat([key, length, bytes]); };
/// ```
fn push_listing_key_field(
    key: &mut Vec<u8>,
    bytes: &[u8],
) {
    // What: the field's length in eight big-endian bytes.
    // Why:  a reader splitting the key can tell where this field ends.
    let length: u64 = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    key.extend_from_slice(&length.to_be_bytes());
    key.extend_from_slice(bytes);
}

/// Build the key every input of one listing answer contributes to.
/// What:
///     `listing_key` writes the caller's words,
///     sorted environment,
///     home,
///     working folder,
///     output columns,
///     project and gcloud configuration values into one byte key.
///     Its sibling `shared_listing` uses it to find the listing under way.
/// Why:
///     Clients share a listing only when every input that changes its answer is the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listingKey = (who, configuration, project) => JSON.stringify([who.words, sort(who.environment), who.home, who.workingFolder, who.columns, project, configuration]);
/// ```
pub(crate) fn listing_key(
    who: &WhoAsked,
    configuration: &GcloudCoreConfiguration,
    project: &str,
) -> Vec<u8> {
    // What: the key bytes built so far.
    // Why:  every input appends length-prefixed fields to it.
    let mut key: Vec<u8> = Vec::new();
    push_listing_key_field(&mut key, b"listing");
    push_listing_key_field(
        &mut key,
        &u64::try_from(who.words().len())
            .unwrap_or(u64::MAX)
            .to_be_bytes(),
    );
    for word in who.words() {
        push_listing_key_field(&mut key, word.as_encoded_bytes());
    }
    // What: every environment entry as borrowed name and value byte slices.
    // Why:  sorting them makes the key stable across map iteration order.
    let mut environment: Vec<(&[u8], &[u8])> = Vec::new();
    for (name, value) in who.environment_entries() {
        environment.push((name.as_encoded_bytes(), value.as_encoded_bytes()));
    }
    environment.sort();
    push_listing_key_field(
        &mut key,
        &u64::try_from(environment.len())
            .unwrap_or(u64::MAX)
            .to_be_bytes(),
    );
    for (name, value) in environment {
        push_listing_key_field(&mut key, name);
        push_listing_key_field(&mut key, value);
    }
    match who.home() {
        Some(folder) => {
            push_listing_key_field(&mut key, b"1");
            push_listing_key_field(&mut key, folder.as_os_str().as_encoded_bytes());
        }
        None => push_listing_key_field(&mut key, b"0"),
    }
    match who.working_folder() {
        Some(folder) => {
            push_listing_key_field(&mut key, b"1");
            push_listing_key_field(&mut key, folder.as_os_str().as_encoded_bytes());
        }
        None => push_listing_key_field(&mut key, b"0"),
    }
    match who.output_terminal_columns() {
        Some(columns) => {
            push_listing_key_field(&mut key, b"1");
            push_listing_key_field(
                &mut key,
                &u64::try_from(columns).unwrap_or(u64::MAX).to_be_bytes(),
            );
        }
        None => push_listing_key_field(&mut key, b"0"),
    }
    push_listing_key_field(&mut key, project.as_bytes());
    push_listing_key_field(&mut key, configuration.account.as_bytes());
    push_listing_key_field(&mut key, configuration.auth_setting.as_bytes());
    return key;
}

/// Removes a listing from the map when its first caller panics,
/// and wakes the waiters so one of them takes over.
/// What:
///     `ListingGuard` holds the key and slot of the listing its caller runs,
///     and `finish` disarms its drop after the answer was published.
///     Its sibling `shared_listing` builds one around each leader's work.
/// Why:
///     A panicking first caller must not leave waiting callers asleep forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ListingGuard { constructor(key, slot) {} finish() { this.finished = true; } }
/// ```
struct ListingGuard {
    /// The key this listing is filed under.
    key: Vec<u8>,
    /// The slot waiting callers hold.
    slot: Arc<ListingSlot>,
    /// Whether the answer was published and this guard must do nothing.
    finished: bool,
}

/// Disarm the guard when the listing published its answer,
/// and otherwise let its drop mark the listing abandoned.
/// What:
///     This implementation owns the normal end of the leader's work.
///     Its sibling `Drop for ListingGuard` owns the panic and early-return path.
/// Why:
///     One guard tracks whether the leader still owes its waiters an answer.
impl ListingGuard {
    /// Disarm this guard after the listing published its answer.
    /// What:
    ///     `finish` marks the guard finished before it drops.
    ///     Its sibling is this type's drop check.
    /// Why:
    ///     The normal end already removed the map entry and woke waiters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// guard.finished = true;
    /// ```
    fn finish(mut self) {
        self.finished = true;
    }
}

/// Remove an unfinished listing and mark it abandoned for its waiters.
/// What:
///     This implementation runs when the leader leaves without calling `finish`.
///     Its sibling `impl ListingGuard` holds `finish` for the normal end.
/// Why:
///     A waiter must wake and take over instead of waiting for ever.
impl Drop for ListingGuard {
    /// Remove an unfinished listing and mark it abandoned for its waiters.
    /// What:
    ///     `drop` removes the map entry and sets `Abandoned` when the leader did not finish.
    ///     Its sibling is `finish`.
    /// Why:
    ///     A waiter wakes and runs the listing itself instead of waiting forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (!finished) { listings.delete(key); slot.state = 'abandoned'; slot.notifyAll(); }
    /// ```
    fn drop(&mut self) {
        if self.finished {
            return;
        }
        {
            let mut map = listings()
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            map.remove(&self.key);
        }
        {
            let mut state = self
                .slot
                .state
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            *state = ListingState::Abandoned;
            self.slot.ready.notify_all();
        }
    }
}

/// Share one listing that is under way with every caller asking for the same key,
/// and never keep its answer after it ends.
/// What:
///     `shared_listing` joins a running listing with the same key or runs `compute` as its first caller,
///     publishes the answer to every waiter,
///     and removes the listing from the map before publishing so a later caller starts a new listing.
///     Its sibling `listing_key` names the callers that share.
/// Why:
///     A provider can change at any moment and this cut keeps no record of changes,
///     so only a listing still under way is shared and a finished one is never kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedListing(key, compute) { const existing = listings.get(key); if (existing) return await existing.promise; const slot = { promise: compute() }; listings.set(key, slot); try { return await slot.promise; } finally { listings.delete(key); } }
/// ```
pub(crate) fn shared_listing<F>(
    key: Vec<u8>,
    compute: F,
) -> SizesAnswer
where
    F: FnOnce() -> SizesAnswer,
{
    // What: the work still to run, taken once by the leader this call becomes.
    // Why:  a caller that joins another listing has no work of its own to run.
    let mut pending_work: Option<F> = Some(compute);
    loop {
        // What: an existing listing under way with this key, if one stands.
        // Why:  a caller joins it instead of asking the provider a second time.
        let existing: Option<Arc<ListingSlot>> = {
            let map = listings()
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            match map.get(&key) {
                Some(slot) => Some(Arc::clone(slot)),
                None => Option::None,
            }
        };
        if let Some(slot) = existing {
            let mut state = slot
                .state
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            loop {
                match &*state {
                    ListingState::Done(answer) => return answer.clone(),
                    ListingState::Abandoned => break,
                    ListingState::Running => {
                        state = slot
                            .ready
                            .wait(state)
                            .unwrap_or_else(|error| return error.into_inner());
                    }
                }
            }
            continue;
        }
        // What: the new listing record this caller runs.
        // Why:  other callers joining while it runs wait on this record.
        let slot: Arc<ListingSlot> = Arc::new(ListingSlot {
            state: Mutex::new(ListingState::Running),
            ready: Condvar::new(),
        });
        {
            let mut map = listings()
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            if map.contains_key(&key) {
                continue;
            }
            map.insert(key.clone(), Arc::clone(&slot));
        }
        let guard: ListingGuard = ListingGuard {
            key: key.clone(),
            slot: Arc::clone(&slot),
            finished: false,
        };
        // What: the listing's answer from the one caller that runs it.
        // Why:  it becomes the same answer every waiting caller receives.
        let answer: SizesAnswer = match pending_work.take() {
            Some(work) => work(),
            None => return SizesAnswer::HandOver,
        };
        {
            let mut map = listings()
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            map.remove(&key);
        }
        {
            let mut state = slot
                .state
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            *state = ListingState::Done(answer.clone());
            slot.ready.notify_all();
        }
        guard.finish();
        return answer;
    }
}
