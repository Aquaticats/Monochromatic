//! What:
//!  The read-ahead of the object reader:
//!  a window of request lines written at once,
//!  and one reply read for each of them before the next window.
//! Why:
//!  One object's read costs a turn to `git cat-file --batch`,
//!  and a run of request lines costs one turn whatever number of names it carries,
//!  so reading ahead removes most of the turns a pass over many objects takes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reader.readAhead(objects): send each window, then keep one reply per name.
//! ```

/// Import the read counter,
///  which a window adds one to per reply it reads in a build made for controls,
///  and which the reader's own file keeps beside the blob table it counts.
#[cfg(test)]
use super::one_long_lived_cat_file_process::note_a_blob_read;
/// Import the turn counter,
///  which a window adds one to in a build made for controls,
///  and which the reader's own file keeps beside the value it counts.
#[cfg(test)]
use super::one_long_lived_cat_file_process::note_a_turn;
/// Import the reader value whose fields a window advances,
///  and the window of names one turn carries,
///  which the reader's own file keeps so every caller keeps writing its name.
use super::one_long_lived_cat_file_process::{
    ObjectReader,
    READ_AHEAD_WINDOW,
};
/// Import the pure reply reader,
///  which reads one reply's header and content from an open pipe,
///  and the reply shape it answers.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_a_cat_file_batch_reply::{
    BatchReply,
    read_batch_reply_within,
};
/// Import the layer's failure type,
///  so a reply that failed is kept under its own object name.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError;
/// Import the validated object name every request line holds,
///  from the file that defines it rather than from the reader's own import.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::ObjectId;
/// Import the length one request line reaches,
///  which sizes the buffer a whole window is written from in one write.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::SHA256_HEX_LENGTH;
/// Import the trait that gives the reader's request pipe its `.write_all(..)` method,
///  which one write of a whole window's request lines needs.
use std::io::Write;

/// What:
///  `impl ObjectReader { ... }` attaches the read-ahead and the window of one turn
///  to the reader value that owns the pipes it writes.
/// Why:
///  The window reads the same reader's own pipes and ceiling,
///  so it cannot live away from the value's methods without handing each of them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ObjectReader.prototype.readAhead = function (objects) { ... };
/// ```
impl ObjectReader {
    /// What:
    ///  Read these objects ahead of the calls that ask for them,
    ///  a window of request lines at a time,
    ///  and remember each reply so the call that asks for it costs a lookup and no turn.
    /// Why:
    ///  One object's read costs a turn to `git cat-file --batch`:
    ///  one write,
    ///  one wake of Git and one read back,
    ///  which the probe on the machine of 2026-12-04 puts at 8 to 10 microseconds of the 44 to 49 one
    ///       object's read costs;
    ///  a run of request lines costs one turn whatever number of names it carries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAhead(objects) { for (const window of chunks(objects, READ_AHEAD_WINDOW)) this.readWindow(window); }
    /// ```
    pub(crate) fn read_ahead(
        &mut self,
        objects: &[&ObjectId],
    ) {
        for window in objects.chunks(READ_AHEAD_WINDOW) {
            // What: the names of this window that neither a reply nor a failure answers already,
            //       in the order they were asked for.
            // Why:  a second pass over the same objects costs no turn at all.
            let mut wanted: Vec<&ObjectId> = Vec::with_capacity(window.len());
            for object in window {
                if self.blobs.contains_key(*object) || self.failed.contains_key(*object) {
                    continue;
                }
                wanted.push(*object);
            }
            if wanted.is_empty() {
                continue;
            }
            // A build made for controls counts one turn per window: the work a read-ahead removes.
            #[cfg(test)]
            note_a_turn();
            self.watch.begin();
            self.read_window(wanted.as_slice());
            self.watch.end();
        }
    }

    /// What:
    ///  Write one window of request lines,
    ///  then read one reply for each of them.
    /// Why:
    ///  Every reply of the window is read whatever one of them says,
    ///  because a reply left in the pipe would answer the next window's request;
    ///  a failure is remembered under its own object and the call that asks for that object reads it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readWindow(names) { write(names.map(n => n + '\n').join('')); for (const name of names) { if (!pipes) return; const reply = readReply(name); if (reply.error) { failed.set(name, reply.error); if (!pipes) return; } else keepReply(name, reply); } }
    /// ```
    fn read_window(
        &mut self,
        wanted: &[&ObjectId],
    ) {
        // `.with_capacity(..)` reserves room for one complete name and its line feed per object, so the run is one
        //  buffer and one write.
        let mut requests: Vec<u8> = Vec::with_capacity(wanted.len() * (SHA256_HEX_LENGTH + 1));
        for object in wanted {
            requests.extend_from_slice(object.as_str().as_bytes());
            requests.push(b'\n');
        }
        let Some(pipes) = self.pipes.as_mut() else {
            // A reader closed by an earlier failure answers nothing, and the call that asks meets that same failure.
            return;
        };
        // One write carries the whole window: the pipe holds far more than a window of names.
        if pipes.input.write_all(requests.as_slice()).is_err() {
            // `None` is the "absent" variant: assigning it drops, and so closes, both pipes.
            self.pipes = None;
            return;
        }
        for object in wanted {
            let read: Result<BatchReply, CandidateError> = match self.pipes.as_mut() {
                Some(open) => read_batch_reply_within(
                    &mut open.output,
                    object.as_str().as_bytes(),
                    self.ceiling,
                ),
                None => {
                    // The stream ended with an earlier reply's failure, so nothing more can be read.
                    return;
                }
            };
            #[cfg(test)]
            note_a_blob_read();
            let reply: BatchReply = match read {
                Ok(answered) => answered,
                Err(error) => {
                    // The rest of this stream can no longer be trusted, so both pipes go and the failure is kept.
                    self.pipes = None;
                    self.failed.insert((*object).clone(), error);
                    return;
                }
            };
            if let Err(error) = self.keep_reply(object, reply) {
                self.failed.insert((*object).clone(), error);
            }
        }
    }
}
