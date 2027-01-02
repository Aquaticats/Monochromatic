//! What:
//!  The accounting of one add's steps,
//!  and the JSON line that is written for it.
//! Why:
//!  The accounting is separate from the clock so that a control can drive it with chosen times:
//!  a step inside another is taken out of the outer one,
//!  so nested steps are disjoint,
//!  while two steps that overlap may add up to more than the whole,
//!  and what none covers is reported as `otherMs`.
//!  The line is written once when the add ends,
//!  in one `write`,
//!  and a word with a quote or a newline is escaped,
//!  so the lines of concurrent adds never interleave.
//!  This file is one part of the module whose name it carries,
//!  split because that module was over the line limit:
//!  `add_timing_steps.rs` holds the recording of one add and the steps it publishes,
//!  and `add_timing.rs` holds the clock,
//! the work of other threads and the file the line goes to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorder = new Recorder(commonDir); const id = recorder.enter('walkSource', at); recorder.leave(id, later);
//! const line = recorder.line(total, exitCode);
//! ```

/// Formats the add's start time as a UTC timestamp like JavaScript's.
use crate::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// Quotes a JSON string field so a quote or newline in a word is escaped.
use crate::text_time_and_records_written_like_javascript::compact_json_records::quote;
/// Formats the recorded quiet-gap pairs as one JSON object.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::longest_quiet_gaps::object_json;
/// Names this release in the written record.
use crate::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::RELEASE;
/// The paths the recorder holds and checks while accounting steps.
use std::path::{
    Path,
    PathBuf,
};
/// The unit of every step's recorded time.
use std::time::Duration;

/// The version of the record's fields;
/// it changes only when a field's meaning changes,
/// never when a field is added.
pub const ADD_TIMING_SCHEMA_VERSION: u32 = 1;

/// A step that has been entered and not yet left.
#[derive(Debug)]
struct OpenFrame {
    /// The step's identity,
    /// which its end carries back.
    id: u64,
    /// The step's name.
    name: String,
    /// When the step was entered,
    /// since the recorder began.
    entered: Duration,
}

/// A step that has been left,
/// kept until the record is written.
#[derive(Debug)]
struct ClosedFrame {
    /// The step's identity,
    /// which tells two equal stretches apart.
    id: u64,
    /// The step's name.
    name: String,
    /// When the step was entered,
    /// since the recorder began.
    entered: Duration,
    /// When the step was left,
    /// since the recorder began.
    left: Duration,
}

/// What one step name has spent so far.
#[derive(Debug)]
struct Spent {
    /// The step's name.
    name: String,
    /// The time of the step itself,
    /// the steps inside it taken out.
    own: Duration,
    /// How many times the step was entered.
    calls: usize,
}

/// What:
///  Add `own` to the time of the step named `name`,
/// as one more call,
/// or start the name's entry at the end of `list`.
/// Why:
///   Steps and worker-thread work both sum their time per name,
/// in the order the names first appeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const known = list.find((each) => each.name === name);
/// if (known) { known.own += own; known.calls += 1; } else { list.push({ name, own, calls: 1 }); }
/// ```
fn add_spent(
    list: &mut Vec<Spent>,
    name: &str,
    own: Duration,
) {
    for known in list.iter_mut() {
        if known.name == name {
            known.own += own;
            known.calls += 1;
            return;
        }
    }
    list.push(Spent {
        name: name.to_string(),
        own,
        calls: 1,
    });
}

/// What:
///  Whether `outer` contains `inner` in time.
/// Why:
///   A nested step is taken out of the outer one,
/// so a wholly contained stretch is inside it,
/// and two stretches that merely overlap stay each their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contains = (outer, inner) => outer.id !== inner.id && outer.entered <= inner.entered && inner.left <= outer.left && (outer.entered < inner.entered || outer.left > inner.left || outer.id < inner.id);
/// ```
fn contains(
    outer: &ClosedFrame,
    inner: &ClosedFrame,
) -> bool {
    if outer.id == inner.id || outer.entered > inner.entered || inner.left > outer.left {
        return false;
    }
    return outer.entered < inner.entered || outer.left > inner.left || outer.id < inner.id;
}

/// What:
///  The total time covered by `intervals`,
/// counting a stretch that two intervals share once.
/// Why:
///   Overlapping steps may cover the same moment,
/// so the union is what a contained step or `otherMs` subtracts,
/// and never the sum of overlapping stretches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const union = (intervals) => intervals.sort((a, b) => a.start - b.start).reduce(({ covered, end, last }, [start, stop]) => ...);
/// ```
fn union_duration(intervals: &[(Duration, Duration)]) -> Duration {
    let mut ordered: Vec<(Duration, Duration)> = intervals.to_vec();
    ordered.sort();
    let mut covered: Duration = Duration::ZERO;
    let mut current: Option<(Duration, Duration)> = None;
    for (start, left) in ordered {
        let end: Duration = left.max(start);
        current = match current {
            None => Some((start, end)),
            Some((began, reached)) if start <= reached => {
                // The interval overlaps or touches the open stretch, so the stretch reaches the farther end.
                let farther: Duration = end.max(reached);
                Some((began, farther))
            }
            Some((began, reached)) => {
                covered += reached.saturating_sub(began);
                Some((start, end))
            }
        };
    }
    if let Some((began, reached)) = current {
        covered += reached.saturating_sub(began);
    }
    return covered;
}

/// What:
///  A duration as milliseconds with three decimals,
/// the spelling of the record's `ms` fields.
/// Why:
///   Microsecond resolution matters for steps that take less than a millisecond.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (micros / 1000).toFixed(3)
/// ```
fn micros_to_ms(time: Duration) -> String {
    return format!("{:.3}", time.as_micros() as f64 / 1000.0);
}

/// What:
///  One step or work entry as its JSON member value `"name":{"ms":..,"calls":..}`.
/// Why:
///   The record lists steps and work in the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${quote(each.name)}:{"ms":${ms(each.own)},"calls":${each.calls}}`
/// ```
fn spent_json(each: &Spent) -> String {
    return format!(
        "{}:{{\"ms\":{},\"calls\":{}}}",
        quote(each.name.as_str()),
        micros_to_ms(each.own),
        each.calls
    );
}

/// What:
///  One note as its JSON member `"key":"value"`.
/// Why:
///   Notes are words,
/// so both halves are quoted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${quote(key)}:${quote(value)}`
/// ```
fn note_json((key, value): &(String, String)) -> String {
    return format!("{}:{}", quote(key.as_str()), quote(value.as_str()));
}

/// What:
///  The steps of one add,
/// filled as the add runs and written when it ends.
/// Why:
///   The accounting is separate from the clock so that the controls can drive it with chosen times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recorder = { commonDir: string; open: OpenFrame[]; closed: ClosedFrame[]; nextId: number; notes: [string, string][] };
/// ```
#[derive(Debug)]
pub struct Recorder {
    /// The common Git directory that holds the file.
    common_dir: PathBuf,
    /// The steps entered and not left,
    /// the innermost last.
    open: Vec<OpenFrame>,
    /// The steps left,
    /// in the order they left.
    closed: Vec<ClosedFrame>,
    /// The identity the next entered step gets.
    next_id: u64,
    /// Facts about the add that are words,
    /// not times (the route taken,
    /// why not the snapshot),
    /// in the order they were noted.
    notes: Vec<(String, String)>,
    /// Milliseconds since the Unix epoch at the start,
    /// for finding the add among other logs.
    start_millis: u128,
    /// Time spent on worker threads by name,
    /// summed over the threads;
    /// threads overlap,
    /// so it is not part of the sum rule.
    work: Vec<Spent>,
    /// The longest quiet gap of every Git step and tool the add ran,
    /// by name,
    /// taken from the ledger when the record is written.
    pub(crate) quiet: Vec<(String, Duration)>,
}

/// The recording methods that enter and leave steps and write the JSON line.
impl Recorder {
    /// A recorder for an add in the repository whose common Git directory is `common_dir`.
    pub fn new(common_dir: PathBuf) -> Self {
        // A clock before the Unix epoch gives zero, as `unwrap_or_default` did.
        let start_millis: u128 =
            match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
                Ok(elapsed) => elapsed.as_millis(),
                Err(_before_epoch) => 0,
            };
        return Self {
            common_dir,
            open: Vec::new(),
            closed: Vec::new(),
            next_id: 0,
            notes: Vec::new(),
            start_millis,
            work: Vec::new(),
            quiet: Vec::new(),
        };
    }

    /// Enter the step `name` at `at`,
    /// a time since the recorder began,
    /// and answer the identity its end carries back.
    pub fn enter(
        &mut self,
        name: &str,
        at: Duration,
    ) -> u64 {
        let id: u64 = self.next_id;
        self.next_id += 1;
        self.open.push(OpenFrame {
            id,
            name: name.to_string(),
            entered: at,
        });
        return id;
    }

    /// Leave the step whose identity is `id` at `at`;
    /// the step keeps its own duration,
    /// and records written later take out the stretches wholly inside it.
    pub fn leave(
        &mut self,
        id: u64,
        at: Duration,
    ) {
        let mut found: Option<usize> = None;
        for (index, frame) in self.open.iter().enumerate() {
            if frame.id == id {
                found = Some(index);
                break;
            }
        }
        let Some(position) = found else {
            return;
        };
        let frame: OpenFrame = self.open.remove(position);
        self.closed.push(ClosedFrame {
            id: frame.id,
            name: frame.name,
            entered: frame.entered,
            left: at.max(frame.entered),
        });
    }

    /// Remove a fact noted earlier,
    /// when the add's later work made it untrue.
    pub fn remove_note(
        &mut self,
        key: &str,
    ) {
        let mut kept: Vec<(String, String)> = Vec::with_capacity(self.notes.len());
        for known in self.notes.drain(..) {
            if known.0 != key {
                kept.push(known);
            }
        }
        self.notes = kept;
    }

    /// The value of a fact noted earlier.
    pub fn note_value(
        &self,
        key: &str,
    ) -> Option<String> {
        for known in &self.notes {
            if known.0 == key {
                return Some(known.1.clone());
            }
        }
        return None;
    }

    /// Note a fact about the add;
    /// a later note of the same key replaces the earlier one.
    pub fn note(
        &mut self,
        key: &str,
        value: &str,
    ) {
        // Replace the value of a key that is already noted; the loop stops at the first match, as `find` did.
        for known in &mut self.notes {
            if known.0 == key {
                known.1 = value.to_string();
                return;
            }
        }
        self.notes.push((key.to_string(), value.to_string()));
    }

    /// Add `own` to the work named `name`,
    /// as one call.
    pub fn add_work(
        &mut self,
        name: &str,
        own: Duration,
    ) {
        add_spent(&mut self.work, name, own);
    }

    /// The record as one line of JSON ending in a newline;
    /// `total` is the add's whole time.
    ///
    /// One `write` per line keeps the lines of concurrent adds from interleaving;
    /// a word with a quote or a newline is escaped by `quote`,
    /// so the line stays one line.
    pub fn line(
        &self,
        total: Duration,
        exit_code: i32,
    ) -> String {
        let mut spent: Vec<Spent> = Vec::new();
        for frame in &self.closed {
            let whole: Duration = frame.left.saturating_sub(frame.entered);
            let mut inside: Vec<(Duration, Duration)> = Vec::new();
            for other in &self.closed {
                if contains(frame, other) {
                    inside.push((other.entered, other.left));
                }
            }
            let own: Duration = whole.saturating_sub(union_duration(inside.as_slice()));
            add_spent(&mut spent, frame.name.as_str(), own);
        }
        let mut intervals: Vec<(Duration, Duration)> = Vec::with_capacity(self.closed.len());
        for frame in &self.closed {
            intervals.push((frame.entered, frame.left));
        }
        let covered: Duration = union_duration(intervals.as_slice());
        let steps: Vec<String> = spent.iter().map(spent_json).collect();
        let work: Vec<String> = self.work.iter().map(spent_json).collect();
        let notes: Vec<String> = self.notes.iter().map(note_json).collect();
        return format!(
            "{{\"schemaVersion\":{ADD_TIMING_SCHEMA_VERSION},\"time\":{},\"startMillis\":{},\"pid\":{},\"release\":{},\"exitCode\":{exit_code},\"totalMs\":{},\"steps\":{{{}}},\"otherMs\":{},\"work\":{{{}}},\"notes\":{{{}}},\"quiet\":{}}}\n",
            quote(now_iso().as_str()),
            self.start_millis,
            std::process::id(),
            quote(RELEASE),
            micros_to_ms(total),
            steps.join(","),
            micros_to_ms(total.saturating_sub(covered)),
            work.join(","),
            notes.join(","),
            object_json(self.quiet.as_slice()),
        );
    }

    /// The innermost step the recorder has entered and not left,
    /// or nothing between two steps.
    pub(crate) fn innermost(&self) -> Option<String> {
        let frame: &OpenFrame = self.open.last()?;
        return Some(frame.name.clone());
    }

    /// The directory that holds the record's file.
    pub fn common_dir(&self) -> &Path {
        return self.common_dir.as_path();
    }
}
