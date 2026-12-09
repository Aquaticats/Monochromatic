//! Controls of the service's drain of one filling record,
//! and of the environment the program builds for every repair it starts.

use super::*;
use crate::repair::package_repair_command_answers::ToolLimits;
use crate::repair::package_repair_request::REPAIR_TOOL_CEILING;
use crate::repair::package_repair_request::RepairEnvironment;
use crate::repair::package_repair_request::TOOL_QUIET_WINDOW;
use crate::service::wait_ceilings::{
    REPAIR_NOTICE_WRITE_CEILING,
    REPAIR_TOOL_NOTICE_AFTER,
    REPAIR_TOOL_START_CEILING,
};
use std::path::PathBuf;

/// What:
///  The program hands every repair the four values it owns,
///  each as the constant that owns it,
///  and the ceiling it hands is past the quiet window,
///  or that window would never end a tool.
/// Why:
///  The four values are read from the process's own values where a caller builds a request,
///  so a figure that drifted there would leave a tool that silence can never end,
///  or a notice that waits for a bound nobody reads:
///  this control names the one owner of each,
///  and the window under the ceiling it must stay below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = theEnvironmentOfThisProcess();
/// expect(environment).toMatchObject({ quietWindow: TOOL_QUIET_WINDOW, ceiling: REPAIR_TOOL_CEILING, noticeAfter: REPAIR_TOOL_NOTICE_AFTER, startCeiling: REPAIR_TOOL_START_CEILING, noticeWriteCeiling: REPAIR_NOTICE_WRITE_CEILING });
/// expect(environment.ceiling > environment.quietWindow).toBe(true);
/// ```
#[test]
fn the_environment_this_process_hands_a_repair_carries_the_four_values_the_program_owns() {
    let environment: RepairEnvironment = the_environment_of_this_process();
    assert_eq!(environment.quiet_window, TOOL_QUIET_WINDOW);
    assert_eq!(environment.ceiling, REPAIR_TOOL_CEILING);
    assert_eq!(environment.notice_after, REPAIR_TOOL_NOTICE_AFTER);
    assert_eq!(environment.start_ceiling, REPAIR_TOOL_START_CEILING);
    assert_eq!(
        environment.notice_write_ceiling,
        REPAIR_NOTICE_WRITE_CEILING
    );
    assert!(
        environment.ceiling > environment.quiet_window,
        "the ceiling {:?} is not past the quiet window {:?}, so silence would never end a tool",
        environment.ceiling,
        environment.quiet_window
    );
}

/// What:
///  Every field of a repair environment reaches the tool's bounds through `limits()`,
///  in the field that carries the same job,
///  so one value cannot stand in another's place.
/// Why:
///  A tool's run reads one `ToolLimits`,
///  and a mapping that put the quiet window where the ceiling belongs would end every tool at silence
///  while every value in the request still read correctly:
///  each field here holds a value no other holds,
///  so a swap is a failure by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = { quietWindow: 1s, connectedWindow: 6s, ceiling: 2s, noticeAfter: 3s, startCeiling: 4s, noticeWriteCeiling: 5s };
/// expect(environment.limits()).toEqual({ window: 1s, connectedWindow: 6s, ceiling: 2s, noticeAfter: 3s, start: 4s, noticeWriteCeiling: 5s });
/// ```
#[test]
fn every_field_of_a_repair_environment_reaches_its_own_bound() {
    // One value per bound, each different from every other, so a swapped pair cannot pass.
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: None,
        quiet_window: std::time::Duration::from_secs(11),
        connected_window: std::time::Duration::from_secs(66),
        ceiling: std::time::Duration::from_secs(22),
        notice_after: std::time::Duration::from_secs(33),
        start_ceiling: std::time::Duration::from_secs(44),
        notice_write_ceiling: std::time::Duration::from_secs(55),
        workers: 1,
        start_directory: Ok(PathBuf::from("/")),
    };
    let limits: ToolLimits = environment.limits();
    assert_eq!(limits.window, environment.quiet_window, "the quiet window");
    assert_eq!(
        limits.connected_window, environment.connected_window,
        "the window a silent open connection is stopped at"
    );
    assert_eq!(limits.ceiling, environment.ceiling, "the ceiling");
    assert_eq!(
        limits.notice_after, environment.notice_after,
        "the notice bound"
    );
    assert_eq!(limits.start, environment.start_ceiling, "the start bound");
    assert_eq!(
        limits.notice_write_ceiling, environment.notice_write_ceiling,
        "the notice's write bound"
    );
}
