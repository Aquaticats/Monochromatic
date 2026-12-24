//! What:
//!  The exact shell scripts the holder-scan and snapdir arms run inside the guest.
//! Why:
//!  The unit controls hold their unmount ordering,
//!  skip refusal and grep patterns without starting a guest,
//!  and other guest drivers reuse these builders.

/// Import the guest paths,
/// variables and expected lines the arms read.
///
/// What:
///     `CRATE_DIRECTORY` is where the crate is unpacked in the guest,
///     `SCAN_CHECKOUT` the checkout the holder-scan arms build in,
///     `SCAN_GUEST_VARIABLE` the variable that arm reads,
///     `STORE_POOL` the ZFS pool the guest makes,
///     `DELEGATION_POOL` and `DELEGATION_ACCOUNT` the delegation arm's pool and account,
///     `OPEN_ZFS_PATH`,
///     `OPEN_ZFS_SBIN` and `OPEN_ZFS_LIBRARY` its userspace paths,
///     and `expected_scan_markers` and `expected_scan_measurements` its expected lines;
///     their sibling literals in the scripts would drift from the fixture.
/// Why:
///     the scripts print and check the same paths and lines the fixture expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_DIRECTORY, STORE_POOL, expectedScanMarkers } from './check-guest-adoption-fixture.ts';
/// ```
use crate::check_guest_adoption_fixture::{
    CRATE_DIRECTORY,
    DELEGATION_ACCOUNT,
    DELEGATION_POOL,
    OPEN_ZFS_LIBRARY,
    OPEN_ZFS_PATH,
    OPEN_ZFS_SBIN,
    SCAN_CHECKOUT,
    SCAN_GUEST_VARIABLE,
    STORE_POOL,
    expected_scan_markers,
    expected_scan_measurements,
};
/// Import the resolved backend script words the scripts start `mvm` with.
///
/// What:
///     `GuestScriptBackendWords` holds the `mvm` argument words and root words of the chosen backend;
///     its sibling a fixed backend word would ignore the backend the run chose.
/// Why:
///     each script writes the backend's own words into its `mvm` calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestScriptBackendWords } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
/// Import the record of one host-side run.
///
/// What:
///     `GuestChosen` holds the guest a run drives and where its logs go;
///     its sibling loose strings would let the guest name and log folder drift apart.
/// Why:
///     each script builder takes the chosen run's guest name and log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the quoting helper for one single-quoted shell word.
///
/// What:
///     `shell_quote` quotes one text as one single-quoted shell word;
///     its sibling raw interpolation would let a space split the word.
/// Why:
///     each script embeds guest names and paths that a shell must read as one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// The script the holder-scan arm runs inside the guest.
pub fn holder_scan_script(
    chosen: &GuestChosen,
    log: &str,
    backend: &GuestScriptBackendWords,
) -> String {
    let hostname: String = backend.hostname_of(chosen.name.as_str());
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!(
            "for target in $(findmnt --list --noheadings --output TARGET | grep --fixed-strings {SCAN_CHECKOUT} || true); do umount --force \"$target\" 2>/dev/null || true; done"
        ),
        format!("umount --force {SCAN_CHECKOUT} 2>/dev/null || true"),
        format!("rm --recursive --force {SCAN_CHECKOUT}"),
        format!("mkdir --parents {SCAN_CHECKOUT}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!("export {SCAN_GUEST_VARIABLE}={hostname}"),
        format!("export CLI_GIT_ZFS_SCAN_POOL={STORE_POOL}"),
        format!("export CLI_GIT_ZFS_SCAN_SBIN={OPEN_ZFS_SBIN}"),
        format!("export CLI_GIT_ZFS_SCAN_CHECKOUT={SCAN_CHECKOUT}"),
        format!(
            "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --status-level all --filterset \"test(zfs_holder_scan_guest)\" > /root/{log} 2>&1; then status=0; else status=$?; fi"
        ),
        format!("tail --lines=80 /root/{log}"),
        String::from("test \"$status\" = 0"),
        format!(
            "if grep --quiet '^SKIP ' /root/{log}; then echo 'the holder-scan arm returned without running'; exit 1; fi"
        ),
    ];
    for marker in expected_scan_markers() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/{log}",
            shell_quote(marker.as_str())
        ));
    }
    for marker in expected_scan_measurements() {
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/{log}",
            shell_quote(marker.as_str())
        ));
    }
    lines.push(format!("cp /root/{log} /mnt/shared/{log}"));
    return lines.join("\n");
}

/// The script the snapdir arm runs inside the guest.
pub fn snapdir_script() -> String {
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH}"),
        format!("export LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY}"),
        format!("ACCOUNT={DELEGATION_ACCOUNT}"),
        format!("POOL={DELEGATION_POOL}"),
        String::from("IMAGE=/var/lib/snapdir-matrix.img"),
        String::from("CHECKOUT=/var/lib/snapdir-checkout"),
        String::from("DS=\"$POOL/ROOT/cos/home/monochromatic-git-checkout\""),
        format!(
            "as_account() {{ runuser -u \"$ACCOUNT\" -- env LD_LIBRARY_PATH={OPEN_ZFS_LIBRARY} {OPEN_ZFS_SBIN}/zfs \"$@\"; }}"
        ),
        String::from("as_account_ls() { runuser -u \"$ACCOUNT\" -- ls -a \"$1\"; }"),
        String::from(
            "snapshot_rows() { findmnt --list --noheadings --output SOURCE --type zfs | grep --count \"@\" || true; }",
        ),
        String::from(
            r#"leaf_rows() { findmnt --list --noheadings --output TARGET,SOURCE --type zfs | grep --fixed-strings "monochromatic-git-checkout" | tr "\n" ";"; }"#,
        ),
        String::from(
            r#"snapdir_rows_cleanup() { findmnt --list --noheadings --output TARGET,SOURCE --type zfs | grep --fixed-strings "@account-origin" | sed "s/ .*//" | xargs --no-run-if-empty umount || true; }"#,
        ),
        String::from("zpool destroy -f \"$POOL\" > /dev/null 2>&1 || true"),
        String::from("rm --force \"$IMAGE\""),
        String::from("truncate --size 512M \"$IMAGE\""),
        String::from("zpool create -f -O mountpoint=none \"$POOL\" \"$IMAGE\""),
        String::from("zfs create -o mountpoint=none \"$POOL/ROOT\""),
        String::from("zfs create -o mountpoint=none \"$POOL/ROOT/cos\""),
        String::from("zfs create -o mountpoint=none \"$POOL/ROOT/cos/home\""),
        String::from("zfs create -o mountpoint=\"$CHECKOUT\" \"$DS\""),
        String::from("mount --make-private \"$CHECKOUT\""),
        String::from("zfs snapshot \"$DS@account-origin\""),
        String::from("zfs allow -l -u \"$ACCOUNT\" snapshot \"$DS\""),
        String::from("zfs allow -d -u \"$ACCOUNT\" clone,destroy,mount \"$DS\""),
        String::from(
            "if zfs set snapdir=disabled \"$DS\" > /root/snapdir-disabled-set.log 2>&1; then echo \"SNAPDIR release has-disabled=true\"; else echo \"SNAPDIR release has-disabled=false\"; cat /root/snapdir-disabled-set.log; exit 1; fi",
        ),
        String::from("zfs inherit snapdir \"$DS\""),
        String::from("for value in visible hidden disabled; do"),
        String::from("  zfs unmount \"$DS\" > /dev/null 2>&1 || true"),
        String::from("  snapdir_rows_cleanup"),
        String::from("  zfs set \"snapdir=$value\" \"$DS\""),
        String::from("  zfs mount \"$DS\""),
        String::from("  mount --make-private \"$CHECKOUT\""),
        String::from("  read_value=$(zfs get -H -o value snapdir \"$DS\")"),
        String::from("  test \"$read_value\" = \"$value\""),
        String::from(
            r#"  if as_account_ls "$CHECKOUT" > /root/snapdir-list.log 2>&1 && grep --quiet "^\.zfs$" /root/snapdir-list.log; then listed=true; else listed=false; fi"#,
        ),
        String::from("  before=$(snapshot_rows)"),
        String::from(
            "  if as_account_ls \"$CHECKOUT/.zfs/snapshot/account-origin\" > /root/snapdir-enter.log 2>&1; then entered=true; else entered=false; fi",
        ),
        String::from("  after=$(snapshot_rows)"),
        String::from("  if test \"$after\" -gt \"$before\"; then grown=true; else grown=false; fi"),
        String::from(
            "  echo \"SNAPDIR $value listed=$listed entered=$entered mounts-grown=$grown enter-answer=$(head --lines=1 /root/snapdir-enter.log 2>/dev/null || true)\"",
        ),
        String::from(
            "  # Entering a snapshot directory is what makes the kernel mount it, so the two answers must agree in every state.",
        ),
        String::from(
            "  test \"$entered\" = \"$grown\" || { echo \"SNAPDIR $value entered=$entered grown=$grown disagree\"; exit 1; }",
        ),
        String::from("  snapdir_rows_cleanup"),
        String::from("done"),
        String::from(
            "if as_account set snapdir=visible \"$DS\" > /root/snapdir-account-set.log 2>&1; then echo \"SNAPDIR account-cannot-set-it-back=false\"; else echo \"SNAPDIR account-cannot-set-it-back=true\"; sed \"s/^/  /\" /root/snapdir-account-set.log; fi",
        ),
        String::from("zfs get -H -o property,value snapdir \"$DS\""),
        String::from(
            "if test -f /usr/sbin/zfs; then /usr/sbin/zfs --version || true; else echo \"SNAPDIR distro-userspace absent\"; fi",
        ),
        String::from("zpool destroy -f \"$POOL\""),
        String::from("rm --force \"$IMAGE\""),
        String::from("echo \"SNAPDIR done\""),
    ];
    return lines.join("\n");
}

/// Sidecar tests for the script builders.
#[cfg(test)]
#[path = "check_guest_adoption_scripts_tests.rs"]
mod tests;
