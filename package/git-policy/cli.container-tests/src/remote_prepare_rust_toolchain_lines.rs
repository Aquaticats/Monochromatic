//! What:
//!  The shell lines that give a rented machine the locked Rust toolchain and cargo-nextest.
//! Why:
//!  A round's own action and a gate call take the same lines,
//!  and a gate call takes the image's rustup where the image has one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rustToolchainLinesOf(pins: RentedMachinePins, imageRustup: boolean): string[] {}
//! ```

/// Import where the dev tools image keeps its toolchain tools,
/// and the lines that link them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_dev_tools } from './remote_prepare_dev_tools';
/// ```
use crate::remote_prepare_dev_tools::{
    DEV_TOOLS_NEXTEST_BINARY,
    DEV_TOOLS_RUSTUP_BINARY,
    DEV_TOOLS_RUSTUP_HOME,
    TOOLCHAIN_TOOLS,
    dev_tools_link_toolchain_lines_of,
};
/// Import the account's home on the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RENTED_ACCOUNT_HOME } from './remote_prepare_downloaded_release_constants';
/// ```
use crate::remote_prepare_downloaded_release_constants::RENTED_ACCOUNT_HOME;
/// Import where the pinned cargo-nextest and rustup installer are downloaded from,
/// and their releases and digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remote_prepare_machine_constants } from './remote_prepare_machine_constants';
/// ```
use crate::remote_prepare_machine_constants::{
    NEXTEST_DOWNLOAD_URL,
    RUSTUP_INIT_RELEASE,
    RUSTUP_INIT_SHA256,
    RUSTUP_INIT_URL,
};
/// Import the pinned releases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RentedMachinePins } from './remote_prepare_release_types';
/// ```
use crate::remote_prepare_release_types::RentedMachinePins;

/// What:
///  `rustup_lines_of` returns the lines that give the account a rustup where it has none:
///  the image's own,
///  when `image_rustup` asks for it and the image holds the pinned release,
///  else the downloaded installer.
///  `&str` borrows the toolchain's name and `bool` is true or false.
/// Why:
///  An image a day behind the locked toolchain still holds rustup,
///  so nothing but the toolchain is downloaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustupLinesOf(toolchain: string, imageRustup: boolean): string[]
/// ```
fn rustup_lines_of(
    toolchain: &str,
    image_rustup: bool,
) -> Vec<String> {
    // The installer's download, checksum and first run.
    let download: Vec<String> = vec![
        format!(
            "    echo \"RENTED-MACHINE: installing the rustup install program {RUSTUP_INIT_RELEASE}\""
        ),
        format!(
            "    curl --fail --location --retry 2 --max-time 300 --output /root/rustup-init {RUSTUP_INIT_URL}"
        ),
        format!(
            "    printf '%s  %s\\n' {RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -"
        ),
        String::from("    chmod 0755 /root/rustup-init"),
        format!("    /root/rustup-init --yes --profile minimal --default-toolchain {toolchain}"),
        String::from("    rm --force /root/rustup-init"),
    ];
    let mut lines: Vec<String> = vec![format!(
        "  if test ! -x {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup; then"
    )];
    // What:     `if image_rustup { .. } else { .. }` runs one of the two blocks.
    // Why:      A round's own action keeps the script it always had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (imageRustup) { ... } else { lines.push(...download); }
    // ```
    if image_rustup {
        // What:     the shell's `for` links each toolchain program's name to the copied rustup.
        // Why:      rustup runs as whichever program its name says, and the installer would have made these names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const tool of TOOLCHAIN_TOOLS) linkSync(rustup, join(cargoBin, tool));
        // ```
        lines.extend(vec![
            format!("    if dev_tools_has rustup-init {RUSTUP_INIT_RELEASE} && test -x {DEV_TOOLS_RUSTUP_BINARY}; then"),
            String::from("      dev_tools_record_used rustup-init"),
            format!("      mkdir --parents {RENTED_ACCOUNT_HOME}/.cargo/bin"),
            format!("      install --mode=0755 {DEV_TOOLS_RUSTUP_BINARY} {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup"),
            format!(
                "      for tool in {}; do ln --force {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup {RENTED_ACCOUNT_HOME}/.cargo/bin/$tool; done",
                TOOLCHAIN_TOOLS.join(" ")
            ),
            String::from("    else"),
        ]);
        lines.extend(download);
        lines.push(String::from("    fi"));
    } else {
        lines.extend(download);
    }
    lines.push(String::from("  fi"));
    return lines;
}

/// What:
///  `rust_toolchain_lines_of` returns the lines that install or link the locked Rust toolchain
///  and then cargo-nextest,
///  which goes into the same folder and so comes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustToolchainLinesOf(pins: RentedMachinePins): string[]
/// ```
pub(crate) fn rust_toolchain_lines_of(
    pins: &RentedMachinePins,
    image_rustup: bool,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("if dev_tools_has rust {}; then", pins.rust),
        format!("  export RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME}"),
        String::from("  dev_tools_record_used rust"),
    ];
    lines.extend(dev_tools_link_toolchain_lines_of(
        RENTED_ACCOUNT_HOME,
        pins.rust.as_str(),
    ));
    lines.extend(vec![
        String::from("else"),
        format!("  export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
    ]);
    lines.extend(rustup_lines_of(pins.rust.as_str(), image_rustup));
    lines.extend(vec![
        format!("  rustup toolchain install {} --profile minimal --component clippy --component rustfmt --no-self-update", pins.rust),
        format!("  rustup default {}", pins.rust),
        String::from("  dev_tools_record_installed rust"),
        String::from("fi"),
        format!("if dev_tools_has cargo-nextest {}; then", pins.nextest),
        String::from("  dev_tools_record_used cargo-nextest"),
        format!("  mkdir --parents {RENTED_ACCOUNT_HOME}/.cargo/bin"),
        format!("  ln --force --symbolic {DEV_TOOLS_NEXTEST_BINARY} {RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest"),
        format!("elif test ! -x {RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest; then"),
        format!("  echo \"RENTED-MACHINE: installing cargo-nextest {}\"", pins.nextest),
        format!("  curl --fail --location --retry 2 --max-time 300 --output /root/cargo-nextest.tar.gz {NEXTEST_DOWNLOAD_URL}/{}/linux", pins.nextest),
        format!("  tar --extract --gzip --file /root/cargo-nextest.tar.gz --directory {RENTED_ACCOUNT_HOME}/.cargo/bin"),
        String::from("  rm --force /root/cargo-nextest.tar.gz"),
        String::from("  dev_tools_record_installed cargo-nextest"),
        String::from("fi"),
    ]);
    return lines;
}
