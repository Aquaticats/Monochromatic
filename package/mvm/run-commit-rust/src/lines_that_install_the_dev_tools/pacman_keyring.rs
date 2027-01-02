//! What:
//!     pacman's keyring as a machine's own trace,
//!     and the shell lines a bake runs to clear it.
//! Why:
//!     `/etc/pacman.d/gnupg` holds the private master key
//!     `pacman-key --init` makes on the machine itself,
//!     so an image that kept it would give one key to every machine
//!     made from it:
//!     a machine that boots gets its own keyring from CachyOS's
//!     `cachyos-pacman-init.service`,
//!     which runs when `trustdb.gpg` is missing,
//!     and a container has no boot and no such service,
//!     so the image build makes a new keyring and deletes its
//!     private half.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pacman-keyring.ts
//! ```

/// What:
///     How a bake replaces the pacman keyring its machine holds:
///     `BootService` means the next boot's service makes one,
///     `ImageBuild` means the image build makes one without its
///     private half.
///     The sibling a reader might expect is a plain `&str`,
///     which would let a misspelt maker reach the removal lines.
/// Why:
///     The removal lines differ completely by maker,
///     and an enum makes the compiler refuse a maker none knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type PacmanKeyringMaker = 'boot-service' | 'image-build';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PacmanKeyringMaker {
    /// The next boot's `cachyos-pacman-init.service` makes the keyring.
    BootService,
    /// The image build makes a keyring and deletes its private half.
    ImageBuild,
}

/// The word of each maker,
/// decided in the one place a caller's texts read it.
impl PacmanKeyringMaker {
    /// What:
    ///     The lower-case word the TypeScript program uses for this
    ///     maker,
    ///     `boot-service` or `image-build`.
    /// Why:
    ///     A caller that names makers in text reads the same words
    ///     as today's program,
    ///     so one method decides them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// maker; // 'boot-service' | 'image-build'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            PacmanKeyringMaker::BootService => "boot-service",
            PacmanKeyringMaker::ImageBuild => "image-build",
        };
    }
}
/// What:
///     The folder holding pacman's keyring.
/// Why:
///     Every keyring line names this one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACMAN_KEYRING_FOLDER = '/etc/pacman.d/gnupg';
/// ```
const PACMAN_KEYRING_FOLDER: &str = "/etc/pacman.d/gnupg";

/// What:
///     The unit that makes the keyring at a boot that finds none.
/// Why:
///     The boot-service lines check that this unit is enabled
///     and order the guest agent after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYRING_SERVICE = 'cachyos-pacman-init.service';
/// ```
const KEYRING_SERVICE: &str = "cachyos-pacman-init.service";

/// What:
///     The folder of the drop-ins of the unit of the agent
///     `mvm exec` reaches a libvirt guest through.
/// Why:
///     The boot-service lines write one drop-in there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_AGENT_DROP_IN_FOLDER = '/etc/systemd/system/qemu-guest-agent.service.d';
/// ```
const GUEST_AGENT_DROP_IN_FOLDER: &str = "/etc/systemd/system/qemu-guest-agent.service.d";

/// What:
///     The command that removes the keyring.
/// Why:
///     Both makers' lines start by removing the keyring the image
///     was built with,
///     so both read the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYRING_REMOVAL_LINE: string = `rm --recursive --force ${PACMAN_KEYRING_FOLDER}`;
/// ```
const KEYRING_REMOVAL_LINE: &str = "rm --recursive --force /etc/pacman.d/gnupg";
/// What:
///     `fn pacman_keyring_removal_lines_of` returns the lines of a
///     bake's machine trace removal that clear pacman's keyring.
///     For a container image,
///     the lines make a new keyring,
///     populate it as `cachyos-pacman-init.service` does,
///     end the programs gpg left running and delete the private
///     half:
///     the secret keys and the certificates that revoke them.
///     For a machine that boots,
///     the script first fails,
///     so no image is made,
///     unless the service that makes the next keyring is enabled.
///     It also orders the guest agent after that service:
///     without the order,
///     the agent may answer a first command while the keyring is
///     still being made.
/// Why:
///     An image that kept its private key would give one key to
///     every machine made from it,
///     so both makers clear it before the bake ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pacmanKeyringRemovalLinesOf(maker: PacmanKeyringMaker): readonly string[] { /* ... */ }
/// ```
pub fn pacman_keyring_removal_lines_of(maker: PacmanKeyringMaker) -> Vec<String> {
    return match maker {
        PacmanKeyringMaker::ImageBuild => vec![
            // What:     A copy of the removal line as an owned string.
            // Why:      The vector must own every line it holds.
            // In TS you'd write (pseudocode):
            // ```ts
            // KEYRING_REMOVAL_LINE
            // ```
            String::from(KEYRING_REMOVAL_LINE),
            String::from("pacman-key --init"),
            String::from("pacman-key --populate archlinux cachyos"),
            // What:     One line built from the keyring folder.
            // Why:      gpg must end before its private half is deleted.
            // In TS you'd write (pseudocode):
            // ```ts
            // `gpgconf --homedir ${PACMAN_KEYRING_FOLDER} --kill all`
            // ```
            format!("gpgconf --homedir {PACMAN_KEYRING_FOLDER} --kill all"),
            String::from(
                "rm --recursive --force /etc/pacman.d/gnupg/private-keys-v1.d /etc/pacman.d/gnupg/openpgp-revocs.d",
            ),
        ],
        PacmanKeyringMaker::BootService => vec![
            format!("systemctl is-enabled --quiet {KEYRING_SERVICE}"),
            format!("mkdir --parents {GUEST_AGENT_DROP_IN_FOLDER}"),
            format!(
                "printf '%s\\n' '[Unit]' 'After={KEYRING_SERVICE}' > {GUEST_AGENT_DROP_IN_FOLDER}/mvm-pacman-keyring.conf"
            ),
            String::from(KEYRING_REMOVAL_LINE),
        ],
    };
}
