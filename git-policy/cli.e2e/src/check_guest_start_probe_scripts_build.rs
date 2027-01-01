//! What:
//! the guest crate build script.
//! Why:
//! it builds the shipped release and the raised-deadline release into
//! separate target folders from the pushed checkout snapshot.

/// What:
///  `CRATE_DIRECTORY` is the guest folder the probe crate is built in,
///  `/opt/git-policy-cli-start-probe`,
///  which the build script empties and refills from the pushed checkout.
///  Its sibling `BUILD_LOG` in the same module names the build's guest log.
/// Why:
///  the build script below removes and recreates that one folder before it compiles,
///  so a stale build from an earlier round cannot stay behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_DIRECTORY } from './check-guest-start-probe-fixture.ts';
/// ```
use crate::check_guest_start_probe_fixture::CRATE_DIRECTORY;

/// The guest crate build script captured from `crate-build.ts`.
pub fn crate_build_script() -> String {
    let lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from(
            "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
        format!("rm --recursive --force {CRATE_DIRECTORY}"),
        format!("mkdir --parents {CRATE_DIRECTORY}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIRECTORY}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        String::from(
            "cargo build --release --locked --features test-only-switches --bins > /root/probe-build.log 2>&1",
        ),
        String::from(
            "cargo build --release --locked --bin monochromatic-git-policy-cli --features test-only-switches,start-probe-raised-deadline --target-dir target/raised-deadline > /root/probe-build-raised.log 2>&1",
        ),
        String::from("tail --lines=3 /root/probe-build.log"),
        String::from("tail --lines=3 /root/probe-build-raised.log"),
    ];
    return lines.join("\n");
}
