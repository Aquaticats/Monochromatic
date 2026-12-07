//! What:
//!  The instants at which the named steps of one request were reached,
//!  each kept under the scope its caller knows,
//!  so a control reads the steps of its own fixture and of no other's.
//! Why:
//!   A control that fails in a run of many threads of one process cannot say which step was late
//!   by reading the service's log:
//!   a log line carries the writer's wall clock and no name a control can look up,
//!   and a measurement built out of a control's own sleeps cannot tell a slow connect from a slow greeting
//!   (`doc/troubleshooting/git-policy-cli-the-module-service-land-threaded-run-on-one-processor.md`).
//!   So each step of a request calls one of the functions here with a scope that belongs to one fixture and nothing else
//!   (the socket a client reaches, the directory a service keeps its records in, or the journal and the repository a
//!   request names),
//!   and a control reads the entries of its own scopes,
//!   with the monotonic clock the operating system hands this process,
//!   in the order they were reached.
//!   The scope is a path and the name is text,
//!   so a release build passes both to a function that computes nothing and allocates nothing.
//! Gotcha:
//!  This ledger belongs to the whole process, so the scope is what keeps two controls apart:
//!  every entry of one fixture carries a path only that fixture holds.
//!  A control that read the ledger without a scope would read other controls' steps, which is why
//!  `steps_of_the_scopes` takes the scopes it may read rather than offering the whole ledger.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! step(join(journal, 'busy'), 'service/board-made');
//! const steps = stepsOfTheScopes([serving.socket, join(journal, 'busy')]);
//! ```

/// The entries a control reads:
/// the kept instants,
/// the scope each was recorded under,
/// and the name of each step.
#[cfg(test)]
pub(crate) use self::kept::steps_of_the_scopes;

/// What:
///  The entries a test build keeps in one place of the process,
///  and the read a control makes of its own scopes.
/// Why:
///  A library build is what ships,
///  so the list itself must not be in it;
///  the module is compiled into a test build alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a module that exists only in test builds
/// export const stepsOfTheScopes = (scopes: string[]) => entries;
/// ```
#[cfg(test)]
#[path = "service_step_instants_kept_while_the_process_runs.rs"]
mod kept;

/// What:
///  `step(scope, name)` records that `name` was reached now, under `scope`.
/// Why:
///   One call at each step a request takes is what turns "the fixture was slow" into "this step took the time";
///   a call with a scope no control asks for costs a test build one entry and a release build nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// step(boardDirectory, 'service/welcome-sent')
/// ```
pub(crate) fn step(
    scope: &std::path::Path,
    name: &str,
) {
    // A test build keeps the instant beside its scope and its name.
    #[cfg(test)]
    kept::record(scope, name, "");
    // What: A release build does nothing with the two arguments, and says so once so neither is unused.
    // Why:  The ledger is a control's, and a shipped service must not hold a list of every step it takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // nothing: the shipped program records no steps
    // ```
    #[cfg(not(test))]
    {
        let _unrecorded: (&std::path::Path, &str) = (scope, name);
    }
}

/// What:
///  `step_of(scope, name, detail)` records that `name`, about `detail`, was reached now, under `scope`.
/// Why:
///   Two requests of one fixture reach the same steps,
///   and the detail is what tells the first request's admission from the second's in the list a control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stepOf(boardDirectory, 'service/admitted', 'first')
/// ```
pub(crate) fn step_of(
    scope: &std::path::Path,
    name: &str,
    detail: &str,
) {
    // A test build joins the detail to the name it keeps.
    #[cfg(test)]
    kept::record(scope, name, detail);
    // A release build records nothing, so none of the three is used beyond this line.
    #[cfg(not(test))]
    {
        let _unrecorded: (&std::path::Path, &str, &str) = (scope, name, detail);
    }
}

/// What:
///  The scope a step that belongs to no fixture is recorded under:
///  one connection ending and why,
///  which a client of any fixture may meet.
/// Why:
///   The end of a connection is read by the code that reads the line, which knows no socket path,
///   and a control that found a request closed under it has to read the reason;
///   the scope is not a path any fixture holds, so a control that reads its own scopes never sees another fixture's steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CONNECTION_THAT_ENDED = 'no-fixture/a-connection-that-ended';
/// ```
const A_CONNECTION_THAT_ENDED: &str = "no-fixture/a-connection-that-ended";

/// What:
///  `note_a_close(reason)` records why one connection of this process ended, under the scope no fixture holds.
/// Why:
///   The reader of a line has no socket path in hand,
///   and the reason is what tells a service that closed its end from a read a signal interrupted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noteAClose('error/Interrupted ...');
/// ```
pub(crate) fn note_a_close(reason: &str) {
    step(std::path::Path::new(A_CONNECTION_THAT_ENDED), reason);
}

/// What:
///  `mark(scope, name)` records a step of a client that reaches an address which may have no path,
///  and records nothing where the address has none.
/// Why:
///   A client's scope is its socket's path,
///   and an abstract name or an inherited socket has no path a control can look up,
///   so the client's own steps are recorded where there is one and skipped where there is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mark(scopeOf(address), 'client/greeted')
/// ```
pub(crate) fn mark(
    scope: Option<&std::path::Path>,
    name: &str,
) {
    if let Some(path) = scope {
        step(path, name);
    }
}

/// What:
///  `mark_of(scope, name, detail)` records a step of a client, about `detail`, under the socket it reaches,
///  and records nothing where the address has no path.
/// Why:
///   Two clients of one fixture reach the same socket,
///   so the request's identity is what tells the first client's steps from the second client's in the list a control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// markOf(scopeOf(address), 'client/request-written', 'first')
/// ```
pub(crate) fn mark_of(
    scope: Option<&std::path::Path>,
    name: &str,
    detail: &str,
) {
    // A path lends itself as the scope; an address without one records nothing.
    if let Some(path) = scope {
        step_of(path, name, detail);
    }
}

/// What:
///  `scope_of_address(address)` is the socket's path when the address is a path, and nothing otherwise.
/// Why:
///   A control of a fixture reaches a socket in a folder of its own,
///   so that path is the scope that separates its client's steps from every other fixture's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scopeOfAddress({ kind: 'path', path }) // the path
/// ```
pub(crate) fn scope_of_address(address: &crate::service_server::Bind) -> Option<&std::path::Path> {
    // What: The two arms that are not a path have no path to lend, and the path arm lends its own.
    // Why:  The scope is compared as text with the path a control computed from the folder it made, so it must be that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return address.kind === 'path' ? address.path : undefined;
    // ```
    return match address {
        crate::service_server::Bind::Path(path) => Some(path.as_path()),
        crate::service_server::Bind::Abstract(_) | crate::service_server::Bind::Inherited => None,
    };
}
