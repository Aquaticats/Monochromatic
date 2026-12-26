//! What:
//!  The blobs of one pack deflated across the threads the machine reports,
//!  one bounded window at a time.
//! Why:
//!  A deflate shares nothing with another blob's,
//!  so the work splits by index and each thread writes only its own slots of the answer.
//!  The window keeps a commit of a great many large files from holding every object's bytes twice,
//!  and the window starts a new set of threads only after the last window's are joined.
//!  A part the system refuses a thread for is deflated on the thread that asked,
//!  so the refusal costs only the overlap and the pack holds the same bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const out = contents.map(() => undefined); for (const window of windows) await Promise.all(chunks.map(deflateInto(out))); return out.every(set) ? out : undefined;
//! ```

/// Import the number of threads one window deflates on.
use super::commit_objects_pack_workers::workers_for;
/// Import the scoped start that runs the deflate on the calling thread when the system refuses a thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::{
    Started,
    start_or_run_with,
};
/// Import the one place a thread scope is made callable,
/// and the body it carries.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::{
    ScopeBody,
    in_thread_scope,
};
/// Import the repository's object format,
/// which decides every blob name's length and hash.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;

/// What:
///  How many packed bytes one pass over the blobs may hold at once before the next window starts.
/// Why:
///  The deflated bytes of 10,000 files of the measured shape are 858 KiB,
///  and a window of 64 MiB keeps a commit of a few hundred megabytes of corrected text inside one pass
///  without holding the whole change twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_BYTES = 64 << 20;
/// ```
const WINDOW_BYTES: usize = 64 << 20;

/// What:
///  One blob's deflated entry bytes,
///  before the pack is assembled.
/// Why:
///  The header carries the size of the object and not of the deflated bytes,
///  so the size and the deflated body are kept apart until the pack places them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { name: Vec<u8>; size: u64; body: Vec<u8> };
/// ```
pub(super) struct Entry {
    /// The object's name.
    pub(super) name: Vec<u8>,
    /// The size of the object's own bytes,
    /// which the header names.
    pub(super) size: u64,
    /// The deflated body.
    pub(super) body: Vec<u8>,
}

/// What:
///  The blobs deflated,
///  one window at a time,
///  on `workers_for` threads,
///  each with the object name its bytes hash to.
/// Why:
///  A deflate shares nothing with another blob's,
///  so the work splits by index and each thread writes only its own slots of the answer.
///  The window keeps a commit of a great many large files from holding every object's bytes twice,
///  and it starts a new set of threads only after the last window's are joined.
///  A slot a thread did not fill is no answer at all,
///  which the caller reads as a pack it must not write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const out = contents.map(() => undefined); for (const window of windows) await Promise.all(chunks.map(deflateInto(out))); return out.every(set) ? out : undefined;
/// ```
pub(super) fn deflate_in_parallel(
    contents: &[Vec<u8>],
    format: ObjectFormat,
) -> Option<Vec<Entry>> {
    let mut names: Vec<Vec<u8>> = Vec::with_capacity(contents.len());
    for content in contents {
        names.push(
            crate::reading_what_git_saved_on_disk::finding_the_git_folders::blob_name::blob_name(
                content.as_slice(),
                format,
            ),
        );
    }
    let mut entries: Vec<Option<Entry>> = Vec::with_capacity(contents.len());
    for _content in contents {
        entries.push(None);
    }
    let mut first: usize = 0;
    while first < contents.len() {
        let mut last: usize = first;
        let mut held: usize = 0;
        while last < contents.len() && (last == first || held < WINDOW_BYTES) {
            held += contents[last].len();
            last += 1;
        }
        deflate_a_window(contents, names.as_slice(), &mut entries, first, last);
        first = last;
    }
    let mut out: Vec<Entry> = Vec::with_capacity(contents.len());
    for entry in entries {
        out.push(entry?);
    }
    return Some(out);
}

/// What:
///  One run of slots of a window,
///  deflated on a thread or on the thread that asked when the system refused one.
/// Why:
///  Each job owns its slice of slots and writes no other,
///  so the same function serves a worker thread and the fallback run in turn,
///  and the bytes it deflates are the same either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deflatePart([partContents, partNames, chunk]) { partContents.forEach((content, at) => { chunk[at] = makeEntry(content, partNames[at]); }); }
/// ```
fn deflate_part(
    (part_contents, part_names, chunk): (&[Vec<u8>], &[Vec<u8>], &mut [Option<Entry>])
) {
    for (at, content) in part_contents.iter().enumerate() {
        chunk[at] = Some(Entry {
            name: part_names[at].clone(),
            size: content.len() as u64,
            // What: the object's own bytes, with no `blob <size>` framing.
            // Why:  a loose object carries the framing, and a pack entry does not: its type and size stand
            //  in the entry header, and Git inflates the body straight into the object.
            //  A body that carries the framing inflates to bytes the entry's size denies, and
            //  `git index-pack` answers `pack has bad object ... inflate returned -5`.
            //  Level 1 is Git's own default for the objects a commit writes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // body: zlib.deflateSync(content, { level: 1 })
            // ```
            body: miniz_oxide::deflate::compress_to_vec_zlib(content.as_slice(), 1),
        });
    }
}

/// What:
///  One window of blobs,
///  deflated across the threads the machine reports.
/// Why:
///  `std::thread::scope` lets a thread borrow the caller's slices,
///  so no blob's bytes are copied to reach a worker and none outlive the call.
///  A job the system refuses a thread for runs on the thread that asked instead
///  (`start_or_run_with`);
///  a refused thread costs only the overlap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// threadScope((scope) => { for (const part of parts) started.push(startOrRunWith(scope, part, deflatePart)); });
/// ```
fn deflate_a_window(
    contents: &[Vec<u8>],
    names: &[Vec<u8>],
    entries: &mut [Option<Entry>],
    first: usize,
    last: usize,
) {
    let workers: usize = workers_for(last - first);
    let each: usize = (last - first).div_ceil(workers);
    let window_contents: &[Vec<u8>] = &contents[first..last];
    let window_names: &[Vec<u8>] = &names[first..last];
    let slots: &mut [Option<Entry>] = &mut entries[first..last];
    in_thread_scope(DeflateWindow {
        slots,
        contents: window_contents,
        names: window_names,
        each,
    });
}

/// What:
///  One window of slots and the blob bytes its chunks deflate.
/// Why:
///  `std::thread::scope` accepts only a callable,
///  so the scoped body carries its slices in a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface DeflateWindow { slots: Entry[]; contents: Vec<Vec<u8>>; names: Vec<Vec<u8>>; each: number }
/// ```
struct DeflateWindow<'env> {
    slots: &'env mut [Option<Entry>],
    contents: &'env [Vec<u8>],
    names: &'env [Vec<u8>],
    each: usize,
}

impl<'env> ScopeBody<'env> for DeflateWindow<'env> {
    type Output = ();

    fn run<'scope>(
        self,
        scope: &'scope std::thread::Scope<'scope, 'env>,
    ) -> Self::Output {
        let mut offset: usize = 0;
        // What: one job for each run of slots, taken from the slice itself.
        // Why:  `chunks_mut` hands out disjoint mutable slices, so no two jobs can reach one slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let started = []; for (const chunk of chunks(slots, each)) started.push(startOrRunWith(scope, [contents.slice(offset), names.slice(offset), chunk], deflatePart));
        // ```
        let mut started: Vec<Started<'scope, ()>> = Vec::new();
        for chunk in self.slots.chunks_mut(self.each) {
            let taken: usize = chunk.len();
            let part_contents: &[Vec<u8>] = &self.contents[offset..offset + taken];
            let part_names: &[Vec<u8>] = &self.names[offset..offset + taken];
            offset += taken;
            // What: the start of one run of slots, on a thread or on this one when the system refuses the thread.
            // Why:  the part is deflated the same way either way, and a refused thread is no end to the commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // started.push(startOrRunWith(scope, [partContents, partNames, chunk], deflatePart));
            // ```
            started.push(start_or_run_with(
                scope,
                (part_contents, part_names, chunk),
                deflate_part,
            ));
        }
        for work in started {
            // What: the value or panic a job gave, raised here as the scope would have raised it.
            // Why:  a job that ran inline is no scoped thread for `std::thread::scope` to join, so its panic is carried here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (work.join() instanceof Panic) throw payload;
            // ```
            if let Err(payload) = work.join() {
                std::panic::resume_unwind(payload);
            }
        }
    }
}
