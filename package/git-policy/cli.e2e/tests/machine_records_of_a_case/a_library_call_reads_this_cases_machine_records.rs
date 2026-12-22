//! What:
//!  Lets a driver that a test calls as a library read the machine records of the test's own case.
//! Why:
//!  A driver asks a virtual provider's record where a machine really stands,
//!  and the shared steps read the folder of those records from the process they run in.
//!  A test that starts the program gives it that folder with its environment.
//!  A test that calls the driver has to set it for itself,
//!  or a machine on this host looks like a rented one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.env.MVM_PROVIDER_RECORDS_DIR = providerRecordsFolder(caseHome, override);
//! ```

use git_policy_cli_container_tests::guest_options_backend::{
    PROVIDER_RECORDS_DIR_ENV,
    provider_records_folder,
};
use std::path::Path;

/// What:
///  Name the folder of one case's machine records to this process.
/// Why:
///  Each case has records of its own,
///  so this runs before each call of a driver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aLibraryCallReadsThisCasesMachineRecords(join(caseDir, 'home'), environment.MVM_PROVIDER_RECORDS_DIR);
/// ```
pub fn a_library_call_reads_this_cases_machine_records(
    home: &Path,
    override_value: Option<&str>,
) {
    let folder = provider_records_folder(home, override_value);
    // SAFETY: nextest runs each test in a process of its own, and between two cases the test has no other thread that
    // reads or writes the environment.
    unsafe {
        std::env::set_var(PROVIDER_RECORDS_DIR_ENV, folder);
    }
}
