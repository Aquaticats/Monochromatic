//! What:
//!  The one place a guest driver takes the machine its guest lives on from:
//!  each backend's `mvm` words,
//!  hostname form,
//!  root words,
//!  shared folder,
//!  push destination and optional shared-folder instruction,
//!  plus the virtual provider record read.
//! Why:
//!  The TypeScript module `mvm-guest-backend.ts` gives every guest step the
//!  same answer for the backend it drives and refuses a run that names none.
//!  Keeping the records typed and the reads parameterized lets the eventual
//!  Rust runner pass its own command line,
//!  environment and home folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type GuestBackendKind = 'beam' | 'gcloud' | 'libvirt' | 'local-beam-gcloud' | 'ovh';
//! export type GuestBackend = { kind, mvmArgumentWords, ... };
//! ```

/// Import `Path` and `PathBuf` for virtual provider record paths.
/// What:
///     `Path` is a borrowed filesystem path view and `PathBuf` owns one
///     (siblings `String` would lose platform path handling and `&str`
///     would not own a constructed path).
/// Why:
///     The provider record folder and record file are filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import `read_to_string` for reading one provider record file.
/// What:
///     `std::fs::read_to_string` reads a whole UTF-8 text file (sibling
///     `read` returns bytes and `File::open` needs separate reads).
/// Why:
///     A provider record is one small JSON text file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs::read_to_string;

/// What:
///  The environment variable `mvm` reads when no `--backend` word is given
///  (`package/mvm/cli/src/backend/registry.ts`,
///  `BACKEND_ENV_VAR`).
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation for one constant).
/// Why:
///  A run's own word and this variable decide the backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const GUEST_BACKEND_ENV_VAR = 'MVM_BACKEND';
/// ```
pub const GUEST_BACKEND_ENV_VAR: &str = "MVM_BACKEND";

/// What:
///  The word a driver's own command line gives the backend on.
///  `&'static str` is baked into the executable (sibling `String` would
///  allocate for one constant).
/// Why:
///  Both the flag scan and the backend lookup use this spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACKEND_FLAG = '--backend';
/// ```
pub const BACKEND_FLAG_WORD: &str = "--backend";

/// What:
///  The environment variable `mvm` reads to move the virtual provider's
///  record folder (`package/mvm/cli/src/backend/provider-record-types.ts`,
///  `PROVIDER_RECORDS_DIR_ENV`).
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation).
/// Why:
///  The caller passes this value and the home folder explicitly to the pure
///  folder builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_RECORDS_DIR_ENV = 'MVM_PROVIDER_RECORDS_DIR';
/// ```
pub const PROVIDER_RECORDS_DIR_ENV: &str = "MVM_PROVIDER_RECORDS_DIR";

/// What:
///  The folders of the virtual provider's record folder below the home when
///  the environment names no other (`package/mvm/cli/src/config.ts`,
///  `DATA_DIR`).
///  A borrowed slice of static `&str` parts (sibling `Vec<String>` would
///  allocate on every read).
/// Why:
///  The default record folder is one fixed path under the account's home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_RECORDS_FOLDER_PARTS = ['.local', 'share', 'mvm', 'provider-records'];
/// ```
const PROVIDER_RECORDS_FOLDER_PARTS: [&str; 4] =
    [".local", "share", "mvm", "provider-records"];

/// What:
///  The home of the account a cloud Ubuntu image logs in as;
///  `/root` is not
///  writable by that account,
///  so a pushed file and a copied-out log live
///  here.
///  `&'static str` is baked into the executable (sibling `String`
///  would own an allocation).
/// Why:
///  The shared-folder instruction and cloud account name use this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UBUNTU_ACCOUNT = 'ubuntu';
/// ```
const UBUNTU_ACCOUNT: &str = "ubuntu";

/// What:
///  The folder inside the guest every pushed file lands in,
///  and the one a
///  libvirt guest mounts its virtiofs share at.
///  `&'static str` is baked into the executable (sibling `String` would own
///  an allocation).
/// Why:
///  Every backend's shared folder and non-libvirt push destination use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_FOLDER = '/mnt/shared';
/// ```
const SHARED_FOLDER: &str = "/mnt/shared";

/// What:
///  The argument words every backend's `create` step passes so the guest
///  gets a kernel of its own and its kernel modules.
///  A borrowed slice of static `&str` words (sibling `Vec<String>` would
///  allocate on each backend construction).
/// Why:
///  Every guest of this package needs a virtual machine,
///  never a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VM_NEED_WORDS = ['--needs-vm', 'kernel-modules'];
/// ```
const GUEST_VM_NEED_WORDS: [&str; 2] = ["--needs-vm", "kernel-modules"];

/// What:
///  The words that ask for root on a backend reached over SSH as the
///  image's own account.
///  A borrowed slice of static `&str` words (sibling `Vec<String>` would
///  allocate on each backend construction).
/// Why:
///  A rented guest's service manager accepts a reboot only through `sudo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOT_WORDS_OVER_SSH = ['sudo', '--non-interactive', '--'];
/// ```
const ROOT_WORDS_OVER_SSH: [&str; 3] = ["sudo", "--non-interactive", "--"];

/// What:
///  The command a guest runs to make its shared folder when the backend
///  mounts none there.
///  A borrowed slice of static `&str` words (sibling `Vec<String>` would
///  allocate on each backend construction).
/// Why:
///  Every SSH-backed provider's guest and pushes need the folder owned by
///  the account every push and pull runs as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAKES_SHARED_FOLDER = ['install', '--directory', '--owner', 'ubuntu', '--group', 'ubuntu', '--mode', '0755', '/mnt/shared'];
/// ```
const MAKES_SHARED_FOLDER: [&str; 9] = [
    "install",
    "--directory",
    "--owner",
    UBUNTU_ACCOUNT,
    "--group",
    UBUNTU_ACCOUNT,
    "--mode",
    "0755",
    SHARED_FOLDER,
];

/// What:
///  The backends a guest driver can drive a machine on.
///  This enum lists only the kinds this package's steps run on (sibling
///  string constants could hold a typo and a new kind would need every call
///  site updated).
/// Why:
///  Matching on a closed enum keeps backend differences visible and typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestBackendKind = 'beam' | 'gcloud' | 'libvirt' | 'local-beam-gcloud' | 'ovh';
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum GuestBackendKind {
    /// What:
    ///  The rented Beam backend;
    ///  its `mvm` commands start as root and the
    ///  account is reached with `runuser`.
    /// Why:
    ///  Beam runs the guest command as root,
    ///  so a root step asks for no
    ///  root words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'beam'
    /// ```
    Beam,
    /// What:
    ///  The Google Compute Engine backend,
    ///  reached over SSH as `ubuntu`.
    /// Why:
    ///  Its guest commands ask for root with `sudo --non-interactive --`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'gcloud'
    /// ```
    Gcloud,
    /// What:
    ///  The local libvirt backend,
    ///  whose guest agent already runs as root
    ///  and whose virtiofs share is mounted at `/mnt/shared`.
    /// Why:
    ///  Its hostname is the run's name and its push destination is
    ///  `/shared/<file>`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'libvirt'
    /// ```
    Libvirt,
    /// What:
    ///  The virtual provider that lands on libvirt,
    ///  Beam or Google Cloud and
    ///  records which concrete provider made each machine.
    /// Why:
    ///  Its hostname depends on the provider record,
    ///  and its launcher runs
    ///  as root while only the action script drops.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'local-beam-gcloud'
    /// ```
    LocalBeamGcloud,
    /// What:
    ///  The OVHcloud backend,
    ///  reached over SSH as the image's own account.
    /// Why:
    ///  Its guest commands ask for root with `sudo --non-interactive --`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'ovh'
    /// ```
    Ovh,
}

/// What:
///  Every backend kind in the order the TypeScript module lists them.
///  A borrowed slice of the enum values (sibling `Vec` would allocate on
///  every read).
/// Why:
///  Error messages and the backend table use one stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KINDS = ['libvirt', 'beam', 'ovh', 'gcloud', 'local-beam-gcloud'];
/// ```
pub const ALL_GUEST_BACKEND_KINDS: [GuestBackendKind; 5] = [
    GuestBackendKind::Libvirt,
    GuestBackendKind::Beam,
    GuestBackendKind::Ovh,
    GuestBackendKind::Gcloud,
    GuestBackendKind::LocalBeamGcloud,
];

/// What:
///  The spelling of one backend kind;
///  `&'static str` is baked into the
///  executable (sibling `String` would allocate on each comparison).
/// Why:
///  `--backend` words,
///  hostnames and error messages need the kind's word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindWord(kind: GuestBackendKind): string { ... }
/// ```
pub fn kind_word(kind: GuestBackendKind) -> &'static str {
    // What: `match kind` maps each enum variant to its word.
    // Why: One place owns the spelling of every kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kind;
    // ```
    match kind {
        // What: `GuestBackendKind::Beam` is the Beam variant.
        // Why: Its word is `beam`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'beam': return 'beam';
        // ```
        GuestBackendKind::Beam => return "beam",
        // What: `GuestBackendKind::Gcloud` is the Compute Engine variant.
        // Why: Its word is `gcloud`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'gcloud': return 'gcloud';
        // ```
        GuestBackendKind::Gcloud => return "gcloud",
        // What: `GuestBackendKind::Libvirt` is the local variant.
        // Why: Its word is `libvirt`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'libvirt': return 'libvirt';
        // ```
        GuestBackendKind::Libvirt => return "libvirt",
        // What: `GuestBackendKind::LocalBeamGcloud` is the virtual
        // provider variant.
        // Why: Its word is `local-beam-gcloud`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'local-beam-gcloud': return 'local-beam-gcloud';
        // ```
        GuestBackendKind::LocalBeamGcloud => return "local-beam-gcloud",
        // What: `GuestBackendKind::Ovh` is the OVHcloud variant.
        // Why: Its word is `ovh`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'ovh': return 'ovh';
        // ```
        GuestBackendKind::Ovh => return "ovh",
    }
}

/// What:
///  Whether `value` names a backend a guest driver can drive.
///  `&str` borrows the candidate word for this test only (sibling `String`
///  would force allocation).
/// Why:
///  A run's chosen word must be one of the five kinds before a backend is
///  returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isGuestBackendKind(value: string): value is GuestBackendKind {
///   return Object.hasOwn(GUEST_BACKENDS, value);
/// }
/// ```
pub fn is_guest_backend_kind(value: &str) -> bool {
    // What: `ALL_GUEST_BACKEND_KINDS.iter().any(...)` tests every kind word
    // against the candidate.
    // Why: A closed set of words decides membership.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return KINDS.includes(value);
    // ```
    return ALL_GUEST_BACKEND_KINDS
        .iter()
        .any(|kind| return kind_word(*kind) == value);
}

/// What:
///  Parse one backend kind word.
///  `&str` borrows the word and returns an owned enum copy (sibling
///  `Result` would carry an error channel not needed when matching words).
/// Why:
///  Resolution needs the enum from the run's chosen word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindOf(value: string): GuestBackendKind | undefined { ... }
/// ```
pub fn kind_of(value: &str) -> Option<GuestBackendKind> {
    // What: `ALL_GUEST_BACKEND_KINDS.iter().copied().find(...)` returns the
    // first matching kind or `None`.
    // Why: The kinds are unique so one comparison per kind suffices.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return KINDS.find((kind) => kind === value);
    // ```
    return ALL_GUEST_BACKEND_KINDS
        .iter()
        .copied()
        .find(|kind| return kind_word(*kind) == value);
}

/// What:
///  One backend as every guest step needs it:
///  its kind,
///  the words that
///  select it on `mvm`,
///  the words for a machine-only create,
///  its hostname rule,
///  its root words,
///  its shared folder,
///  its optional shared-folder
///  instruction,
///  whether commands start as root and optional action words.
///  All text lists own `String` values because a record is built per call
///  and later compared or joined (sibling `&str` would borrow static words
///  but cannot hold arbitrary lists without lifetime parameters).
/// Why:
///  A guest step reads one record instead of repeating backend differences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestBackend = {
///   kind: GuestBackendKind;
///   mvmArgumentWords: readonly string[];
///   createMachineKindWords: readonly string[];
///   hostnameOf: (name: string) => string;
///   rootWords: readonly string[];
///   guestSharedFolder: string;
///   pushDestinationOf: (file: string) => string;
///   makesTheSharedFolder?: readonly string[];
///   commandsRunAsRoot?: boolean;
///   actionWords?: readonly string[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuestBackend {
    /// What:
    ///  The kind this record answers for;
    ///  `GuestBackendKind` is the closed
    ///  enum (sibling `String` could hold a typo).
    /// Why:
    ///  Callers branch on the concrete backend.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly kind: GuestBackendKind;
    /// ```
    pub kind: GuestBackendKind,
    /// What:
    ///  The words that select this backend on every `mvm` a driver starts;
    ///  `Vec<String>` owns two words (sibling `&'static [&'static str]`
    ///  could not hold a dynamic future spelling).
    /// Why:
    ///  Every `mvm` call names the backend so no inherited variable decides.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly mvmArgumentWords: readonly string[];
    /// ```
    pub mvm_argument_words: Vec<String>,
    /// What:
    ///  The words that declare the guest needs only a virtual machine meets;
    ///  `Vec<String>` owns the flag pair (sibling `&'static [&'static str]`
    ///  would tie the struct to static storage).
    /// Why:
    ///  A create runs on a virtual machine and never in a container.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly createMachineKindWords: readonly string[];
    /// ```
    pub create_machine_kind_words: Vec<String>,
    /// What:
    ///  What a guest command that must run as root is started with,
    ///  empty on a backend whose command already runs as root;
    ///  `Vec<String>` owns an empty or three-word list (sibling `Option<Vec<String>>` would
    ///  duplicate the empty case).
    /// Why:
    ///  A rented guest's reboot and root steps need `sudo` words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly rootWords: readonly string[];
    /// ```
    pub root_words: Vec<String>,
    /// What:
    ///  The folder inside the guest every pushed file lands in and every
    ///  pulled log is read from;
    ///  `String` owns the folder text (sibling
    ///  `&'static str` would fix it to one static word).
    /// Why:
    ///  Detached script paths and pushes name this folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly guestSharedFolder: string;
    /// ```
    pub guest_shared_folder: String,
    /// What:
    ///  The command a guest runs to make that folder,
    ///  absent when the
    ///  backend already mounts it there;
    ///  `Option<Vec<String>>` models the
    ///  absent optional instruction (sibling `Vec<String>` cannot express
    ///  absent versus empty).
    /// Why:
    ///  An SSH-backed guest has no share and must make the folder once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly makesTheSharedFolder?: readonly string[];
    /// ```
    pub makes_the_shared_folder: Option<Vec<String>>,
    /// What:
    ///  Whether every guest command already starts as root;
    ///  `Option<bool>` keeps absent distinct from explicit false (sibling `bool` would
    ///  collapse the TypeScript's absent property).
    /// Why:
    ///  Beam and the virtual provider need only the action script to drop
    ///  to the account.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly commandsRunAsRoot?: boolean;
    /// ```
    pub commands_run_as_root: Option<bool>,
    /// What:
    ///  Words that run one command as the machine's account when they
    ///  differ from the launcher's root words;
    ///  `Option<Vec<String>>` models an optional override (sibling `Vec<String>` cannot say absent).
    /// Why:
    ///  A backend whose commands already run as root can give the action
    ///  script its own account words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly actionWords?: readonly string[];
    /// ```
    pub action_words: Option<Vec<String>>,
}

/// What:
///  `GuestBackend::push_destination_of` gives the path `mvm push` is given
///  for one file,
///  whose base name is what the guest reads.
///  `file: &str` borrows the base name and returns an owned path `String`
///  because the path is built by joining folder and name (sibling `&str`
///  would borrow the backend's folder only until the backend drops).
/// Why:
///  libvirt's share keeps only the base name under `/shared`,
///  while every other backend writes the absolute path under `/mnt/shared`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushDestinationOf(file: string): string
/// ```
impl GuestBackend {
    /// What:
    ///  The path `mvm push` is given for one file;
    ///  `file` is borrowed and
    ///  the result is an owned `String`.
    /// Why:
    ///  Each backend's push mechanism expects its own destination shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// libvirt: return `/shared/${file}`;
    /// others: return `/mnt/shared/${file}`;
    /// ```
    pub fn push_destination_of(&self, file: &str) -> String {
        // What: `match self.kind` branches on the concrete backend.
        // Why: Only libvirt renames the share path to `/shared`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'libvirt') return `/shared/${file}`;
        // ```
        match self.kind {
            // What: `GuestBackendKind::Libvirt` is the share backend.
            // Why: Its share mounts at `/shared` and keeps only the file
            // name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'libvirt': return `/shared/${file}`;
            // ```
            GuestBackendKind::Libvirt => {
                // What: `format!` builds `/shared/` plus the file name.
                // Why: The virtiofs share keeps only the file name.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return '/shared/' + file;
                // ```
                return format!("/shared/{file}");
            }
            // What: `_` is every other backend kind (Beam, Gcloud, Ovh and
            // LocalBeamGcloud).
            // Why: They write the absolute path under `/mnt/shared`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: return `${SHARED_FOLDER}/${file}`;
            // ```
            _ => {
                // What: `format!` builds `/mnt/shared/` plus the file name.
                // Why: Those backends write the absolute path they are given.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return '/mnt/shared/' + file;
                // ```
                return format!("{SHARED_FOLDER}/{file}");
            }
        }
    }

    /// What:
    ///  The hostname a guest made under `name` answers on,
    ///  for a concrete
    ///  backend or the virtual provider with no recorded concrete provider;
    ///  `name` is borrowed and the result is an owned `String`.
    /// Why:
    ///  Guest command lines check the guest's own hostname before running a
    ///  script.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hostnameOf(name: string): string
    /// ```
    pub fn hostname_of(&self, name: &str) -> String {
        if self.kind == GuestBackendKind::LocalBeamGcloud {
            return hostname_from_machine_record(name);
        }
        return self.hostname_of_with_provider(name, "");
    }

    /// What:
    ///  The hostname for one guest,
    ///  using the concrete provider word read
    ///  from a virtual provider record;
    ///  `name` and `provider` are borrowed
    ///  and the result is an owned `String`.
    /// Why:
    ///  A libvirt machine made by the virtual provider answers the run's
    ///  name while Beam and Google Cloud answer `mvm-<name>`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hostnameOf(name: string): string {
    ///   if (kind !== 'local-beam-gcloud') return kind === 'libvirt' ? name : `mvm-${name}`;
    ///   return virtualGuestHostnameOf({ name, provider: recordedProviderOf({ name }) });
    /// }
    /// ```
    pub fn hostname_of_with_provider(&self, name: &str, provider: &str) -> String {
        // What: `match self.kind` selects libvirt's bare name, the virtual
        // provider's recorded-provider rule and the cloud `mvm-` form.
        // Why: Each backend's cloud-init or provider names the machine
        // differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (kind === 'libvirt') return name;
        // if (kind === 'local-beam-gcloud') return virtualGuestHostnameOf({ name, provider });
        // return `mvm-${name}`;
        // ```
        match self.kind {
            // What: `GuestBackendKind::Libvirt` names the guest as the run
            // named it.
            // Why: `mvm`'s cloud-init seed sets that hostname.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'libvirt': return name;
            // ```
            GuestBackendKind::Libvirt => {
                // What: `name.to_owned()` copies the borrowed name into an
                // owned String.
                // Why: The caller keeps the hostname after this call.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return name;
                // ```
                return name.to_owned();
            }
            // What: `GuestBackendKind::LocalBeamGcloud` reads the virtual
            // provider's concrete provider word.
            // Why: Only the record tells whether the machine is libvirt or a
            // cloud instance.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 'local-beam-gcloud': return virtualGuestHostnameOf({ name, provider });
            // ```
            GuestBackendKind::LocalBeamGcloud => {
                // What: `virtual_guest_hostname_of(name, provider)` applies
                // the libvirt-or-cloud rule.
                // Why: A libvirt record answers the run's name and any other
                // record answers `mvm-<name>`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return virtualGuestHostnameOf({ name, provider });
                // ```
                return virtual_guest_hostname_of(name, provider);
            }
            // What: `_` is every concrete cloud backend kind.
            // Why: Beam, Google Cloud and OVH prefix the instance name with
            // `mvm-`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: return `mvm-${name}`;
            // ```
            _ => {
                // What: `format!` prefixes the name with `mvm-`.
                // Why: Those providers name the instance `mvm-<name>` and
                // its hostname is that instance name.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return 'mvm-' + name;
                // ```
                return format!("mvm-{name}");
            }
        }
    }
}

/// What:
///  Convert a slice of static words into an owned `Vec<String>`.
///  `words: &[&str]` borrows the static words (sibling `Vec<String>`
///  parameter would force callers to allocate first);
///  the returned `Vec<String>` owns one String per word.
/// Why:
///  The backend records own their word lists and callers compare them as
///  Strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (list: readonly string[]): string[] => [...list];
/// ```
fn words_of(words: &[&str]) -> Vec<String> {
    // What: `.iter().map(|word| return word.to_string()).collect()` copies
    // every borrowed word into an owned `String` list.
    // Why: The record owns its words after construction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...list];
    // ```
    return words
        .iter()
        .map(|word| return word.to_string())
        .collect();
}

/// What:
///  Build the backend record for one kind.
///  `kind: GuestBackendKind` is a small enum copy (sibling `&GuestBackendKind`
///  would borrow for one call only);
///  the returned `GuestBackend` owns all
///  its words and folder text.
/// Why:
///  Every caller that needs a backend's facts asks this one table-like
///  builder,
///  which matches `GUEST_BACKENDS` in the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestBackendOf(kind: GuestBackendKind): GuestBackend
/// ```
pub fn guest_backend_of(kind: GuestBackendKind) -> GuestBackend {
    // What: The words that select one backend are always `--backend` plus
    // the kind's word, built by `select_words`.
    // Why: Every `mvm` call names the same backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const select = ['--backend', kindWord(kind)];
    // ```
    let select: Vec<String> = select_words(kind);
    // What: The machine-need words come from the static pair.
    // Why: Every backend's create asks for a virtual machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const machineKind = [...GUEST_VM_NEED_WORDS];
    // ```
    let machine_kind: Vec<String> = words_of(&GUEST_VM_NEED_WORDS);
    // What: `match kind` fills the differing fields per backend.
    // Why: Hostname, root words, push rule and folder instruction differ by
    // backend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (kind) { ... }
    // ```
    match kind {
        // What: `GuestBackendKind::Libvirt` is the local share backend.
        // Why: It needs no root words, no folder maker and uses `/shared`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // libvirt: { rootWords: [], makesTheSharedFolder: undefined, ... }
        // ```
        GuestBackendKind::Libvirt => {
            // What: Return the libvirt record with the shared folder text and
            // no folder maker or action override.
            // Why: `mvm create` mounts the virtiofs share itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'libvirt', mvmArgumentWords: select, createMachineKindWords: machineKind, rootWords: [], guestSharedFolder: '/mnt/shared', makesTheSharedFolder: undefined, commandsRunAsRoot: undefined, actionWords: undefined };
            // ```
            return GuestBackend {
                kind,
                mvm_argument_words: select,
                create_machine_kind_words: machine_kind,
                root_words: Vec::new(),
                guest_shared_folder: String::from(SHARED_FOLDER),
                makes_the_shared_folder: None,
                commands_run_as_root: None,
                action_words: None,
            };
        }
        // What: `GuestBackendKind::Beam` is the rented Beam backend.
        // Why: Its commands start as root and its shared folder is made once
        // under `ubuntu`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // beam: { rootWords: [], makesTheSharedFolder: MAKES_SHARED_FOLDER, commandsRunAsRoot: true, ... }
        // ```
        GuestBackendKind::Beam => {
            // What: `words_of(&MAKES_SHARED_FOLDER)` owns the folder-making
            // instruction.
            // Why: A push to Beam needs `/mnt/shared` made under `ubuntu`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // makesTheSharedFolder: [...MAKES_SHARED_FOLDER];
            // ```
            let makes_folder: Vec<String> = words_of(&MAKES_SHARED_FOLDER);
            // What: Return the Beam record with explicit root-command and
            // folder instructions.
            // Why: Beam's `vm exec` starts as root, so only the action drops.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'beam', mvmArgumentWords: select, createMachineKindWords: machineKind, rootWords: [], guestSharedFolder: SHARED_FOLDER, makesTheSharedFolder: makes_folder, commandsRunAsRoot: true, actionWords: undefined };
            // ```
            return GuestBackend {
                kind,
                mvm_argument_words: select,
                create_machine_kind_words: machine_kind,
                root_words: Vec::new(),
                guest_shared_folder: String::from(SHARED_FOLDER),
                makes_the_shared_folder: Some(makes_folder),
                commands_run_as_root: Some(true),
                action_words: None,
            };
        }
        // What: `GuestBackendKind::Ovh`, `Gcloud` and `LocalBeamGcloud`
        // share the SSH root words and folder maker.
        // Why: Their guest commands run as the image's own account, which
        // needs `sudo` for root and a made shared folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ovh/gcloud/local-beam-gcloud: { rootWords: ROOT_WORDS_OVER_SSH, makesTheSharedFolder: MAKES_SHARED_FOLDER, ... }
        // ```
        _ => {
            // What: `words_of(&ROOT_WORDS_OVER_SSH)` owns the three root
            // words.
            // Why: A guest reached over SSH asks for root with `sudo`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rootWords: [...ROOT_WORDS_OVER_SSH];
            // ```
            let root: Vec<String> = words_of(&ROOT_WORDS_OVER_SSH);
            // What: `words_of(&MAKES_SHARED_FOLDER)` owns the folder-making
            // instruction.
            // Why: A guest without a mounted share must make `/mnt/shared`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // makesTheSharedFolder: [...MAKES_SHARED_FOLDER];
            // ```
            let makes_folder: Vec<String> = words_of(&MAKES_SHARED_FOLDER);
            // What: `kind == GuestBackendKind::LocalBeamGcloud` decides
            // whether the root-command flag is recorded as `Some(true)`.
            // Why: Only the virtual provider's commands always start as root
            // among these three.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const runsAsRoot = kind === 'local-beam-gcloud' ? true : undefined;
            // ```
            let runs_as_root: Option<bool> = if kind == GuestBackendKind::LocalBeamGcloud
            {
                // What: `Some(true)` marks explicit root-command behavior.
                // Why: The virtual provider always reaches a root launcher.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // commandsRunAsRoot: true;
                // ```
                Some(true)
            } else {
                // What: `None` leaves the flag absent for OVH and Google
                // Cloud.
                // Why: Their commands start as the image's own account.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // commandsRunAsRoot: undefined;
                // ```
                None
            };
            // What: Return the SSH-backed record with root words, shared
            // folder and folder maker.
            // Why: Every field is the one the TypeScript table holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind, mvmArgumentWords: select, createMachineKindWords: machineKind, rootWords: root, guestSharedFolder: SHARED_FOLDER, makesTheSharedFolder: makes_folder, commandsRunAsRoot: runsAsRoot, actionWords: undefined };
            // ```
            return GuestBackend {
                kind,
                mvm_argument_words: select,
                create_machine_kind_words: machine_kind,
                root_words: root,
                guest_shared_folder: String::from(SHARED_FOLDER),
                makes_the_shared_folder: Some(makes_folder),
                commands_run_as_root: runs_as_root,
                action_words: None,
            };
        }
    }
}

/// What:
///  Build the two words that select a backend on `mvm`.
///  `kind` is a small enum copy;
///  the returned `Vec<String>` owns the flag
///  and the kind word.
/// Why:
///  Every backend record needs `--backend <kind>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectWords(kind: GuestBackendKind): string[] { return [BACKEND_FLAG, kind]; }
/// ```
fn select_words(kind: GuestBackendKind) -> Vec<String> {
    // What: Build a two-element vector from the borrowed flag and kind word.
    // Why: The backend record owns its `mvmArgumentWords` list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [BACKEND_FLAG, kindWord(kind)];
    // ```
    return vec![
        BACKEND_FLAG_WORD.to_owned(),
        kind_word(kind).to_owned(),
    ];
}

/// What:
///  Every backend record a guest driver can drive,
///  in the kind order.
///  The returned `Vec<GuestBackend>` owns each record (sibling static
///  references would need once-locks or leaked memory).
/// Why:
///  Callers that print every kind or iterate all backends want one list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_BACKENDS = { libvirt: ..., beam: ..., ovh: ..., gcloud: ..., 'local-beam-gcloud': ... };
/// ```
pub fn all_guest_backends() -> Vec<GuestBackend> {
    // What: Map the ordered kind list through `guest_backend_of`.
    // Why: Every record is built from one table and stays in the same order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.values(GUEST_BACKENDS);
    // ```
    return ALL_GUEST_BACKEND_KINDS
        .iter()
        .copied()
        .map(|kind| return guest_backend_of(kind))
        .collect();
}

/// What:
///  The hostname a guest made by the virtual provider answers on,
///  from the concrete provider its record names;
///  both texts are borrowed and the
///  result is an owned `String`.
/// Why:
///  A libvirt guest's cloud-init names it the way the run named it,
///  while a Beam or Google Cloud guest answers `mvm-<name>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function virtualGuestHostnameOf({ name, provider }: { name: string; provider: string }): string {
///   return provider === 'libvirt' ? name : `mvm-${name}`;
/// }
/// ```
pub fn virtual_guest_hostname_of(name: &str, provider: &str) -> String {
    // What: `if provider == "libvirt"` selects the run's own name.
    // Why: A libvirt machine made by the virtual provider keeps its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (provider === 'libvirt') return name;
    // ```
    if provider == "libvirt" {
        // What: `name.to_owned()` copies the borrowed name into an owned
        // String.
        // Why: The caller keeps the hostname after this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return name;
        // ```
        return name.to_owned();
    }
    // What: `format!` builds `mvm-` followed by the name.
    // Why: Beam and Google Cloud answer the instance name `mvm-<name>`,
    // and an unknown provider falls back to the cloud form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `mvm-${name}`;
    // ```
    return format!("mvm-{name}");
}

/// What:
///  The folder holding the virtual provider's records,
///  from the override
///  value (when nonblank after trimming) or the account's home.
///  `home: &Path` and `override_value: Option<&str>` are borrowed inputs
///  (sibling owned values would force callers to copy them) and the result
///  is an owned `PathBuf`.
/// Why:
///  `mvm` moves its provider record folder through the environment,
///  and the eventual Rust runner passes that value and home explicitly instead of
///  reading process state inside a pure module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerRecordsFolder(): string {
///   const override = (process.env.MVM_PROVIDER_RECORDS_DIR ?? '').trim();
///   if (override !== '') return override;
///   return join(homedir(), '.local', 'share', 'mvm', 'provider-records');
/// }
/// ```
pub fn provider_records_folder(home: &Path, override_value: Option<&str>) -> PathBuf {
    // What: `override_value.unwrap_or("").trim()` borrows the override text
    // with surrounding whitespace removed.
    // Why: An empty variable falls back to the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const override = (process.env.MVM_PROVIDER_RECORDS_DIR ?? '').trim();
    // ```
    let override_text: &str = override_value.unwrap_or("").trim();
    // What: `!override_text.is_empty()` checks whether the override names a
    // folder.
    // Why: Only a nonblank override moves the record folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (override !== '') return override;
    // ```
    if !override_text.is_empty() {
        // What: `PathBuf::from(override_text)` owns the override path.
        // Why: The caller receives a path it can join and pass to reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return override;
        // ```
        return PathBuf::from(override_text);
    }
    // What: `home.to_path_buf()` owns a copy of the borrowed home path.
    // Why: The returned path outlives the `home` borrow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = homedir();
    // ```
    let mut folder: PathBuf = home.to_path_buf();
    // What: `.push(part)` appends each record folder part in order.
    // Why: The default record folder is under the home's `.local/share/mvm`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of PROVIDER_RECORDS_FOLDER_PARTS) folder = join(folder, part);
    // ```
    for part in PROVIDER_RECORDS_FOLDER_PARTS {
        // What: `folder.push(part)` mutates the owned path by adding one
        // component.
        // Why: One component per folder name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // folder = join(folder, part);
        // ```
        folder.push(part);
    }
    // What: Return the owned default path.
    // Why: The caller reads the provider record under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder;
    // ```
    return folder;
}

/// A virtual guest may have been created since option parsing.
/// Resolve the hostname each time the driver prepares a command for that machine.
pub(crate) fn hostname_from_machine_record(name: &str) -> String {
    let override_value = std::env::var(PROVIDER_RECORDS_DIR_ENV).ok();
    let Some(home) = std::env::home_dir() else {
        if let Some(directory) = override_value.as_deref().map(str::trim).filter(|text| return !text.is_empty()) {
            return virtual_guest_hostname_of(name, &recorded_provider_of(name, Path::new(directory)));
        }
        return virtual_guest_hostname_of(name, "");
    };
    let records = provider_records_folder(&home, override_value.as_deref());
    return virtual_guest_hostname_of(name, &recorded_provider_of(name, &records));
}

/// Show which machine record could not be used without copying its contents into the log.
fn provider_diagnostic(path: &Path, reason: &dyn std::fmt::Display) {
    use std::io::Write as _;
    let _reported = writeln!(
        std::io::stderr().lock(),
        "the virtual provider record {} could not be read ({reason}). Using the cloud hostname until a readable record names the provider.",
        path.display()
    );
}

/// What:
///  The concrete provider a virtual machine's record names,
///  or empty text
///  when no readable record names one.
///  `name` is borrowed and `records_directory: &Path` is borrowed;
///  the returned `String` is the concrete provider word or `""`.
/// Why:
///  A guest step needs the concrete provider only to know the hostname the
///  guest answers on;
///  a missing,
///  malformed or unreadable record reads as
///  naming none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedProviderOf({ name, recordsDirectory }: { name: string; recordsDirectory?: string }): string {
///   const path = join(recordsDirectory, `${name}.json`);
///   try {
///     const parsed = JSON.parse(readFileSync(path, 'utf8'));
///     if (typeof parsed !== 'object' || parsed === null) return '';
///     if (!('provider' in parsed)) return '';
///     const { provider } = parsed;
///     return typeof provider === 'string' && VIRTUAL_PROVIDERS.has(provider) ? provider : '';
///   } catch (error) {
///     if (isMissingPathError(error)) return '';
///     console.error(`the virtual provider record ${path} could not be read: ${String(error)}`);
///     return '';
///   }
/// }
/// ```
pub fn recorded_provider_of(name: &str, records_directory: &Path) -> String {
    // What: `records_directory.join(format!("{name}.json"))` builds the one
    // record path for this machine.
    // Why: The virtual provider writes one JSON record per machine name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(recordsDirectory, `${name}.json`);
    // ```
    let path: PathBuf = records_directory.join(format!("{name}.json"));
    // What: `read_to_string(&path)` borrows the path and returns the file
    // text or an I/O error; match handles both branches (the Result branch).
    // Why: A missing, malformed or unreadable record all read as naming no
    // provider.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const text = readFileSync(path, 'utf8'); ... } catch (error) { ... }
    // ```
    let text: String = match read_to_string(&path) {
        // What: `Ok(contents)` binds the read file text.
        // Why: The record's JSON is parsed from the whole file text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(path, 'utf8');
        // ```
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return String::new(),
        Err(error) => {
            provider_diagnostic(&path, &error);
            return String::new();
        }
    };
    // What: `serde_json::from_str(&text)` borrows the JSON text and returns
    // a parsed `Value` or a parse error; match takes the value branch.
    // Why: A malformed record answers empty text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = JSON.parse(text);
    // ```
    let parsed: serde_json::Value = match serde_json::from_str(&text) {
        // What: `Ok(value)` binds the parsed JSON value.
        // Why: The provider field is read from the parsed object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = JSON.parse(text);
        // ```
        Ok(value) => value,
        Err(error) => {
            provider_diagnostic(&path, &error);
            return String::new();
        }
    };
    // What: `let Some(object) = parsed.as_object()` borrows the JSON object
    // when the value is an object (the Option branch).
    // Why: Arrays, strings and null name no provider field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof parsed !== 'object' || parsed === null) return '';
    // ```
    let Some(object) = parsed.as_object() else {
        // What: `String::new()` builds empty provider text.
        // Why: A non-object JSON value names no concrete provider.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return String::new();
    };
    // What: `object.get("provider")` borrows the optional provider value.
    // Why: Only a string provider the virtual provider knows names one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!('provider' in parsed)) return '';
    // ```
    let provider_value: Option<&serde_json::Value> = object.get("provider");
    // What: `.and_then(Value::as_str)` borrows the provider text when the
    // JSON value is a string.
    // Why: A null or number provider names no concrete provider.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof provider !== 'string') return '';
    // ```
    let provider_text: Option<&str> = provider_value.and_then(|value| return value.as_str());
    // What: `match provider_text` checks the string provider against the
    // three concrete providers.
    // Why: An unknown provider word reads as naming none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return provider === 'libvirt' || provider === 'beam' || provider === 'gcloud' ? provider : '';
    // ```
    match provider_text {
        // What: `Some("libvirt") | Some("beam") | Some("gcloud")` matches one
        // of the concrete providers the virtual provider can record.
        // Why: Those three are the concrete providers a virtual machine's
        // record can name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (VIRTUAL_PROVIDERS.has(provider)) return provider;
        // ```
        Some("libvirt") | Some("beam") | Some("gcloud") => {
            // What: `provider_text.unwrap_or("").to_owned()` copies the
            // matched provider text into an owned String.
            // Why: The caller receives the provider word after this call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return provider;
            // ```
            return provider_text.unwrap_or("").to_owned();
        }
        // What: `_` covers a missing, non-string or unknown provider.
        // Why: Only the three concrete provider words are valid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        _ => return String::new(),
    }
}

/// What:
///  The provider a machine's backend names for a line a person reads:
///  the concrete backend's own kind,
///  or the concrete provider the virtual
///  provider's record names when the backend is `local-beam-gcloud` and its
///  record is readable.
///  `backend: &GuestBackend` and `records_directory: &Path` are borrowed
///  and the result is an owned `String`.
/// Why:
///  A person reads which provider actually made a machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineProviderNameOf({ backend, name }: { backend: GuestBackend; name: string }): string {
///   if (backend.kind !== 'local-beam-gcloud') return backend.kind;
///   return recordedProviderOf({ name }) || backend.kind;
/// }
/// ```
pub fn machine_provider_name_of(
    backend: &GuestBackend,
    name: &str,
    records_directory: &Path,
) -> String {
    // What: `if backend.kind != GuestBackendKind::LocalBeamGcloud` checks
    // for every concrete backend.
    // Why: A concrete backend answers its own kind without reading a record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (backend.kind !== 'local-beam-gcloud') return backend.kind;
    // ```
    if backend.kind != GuestBackendKind::LocalBeamGcloud {
        // What: `kind_word(backend.kind).to_owned()` copies the backend's
        // kind word into an owned String.
        // Why: The caller prints the provider word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return backend.kind;
        // ```
        return kind_word(backend.kind).to_owned();
    }
    // What: `recorded_provider_of(name, records_directory)` returns the
    // record's concrete provider or empty text.
    // Why: The virtual provider's record names which provider made the
    // machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = recordedProviderOf({ name });
    // ```
    let recorded: String = recorded_provider_of(name, records_directory);
    // What: `!recorded.is_empty()` tests whether a provider was named.
    // Why: An unknown or missing record falls back to the backend's own kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (recorded) return recorded;
    // ```
    if !recorded.is_empty() {
        // What: Return the recorded provider word.
        // Why: It is the concrete provider the machine stands on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return recorded;
        // ```
        return recorded;
    }
    // What: `kind_word(backend.kind).to_owned()` copies the fallback kind
    // word into an owned String.
    // Why: A record that names no provider leaves the virtual provider's own
    // word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return backend.kind;
    // ```
    return kind_word(backend.kind).to_owned();
}
