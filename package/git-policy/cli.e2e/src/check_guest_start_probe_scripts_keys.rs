//! What:
//! the scripts of the two M1 key controls.
//! Why:
//! one checks the encrypted source with its key loaded and unloaded,
//! and the other checks a read-only request beside a read-write superblock.

/// What:
///  `PROBE_DATASET` is the plain fixture dataset the read-write control mounts,
///  and `PROBE_ENCRYPTED` is the encrypted fixture dataset whose key the unloaded control loads and unloads.
///  Their sibling `PROBE_KEY_FILE` in the same module is that dataset's passphrase file.
/// Why:
///  the two M1 scripts below name these datasets in their mount commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROBE_DATASET, PROBE_ENCRYPTED } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::{
    PROBE_DATASET,
    PROBE_ENCRYPTED,
};
/// What:
///  `probe_script` wraps an arm's own shell lines in the shared header that exports `PATH`,
///  the handler words,
///  the record path and the two shell helper functions.
///  Its sibling `record_line_assertion` copies the M1 controls' shared assertion lines into owned strings.
/// Why:
///  both M1 scripts below need that header,
///  and the key control opens with the shared assertion lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probeScript, recordLineAssertion } from './check-guest-start-probe-scripts-base.ts';
/// ```
use crate::check_guest_start_probe_scripts_base::{
    probe_script,
    record_line_assertion,
};

/// The M1 unloaded-key control script.
pub fn m1_key_script() -> String {
    let mut lines: Vec<String> = record_line_assertion();
    lines.extend([
        String::from("cp $CONF /root/m1-key-config.jsonc"),
        format!("sed --in-place 's|{PROBE_DATASET}|{PROBE_ENCRYPTED}|' $CONF"),
        String::from("echo \"M1 source: $(grep --fixed-strings dataset $CONF)\""),
        String::from("$H start-probe > /root/m1-key-loaded.log 2>&1 || true"),
        String::from("cp $REC /root/m1-key-loaded-record.txt"),
        String::from("check 'verdict passed' /root/m1-key-loaded-record.txt 'key-loaded-passes'"),
        String::from("check 'step attach-exclusive-create passed' /root/m1-key-loaded-record.txt 'key-loaded-creates-a-fresh-superblock'"),
        String::from("check 'source-existed yes' /root/m1-key-loaded-record.txt 'key-loaded-finds-the-source'"),
        format!("zfs unload-key {PROBE_ENCRYPTED}"),
        format!("keystatus=$(zfs get -H -o value keystatus {PROBE_ENCRYPTED})"),
        String::from("echo \"M1 unloaded keystatus=$keystatus\""),
        String::from("test \"$keystatus\" = unavailable"),
        String::from("$H start-probe > /root/m1-key-unloaded.log 2>&1 || true"),
        String::from("cp $REC /root/m1-key-unloaded-record.txt"),
        String::from("check 'verdict failed' /root/m1-key-unloaded-record.txt 'key-unloaded-fails'"),
        String::from("check 'step attach-exclusive-create failed errno EACCES' /root/m1-key-unloaded-record.txt 'key-unloaded-exclusive-create-EACCES'"),
        String::from("check 'arm attach failed errno EACCES' /root/m1-key-unloaded-record.txt 'key-unloaded-attach-EACCES'"),
        String::from("cp /root/m1-key-config.jsonc $CONF"),
        format!("zfs load-key {PROBE_ENCRYPTED}"),
        format!("keystatus=$(zfs get -H -o value keystatus {PROBE_ENCRYPTED})"),
        String::from("echo \"M1 restored keystatus=$keystatus\""),
        String::from("test \"$keystatus\" = available"),
        String::from("$H start-probe > /root/m1-key-restored.log 2>&1 || true"),
        String::from("cp $REC /root/m1-key-restored-record.txt"),
        String::from("check 'verdict passed' /root/m1-key-restored-record.txt 'key-and-configuration-restored-passes'"),
        String::from("echo \"M1 key control done\""),
    ]);
    return probe_script(&lines);
}

/// The M1 read-only against read-write control script.
pub fn m1_read_write_script() -> String {
    let mut lines: Vec<String> = record_line_assertion();
    lines.extend([
        format!("DATASET='{PROBE_DATASET}'"),
        String::from("sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/m1-rw-table-before.txt"),
        String::from("mkdir --parents /root/m1-rw-mount /root/m1-ro-mount"),
        String::from("mount -t zfs \"$DATASET\" /root/m1-rw-mount"),
        String::from("if awk '$5 == \"/root/m1-rw-mount\" { print $6 }' /proc/self/mountinfo | grep --quiet \"^rw,\"; then echo \"M1 read-write-superblock-present\"; else echo \"M1 read-write-superblock-missing\"; grep m1-rw-mount /proc/self/mountinfo; exit 1; fi"),
        String::from("if mount -o ro -t zfs \"$DATASET\" /root/m1-ro-mount > /root/m1-ro-mount.log 2>&1; then status=0; else status=$?; fi"),
        String::from("cat /root/m1-ro-mount.log; echo"),
        String::from("echo \"M1 read-only-request-exit=$status\""),
        String::from("test \"$status\" -ne 0"),
        String::from("if grep --quiet --ignore-case busy /root/m1-ro-mount.log; then echo \"M1 read-only-against-read-write-answers-EBUSY\"; else echo \"M1 read-only-request-answered-something-else\"; exit 1; fi"),
        String::from("$H start-probe > /root/m1-rw-run.log 2>&1 || true"),
        String::from("cp $REC /root/m1-rw-record.txt"),
        String::from("check 'verdict passed' /root/m1-rw-record.txt 'snapshot-attach-passes-beside-a-read-write-superblock'"),
        String::from("check 'step attach-exclusive-create passed' /root/m1-rw-record.txt 'snapshot-creates-a-fresh-superblock-beside-it'"),
        String::from("check 'source-existed yes' /root/m1-rw-record.txt 'snapshot-finds-the-source-beside-it'"),
        String::from("umount /root/m1-rw-mount"),
        String::from("rmdir /root/m1-rw-mount /root/m1-ro-mount"),
        String::from("sort /proc/self/mountinfo | sed \"s/^[0-9]* //\" > /root/m1-rw-table-after.txt"),
        String::from("if cmp --silent /root/m1-rw-table-before.txt /root/m1-rw-table-after.txt; then echo \"M1 table-restored\"; else echo \"M1 table-not-restored\"; exit 1; fi"),
        String::from("if test \"$(leaks | tail --lines=1)\" = \"leaks=0\"; then echo \"M1 no-namespace-lists-the-source\"; else echo \"M1 a-namespace-still-lists-the-source\"; exit 1; fi"),
        String::from("echo \"M1 read-write control done\""),
    ]);
    return probe_script(&lines);
}
