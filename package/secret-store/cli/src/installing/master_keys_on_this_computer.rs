//! What:
//! Makes master keys,
//! locks some of them to this computer and opens them again.
//! Why:
//! A master key for secrets that can simply be got again should be useless in a backup.
//! `systemd-creds` does the locking,
//! with the security chip of the computer (TPM) and the state of Secure Boot.
//! Without a chip it locks to a key that systemd keeps outside of the home folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function openOne(folder: TheFolder, name: MasterKeyName): TheKey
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
/// The kinds of failures.
/// Why:
/// A file that is not there is an ordinary case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// The owner of a file.
/// Why:
/// The service can only read what belongs to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chownSync, statSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    MetadataExt,
    chown,
};

/// What:
/// The types for paths.
/// Why:
/// The service names the folder where it wants the keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Text that is wiped from memory when it is not needed any more.
/// Why:
/// Keys are such text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // There is no such thing.
/// ```
use zeroize::Zeroizing;

/// What:
/// Putting files in place,
/// and starting another program with input.
/// Why:
/// Both exist for the installation already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openTheFolderOf, put } from './files_of_a_person.ts';
/// import { tell, tellWithInput } from './telling_other_programs.ts';
/// ```
use crate::installing::{
    files_of_a_person::{
        A_KEY,
        FOR_EVERYONE,
        open_the_folder_of,
        put,
    },
    telling_other_programs::{
        tell,
        tell_with_input,
    },
};

/// What:
/// Master keys,
/// secrets and their folders.
/// Why:
/// Secrets have to follow when a master key gets another name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderOfMasterKeys } from '../keeping_secrets_in_files/index.ts';
/// ```
use crate::keeping_secrets_in_files::{
    names_of_master_keys::MasterKeyName,
    names_of_secrets::SecretName,
    one_file_for_each_secret::FolderOfSecrets,
    the_folder_of_master_keys::{
        FolderOfMasterKeys,
        Kind,
    },
    the_key::TheKey,
};

/// What:
/// Whose files these are and where they are.
/// Why:
/// Everything here belongs to one person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderFiles, unitOf } from '../places_on_this_computer/index.ts';
/// ```
use crate::places_on_this_computer::{
    a_person::Person,
    the_folder_of_a_person::TheFolder,
    where_everything_is::{
        folder_files,
        unit_of,
    },
};

/// What:
/// Writes a line beside the answer.
/// Why:
/// A weaker lock must not go unnoticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark, say } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::{
    remark,
    say,
};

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
/// Where Linux gives each start of the computer a number of its own.
/// Why:
/// The chip is left out of the lock only until the next start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_START = '/proc/sys/kernel/random/boot_id';
/// ```
const THIS_START: &str = "/proc/sys/kernel/random/boot_id";

/// What:
/// A name inside of the lock.
/// Why:
/// `systemd-creds` refuses to open something under another name,
/// and a lost master key gets another file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_IN_THE_LOCK = '--name=secret-store-master-key';
/// ```
const NAME_IN_THE_LOCK: &str = "--name=secret-store-master-key";

/// What:
/// Locks to a key that systemd keeps on this disk,
/// outside of the home folder.
/// Why:
/// It is for a computer without a usable chip,
/// and for the short time around a BIOS update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TO_THE_DISK = ['--with-key=host'];
/// ```
const TO_THE_DISK: [&str; 1] = ["--with-key=host"];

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
    fn options(self) -> [&'static str; 2] {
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
    fn as_text(self) -> &'static str {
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

/// The folder with the master keys.
fn keys_in(folder: &TheFolder) -> FolderOfMasterKeys {
    return FolderOfMasterKeys::at(folder.at(folder_files::MASTER_KEYS));
}

/// The folder with the secrets.
fn secrets_in(folder: &TheFolder) -> FolderOfSecrets {
    return FolderOfSecrets::at(folder.at(folder_files::SECRETS));
}

/// Starts `systemd-creds`,
/// which reads from its input and writes to its output.
fn lock_or_open(
    doing: &str,
    options: &[&str],
    input: &str,
) -> Result<Zeroizing<String>, String> {
    let mut arguments: Vec<&str> = vec![NAME_IN_THE_LOCK];
    arguments.extend(options);
    arguments.extend([doing, "-", "-"]);
    return match tell_with_input("systemd-creds", &arguments, input.as_bytes()) {
        Ok(output) => Ok(Zeroizing::new(output)),
        // Only the last line says what went wrong. The others are about the way there.
        Err(problem) => Err(problem.lines().last().unwrap_or_default().trim().to_owned()),
    };
}

/// What:
/// Locks a master key,
/// opens it once as a trial,
/// and only then puts it in its place.
/// Why:
/// A lock that does not open again would lose the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putLocked(folder: TheFolder, name: MasterKeyName, key: TheKey, options: string[]): void
/// ```
fn put_locked(
    folder: &TheFolder,
    name: &MasterKeyName,
    key: &TheKey,
    options: &[&str],
) -> Result<(), String> {
    let text: Zeroizing<String> = key.to_text();
    let locked: Zeroizing<String> = lock_or_open("encrypt", options, &text)?;
    let opened: Zeroizing<String> = lock_or_open("decrypt", &[], &locked)?;
    if *opened != *text {
        return Err(format!(
            "the master key {name} did not come back from its lock as it was"
        ));
    }
    return put(
        &keys_in(folder).path_of(name, Kind::OnlyHere),
        locked.as_bytes(),
        A_KEY,
    );
}

/// What:
/// Locks a master key as the person chose,
/// or as tightly as this computer can.
/// Why:
/// A computer without a working chip should have everything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lock(folder: TheFolder, name: MasterKeyName, key: TheKey, to: LockTo): Locked
/// ```
fn lock(
    folder: &TheFolder,
    name: &MasterKeyName,
    key: &TheKey,
    to: LockTo,
) -> Result<Locked, String> {
    if !chip_is_there() {
        put_locked(folder, name, key, &TO_THE_DISK)?;
        return Ok(Locked::WithoutAChip);
    }
    let mut attempts: Vec<(LockTo, Locked)> = Vec::new();
    if to == LockTo::Chip || secure_boot_is_on() {
        attempts.push((to, Locked::AsChosen(to)));
    }
    if to != LockTo::Chip {
        attempts.push((LockTo::Chip, Locked::WithoutSecureBoot));
    }
    let mut refusal: String = String::new();
    for (lock_to, locked) in attempts {
        match put_locked(folder, name, key, &lock_to.options()) {
            Ok(()) => return Ok(locked),
            Err(problem) => refusal = problem,
        }
    }
    remark(&format!("secret: the security chip refused: {refusal}"));
    put_locked(folder, name, key, &TO_THE_DISK)?;
    return Ok(Locked::ChipFailed);
}

/// Writes down how the master keys are locked.
fn write_down(
    folder: &TheFolder,
    locked: Locked,
) -> Result<(), String> {
    return put(
        &folder.at(folder_files::HOW_LOCKED),
        format!("{}\n", locked.as_text()).as_bytes(),
        FOR_EVERYONE,
    );
}

/// What the person chose earlier.
/// Without a choice it is the lock with Secure Boot.
fn chosen_before(folder: &TheFolder) -> LockTo {
    return match Locked::read(&folder.at(folder_files::HOW_LOCKED)) {
        Some(Locked::AsChosen(chosen)) => chosen,
        _ => LockTo::SecureBoot,
    };
}

/// What:
/// Opens one master key.
/// Why:
/// Only the administrator can,
/// and only the one that is needed is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openOne(folder: TheFolder, name: MasterKeyName): TheKey
/// ```
pub fn open_one(
    folder: &TheFolder,
    name: &MasterKeyName,
) -> Result<TheKey, String> {
    let keys: FolderOfMasterKeys = keys_in(folder);
    let Some(kind) = keys.kind_of(name)? else {
        return Err(format!("there is no master key {name}"));
    };
    let path: PathBuf = keys.path_of(name, kind);
    let contents: Zeroizing<String> = match fs::read_to_string(&path) {
        Ok(contents) => Zeroizing::new(contents),
        Err(problem) => return Err(format!("the master key {name} cannot be read: {problem}")),
    };
    let text: Zeroizing<String> = if kind == Kind::WithACopy {
        contents
    } else {
        match lock_or_open("decrypt", &[], &contents) {
            Ok(text) => text,
            Err(problem) => {
                return Err(format!("{}\n({problem})", cannot_be_opened(name)));
            }
        }
    };
    return match TheKey::from_text(&text) {
        Ok(key) => Ok(key),
        Err(problem) => Err(format!("the master key {name}: {problem}")),
    };
}

/// What to do about a master key that does not open any more.
pub fn cannot_be_opened(name: &MasterKeyName) -> String {
    return format!(
        "this computer cannot open the master key {name} any more. That happens after a BIOS update, or when a setting of the BIOS or of Secure Boot was changed. If you changed a setting, change it back and start the computer again, and everything is as before. Otherwise type: secret after-bios-update"
    );
}

/// What:
/// Makes sure that the two usual master keys are there,
/// and that those that stay here are locked as they should be.
/// Why:
/// Nobody should have to set them up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheUsualOnes(folder: TheFolder, chosen?: LockTo): void
/// ```
pub fn make_the_usual_ones(
    folder: &TheFolder,
    chosen: Option<LockTo>,
) -> Result<(), String> {
    let here: MasterKeyName = MasterKeyName::this_computer();
    let copied: MasterKeyName = MasterKeyName::with_a_copy();
    let to: LockTo = chosen.unwrap_or_else(|| return chosen_before(folder));
    let keys: FolderOfMasterKeys = keys_in(folder);
    take_over_the_old_key(folder, &here, to)?;
    if keys.kind_of(&here)?.is_none() {
        let closed: Vec<SecretName> = give_up_the_name(folder, &here)?;
        tell_what_needs_a_new_value(&closed);
        write_down(folder, lock(folder, &here, &TheKey::new_random(), to)?)?;
    }
    lock_all(folder, to)?;
    if keys.kind_of(&copied)?.is_none() {
        make_the_one_with_a_copy(folder, &copied)?;
    }
    return Ok(());
}

/// What:
/// Locks every master key that stays here again,
/// if they are not locked as they should be.
/// Why:
/// The person may have chosen another lock,
/// or the computer has a chip now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockAll(folder: TheFolder, to: LockTo): void
/// ```
fn lock_all(
    folder: &TheFolder,
    to: LockTo,
) -> Result<(), String> {
    let wanted: Locked = Locked::AsChosen(to);
    let mut present: Option<Locked> = Locked::read(&folder.at(folder_files::HOW_LOCKED));
    if present != Some(wanted) {
        for name in keys_in(folder).of_kind(Kind::OnlyHere)? {
            match open_one(folder, &name) {
                Ok(key) => present = Some(lock(folder, &name, &key, to)?),
                Err(problem) => remark(&format!("secret: {problem}")),
            }
        }
        if let Some(locked) = present {
            write_down(folder, locked)?;
        }
    }
    if let Some(warning) = present.and_then(Locked::warning) {
        say(&format!("Please note: {warning}"));
        say("");
    }
    return Ok(());
}

/// What:
/// Makes the master key that a person keeps a copy of.
/// If secrets wait for an old one,
/// it says how to bring that back.
/// Why:
/// A new one could not open any of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheOneWithACopy(folder: TheFolder, name: MasterKeyName): void
/// ```
fn make_the_one_with_a_copy(
    folder: &TheFolder,
    name: &MasterKeyName,
) -> Result<(), String> {
    let mut waiting: Vec<String> = Vec::new();
    for (secret, master) in in_words(secrets_in(folder).what_is_there())?.locked_with {
        if master == *name {
            waiting.push(secret.to_string());
        }
    }
    if waiting.is_empty() {
        return put(
            &keys_in(folder).path_of(name, Kind::WithACopy),
            TheKey::new_random().to_text().as_bytes(),
            A_KEY,
        );
    }
    say(&format!(
        "Please note: the master key {name} is missing, and these secrets need it: {}. Put the line from your copy into ~/.config/secret/master-keys/{name}.key, which needs sudo.",
        waiting.join(", ")
    ));
    return Ok(());
}

/// What:
/// Makes the single key of an older version the one of this computer.
/// The old file goes last.
/// Why:
/// If the computer stops in between,
/// the next installation does the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeOverTheOldKey(folder: TheFolder, here: MasterKeyName, to: LockTo): void
/// ```
fn take_over_the_old_key(
    folder: &TheFolder,
    here: &MasterKeyName,
    to: LockTo,
) -> Result<(), String> {
    let path: PathBuf = folder.at(folder_files::OLD_KEY);
    let text: Zeroizing<String> = match fs::read_to_string(&path) {
        Ok(text) => Zeroizing::new(text),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(problem) => return Err(format!("the old key cannot be read: {problem}")),
    };
    let old: TheKey = match TheKey::from_text(&text) {
        Ok(old) => old,
        Err(problem) => return Err(problem.to_string()),
    };
    if keys_in(folder).kind_of(here)?.is_some()
        && *open_one(folder, here)?.to_text() != *old.to_text()
    {
        return Err(format!(
            "there is a master key {here} already, and ~/.config/secret/key is another one; move that file away and try again"
        ));
    }
    write_down(folder, lock(folder, here, &old, to)?)?;
    in_words(secrets_in(folder).name_the_master_key_of_older_files(here))?;
    if let Err(problem) = fs::remove_file(&path) {
        return Err(format!("the old key cannot be removed: {problem}"));
    }
    return Ok(());
}

/// What:
/// Makes room for a new master key of this name.
/// The old file is kept under another name,
/// and so are the secrets that it locks.
/// Why:
/// When a setting of the BIOS is changed back,
/// the old one opens again and its secrets with it.
/// The secrets go first,
/// so that after a power loss this can be done again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveUpTheName(folder: TheFolder, name: MasterKeyName): SecretName[]
/// ```
pub fn give_up_the_name(
    folder: &TheFolder,
    name: &MasterKeyName,
) -> Result<Vec<SecretName>, String> {
    let keys: FolderOfMasterKeys = keys_in(folder);
    let lost: MasterKeyName = keys.name_for_a_lost_one(name)?;
    let closed: Vec<SecretName> = in_words(secrets_in(folder).call_the_master_key(name, &lost))?;
    let renamed: io::Result<()> = fs::rename(
        keys.path_of(name, Kind::OnlyHere),
        keys.path_of(&lost, Kind::Lost),
    );
    return match renamed {
        Ok(()) => Ok(closed),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => Ok(closed),
        Err(problem) => Err(format!(
            "the master key {name} cannot be set aside: {problem}"
        )),
    };
}

/// Names the secrets that cannot be opened any more.
pub fn tell_what_needs_a_new_value(closed: &[SecretName]) {
    if closed.is_empty() {
        return;
    }
    say("These secrets need a new value, because their master key is lost. Type for each:");
    for name in closed {
        say(&format!("  secret set {name}"));
    }
    say("");
}

/// What:
/// Makes another master key.
/// Why:
/// Some people want to keep more things apart than two master keys can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeAnother(folder: TheFolder, name: MasterKeyName, kind: Kind): void
/// ```
pub fn make_another(
    folder: &TheFolder,
    name: &MasterKeyName,
    kind: Kind,
) -> Result<(), String> {
    let keys: FolderOfMasterKeys = keys_in(folder);
    if keys.kind_of(name)?.is_some() {
        return Err(format!("there is a master key {name} already"));
    }
    let key: TheKey = TheKey::new_random();
    if kind == Kind::OnlyHere {
        lock(folder, name, &key, chosen_before(folder))?;
        return Ok(());
    }
    return put(&keys.path_of(name, kind), key.to_text().as_bytes(), A_KEY);
}

/// The number of this start of the computer.
fn this_start() -> Result<String, String> {
    return match fs::read_to_string(THIS_START) {
        Ok(text) => Ok(text),
        Err(problem) => Err(format!("{THIS_START} cannot be read: {problem}")),
    };
}

/// What:
/// Leaves the chip out of the lock until the computer starts the next time.
/// The answer is whether it was a part of the lock.
/// The note about it comes first.
/// Why:
/// A BIOS update may clear the chip.
/// With the note first,
/// the chip comes back also after a power loss in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheChipOut(folder: TheFolder): boolean
/// ```
pub fn leave_the_chip_out(folder: &TheFolder) -> Result<bool, String> {
    let locked: Option<Locked> = Locked::read(&folder.at(folder_files::HOW_LOCKED));
    if !locked.is_some_and(Locked::uses_the_chip) {
        return Ok(false);
    }
    put(
        &folder.at(folder_files::CHIP_LEFT_OUT),
        this_start()?.as_bytes(),
        FOR_EVERYONE,
    )?;
    for name in keys_in(folder).of_kind(Kind::OnlyHere)? {
        let key: TheKey = open_one(folder, &name)?;
        put_locked(folder, &name, &key, &TO_THE_DISK)?;
    }
    return Ok(true);
}

/// What:
/// Locks to the chip again if it was left out before this start of the computer.
/// Why:
/// Nobody should have to remember a second command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockToTheChipAgain(folder: TheFolder): void
/// ```
fn lock_to_the_chip_again(folder: &TheFolder) -> Result<(), String> {
    let note: PathBuf = folder.at(folder_files::CHIP_LEFT_OUT);
    let since: String = match fs::read_to_string(&note) {
        Ok(since) => since,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(problem) => return Err(format!("{} cannot be read: {problem}", note.display())),
    };
    if since == this_start()? {
        return Ok(());
    }
    for name in keys_in(folder).of_kind(Kind::OnlyHere)? {
        let key: TheKey = open_one(folder, &name)?;
        write_down(folder, lock(folder, &name, &key, chosen_before(folder))?)?;
    }
    return match fs::remove_file(&note) {
        Ok(()) => Ok(()),
        Err(problem) => Err(format!("{} cannot be removed: {problem}", note.display())),
    };
}

/// What:
/// Opens every master key for the service,
/// right before it starts.
/// One that does not open is left out.
/// Why:
/// systemd could open them itself,
/// but then the service would not start at all when one of them does not open.
/// The files are in memory,
/// belong to the service alone,
/// and it removes them as soon as it has read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverMasterKeys(person: number, target: string): void
/// ```
pub fn hand_over_master_keys(
    person: u32,
    target: &Path,
) -> Result<i32, String> {
    let folder: TheFolder = open_the_folder_of(&Person::with_number(person)?)?;
    if let Err(problem) = lock_to_the_chip_again(&folder) {
        remark(&format!("secret: {problem}"));
    }
    let owner: u32 = match fs::metadata(target) {
        Ok(details) => details.uid(),
        Err(problem) => return Err(format!("{} cannot be used: {problem}", target.display())),
    };
    let found = in_words(secrets_in(&folder).what_is_there())?;
    let used: Vec<MasterKeyName> = found.locked_with.into_values().collect();
    for (name, kind) in keys_in(&folder).what_is_there()? {
        // A lost one is tried only as long as a secret still waits for it.
        if kind == Kind::Lost && !used.contains(&name) {
            continue;
        }
        let key: TheKey = match open_one(&folder, &name) {
            Ok(key) => key,
            Err(problem) => {
                if kind != Kind::Lost {
                    remark(&format!("secret: {problem}"));
                }
                continue;
            }
        };
        let path: PathBuf = target.join(name.as_text());
        put(&path, key.to_text().as_bytes(), A_KEY)?;
        if let Err(problem) = chown(&path, Some(owner), None) {
            return Err(format!(
                "{} cannot be handed over: {problem}",
                path.display()
            ));
        }
    }
    return Ok(0);
}

/// Ends the service of a person.
/// The next program that needs it starts it again,
/// with the master keys that are there then.
pub fn let_the_service_start_again(person: u32) -> Result<(), String> {
    tell(
        "systemctl",
        &[
            "--no-ask-password",
            "stop",
            &format!("{}.service", unit_of(person)),
        ],
    )?;
    return Ok(());
}

/// Turns a problem with a secret into its words.
fn in_words<T>(
    result: Result<T, crate::keeping_secrets_in_files::one_file_for_each_secret::SecretProblem>
) -> Result<T, String> {
    return match result {
        Ok(value) => Ok(value),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // master_keys_on_this_computer.unit.test.ts
/// ```
#[cfg(test)]
#[path = "master_keys_on_this_computer_tests.rs"]
mod tests;
