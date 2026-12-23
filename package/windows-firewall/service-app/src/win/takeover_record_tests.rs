//! Windows tests for putting an untrusted takeover record aside.

/// What:
///     `describe_untrusted_record_put_aside` lists the names an untrusted record and folder
///     would be put aside as,
///     and `put_untrusted_record_aside` renames them that way.
/// Why:
///     The control first asks what would be put aside,
///     checks nothing moved,
///     then puts them aside and checks the `.untrusted` names exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeUntrustedRecordPutAside, putUntrustedRecordAside } from './takeover_record.ts';
/// ```
use crate::win::takeover_record::{
    describe_untrusted_record_put_aside,
    put_untrusted_record_aside,
};
/// What:
///     `PathBuf` is the standard library's owned file-system path;
///     its sibling `Path`
///     is a borrowed view.
/// Why:
///     The control builds the test root,
///     folder and record paths as owned `PathBuf` values
///     and lends them as `&Path` to the two helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::PathBuf;
/// What:
///     `SystemTime` is a clock instant and `UNIX_EPOCH` is the zero instant of that clock;
///     their sibling `Instant` is a monotonic clock for measuring elapsed time.
/// Why:
///     `SystemTime::now().duration_since(UNIX_EPOCH)` gives the nanosecond stamp
///     that makes this test's folder name unique.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Date.now()` and `process.pid`.
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

#[test]
fn untrusted_record_and_folder_are_put_aside() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root: PathBuf = PathBuf::from(format!(
        r"C:\wfwc-review-tests\record-aside-{}-{stamp}",
        std::process::id()
    ));
    let folder: PathBuf = root.join("wfwc");
    std::fs::create_dir_all(&folder).expect("create folder");
    let record: PathBuf = folder.join("takeover-state.json");
    std::fs::write(&record, b"{\"made_up\":true}").expect("write record");
    let planned: Vec<String> =
        describe_untrusted_record_put_aside(folder.as_path(), record.as_path());
    assert!(
        planned
            .iter()
            .any(|name| return name.contains("takeover-state.json.untrusted"))
    );
    assert!(record.exists());
    let names: Vec<String> =
        put_untrusted_record_aside(folder.as_path(), record.as_path()).expect("put aside");
    assert!(
        names
            .iter()
            .any(|name| return name.contains("takeover-state.json.untrusted"))
    );
    assert!(!record.exists());
    assert!(folder.join("takeover-state.json.untrusted").exists());
    let _ = std::fs::remove_dir_all(root);
}
