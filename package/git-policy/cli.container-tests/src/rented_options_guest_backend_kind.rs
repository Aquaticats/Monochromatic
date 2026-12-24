//! What:
//!  The five backend kinds the gate's pure sizing and image functions branch on.
//! Why:
//!  The TypeScript functions accept a whole `GuestBackend` record but only read its `kind`,
//!  so the port keeps that small typed branch input without pulling in a process runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GuestBackendKind = 'beam' | 'gcloud' | 'libvirt' | 'local-beam-gcloud' | 'ovh';
//! ```

/// What:
///  `GuestBackendKind` names every backend a gate call can resolve.
/// Why:
///  Sizing,
///  flavor refusal and image lines differ by backend kind and nowhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestBackendKind = 'beam' | 'gcloud' | 'libvirt' | 'local-beam-gcloud' | 'ovh';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuestBackendKind {
    /// What:
    ///  `Beam` is the Beam virtual-machine provider.
    /// Why:
    ///  Beam asks for four vCPUs and names its own Ubuntu default image.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'beam';
    /// ```
    Beam,
    /// What:
    ///  `Gcloud` is Google Cloud.
    /// Why:
    ///  Google Cloud asks for eight vCPUs and boots its Ubuntu family default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'gcloud';
    /// ```
    Gcloud,
    /// What:
    ///  `Libvirt` is a local libvirt guest.
    /// Why:
    ///  Libvirt asks for eight vCPUs and its own default image.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'libvirt';
    /// ```
    Libvirt,
    /// What:
    ///  `LocalBeamGcloud` is the virtual provider that lands on libvirt,
    ///  Beam or Google Cloud.
    /// Why:
    ///  It asks for eight vCPUs and prints one line naming all three possible images.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'local-beam-gcloud';
    /// ```
    LocalBeamGcloud,
    /// What:
    ///  `Ovh` is OVHcloud's catalogue backend.
    /// Why:
    ///  Only OVHcloud accepts a named flavor and a catalogue guest image.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'ovh';
    /// ```
    Ovh,
}

/// What:
///  `impl GuestBackendKind` turns one backend kind back into the lower-case word `mvm` understands.
/// Why:
///  sizing and image refusal sentences quote that word,
///  so it stands in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function backendWordOf(kind: GuestBackendKind): string
/// ```
impl GuestBackendKind {
    /// What:
    ///  `as_str` returns the backend word every `mvm` command and refusal line uses.
    /// Why:
    ///  The exact backend word appears in solid lines and in the refused-flavor sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// we need a string for output and flag arguments;
    /// backend.kind;
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Beam => "beam",
            Self::Gcloud => "gcloud",
            Self::Libvirt => "libvirt",
            Self::LocalBeamGcloud => "local-beam-gcloud",
            Self::Ovh => "ovh",
        };
    }

    /// What:
    ///  `from_name` reads one of the five captured backend words into the enum.
    /// Why:
    ///  Fixture inputs carry the TypeScript kind string and tests translate it once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const kinds = ['beam', 'gcloud', 'libvirt', 'local-beam-gcloud', 'ovh'] as const;
    /// kinds.find((kind) => kind === word);
    /// ```
    pub fn from_name(name: &str) -> Option<Self> {
        return match name {
            "beam" => Some(Self::Beam),
            "gcloud" => Some(Self::Gcloud),
            "libvirt" => Some(Self::Libvirt),
            "local-beam-gcloud" => Some(Self::LocalBeamGcloud),
            "ovh" => Some(Self::Ovh),
            _other => None,
        };
    }
}

/// What:
///  `impl Display for GuestBackendKind` prints the backend word exactly as `as_str` returns it.
/// Why:
///  Refusal sentences interpolate `${backend.kind}` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${backend.kind}`;
/// ```
impl std::fmt::Display for GuestBackendKind {
    /// What:
    ///  `fmt` writes the backend word through `as_str`.
    /// Why:
    ///  Formatting a backend must match its JavaScript string value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(backend.kind);
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.as_str());
    }
}
