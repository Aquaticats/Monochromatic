//! What:
//!  The backend-supplied words and folders the guest script helpers pass to `mvm`.
//! Why:
//!  Backend selection and hostname rules are outside this corpus;
//!  these helpers receive the resolved words as input and only place them in `mvm` argument arrays and path strings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GuestBackendWords = Pick<GuestBackend, 'mvmArgumentWords' | 'rootWords' | 'guestSharedFolder' | 'makesTheSharedFolder' | 'pushDestinationOf'>;
//! ```

/// How one backend's guest answers its own hostname check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestHostnameRule = { kind: 'the-name-itself' } | { kind: 'prefixed-with-mvm' } | { kind: 'from-provider'; provider: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuestHostnameRule {
    /// The guest answers the run's name itself.
    TheNameItself,
    /// The guest answers the run's name with `mvm-` in front.
    PrefixedWithMvm,
    /// A virtual provider record names a concrete provider;
    /// libvirt answers the name itself.
    FromProvider(
        /// The concrete provider name a virtual machine's record gave,
        /// which decides whose hostname rule applies.
        String,
    ),
    /// The guest name is known when the driver runs a step.
    FromMachineRecord,
}

/// The resolved backend words and folders one guest script step uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GuestBackendWords {
///   mvmArgumentWords: readonly string[];
///   rootWords: readonly string[];
///   guestSharedFolder: string;
///   pushDestinationPrefix: string;
///   makesTheSharedFolder?: readonly string[];
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestScriptBackendWords {
    /// The words that select this backend on every `mvm` call.
    pub mvm_argument_words: Vec<String>,
    /// The words that run a guest command as root when the backend needs asking.
    pub root_words: Vec<String>,
    /// Words that run only the action script as the account,
    /// when they differ from root words.
    pub action_words: Option<Vec<String>>,
    /// The folder inside the guest every pushed file lands in.
    pub guest_shared_folder: String,
    /// The prefix of `mvm push`'s guest destination for a file's base name.
    pub push_destination_prefix: String,
    /// The command a guest runs to make the shared folder,
    /// absent when mounted.
    pub makes_the_shared_folder: Option<Vec<String>>,
    /// The hostname the guest answers on.
    pub hostname_rule: GuestHostnameRule,
}

/// Supplies the guest destination and shared path of one pushed file and answers the hostname the guest replies with and whether the backend mounts the host's folder.
impl GuestScriptBackendWords {
    /// The guest path of one pushed file,
    /// from its base name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// backend.pushDestinationOf(file);
    /// ```
    pub fn push_destination_of(
        &self,
        file: &str,
    ) -> String {
        return format!("{}{file}", self.push_destination_prefix);
    }

    /// The hostname the guest answers on for one run name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// backend.hostnameOf(name);
    /// ```
    pub fn hostname_of(
        &self,
        name: &str,
    ) -> String {
        return match &self.hostname_rule {
            GuestHostnameRule::TheNameItself => name.to_owned(),
            GuestHostnameRule::PrefixedWithMvm => format!("mvm-{name}"),
            GuestHostnameRule::FromProvider(provider) => {
                crate::guest_options_backend::virtual_guest_hostname_of(name, provider)
            }
            GuestHostnameRule::FromMachineRecord => {
                crate::guest_options_backend::hostname_from_machine_record(name)
            }
        };
    }

    /// What:
    ///  Whether the machine's record says it is a local one,
    ///  whose shared folder is a folder of the host.
    /// Why:
    ///  Making the folder on such a machine changes the owner of the host's folder,
    ///  and the host's next push into it is refused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const mountsTheHostsFolder = (name) => recordedProviderOf(name) === 'libvirt';
    /// ```
    pub fn mounts_the_hosts_folder(
        &self,
        name: &str,
    ) -> bool {
        return match &self.hostname_rule {
            // The virtual provider's local machine is the one that answers the run's name without a prefix.
            GuestHostnameRule::FromProvider(_) | GuestHostnameRule::FromMachineRecord => {
                self.hostname_of(name) == name
            }
            GuestHostnameRule::TheNameItself | GuestHostnameRule::PrefixedWithMvm => false,
        };
    }

    /// One file's path inside the guest's shared folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// `${backend.guestSharedFolder}/${file}`;
    /// ```
    pub fn shared_file_path(
        &self,
        file: &str,
    ) -> String {
        return format!("{}/{file}", self.guest_shared_folder);
    }
}
