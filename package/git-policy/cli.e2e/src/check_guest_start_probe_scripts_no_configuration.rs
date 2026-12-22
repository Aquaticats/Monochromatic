//! What:
//! the no-configuration arm script.
//! Why:
//! it proves a missing configuration file passes and a renamed dataset
//! blocks with the setup commands named.

use crate::check_guest_start_probe_fixture::PROBE_DATASET;
use crate::check_guest_start_probe_scripts_base::probe_script;

/// The no-configuration arm script captured from `no-configuration-arm.ts`.
pub fn no_configuration_script() -> String {
    let lines: Vec<String> = vec![
        String::from("check() {"),
        String::from("  if ! grep --quiet --fixed-strings \"$1\" \"$2\"; then"),
        String::from("    echo \"MISSING $1 in $2\""),
        String::from("    cat \"$2\""),
        String::from("    exit 1"),
        String::from("  fi"),
        String::from("}"),
        String::from("cp $CONF /root/no-configuration-config.jsonc"),
        String::from("trap 'cp /root/no-configuration-config.jsonc $CONF' EXIT"),
        String::from("rm --force $CONF"),
        String::from("$H start-probe > /root/no-configuration-run.log 2>&1 || true"),
        String::from("cat /root/no-configuration-run.log"),
        String::from("cp $REC /root/no-configuration-record.txt"),
        String::from("cat /root/no-configuration-record.txt"),
        String::from("check 'verdict passed' /root/no-configuration-record.txt"),
        String::from("echo \"NO-CONFIGURATION passed-with-no-file\""),
        format!("check 'source {PROBE_DATASET}@ready' /root/no-configuration-record.txt"),
        String::from("echo \"NO-CONFIGURATION source-is-the-designs-name\""),
        format!("zfs rename {PROBE_DATASET} {PROBE_DATASET}-absent"),
        String::from("$H start-probe > /root/no-configuration-absent-run.log 2>&1 || true"),
        String::from("cat /root/no-configuration-absent-run.log"),
        String::from("cp $REC /root/no-configuration-absent-record.txt"),
        String::from("cat /root/no-configuration-absent-record.txt"),
        String::from("check 'verdict blocked' /root/no-configuration-absent-record.txt"),
        String::from("echo \"NO-CONFIGURATION absent-dataset-blocks\""),
        String::from("check 'step attach-exclusive-create not-exercised errno ENOENT reason missing-source' /root/no-configuration-absent-record.txt"),
        String::from("echo \"NO-CONFIGURATION absent-dataset-names-its-cause\""),
        String::from("if grep --quiet --fixed-strings \"zfs create\" /root/no-configuration-absent-run.log && grep --quiet --fixed-strings \"zfs snapshot\" /root/no-configuration-absent-run.log; then"),
        String::from("  echo \"NO-CONFIGURATION absent-dataset-names-the-setup-commands\""),
        String::from("else"),
        String::from("  echo \"MISSING the setup commands in the mode line\"; cat /root/no-configuration-absent-run.log; exit 1"),
        String::from("fi"),
        format!("zfs rename {PROBE_DATASET}-absent {PROBE_DATASET}"),
        String::from("echo \"NO-CONFIGURATION done\""),
    ];
    return probe_script(&lines);
}
