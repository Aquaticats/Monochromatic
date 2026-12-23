//! What:
//! Guesses the Rust host triple of the machine the prompt runs on,
//! as `guess_host_triple` 0.1.5 does for Starship 1.28.0.
//! Why:
//! A short rustup toolchain name like `stable` is installed as
//! `<name>-<host triple>`,
//! and Starship calls `guess_host_triple()` when `settings.toml` names no
//! `default_host_triple` (`src/modules/rust.rs:48-53`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function guessHostTriple(): string | undefined;
//! ```

/// Import the system-name reader.
/// What:
/// `rustix::system::uname` returns the operating system's `utsname` record,
/// whose `sysname` and `machine` fields hold the OS name and CPU architecture.
/// Why:
/// `guess_host_triple` reads `uname` at run time,
/// and rustix is the repository's
/// safe wrapper around that call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { release } from 'node:os';
/// // Node's `os.machine()` and `process.platform` stand in for uname.
/// ```
#[cfg(unix)]
use rustix::system::uname;

/// What:
/// Maps a `uname` machine name to the architecture part of a Rust host triple.
/// Why:
/// Starship's guesser compares the machine name with these exact spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function architectureTriplePart(machine: string): string | undefined;
/// ```
#[cfg(unix)]
fn architecture_part(machine_name: &[u8]) -> Option<&'static str> {
    // What:
    // `match` compares the borrowed byte slice with the known machine names.
    // Why:
    // Each arm returns the Rust architecture spelling that triple uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (machineName) {
    //   case 'x86_64': return 'x86_64';
    //   ...
    // }
    // ```
    return match machine_name {
        // What: `amd64` and `x86_64` are the 64-bit x86 machine names.
        // Why: Both map to the triple's `x86_64` part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'amd64': case 'x86_64': return 'x86_64';
        // ```
        b"amd64" | b"x86_64" => Some("x86_64"),
        // What: `aarch64` and `arm64` name 64-bit ARM machines.
        // Why: Both map to `aarch64`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'aarch64': case 'arm64': return 'aarch64';
        // ```
        b"aarch64" | b"arm64" => Some("aarch64"),
        // What: `arm` names a 32-bit ARM machine without the version suffix.
        // Why: The guesser distinguishes it from `armv7l` and `armv8l`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'arm': return 'arm';
        // ```
        b"arm" => Some("arm"),
        // What: `armv7l` and `armv8l` name 32-bit ARM machines with the version suffix.
        // Why: The guesser maps both to the triples with the `armv7` architecture part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'armv7l': return 'armv7';
        // case 'armv8l': return 'armv7';
        // ```
        b"armv7l" => Some("armv7"),
        b"armv8l" => Some("armv7"),
        // What: `i686` is the 32-bit x86 machine name.
        // Why: It maps to the triple's `i686` part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'i686': return 'i686';
        // ```
        b"i686" => Some("i686"),
        // What: `mips` and `mips64` name MIPS machines.
        // Why: Their triples carry those exact architecture words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'mips': return 'mips';
        // case 'mips64': return 'mips64';
        // ```
        b"mips" => Some("mips"),
        b"mips64" => Some("mips64"),
        // What: `powerpc` and `powerpc64` name PowerPC machines.
        // Why: The guesser has triples for each.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'powerpc': return 'powerpc';
        // case 'powerpc64': return 'powerpc64';
        // ```
        b"powerpc" => Some("powerpc"),
        b"powerpc64" => Some("powerpc64"),
        // An unrecognised machine name has no triple in the guesser's table.
        _ => None,
    };
}

/// What:
/// Maps a `uname` system name to one of the operating systems the guesser knows.
/// Why:
/// Each operating system chooses a different suffix for the same architecture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operatingSystemPart(sysname: string): string | undefined;
/// ```
#[cfg(unix)]
fn operating_system_part(system_name: &[u8]) -> Option<&'static str> {
    // `match` maps the exact `uname` sysname bytes to a short operating-system name.
    return match system_name {
        // What: `Linux`, `Darwin`, `FreeBSD`, `OpenBSD`, `NetBSD` and `DragonFly` are the names uname reports.
        // Why: Only these systems have host triples in the guesser's table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'Linux': return 'linux'; ...
        // ```
        b"Linux" => Some("linux"),
        b"Darwin" => Some("darwin"),
        b"FreeBSD" => Some("freebsd"),
        b"OpenBSD" => Some("openbsd"),
        b"NetBSD" => Some("netbsd"),
        b"DragonFly" => Some("dragonfly"),
        // An unrecognised system name has no triple in the guesser's table.
        _ => None,
    };
}

/// What:
/// Picks the compile-time endianness word for Linux MIPS triples.
/// Why:
/// The guesser's MIPS Linux triples differ by byte order,
/// and Rust knows the
/// target byte order while the program is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endianness(): 'little' | 'big' | undefined;
/// ```
#[cfg(unix)]
fn endianness() -> Option<&'static str> {
    // The `cfg!` checks are compile-time constants turned into booleans.
    if cfg!(target_endian = "little") {
        return Some("little");
    }
    if cfg!(target_endian = "big") {
        return Some("big");
    }
    return None;
}

/// What:
/// Guesses this machine's Rust host triple the way `guess_host_triple` 0.1.5 does.
/// Why:
/// rustup appends this triple to a short toolchain name to find its folder,
/// and Starship uses it whenever the settings file names no host triple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guessHostTriple(): string | undefined {
///   const info = uname();
///   const arch = architecturePart(info.machine);
///   const os = operatingSystemPart(info.sysname);
///   if (arch === undefined || os === undefined) return undefined;
///   return tripleFor(arch, os, endianness());
/// }
/// ```
#[cfg(unix)]
pub(crate) fn guess_host_triple() -> Option<&'static str> {
    // What:
    // `uname()` returns the operating system's name and machine words.
    // Why:
    // The guesser reads the running system rather than the compile target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = uname();
    // ```
    let system_information = uname();
    // What:
    // `.to_bytes()` borrows each C string without its trailing null byte.
    // Why:
    // The tables compare ASCII byte slices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const machine = info.machine.toString();
    // ```
    let machine_name: &[u8] = system_information.machine().to_bytes();
    // The system name chooses the operating-system suffix.
    let system_name: &[u8] = system_information.sysname().to_bytes();
    // What:
    // `architecture_part(machine_name)?` takes the architecture word or ends the guess with `None`.
    // `?` propagates an absent value out of a function returning `Option`.
    // Why:
    // No triple is built from an unrecognised machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const architecture = architecturePart(machineName);
    // if (architecture === undefined) return undefined;
    // ```
    let architecture: &str = architecture_part(machine_name)?;
    // The same extraction for the operating-system name.
    let operating_system: &str = operating_system_part(system_name)?;
    // What:
    // `match` pairs the architecture and operating system with the triple wording
    // the guesser's own table uses.
    // Why:
    // The arm's `Some("...")` is the exact triple rustup expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (`${architecture}-${operatingSystem}`) { ... }
    // ```
    return match (architecture, operating_system) {
        // What: 32-bit x86 Linux and 64-bit x86 Linux use these two triples.
        // Why: Their vendor part is `unknown` and their libc part is `gnu`, as the guesser writes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'i686-linux': return 'i686-unknown-linux-gnu';
        // case 'x86_64-linux': return 'x86_64-unknown-linux-gnu';
        // ```
        ("i686", "linux") => Some("i686-unknown-linux-gnu"),
        ("x86_64", "linux") => Some("x86_64-unknown-linux-gnu"),
        // What: 64-bit ARM Linux uses the `aarch64` triple with the `gnu` libc.
        // Why: That is the arm64 Linux triple in the guesser's table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'aarch64-linux': return 'aarch64-unknown-linux-gnu';
        // ```
        ("aarch64", "linux") => Some("aarch64-unknown-linux-gnu"),
        // What: 32-bit ARM Linux without a version suffix uses the old `gnueabi` triple.
        // Why: The guesser maps `uname` `arm` there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'arm-linux': return 'arm-unknown-linux-gnueabi';
        // ```
        ("arm", "linux") => Some("arm-unknown-linux-gnueabi"),
        // What: 32-bit ARM Linux with the `armv7l` or `armv8l` suffix uses the hard-float `armv7` triple.
        // Why: Both suffix spellings share this triple in the guesser.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'armv7-linux': return 'armv7-unknown-linux-gnueabihf';
        // ```
        ("armv7", "linux") => Some("armv7-unknown-linux-gnueabihf"),
        // What: MIPS Linux chooses a triple by byte order.
        // Why: Little-endian MIPS triples carry `el` in the architecture word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'mips-linux': return endianness === 'little' ? 'mipsel-unknown-linux-gnu' : 'mips-unknown-linux-gnu';
        // case 'mips64-linux': return endianness === 'little' ? 'mips64el-unknown-linux-gnuabi64' : 'mips64-unknown-linux-gnuabi64';
        // ```
        ("mips", "linux") => match endianness() {
            Some("little") => Some("mipsel-unknown-linux-gnu"),
            Some("big") => Some("mips-unknown-linux-gnu"),
            _ => None,
        },
        ("mips64", "linux") => match endianness() {
            Some("little") => Some("mips64el-unknown-linux-gnuabi64"),
            Some("big") => Some("mips64-unknown-linux-gnuabi64"),
            _ => None,
        },
        // What: macOS calls its two x86 and ARM triples `apple-darwin`.
        // Why: That is how the guesser spells Darwin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'x86_64-darwin': return 'x86_64-apple-darwin';
        // case 'aarch64-darwin': return 'aarch64-apple-darwin';
        // case 'i686-darwin': return 'i686-apple-darwin';
        // ```
        ("x86_64", "darwin") => Some("x86_64-apple-darwin"),
        ("aarch64", "darwin") => Some("aarch64-apple-darwin"),
        ("i686", "darwin") => Some("i686-apple-darwin"),
        // What: The BSD systems use `unknown-<os>` triples for the architectures the guesser lists.
        // Why: Those are the exact BSD triples in the guesser's table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'x86_64-freebsd': return 'x86_64-unknown-freebsd'; ...
        // ```
        ("x86_64", "freebsd") => Some("x86_64-unknown-freebsd"),
        ("i686", "freebsd") => Some("i686-unknown-freebsd"),
        ("x86_64", "openbsd") => Some("x86_64-unknown-openbsd"),
        ("i686", "openbsd") => Some("i686-unknown-openbsd"),
        ("x86_64", "netbsd") => Some("x86_64-unknown-netbsd"),
        ("i686", "netbsd") => Some("i686-unknown-netbsd"),
        ("x86_64", "dragonfly") => Some("x86_64-unknown-dragonfly"),
        // What: The remaining BSD and PowerPC pairs have no entry in the guesser's table.
        // Why: The guesser returns no triple for them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return undefined;
        // ```
        _ => None,
    };
}

/// What:
/// Guesses this machine's Rust host triple on a non-Unix system from the compile target.
/// Why:
/// Windows has no `uname`,
/// and the prompt only runs on the Windows x86-64 targets it was built for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guessHostTriple(): string | undefined {
///   if (process.arch === 'x64' && process.platform === 'win32') return 'x86_64-pc-windows-...';
///   return undefined;
/// }
/// ```
#[cfg(not(unix))]
pub(crate) fn guess_host_triple() -> Option<&'static str> {
    // What:
    // `cfg!` reads the compile-time target the two triples differ by.
    // Why:
    // The rustup toolchain folder name uses the libc environment of this build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = isMsvc ? 'msvc' : 'gnu';
    // ```
    if cfg!(all(target_arch = "x86_64", target_env = "msvc")) {
        // `Some` wraps the MSVC triple as the present answer.
        return Some("x86_64-pc-windows-msvc");
    }
    if cfg!(all(target_arch = "x86_64", target_env = "gnu")) {
        // `Some` wraps the GNU triple as the present answer.
        return Some("x86_64-pc-windows-gnu");
    }
    // `None` means no triple is known for another target.
    return None;
}
