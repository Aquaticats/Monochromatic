//! Windows tests for putting an untrusted takeover record aside.

use crate::win::takeover_record::{
    describe_untrusted_record_put_aside,
    put_untrusted_record_aside,
};
use std::path::PathBuf;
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
