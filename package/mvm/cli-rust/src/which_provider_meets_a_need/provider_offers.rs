//! What:
//!     The one table of what each provider offers:
//!     the needs its machines cannot meet,
//!     whether it can choose a disk size,
//!     which rental kinds it sells,
//!     and where its machines run when it rents nothing,
//!     beside the Ubuntu releases the package-system rule compares.
//! Why:
//!     Every rule in this folder reads these tables,
//!     so no rule branches on a provider's name and no second list of provider offers stands beside it.
//!     The sentences are copied from the TypeScript maps in `which-providers-meet-a-need.ts`,
//!     `disk-size-providers.ts` and `rental-kind.ts` in `package/mvm/cli/src/backend`.

/// How a rented machine is billed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentalKind = 'spot' | 'on-demand';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RentalKind {
    /// Spare capacity the provider may take back.
    Spot,
    /// A machine the provider keeps.
    OnDemand,
}

/// The word today's program prints or reads for each rental kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentalKind = 'spot' | 'on-demand';
/// ```
impl RentalKind {
    /// The word today's program gives this kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rental === 'spot' ? 'spot' : 'on-demand'
    /// ```
    #[must_use]
    pub fn as_str(self) -> &'static str {
        // What: `match` picks the word for the one kind given.
        // Why:  callers print today's words in refusals and records.
        return match self {
            RentalKind::Spot => "spot",
            RentalKind::OnDemand => "on-demand",
        };
    }

    /// The rental kind a word names,
    /// or nothing when it names neither.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// value === 'spot' || value === 'on-demand' ? value : undefined
    /// ```
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        // What: `match` reads the word as one of the two kinds today accepts.
        // Why:  a word that is neither kind asks for no rental kind.
        return match word {
            "spot" => Some(RentalKind::Spot),
            "on-demand" => Some(RentalKind::OnDemand),
            _ => None,
        };
    }
}

/// Every rental word `--rental` accepts,
/// in the order help lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENTAL_KINDS = ['spot', 'on-demand'];
/// ```
pub const RENTAL_KINDS: &[&str] = &["spot", "on-demand"];

/// Both rental kinds a provider could sell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOTH_RENTALS = ['spot', 'on-demand'];
/// ```
const BOTH_RENTALS: &[RentalKind] = &[RentalKind::Spot, RentalKind::OnDemand];

/// The one rental kind a provider that sells no spot machines sells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ON_DEMAND_ONLY = ['on-demand'];
/// ```
const ON_DEMAND_ONLY: &[RentalKind] = &[RentalKind::OnDemand];

/// What:
///     `SYSTEM_NEED_RELEASES` is the least Ubuntu release each package-system need asks for:
///     `desktop` wants `26.04`,
///     and `pinned-tools` and `qml` want `24.04`.
/// Why:
///     One row per need decides whether a provider's default image is too old,
///     without parsing any image name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_NEED_RELEASES = [['desktop', '26.04'], ['pinned-tools', '24.04'], ['qml', '24.04']];
/// ```
pub(super) const SYSTEM_NEED_RELEASES: &[(&str, &str)] = &[
    ("desktop", "26.04"),
    ("pinned-tools", "24.04"),
    ("qml", "24.04"),
];

/// What:
///     `PROVIDER_UBUNTU_RELEASES` is the Ubuntu release each provider's default image runs:
///     Beam's virtual machine boots `24.04` and Beam's container sandbox boots `22.04`.
/// Why:
///     Run-commit names no image to read,
///     so only the providers whose image is known can be too old;
///     a provider absent here is left out of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDER_UBUNTU_RELEASES = [['beam', '24.04'], ['beam-container', '22.04']];
/// ```
pub(super) const PROVIDER_UBUNTU_RELEASES: &[(&str, &str)] =
    &[("beam", "24.04"), ("beam-container", "22.04")];

/// What:
///     `PROVIDERS_OF_RUN_COMMIT` names the providers `run-commit` runs on.
/// Why:
///     Only a `run-commit` asks for a package-system need,
///     so a refusal names no provider it cannot be sent to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDERS_OF_RUN_COMMIT = ['gcloud', 'libvirt', 'aws', 'auto', 'beam', 'hyper-v', 'utm'];
/// ```
pub(super) const PROVIDERS_OF_RUN_COMMIT: &[&str] =
    &["gcloud", "libvirt", "aws", "auto", "beam", "hyper-v", "utm"];

/// What one provider offers and what it lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProviderOffers = { name: string; lacks: [string, string][]; meets: string[]; cannotChooseDisk?: string; sells: RentalKind[]; runsOn?: string };
/// ```
pub(super) struct ProviderOffers {
    /// The backend word that names this provider.
    pub(super) name: &'static str,
    /// Pairs of need and sentence why this provider cannot meet it.
    pub(super) lacks: &'static [(&'static str, &'static str)],
    /// Needs whose refusal lists this provider as one that meets them.
    pub(super) meets: &'static [&'static str],
    /// Sentence why no disk size can be chosen here,
    /// or nothing when one can.
    pub(super) cannot_choose_disk: Option<&'static str>,
    /// Rental kinds this provider sells;
    /// empty when it rents nothing.
    pub(super) sells: &'static [RentalKind],
    /// Where machines run when this provider rents nothing,
    /// or nothing when the command refusal leaves it alone.
    pub(super) runs_on: Option<&'static str>,
}

/// The providers in the order a need refusal lists them,
/// one row each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROVIDERS = [/* one row per provider */];
/// ```
pub(super) const PROVIDERS: &[ProviderOffers] = &[
    ProviderOffers {
        name: "gcloud",
        lacks: &[],
        meets: &["kvm", "graphics-card"],
        cannot_choose_disk: None,
        sells: BOTH_RENTALS,
        runs_on: None,
    },
    ProviderOffers {
        name: "libvirt",
        lacks: &[(
            "graphics-card",
            "the local libvirt backend was left out because the job needs a graphics card, and mvm's libvirt backend has not built graphics-card machines",
        )],
        meets: &["kvm"],
        cannot_choose_disk: None,
        sells: &[],
        runs_on: Some("on this computer"),
    },
    ProviderOffers {
        name: "ovh",
        lacks: &[(
            "graphics-card",
            "OVHcloud was left out because the job needs a graphics card, and mvm's OVHcloud backend has not built graphics-card machines",
        )],
        meets: &["kvm"],
        cannot_choose_disk: Some(
            "OVHcloud cannot choose a disk size apart from its flavors, so --disk-gib cannot be honoured there",
        ),
        sells: ON_DEMAND_ONLY,
        runs_on: None,
    },
    ProviderOffers {
        name: "aws",
        lacks: &[(
            "graphics-card",
            "Amazon was left out because the job needs a graphics card, and mvm's Amazon backend has not built graphics-card machines",
        )],
        meets: &["kvm"],
        cannot_choose_disk: None,
        sells: BOTH_RENTALS,
        runs_on: None,
    },
    ProviderOffers {
        name: "auto",
        lacks: &[],
        meets: &["kvm", "graphics-card"],
        cannot_choose_disk: None,
        sells: &[],
        runs_on: None,
    },
    ProviderOffers {
        name: "beam",
        lacks: &[
            (
                "kvm",
                "Beam was left out because the job needs KVM, and Beam's machines have no /dev/kvm",
            ),
            (
                "graphics-card",
                "Beam was left out because the job needs a graphics card, and mvm's Beam backend has not built graphics-card machines",
            ),
        ],
        meets: &[],
        cannot_choose_disk: Some(
            "Beam cannot choose a disk size, so --disk-gib cannot be honoured there",
        ),
        sells: BOTH_RENTALS,
        runs_on: None,
    },
    ProviderOffers {
        name: "beam-container",
        lacks: &[(
            "graphics-card",
            "Beam container sandboxes were left out because the job needs a graphics card, and mvm has not built graphics-card sandboxes",
        )],
        meets: &[],
        cannot_choose_disk: Some(
            "Beam container sandboxes cannot choose a disk size, so --disk-gib cannot be honoured there",
        ),
        sells: BOTH_RENTALS,
        runs_on: None,
    },
    ProviderOffers {
        name: "gcloud-run",
        lacks: &[(
            "graphics-card",
            "Cloud Run jobs were left out because the job needs a graphics card, and mvm has not built graphics-card Cloud Run jobs",
        )],
        meets: &[],
        cannot_choose_disk: Some(
            "Google Cloud Run jobs have no disk size to choose, so --disk-gib cannot be honoured there",
        ),
        sells: ON_DEMAND_ONLY,
        runs_on: None,
    },
    ProviderOffers {
        name: "hetzner",
        lacks: &[
            (
                "kvm",
                "Hetzner was left out because the job needs KVM, and Hetzner's cloud servers have no /dev/kvm",
            ),
            (
                "graphics-card",
                "Hetzner was left out because the job needs a graphics card, and Hetzner's cloud servers have no graphics card",
            ),
        ],
        meets: &[],
        cannot_choose_disk: Some(
            "Hetzner cannot choose a disk size apart from its server types, so --disk-gib cannot be honoured there",
        ),
        sells: ON_DEMAND_ONLY,
        runs_on: None,
    },
    ProviderOffers {
        name: "hyper-v",
        lacks: &[],
        meets: &[],
        cannot_choose_disk: None,
        sells: &[],
        runs_on: Some("on the Windows computer"),
    },
    ProviderOffers {
        name: "podman",
        lacks: &[],
        meets: &[],
        cannot_choose_disk: Some(
            "Podman containers share this workstation's disk and cannot choose a disk size, so --disk-gib cannot be honoured there",
        ),
        sells: &[],
        runs_on: Some("on this computer"),
    },
    ProviderOffers {
        name: "utm",
        lacks: &[],
        meets: &[],
        cannot_choose_disk: None,
        sells: &[],
        runs_on: Some("on the Mac"),
    },
    ProviderOffers {
        name: "windows-sandbox",
        lacks: &[],
        meets: &[],
        cannot_choose_disk: None,
        sells: &[],
        runs_on: Some("on the Windows computer"),
    },
];

/// The one row a provider word names,
/// or nothing for a word no row names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// PROVIDERS.find((row) => row.name === provider);
/// ```
pub(super) fn offers_of(provider: &str) -> Option<&'static ProviderOffers> {
    // What: `for` reads each row of the table in turn.
    // Why:  one lookup answers every rule that asks about a provider word.
    for row in PROVIDERS {
        // What: `==` compares the row's backend word with the caller's word.
        // Why:  an exact word match picks the row; anything else is no provider.
        if row.name == provider {
            // What: `Some(row)` wraps the borrowed row as the present case.
            // Why:  the caller gets the row's fields or nothing.
            return Some(row);
        }
    }
    // What: `None` is the absent case of `Option`.
    // Why:  a word no row names has no offers and is refused by no rule.
    return None;
}
