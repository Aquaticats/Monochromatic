//! What:
//!  Whether the request the embedded route would send fits the one line the service reads,
//! and the fallback a commit takes when it does not.
//! Why:
//!   The service refuses a line over `MAX_LINE_BYTES` as too long,
//! and "Commits should never fail":
//! a commit whose changed paths would not fit is built by Git instead,
//! which is the route it took before a changed path carried its bytes.
//! The measurement counts this command's program search list and transport flag as well,
//! because the line the service is sent carries them (`service_client::submit_traced`),
//! so a request near the ceiling is measured as it travels rather than as it was built.
//! A name that is not text carries its bytes beside the readable spelling,
//! so the most changes at the path length that ceiling was measured for no longer fit one line.
//! The decision is split from `service_commit.rs`,
//! which holds the loop that uses it and is at its line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! embedded = embeddedThatFits(embedded, ready, inputs, id, tree); // undefined when Git must build the commit
//! ```

use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_commit_input_notes_and_embedded_commit::Embedded;
use crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::service_commit_requests_and_landing_report::request_for_embedded;
use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_prepare_ready_shapes::{
    NativeInputs,
    Ready,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_the_commit_line::commit_request_fits;

/// What:
///  The commit the embedded route may ask the service to make:
/// the one `embedded` holds when its request fits the line the service reads,
/// and nothing when Git must build the commit instead.
/// Why:
///   A request over the line is refused as too long and the commit would fail,
/// so the loop gives up the embedded route and takes the one where Git builds the commit,
/// which sends no list of changes and so fits whatever the names are.
/// A commit whose preparation needs Git already names nothing here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const embeddedThatFits = (embedded, ready, inputs, id, tree) => {
///   const made = embedded; if (made === undefined || ready.needsNative) return undefined;
///   return fitsTheLine(ready, inputs, id, made, tree) ? made : undefined;
/// };
/// ```
pub(crate) fn embedded_that_fits(
    embedded: Option<Embedded>,
    ready: &Ready,
    native_inputs: &NativeInputs,
    id: &str,
    tree: &Option<String>,
) -> Option<Embedded> {
    let made: &Embedded = embedded.as_ref()?;
    if ready.needs_native {
        return None;
    }
    return fits_the_line(ready, native_inputs, id, made, tree)
        .then_some(embedded)
        .flatten();
}

/// Whether the request the embedded route would send is one the service accepts.
fn fits_the_line(
    ready: &Ready,
    native_inputs: &NativeInputs,
    id: &str,
    made: &Embedded,
    tree: &Option<String>,
) -> bool {
    return commit_request_fits(&request_for_embedded(ready, native_inputs, id, made, tree));
}
