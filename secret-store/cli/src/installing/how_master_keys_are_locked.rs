//! What:
//! How master keys are locked to this computer,
//! and what a person should know about a weaker lock.
//! Why:
//! The installation writes it,
//! and other commands need it later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type LockTo = 'chip' | 'secure-boot' | 'bios';
//! type Locked = 'chip' | 'secure-boot' | 'bios' | 'no-secure-boot' | 'no-chip' | 'chip-failed';
//! ```

/// What:
/// Files and their failures.
/// Why:
/// Master keys are files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, renameSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The types for paths.
/// Why:
/// The file that says how the keys are locked is named by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::Path;

/// What:
/// The security chip,
/// as Linux offers it to programs.
/// Why:
/// It is missing without a chip,
/// or when the BIOS has turned it off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CHIP = '/dev/tpmrm0';
/// ```
const THE_CHIP: &str = "/dev/tpmrm0";

/// What:
/// Where the firmware says whether Secure Boot is on.
/// The long number is the one of the UEFI specification for its own variables.
/// Why:
/// What the lock protects against depends on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECURE_BOOT = '/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c';
/// ```
const SECURE_BOOT: &str =
    "/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";

/// What:
/// How tightly a person wants the master keys tied to this computer.
/// Why:
/// A tighter lock stops more thieves and closes more easily by accident,
/// and only the person can weigh that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockTo = 'chip' | 'secure-boot' | 'bios';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
pub enum LockTo {
    /// To the security chip
    Chip,
    /// And to the state of Secure Boot
    SecureBoot,
    /// And to the BIOS as it is
    Bios,
}

/// What:
/// The options of `systemd-creds` for each lock.
/// The chip measures the BIOS under the number 0 and Secure Boot under the number 7.
/// Nothing behind `--tpm2-pcrs` means neither.
/// Why:
/// Versions of systemd differ in what they measure when nobody says it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = { chip: ['--with-key=host+tpm2', '--tpm2-pcrs='] /* ... */ };
/// ```
impl LockTo {
    /// The word for it on the command line and in the file.
    pub fn as_text(self) -> &'static str {
        return match self {
            LockTo::Chip => "chip",
            LockTo::SecureBoot => "secure-boot",
            LockTo::Bios => "bios",
        };
    }

    /// The options for this lock.
    pub(super) fn options(self) -> [&'static str; 2] {
        return match self {
            LockTo::Chip => ["--with-key=host+tpm2", "--tpm2-pcrs="],
            LockTo::SecureBoot => ["--with-key=host+tpm2", "--tpm2-pcrs=7"],
            LockTo::Bios => ["--with-key=host+tpm2", "--tpm2-pcrs=0+7"],
        };
    }
}

/// What:
/// How the master keys that stay here are locked now.
/// Why:
/// A weaker lock can be a choice or a lack,
/// and only a lack is worth a warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Locked = 'chip' | 'secure-boot' | 'bios' | 'no-secure-boot' | 'no-chip' | 'chip-failed';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Locked {
    /// As the person chose.
    AsChosen(
        /// Their choice.
        LockTo,
    ),
    /// To the chip alone,
    /// because Secure Boot is off or cannot be used.
    WithoutSecureBoot,
    /// To the disk,
    /// because there is no chip.
    WithoutAChip,
    /// To the disk,
    /// because the chip did not work.
    ChipFailed,
}

/// What:
/// Writing it into a file and reading it again,
/// and the warning about it.
/// Why:
/// The installation writes it,
/// and other commands need it later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Locked = { asText, read, usesTheChip, warning };
/// ```
impl Locked {
    /// All of them.
    const ALL: [Locked; 6] = [
        Locked::AsChosen(LockTo::Chip),
        Locked::AsChosen(LockTo::SecureBoot),
        Locked::AsChosen(LockTo::Bios),
        Locked::WithoutSecureBoot,
        Locked::WithoutAChip,
        Locked::ChipFailed,
    ];

    /// The word in the file.
    pub(super) fn as_text(self) -> &'static str {
        return match self {
            Locked::AsChosen(to) => to.as_text(),
            Locked::WithoutSecureBoot => "no-secure-boot",
            Locked::WithoutAChip => "no-chip",
            Locked::ChipFailed => "chip-failed",
        };
    }

    /// Reads the file,
    /// which everyone in the group of the folder may.
    /// Nothing means that nobody was asked yet.
    pub fn read(path: &Path) -> Option<Locked> {
        let text: String = fs::read_to_string(path).ok()?;
        for locked in Locked::ALL {
            if locked.as_text() == text.trim() {
                return Some(locked);
            }
        }
        return None;
    }

    /// Whether the chip is a part of the lock,
    /// so that a BIOS update matters.
    pub fn uses_the_chip(self) -> bool {
        return !matches!(self, Locked::WithoutAChip | Locked::ChipFailed);
    }

    /// What a person should know about a weaker lock that they did not choose.
    pub fn warning(self) -> Option<&'static str> {
        return match self {
            Locked::AsChosen(_) => None,
            Locked::WithoutSecureBoot => Some(
                "the startup check of this computer (Secure Boot) is off or cannot be used. The secrets of the master key this-computer open only in this computer, but whoever has it can start it with a system of their own, such as from a USB stick, and could open them. If you turn the check on, type afterwards: secret install",
            ),
            Locked::WithoutAChip => Some(
                "this computer has no security chip (TPM), or it is turned off in the BIOS. Everything works, but whoever gets a copy of the whole disk, such as a full backup, can open the secrets of the master key this-computer. If you turn the chip on, type: secret install",
            ),
            Locked::ChipFailed => Some(
                "the security chip (TPM) of this computer could not be used. Everything works, but whoever gets a copy of the whole disk, such as a full backup, can open the secrets of the master key this-computer. To try the chip again, type: secret install",
            ),
        };
    }
}

/// Whether there is a security chip that programs can use.
pub fn chip_is_there() -> bool {
    return Path::new(THE_CHIP).exists();
}

/// Whether Secure Boot is on.
/// The value follows four bytes with its attributes.
pub fn secure_boot_is_on() -> bool {
    return match fs::read(SECURE_BOOT) {
        Ok(bytes) => bytes.get(4) == Some(&1),
        Err(_) => false,
    };
}

/// Whether the person still has to choose a lock.
/// Without a chip or with Secure Boot turned off there is nothing to choose.
pub fn needs_a_choice(how_locked: &Path) -> bool {
    return chip_is_there()
        && secure_boot_is_on()
        && matches!(
            Locked::read(how_locked),
            None | Some(Locked::WithoutAChip | Locked::WithoutSecureBoot)
        );
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // how_master_keys_are_locked.unit.test.ts
/// ```
#[cfg(test)]
#[path = "how_master_keys_are_locked_tests.rs"]
mod tests;
