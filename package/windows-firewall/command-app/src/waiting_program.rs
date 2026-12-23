//! What:
//!     Turning the service's waiting-program reply rows into the screen value `wfwc open` and `wfwc rules` use.
//! Why:
//!     The service runs as the system account and names processes an ordinary person cannot open,
//!     while a nameless listener stays a waiting program instead of nothing waiting.

/// What:
///     `crate::environment::ProgramDescription` is the product name and signer read from one program file.
/// Why:
///     A named waiting program carries the same facts as every other program match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramDescription } from './environment.ts';
/// ```
use crate::environment::ProgramDescription;
/// What:
///     `wfwc_rule_core::is_shared_service_host` recognizes `svchost.exe` by its file name.
/// Why:
///     The waiting program marks a shared host through the one classifier in rule core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isSharedServiceHost } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::is_shared_service_host;
/// What:
///     `wfwc_rule_core::screen::WaitingProgram` is the screen's waiting-program value.
/// Why:
///     Nothing waiting,
///     an unnamed listener and a named program must stay distinct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaitingProgram } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::screen::WaitingProgram;
/// What:
///     `wfwc_rule_core::{ ProgramMatch, ProgramSource, WindowsPath }` are the program match and path types.
/// Why:
///     A named listener becomes the same program match every program screen takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch, ProgramSource, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    ProgramMatch,
    ProgramSource,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::WaitingProgramView` is one reply row from the service's read channel.
/// Why:
///     The mapper reads only the port,
///     program and service values the channel carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaitingProgramView } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::WaitingProgramView;

/// What:
///     `waiting_program_from_views` chooses the first named listener row,
///     keeps the unnamed state when rows exist without a program path,
///     and says nothing waits only when the reply has no rows.
/// Why:
///     `wfwc open` must name the system account's program when the service can,
///     and never turn an unnamed listener into "nothing is waiting".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingProgramFromViews(
///   views: WaitingProgramView[],
///   describe: (path: WindowsPath) => ProgramDescription,
/// ): WaitingProgram
/// ```
pub fn waiting_program_from_views(
    views: &[WaitingProgramView],
    describe: &mut dyn FnMut(&WindowsPath) -> ProgramDescription,
) -> WaitingProgram {
    if views.is_empty() {
        // `WaitingProgram::Nothing` is the one state that lets the screen say nothing waits.
        return WaitingProgram::Nothing;
    }
    for view in views {
        // `let Some(path)` skips an unnamed row and keeps looking for a named one.
        let Some(view_path) = view.program.as_ref() else {
            continue;
        };
        // `disk_case_path` spells the waiting program path as Windows writes it on disk.
        let disk_text: String = crate::path_case::disk_case_path(view_path.as_str());
        let path: WindowsPath = WindowsPath::new(disk_text.as_str());
        let details: ProgramDescription = describe(&path);
        // `ProgramMatch { ... }` names the waiting program with its full path and services flag.
        let program: ProgramMatch = ProgramMatch {
            path: path.clone(),
            product_name: details.product_name,
            signer: details.signer,
            source: ProgramSource::Running,
            refused_count: 0,
            runs_many_services: is_shared_service_host(&path),
        };
        // `WaitingProgram::Named` carries the program and the Windows services Windows told.
        return WaitingProgram::Named {
            program,
            services: view.services.clone(),
        };
    }
    // `WaitingProgram::Unnamed` says a row waits on the port while Windows did not name its program.
    return WaitingProgram::Unnamed;
}

/// What:
///     `mod tests` declares the sidecar test module for the waiting-program mapping.
/// Why:
///     The mapping controls live in `waiting_program_tests.rs` beside this file,
///     so this file stays under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `waiting_program_tests.rs` beside `waiting_program.rs`.
/// ```
#[cfg(test)]
#[path = "waiting_program_tests.rs"]
mod tests;
