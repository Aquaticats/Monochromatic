//! What:
//!  Controls for the two propagation guest script builders.
//! Why:
//!  The detached step quotes them into the captured `.step.sh` files,
//!  so their fixed lines and chosen guest name must stay exact.

use super::*;

#[test]
fn build_script_names_the_crate_folder_cache_swap_and_build_log() {
    let script: String = build_script();
    assert!(script.starts_with("set -eu\n"));
    assert!(script.contains(&format!(
        "if test -d {CRATE_DIRECTORY}/package/git-policy/cli/target; then rm --recursive --force /root/target-kept; mv {CRATE_DIRECTORY}/package/git-policy/cli/target /root/target-kept; fi"
    )));
    assert!(script.contains(&format!(
        "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
    )));
    assert!(script.contains(&format!(
        "{} cargo test --release --lib --no-run --locked --features test-only-switches > /root/propagation-build.log 2>&1",
        crate::guest_build_shell_words::guest_build_words()
    )));
    assert!(script.ends_with("tail --lines=3 /root/propagation-build.log"));
}

#[test]
fn run_script_exports_the_guest_name_and_judges_the_arm_log() {
    let script: String = run_script("zh-r1");
    assert!(script.starts_with("set -eu\n"));
    assert!(script.contains(&format!(
        "export PATH={OPEN_ZFS_PATH}:/root/.cargo/bin:$PATH"
    )));
    assert!(script.contains(&format!("export {GUEST_VARIABLE}=zh-r1")));
    assert!(script.contains(&format!("export CLI_GIT_ZFS_PROPAGATION_POOL={POOL}")));
    assert!(script.contains(&format!(
        "export CLI_GIT_ZFS_PROPAGATION_CHECKOUT={CHECKOUT}"
    )));
    assert!(script.contains(&format!(
        "export CLI_GIT_ZFS_PROPAGATION_PREFIX={OPEN_ZFS_PREFIX}"
    )));
    assert!(script.contains("--filterset \"test(the_propagation_guest_arm_tests)\""));
    assert!(script.contains(&format!(
        "if grep --quiet '^SKIPPED' /root/{ARM_LOG}; then echo 'the arm returned without running'; exit 1; fi"
    )));
    assert!(script.contains(&format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG}")));
    assert!(script.contains(
        "cp /root/propagation-gate.log /mnt/shared/propagation-gate.log 2>/dev/null || true"
    ));
}
