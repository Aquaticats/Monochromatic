//! The failures the worker keeps per server process,
//!  and how a failure is worded.

/// A failed request is described in the words the interface uses for it.
use crate::language::{
    reply::RequestFailure,
    status::sentence,
};

/// What:
///  The last failure of each request the worker makes on its own,
///  per server process.
///  `Option<RequestFailure>` is "a failure,
///  or nothing";
///  `Default` builds the value with no failures.
/// Why:
///  A server that is running but answers hover or inlay hint requests with errors,
///  or never answers,
///  looks like a server without those features unless the failure is kept.
///  A later answer clears it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Trouble = { hints?: RequestFailure; hover?: RequestFailure };
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::language) struct Trouble {
    /// The last inlay hint request that failed and was not asked again.
    pub(in crate::language) hints: Option<RequestFailure>,
    /// The last hover request that failed.
    pub(in crate::language) hover: Option<RequestFailure>,
}

/// What the entry forgets when a server has finished its work.
impl Trouble {
    /// What:
    ///  Forget the requests that only ran out of time.
    ///  `&mut self` lends the kept failures for modification.
    /// Why:
    ///  A server that indexes a large project answers nothing meanwhile.
    ///  When that work ends the old timeout says nothing about the server any more.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetTimeouts(): void
    /// ```
    pub(in crate::language) fn forget_timeouts(&mut self) {
        for kept in [&mut self.hints, &mut self.hover] {
            if *kept == Some(RequestFailure::Timeout) {
                *kept = None;
            }
        }
    }
}

/// What:
///  One line about a failed request.
///  `progress` is the title of the work the server reports as running,
///  or nothing.
/// Why:
///  A request that ran out of time while the server loads the project has not failed:
///  it waits,
///  and "failed" sent the reader looking for a fault.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestLine(server: string, request: string, failure: RequestFailure, progress?: string): string
/// ```
pub(super) fn request_line(
    server: &str,
    request: &str,
    failure: &RequestFailure,
    progress: Option<&str>,
) -> String {
    if *failure == RequestFailure::Timeout
        && let Some(work) = progress
    {
        return format!(
            "{server} is still working on the project ({work}) and has not answered the {request} request yet."
        );
    }
    return sentence(&format!(
        "The {request} request to {server} failed: {}",
        failure_text(failure)
    ));
}

/// What:
///  Describe a failed request in words that follow "answer" or "request".
///  `&RequestFailure` is a borrowed value.
/// Why:
///  The same failure is named the same way wherever it is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureText(failure: RequestFailure): string
/// ```
fn failure_text(failure: &RequestFailure) -> String {
    return match failure {
        RequestFailure::Rpc {
            code,
            message,
        } => {
            format!("the server answered with error {code}: {message}")
        }
        RequestFailure::Timeout => "the server did not answer in time".to_string(),
        RequestFailure::StreamClosed => "the server stopped while answering".to_string(),
        RequestFailure::Other(text) => text.clone(),
    };
}
