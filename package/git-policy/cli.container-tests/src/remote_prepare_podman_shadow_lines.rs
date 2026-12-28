//! Shell lines that put the newest released `podman-shadow` in front of podman on a rented machine.
//! The release is found through GitHub's tag list and its archive is checked with the checksum
//! file that belongs to that release,
//! the same way the gate checks every other downloaded tool.

/// What:
///  The directory the newest release archive is unpacked into.
/// Why:
///  The upload's own folder holds the `podman-shadow` program that `podman` reflects.
pub const RENTED_PODMAN_SHADOW_DIRECTORY: &str = "/home/ubuntu/git-policy-cli-rented/podman-shadow";

/// What:
///  The account's local bin directory,
///  where an installation links `podman`.
/// Why:
///  Putting this directory first on PATH is how an installation puts the shadow in front.
pub const RENTED_PODMAN_SHADOW_LOCAL_BIN: &str = "/home/ubuntu/.local/bin";

/// What:
///  The state folder of the shadow's automatic cleaning.
/// Why:
///  Its off-file keeps a cleanup service from starting on the rented machine.
pub const RENTED_PODMAN_SHADOW_STATE: &str = "/home/ubuntu/.local/state/podman-lean";

/// What:
///  The repository tag-list address the newest shadow release is read from.
/// Why:
///  The matching-refs endpoint lists every tag of this crate without a page,
///  however old,
///  and a version is never written into the source.
pub const PODMAN_SHADOW_TAGS_URL: &str =
    "https://api.github.com/repos/Aquaticats/Monochromatic/git/matching-refs/tags/monochromatic-podman-shadow-v";

/// What:
///  The tag prefix of the repository's podman-shadow releases.
/// Why:
///  The tag list holds every crate,
///  so the newest one of this crate is selected by its tag and version order.
pub const PODMAN_SHADOW_TAG_PREFIX: &str = "monochromatic-podman-shadow-v";

/// What:
///  The target part of the Linux archive asset name.
/// Why:
///  The rented machine is x86_64 Linux.
pub const PODMAN_SHADOW_TARGET: &str = "x86_64-unknown-linux-gnu";

/// What:
///  `podman_shadow_preparation_lines_of` returns the lines that fetch the newest release,
///  check its digest,
///  unpack it,
///  link it as `podman`,
///  and disable automatic cleaning.
/// Why:
///  The gate must prove the shadow rather than build it,
///  and a failed fetch stops the script red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [mkdir, curl releases, parse tag, curl checksums, curl archive, sha256sum --check, tar, ln];
/// ```
pub fn podman_shadow_preparation_lines_of() -> Vec<String> {
    return vec![
        format!("mkdir --parents {RENTED_PODMAN_SHADOW_LOCAL_BIN}"),
        format!("mkdir --parents {RENTED_PODMAN_SHADOW_STATE}"),
        format!("touch {RENTED_PODMAN_SHADOW_STATE}/no-automatic-cleaning"),
        format!("chown --recursive ubuntu:ubuntu /home/ubuntu/.local"),
        format!(
            "if ! curl --fail --location --retry 2 --max-time 60 --output /root/podman-shadow-refs.json '{PODMAN_SHADOW_TAGS_URL}'; then echo 'RENTED-MACHINE: the tag list of podman-shadow could not be fetched, so this gate cannot put our podman in front' >&2; exit 1; fi"
        ),
        format!(
            "podman_shadow_version=$(grep --only-matching --regexp='refs/tags/{PODMAN_SHADOW_TAG_PREFIX}[^\"]*' /root/podman-shadow-refs.json | sed 's|.*refs/tags/{PODMAN_SHADOW_TAG_PREFIX}||' | sed 's/-/~/;' | sort --version-sort | tail --lines=1 | sed 's/~/-/' || true)"
        ),
        String::from(
            "if test -z \"$podman_shadow_version\"; then echo 'RENTED-MACHINE: no released archive of podman-shadow was found in the tag list, so this gate cannot put our podman in front' >&2; exit 1; fi",
        ),
        format!("podman_shadow_tag={PODMAN_SHADOW_TAG_PREFIX}$podman_shadow_version"),
        format!(
            "podman_shadow_archive=monochromatic-podman-shadow-${{podman_shadow_version}}-{PODMAN_SHADOW_TARGET}.tar.gz"
        ),
        String::from(
            "podman_shadow_checksums=monochromatic-podman-shadow-${podman_shadow_version}-sha256sums.txt",
        ),
        String::from(
            "podman_shadow_download=https://github.com/Aquaticats/Monochromatic/releases/download/${podman_shadow_tag}",
        ),
        String::from(
            "if ! curl --fail --location --retry 2 --max-time 300 --output /root/podman-shadow-checksums.txt \"$podman_shadow_download/$podman_shadow_checksums\"; then echo \"RENTED-MACHINE: the checksum file of the podman-shadow release $podman_shadow_tag could not be fetched, so this gate cannot put our podman in front\" >&2; exit 1; fi",
        ),
        String::from(
            "if ! curl --fail --location --retry 2 --max-time 300 --output /root/podman-shadow.tar.gz \"$podman_shadow_download/$podman_shadow_archive\"; then echo \"RENTED-MACHINE: the archive of the podman-shadow release $podman_shadow_tag could not be fetched, so this gate cannot put our podman in front\" >&2; exit 1; fi",
        ),
        String::from(
            "podman_shadow_sha256=$(grep --max-count=1 --fixed-strings --regexp=\"$podman_shadow_archive\" /root/podman-shadow-checksums.txt | cut --delimiter=' ' --fields=1 || true)",
        ),
        String::from(
            "if test -z \"$podman_shadow_sha256\"; then echo \"RENTED-MACHINE: the checksum file of the podman-shadow release $podman_shadow_tag names no archive $podman_shadow_archive, so this gate cannot put our podman in front\" >&2; exit 1; fi",
        ),
        String::from(
            "if ! printf '%s  %s\\n' \"$podman_shadow_sha256\" /root/podman-shadow.tar.gz | sha256sum --check --strict -; then echo \"RENTED-MACHINE: the podman-shadow archive $podman_shadow_archive did not match the checksum of its release, so this gate cannot put our podman in front\" >&2; exit 1; fi",
        ),
        format!("rm --recursive --force {RENTED_PODMAN_SHADOW_DIRECTORY}"),
        format!("mkdir --parents {RENTED_PODMAN_SHADOW_DIRECTORY}"),
        String::from(
            "tar --extract --gzip --file /root/podman-shadow.tar.gz --directory /home/ubuntu/git-policy-cli-rented/podman-shadow",
        ),
        String::from(
            "podman_shadow_binary=/home/ubuntu/git-policy-cli-rented/podman-shadow/monochromatic-podman-shadow-${podman_shadow_version}-x86_64-unknown-linux-gnu/podman-shadow",
        ),
        String::from(
            "if test ! -x \"$podman_shadow_binary\"; then echo \"RENTED-MACHINE: the podman-shadow archive $podman_shadow_archive holds no executable podman-shadow, so this gate cannot put our podman in front\" >&2; exit 1; fi",
        ),
        String::from("chmod 0755 \"$podman_shadow_binary\""),
        String::from(
            "ln --force --symbolic \"$podman_shadow_binary\" /home/ubuntu/.local/bin/podman",
        ),
        String::from(
            "ln --force --symbolic \"$podman_shadow_binary\" /home/ubuntu/.local/bin/podman-shadow",
        ),
        String::from(
            "rm --force /root/podman-shadow-refs.json /root/podman-shadow-checksums.txt /root/podman-shadow.tar.gz",
        ),
        String::from(
            "echo \"RENTED-MACHINE: the podman-shadow release $podman_shadow_tag is linked as podman in /home/ubuntu/.local/bin\"",
        ),
    ];
}

/// What:
///  `podman_shadow_record_lines_of` returns the shell lines that record what `podman` names and its version,
///  and refuse a gate whose `podman` is not our shadow.
/// Why:
///  A record that claims a shadow it did not resolve proves nothing,
///  and a failed proof turns the gate red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = [program = command -v podman, resolved = readlink, check basename, version = ... , printf GATE-PODMAN-SHADOW=... | tee --append log];
/// ```
pub fn podman_shadow_record_lines_of(log_path: &str) -> Vec<String> {
    return vec![
        String::from("podman_shadow_program=$(command -v podman || true)"),
        String::from(
            "if test -z \"$podman_shadow_program\"; then echo 'RENTED-MACHINE: no podman was found on PATH, so this gate cannot put our podman in front' >&2; exit 1; fi",
        ),
        String::from(
            "podman_shadow_resolved=$(readlink --canonicalize \"$podman_shadow_program\" || true)",
        ),
        String::from("case \"$podman_shadow_resolved\" in"),
        String::from("  */podman-shadow) ;;"),
        String::from(
            "  *) echo \"RENTED-MACHINE: the podman that PATH names is $podman_shadow_program, which resolves to $podman_shadow_resolved and not our podman-shadow, so this gate is not green\" >&2; exit 1 ;;",
        ),
        String::from("esac"),
        String::from(
            "podman_shadow_version=$(\"$podman_shadow_resolved\" --version 2>/dev/null | awk '{ print $2 }' | head --lines=1)",
        ),
        String::from(
            "podman_shadow_podman_version=$(podman --version 2>/dev/null | awk '{ print $3 }' | head --lines=1)",
        ),
        String::from(
            "if test -z \"$podman_shadow_version\" || test -z \"$podman_shadow_podman_version\"; then echo \"RENTED-MACHINE: the podman-shadow at $podman_shadow_resolved or podman did not answer its version, so this gate cannot record that the shadow was in front\" >&2; exit 1; fi",
        ),
        String::from(
            "podman_shadow_line=\"GATE-PODMAN-SHADOW=$podman_shadow_program RESOLVED=$podman_shadow_resolved VERSION=$podman_shadow_version PODMAN_VERSION=$podman_shadow_podman_version\"",
        ),
        format!(
            "printf '%s %s\\n' \"$(date +%s)\" \"$podman_shadow_line\" | tee --append {log_path}"
        ),
    ];
}
