//! What:
//!     Shares one provider reading still under way between callers whose sign-in,
//!     project,
//!     wished zones and provider address match,
//!     and never keeps a finished reading.
//! Why:
//!     A provider can change at any moment and this cut keeps no record of changes,
//!     so a caller joins only a reading whose ask happens after it came.

/// Import the Google Cloud machine shapes a shared reading returns.
/// What:
///     `GcloudMachine` is one readable instance record,
///     and `GcloudMachineType` is one offered machine type record.
///     Their sibling is the raw JSON value before the record reader parses it.
/// Why:
///     Each caller copies these shared records into its own printed rows and sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudMachine, GcloudMachineType } from './gcloud-list-reading.ts';
/// ```
use crate::gcloud::gcloud_list_reading::{
    GcloudMachine,
    GcloudMachineType,
};

/// Import one caller's sign-in identity.
/// What:
///     `SignInIdentity` holds the gcloud configuration folder,
///     active configuration name and account a caller uses.
///     Its sibling is the raw account string alone.
/// Why:
///     Callers with different sign-ins never share one provider reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SignInIdentity } from './gcloud-shared-sign-ins.ts';
/// ```
use crate::gcloud::gcloud_shared_sign_ins::SignInIdentity;

/// Import the reader that uses the young kept machine types when they cover every pair.
/// What:
///     `kept_types_for_wanted` answers the wanted machine types from the kept file,
///     or nothing when a provider read is needed.
///     Its sibling is the machine types request over HTTPS.
/// Why:
///     The shared reading takes the same kept-file shortcut today's listing uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keptTypesForWanted } from './gcloud-kept-types-choice.ts';
/// ```
use crate::gcloud::gcloud_kept_types_choice::kept_types_for_wanted;

/// Import the read context type of one Google Cloud HTTPS read.
/// What:
///     `GcloudReadContext` holds the API root,
///     the HTTP agent,
///     the deadline and the shared token state.
///     Its sibling is today's read context with its token provider.
/// Why:
///     Every zone,
///     instance and machine-types request of the shared reading uses one context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GcloudReadContext } from './gcloud-https-token.ts';
/// ```
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the readers that ask Google Cloud for zones,
/// instances and machine types.
/// What:
///     `listing_context` builds the read context,
///     `read_zones` reads the zone list,
///     `read_instances` reads the instance records,
///     and `read_machine_types` reads the offered machine types.
///     Their sibling is the kept-file readers those requests fall back beside.
/// Why:
///     These calls are the provider work every matching caller shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listingContext, readInstances, readMachineTypes, readZones } from './gcloud-list-requests.ts';
/// ```
use crate::gcloud::gcloud_list_requests::{
    listing_context,
    read_instances,
    read_machine_types,
    read_zones,
};

/// Import the zone selector.
/// What:
///     `selected_zones` orders and expands the zone entries against the known zones.
///     Its sibling is the zone list request those zones come from.
/// Why:
///     The shared reading asks instances in the ordered zones it selects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectedZones } from './gcloud-zone-selection.ts';
/// ```
use crate::gcloud::gcloud_zone_selection::selected_zones;

/// Import the zone-name check.
/// What:
///     `is_zone_name` tells a zone entry from a region entry by its last character.
///     Its sibling is the region-name comparison.
/// Why:
///     A zone entry needs no zone list request while a region entry does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isZoneName } from './kept-zones-file.ts';
/// ```
use crate::gcloud::kept_zones_file::is_zone_name;

/// Import the caller's facts.
/// What:
///     `WhoAsked` holds one caller's words,
///     environment,
///     home folder and output width.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The shared reading runs gcloud's token command,
///     reads the kept file and writes its warning with the leader's facts.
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
/// // Built in: Map<SharedListingKey, ListingSlot>.
/// ```
use std::collections::HashMap;

/// Import the shared pointer,
/// wait signal,
/// lock and asking flag of one listing slot.
/// What:
///     `Arc` shares one slot across threads,
///     `Mutex` guards its state,
///     `Condvar` wakes waiting callers and `AtomicBool` records whether asking began.
///     Their sibling `Rc` is single-threaded and cannot cross connection threads.
/// Why:
///     Many callers in one server wait for one reading and all read its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object with one lock, one flag and waiters.
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    OnceLock,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Import the clock reading that orders a caller's arrival against a reading.
/// What:
///     `Instant` measures a monotonic moment unaffected by wall-clock steps.
///     Its sibling `SystemTime` reads the wall clock and can step.
/// Why:
///     A caller joins only a reading that began after it came or has not begun to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::Instant;

/// One caller's key naming what a shared provider reading answers.
/// What:
///     `SharedListingKey` holds the sign-in,
///     project,
///     wished zones and any provider address override.
///     Its sibling is the old byte key that held every word and environment entry.
/// Why:
///     Callers with the same key share one Google read while others never do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedListingKey = { signIn: SignInIdentity; project: string; wishedZones: string[]; providerAddresses?: string };
/// ```
#[derive(Clone, Eq, PartialEq, Hash)]
pub(crate) struct SharedListingKey {
    /// Sign-in whose token and credentials the reading uses.
    pub(crate) sign_in: SignInIdentity,
    /// Project the reading asks Google Cloud for.
    pub(crate) project: String,
    /// Zone entries the caller's environment names,
    /// in its own order.
    pub(crate) wished_zones: Vec<String>,
    /// Local provider address when the caller sets one,
    /// or nothing when unset or blank.
    pub(crate) provider_addresses: Option<String>,
}

/// What one shared provider reading hands to every caller that joined it.
/// What:
///     `HandOver` means the reading asks today's program to answer,
///     `Refused` carries the sentence of a failed read and
///     `Ready` holds the records and warnings each caller prints itself.
///     Its sibling is the printed answer one caller alone builds from these.
/// Why:
///     Waiters share what Google returned and never one caller's printed rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedListingRead = 'hand-over' | { refused: string } | { readings: SharedReadings };
/// ```
pub(crate) enum SharedListingRead {
    /// The reading cannot be answered here.
    HandOver,
    /// The reading failed and every caller prints this sentence.
    Refused(
        /// The failure sentence every caller prints as its refusal.
        String,
    ),
    /// The reading succeeded and each caller builds its own answer.
    Ready(
        /// The raw Google records each caller turns into its own rows.
        SharedReadings,
    ),
}

/// The Google Cloud records one shared reading returns.
/// What:
///     `SharedReadings` holds the readable machines,
///     the failure sentences of bad records,
///     the offered machine types and the machine-types warning sentences.
///     Its sibling is the printed rows and status of one caller.
/// Why:
///     Prefix choice,
///     warnings,
///     owners and printing are done for each caller from these raw readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedReadings = { machines: GcloudMachine[]; problems: string[]; types: GcloudMachineType[]; typesRetryMessage?: string; typesError?: string };
/// ```
pub(crate) struct SharedReadings {
    /// Readable owned machines in listing order.
    pub(crate) machines: Vec<GcloudMachine>,
    /// Failure sentence of every bad owned record.
    pub(crate) problems: Vec<String>,
    /// Machine types the rows take their size columns from.
    pub(crate) types: Vec<GcloudMachineType>,
    /// Retry sentence of the machine types read when it asked once more.
    pub(crate) types_retry_message: Option<String>,
    /// Failure sentence when the machine types could not be read.
    pub(crate) types_error: Option<String>,
}

/// What one shared listing is doing now.
/// What:
///     `Running` means its first caller is still reading the provider,
///     `Done` carries the reading every waiter gets,
///     and `Abandoned` means that caller panicked and a waiter must try again.
///     Its sibling is `ListingSlot`,
/// which guards one state.
/// Why:
///     Waiting callers get one reading or become the first caller when the first one died.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingState = { kind: 'running' } | { kind: 'done'; answer: SharedListingRead } | { kind: 'abandoned' };
/// ```
enum ListingState {
    /// The first caller is still reading the provider.
    Running,
    /// The shared reading every waiter copies.
    Done(
        /// The reading the leader produced,
        /// cloned for each waiter.
        Arc<SharedListingRead>,
    ),
    /// The first caller ended without a reading,
    /// so a waiter takes over.
    Abandoned,
}

/// One listing under way that callers with the same key wait on.
/// What:
///     `ListingSlot` holds the protected state,
///     the signal waiters sleep on,
///     the moment the reading began and whether asking has begun.
///     Its sibling `ListingState` is what its lock protects.
/// Why:
///     Many clients can join one provider reading and all receive its records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingSlot = { state: ListingState; waiters: Condvar; beganAt: number; asking: boolean };
/// ```
struct ListingSlot {
    /// The state every caller reads or waits on.
    state: Mutex<ListingState>,
    /// The signal that wakes waiting callers when the state ends.
    ready: Condvar,
    /// The moment this reading began.
    began_at: Instant,
    /// Whether the first Google request of this reading has begun.
    asking: AtomicBool,
}

/// The signal that a leader is about to send the first Google request.
/// What:
///     `SharedListingAsking` lends the leader the slot whose asking flag it sets.
///     Its sibling is the slot's wait state.
/// Why:
///     A later caller joins only a reading that has not begun to ask or began after it came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SharedListingAsking { constructor(private slot: ListingSlot) {} beginAsking() { this.slot.asking = true; } }
/// ```
struct SharedListingAsking {
    /// The slot whose asking flag this handle sets.
    slot: Arc<ListingSlot>,
}

/// Mark that the first Google request of this reading is about to begin.
/// What:
///     `begin_asking` sets the slot's asking flag.
///     Its sibling is the slot's arrival and asking check in `shared_listing`.
/// Why:
///     Callers arriving after the ask began start a new reading instead of joining a stale one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// asking.beginAsking();
/// ```
impl SharedListingAsking {
    /// Mark that the first Google request is about to begin.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.slot.asking = true;
    /// ```
    fn begin_asking(&self) {
        self.slot.asking.store(true, Ordering::SeqCst);
    }
}

/// The process-wide map of listings under way,
/// keyed by every input of one Google reading.
/// What:
///     `ListingMap` guards the map from each listing key to its shared slot.
///     Its sibling is `LISTINGS`,
/// which holds the one map of this process.
/// Why:
///     A server answers many clients in one process and shares only identical readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listings = new Map<SharedListingKey, ListingSlot>();
/// ```
type ListingMap = Mutex<HashMap<SharedListingKey, Arc<ListingSlot>>>;

/// The one map of listings under way in this process.
/// What:
///     `LISTINGS` holds the map built on first use.
///     Its sibling `listings` hands it out.
/// Why:
///     Every connection thread of the server finds the same listings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let listings: Map<SharedListingKey, ListingSlot> | undefined;
/// ```
static LISTINGS: OnceLock<ListingMap> = OnceLock::new();

/// Read the one map of listings under way.
/// What:
///     `listings` builds the empty map on first use and lends it.
///     Its sibling `shared_listing` uses it to join or start a reading.
/// Why:
///     A server's clients share a reading without a global initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listings = () => (listings ??= new Map());
/// ```
fn listings() -> &'static ListingMap {
    return LISTINGS.get_or_init(|| return Mutex::new(HashMap::new()));
}

/// Removes a listing from the map when its first caller panics,
/// and wakes the waiters so one of them takes over.
/// What:
///     `ListingGuard` holds the key and slot of the listing its caller runs,
///     and `finish` disarms its drop after the reading was published.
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
    key: SharedListingKey,
    /// The slot waiting callers hold.
    slot: Arc<ListingSlot>,
    /// Whether the reading was published and this guard must do nothing.
    finished: bool,
}

/// Disarm the guard when the reading published its result,
/// and otherwise let its drop mark the listing abandoned.
/// What:
///     This implementation owns the normal end of the leader's work.
///     Its sibling `Drop for ListingGuard` owns the panic and early-return path.
/// Why:
///     One guard tracks whether the leader still owes its waiters a reading.
impl ListingGuard {
    /// Disarm this guard after the reading published its result.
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
    ///     `drop` removes this slot's map entry when it still stands
    ///     and sets `Abandoned` when the leader did not finish.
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
            if let Some(current) = map.get(&self.key) {
                if Arc::ptr_eq(current, &self.slot) {
                    map.remove(&self.key);
                }
            }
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

/// Ask Google Cloud for the zones,
/// instances and machine types one shared reading holds.
/// What:
///     `read_google_listing` builds the read context,
///     marks when asking begins,
///     reads the zones when an entry needs the zone list,
///     selects the zones,
///     reads the instances and reads or keeps the machine types,
///     and answers the records and warning sentences of each read.
///     Its sibling is `shared_listing`,
/// which runs it once for every matching caller.
/// Why:
///     Each caller receives these raw records and builds its own answer from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGoogleListing(who, project, entries, asking): SharedListingRead { ... }
/// ```
fn read_google_listing(
    who: &WhoAsked,
    project: &str,
    entries: &[String],
    asking: &SharedListingAsking,
) -> SharedListingRead {
    let Some(base): Option<GcloudReadContext> = listing_context(who) else {
        return SharedListingRead::HandOver;
    };
    let mut needs_zone_list: bool = entries.is_empty();
    for entry in entries {
        if !is_zone_name(entry.as_str()) {
            needs_zone_list = true;
        }
    }
    // What: mark that the first Google request is about to begin.
    // Why:  a later caller joins only a reading that has not begun to ask yet.
    asking.begin_asking();
    let known_zones = if needs_zone_list {
        match read_zones(project, &base) {
            Ok(zones) => zones,
            Err(message) => return SharedListingRead::Refused(message),
        }
    } else {
        Vec::new()
    };
    let zones: Vec<String> = match selected_zones(entries, known_zones.as_slice()) {
        Ok(zones) => zones,
        Err(message) => return SharedListingRead::Refused(message),
    };
    let read = match read_instances(who, project, zones.as_slice(), &base) {
        Ok(read) => read,
        Err(message) => return SharedListingRead::Refused(message),
    };
    if !read.problems.is_empty() && read.machines.is_empty() {
        return SharedListingRead::Refused(read.problems[0].clone());
    }
    // What: the offered machine types used for the size columns.
    // Why:  no machine asks no type,
    // and an unreadable type list leaves sizes unstated.
    let mut types: Vec<GcloudMachineType> = Vec::new();
    // What: the retry warning message of the machine types read,
    // if it asked again.
    // Why:  every caller formats and suppresses its own warning line.
    let mut types_retry_message: Option<String> = Option::None;
    // What: the failure sentence of the machine types read,
    // if it failed.
    // Why:  every caller formats and suppresses its own warning line.
    let mut types_error: Option<String> = Option::None;
    if !read.machines.is_empty() {
        // What: the ordered zones the listed machines stand in, each once.
        // Why:  the type listing asks only those zones.
        let mut machine_zones: Vec<String> = Vec::new();
        // What: the machine type and zone pairs the rows need.
        // Why:  kept records cover the question only when every pair stands there.
        let mut wanted: Vec<(String, String)> = Vec::with_capacity(read.machines.len());
        for machine in read.machines.as_slice() {
            wanted.push((machine.machine_type.clone(), machine.zone.clone()));
            if !machine_zones.iter().any(|zone| {
                return zone == &machine.zone;
            }) {
                machine_zones.push(machine.zone.clone());
            }
        }
        let kept = kept_types_for_wanted(who, project, wanted.as_slice(), machine_zones.as_slice());
        match kept {
            Some(kept_types) => types = kept_types,
            None => {
                // What: the distinct machine type names, in the order first seen.
                // Why:  today's filter asks Google Cloud for only these names.
                let mut names: Vec<String> = Vec::new();
                for machine in read.machines.as_slice() {
                    if !names.iter().any(|name| {
                        return name == &machine.machine_type;
                    }) {
                        names.push(machine.machine_type.clone());
                    }
                }
                // What: a copy of who asked that keeps the retry warning visible to read.
                // Why:  the caller's own suppression is applied when each caller prints.
                let warning_who: WhoAsked = who
                    .with_environment_text("MONOCHROMATIC_WARN", "true")
                    .with_environment_text("MONOCHROMATIC_LOG_CONSOLE", "true");
                // What: the warning lines the machine types read wrote.
                // Why:  its retry sentence is handed to every caller to format itself.
                let mut types_warnings: Vec<String> = Vec::new();
                match read_machine_types(
                    &warning_who,
                    project,
                    machine_zones.as_slice(),
                    names.as_slice(),
                    &base,
                    &mut types_warnings,
                ) {
                    Ok(offered) => types = offered,
                    Err(error) => {
                        types_error = Some(format!(
                            "the sizes of the listed machines could not be read: {}",
                            error.message
                        ));
                    }
                }
                // What: the retry sentence warning_line_for put after its own prefix.
                // Why:  gcloud_list_requests.rs:360-365 wrote it with the `[mvm]` prefix.
                for line in types_warnings {
                    if let Some((_head, message)) = line.split_once("] [mvm] ") {
                        types_retry_message = Some(message.trim_end_matches('\n').to_owned());
                    }
                }
            }
        }
    }
    return SharedListingRead::Ready(SharedReadings {
        machines: read.machines,
        problems: read.problems,
        types,
        types_retry_message,
        types_error,
    });
}

/// Share one provider reading with every caller whose key matches,
/// and whose command makes sharing safe,
/// and never keep its result after it ends.
/// What:
///     `shared_listing` joins a reading that has not begun to ask or began after the caller came,
///     replaces a stale reading with a new one the caller leads,
///     runs the Google reading as its leader,
///     publishes the result to every waiter,
///     and removes the reading from the map before publishing so a later caller starts a new one.
///     Its sibling `read_google_listing` does the provider work once.
/// Why:
///     A provider can change at any moment and this cut keeps no record of changes,
///     so only a reading asking after the caller came is shared and a finished one is never kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedListing(key, cameAt, who, project, entries) { ... }
/// ```
pub(crate) fn shared_listing(
    key: SharedListingKey,
    came_at: Instant,
    who: &WhoAsked,
    project: &str,
    entries: &[String],
) -> Arc<SharedListingRead> {
    loop {
        // What: an existing reading whose ask or start makes joining safe.
        // Why:  a caller joins it instead of asking the provider a second time.
        let existing: Option<Arc<ListingSlot>> = {
            let map = listings()
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            match map.get(&key) {
                Some(slot) if !slot.asking.load(Ordering::SeqCst) || slot.began_at > came_at => {
                    Some(Arc::clone(slot))
                }
                _ => Option::None,
            }
        };
        if let Some(slot) = existing {
            let mut state = slot
                .state
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            loop {
                match &*state {
                    ListingState::Done(answer) => return Arc::clone(answer),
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
        // What: the new reading record this caller runs.
        // Why:  other callers joining while it runs wait on this record.
        let slot: Arc<ListingSlot> = Arc::new(ListingSlot {
            state: Mutex::new(ListingState::Running),
            ready: Condvar::new(),
            began_at: Instant::now(),
            asking: AtomicBool::new(false),
        });
        {
            let mut map = listings()
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            if let Some(other) = map.get(&key)
                && (!other.asking.load(Ordering::SeqCst) || other.began_at > came_at)
            {
                continue;
            }
            map.insert(key.clone(), Arc::clone(&slot));
        }
        let guard: ListingGuard = ListingGuard {
            key: key.clone(),
            slot: Arc::clone(&slot),
            finished: false,
        };
        // What: the handle the leader marks when its first Google request begins.
        // Why:  later callers check the asking flag it sets.
        let asking: SharedListingAsking = SharedListingAsking {
            slot: Arc::clone(&slot),
        };
        // What: the reading's result from the one caller that runs it.
        // Why:  it becomes the same result every waiting caller receives.
        let answer: Arc<SharedListingRead> =
            Arc::new(read_google_listing(who, project, entries, &asking));
        {
            let mut map = listings()
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            if let Some(current) = map.get(&key) {
                if Arc::ptr_eq(current, &slot) {
                    map.remove(&key);
                }
            }
        }
        {
            let mut state = slot
                .state
                .lock()
                .unwrap_or_else(|error| return error.into_inner());
            *state = ListingState::Done(Arc::clone(&answer));
            slot.ready.notify_all();
        }
        guard.finish();
        return answer;
    }
}
