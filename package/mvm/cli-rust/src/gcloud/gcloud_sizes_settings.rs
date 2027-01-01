//! What:
//!     Holds the fixed numbers,
//!     environment variable names and value types the Google Cloud sizes listing reads.
//! Why:
//!     Every sizes module reads these same declarations,
//!     so no number or word is written twice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/config.ts, sizes-candidates.ts and sizes.ts
//! ```

//region Constants

/// Environment variable naming the project id,
/// which wins over gcloud's configuration files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_PROJECT_ENV = 'MVM_GCLOUD_PROJECT';
/// ```
pub(crate) const GCLOUD_PROJECT_ENV: &str = "MVM_GCLOUD_PROJECT";

/// Environment variable naming the ordered zone list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_ZONES_ENV = 'MVM_GCLOUD_ZONES';
/// ```
pub(crate) const GCLOUD_ZONES_ENV: &str = "MVM_GCLOUD_ZONES";

/// Environment variable naming a machine type outright.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_MACHINE_TYPE_ENV = 'MVM_GCLOUD_MACHINE_TYPE';
/// ```
pub(crate) const GCLOUD_MACHINE_TYPE_ENV: &str = "MVM_GCLOUD_MACHINE_TYPE";

/// Environment variable gcloud reads for its configuration folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_CONFIG_ENV = 'CLOUDSDK_CONFIG';
/// ```
pub(crate) const GCLOUD_CONFIG_ENV: &str = "CLOUDSDK_CONFIG";

/// Environment variable naming gcloud's active configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_ACTIVE_CONFIG_ENV = 'CLOUDSDK_ACTIVE_CONFIG_NAME';
/// ```
pub(crate) const GCLOUD_ACTIVE_CONFIG_ENV: &str = "CLOUDSDK_ACTIVE_CONFIG_NAME";

/// Environment variable naming gcloud's core project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_CORE_PROJECT_ENV = 'CLOUDSDK_CORE_PROJECT';
/// ```
pub(crate) const GCLOUD_CORE_PROJECT_ENV: &str = "CLOUDSDK_CORE_PROJECT";


/// Option the `sizes` command parses to name a machine type outright.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_TYPE_FLAG = '--server-type';
/// ```
pub(crate) const SERVER_TYPE_FLAG: &str = "--server-type";

/// Folder under the cache folder that holds the kept machine types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_MACHINE_TYPES_DIR_NAME = 'gcloud-machine-types';
/// ```
pub(crate) const KEPT_MACHINE_TYPES_DIR_NAME: &str = "gcloud-machine-types";


/// File name stem of the Google Cloud dated price copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_PRICE_LIST_NAME = 'gcloud-compute';
/// ```
pub(crate) const GCLOUD_PRICE_LIST_NAME: &str = "gcloud-compute";

/// Shape number of the kept machine-types file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_SHAPE = 1;
/// ```
pub(crate) const KEPT_SHAPE: u32 = 1;

/// Shape number of the kept zone-list file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_ZONES_SHAPE = 1;
/// ```
pub(crate) const KEPT_ZONES_SHAPE: u32 = 1;

/// File name stem of the kept zone-list file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_ZONES_FILE_STEM = 'zones-';
/// ```
pub(crate) const KEPT_ZONES_FILE_STEM: &str = "zones-";




/// How many sizes a listing prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LISTED_SIZES = 4;
/// ```
pub(crate) const LISTED_SIZES: usize = 4;



/// Cards one machine carries when the job needs a graphics card.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRAPHICS_CARDS_PER_MACHINE = 1;
/// ```
pub(crate) const GRAPHICS_CARDS_PER_MACHINE: u64 = 1;

/// Machine series whose guest can have `/dev/kvm`,
/// in today's error order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERIES_WITH_NESTED_VIRTUALIZATION = new Set(['c2', 'c3', 'c4', 'n1', 'n2', 'n4', 'n4d']);
/// ```
pub(crate) const SERIES_WITH_NESTED_VIRTUALIZATION: [&str; 7] =
    ["c2", "c3", "c4", "n1", "n2", "n4", "n4d"];

/// Machine series that can attach a graphics card and the card each takes,
/// in today's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRAPHICS_CARD_BY_SERIES = new Map([['n1', 'nvidia-tesla-t4'], ['g2', 'nvidia-l4']]);
/// ```
pub(crate) const GRAPHICS_CARD_BY_SERIES: [(&str, &str); 2] =
    [("n1", "nvidia-tesla-t4"), ("g2", "nvidia-l4")];

/// Machine families whose boot disk must be Hyperdisk Balanced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPERDISK_BOOT_DISK_FAMILIES = new Set(['c3', 'c4', 'c4a', 'c4d', 'c4n', 'n4', 'n4a', 'n4d']);
/// ```
pub(crate) const HYPERDISK_BOOT_DISK_FAMILIES: [&str; 8] =
    ["c3", "c4", "c4a", "c4d", "c4n", "n4", "n4a", "n4d"];

//endregion Constants

//region Value types


/// One normalized Compute Engine rate row read from the dated price list.
/// What:
///     `RateEntry` holds the machine family or accelerator name,
/// the region,
/// whether it prices CPU,
///GPU or RAM,
/// whether it is the spot or on-demand usage,
///     and the USD per hour.
///     Its sibling is a row whose shape fails a check,
///which reads as no price list at all.
/// Why:
///     Machine and card hourly rates are looked up from these rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudRateEntry = { family: string; region: string; resource: 'CPU' | 'GPU' | 'RAM'; usage: 'OnDemand' | 'Preemptible'; usdPerHour: number };
/// ```
pub(crate) struct RateEntry {
    /// Lower-case machine family token or accelerator type name.
    pub(crate) family: String,
    /// Compute Engine region name.
    pub(crate) region: String,
    /// Resource kind the rate prices.
    pub(crate) resource: String,
    /// Catalog usage type the rate belongs to.
    pub(crate) usage: String,
    /// USD per hour,
    /// excluding tax.
    pub(crate) usd_per_hour: f64,
}

/// One machine type's price row in one region.
/// What:
///     `PriceRow` holds the spot and standard hourly rates when the list has them,
/// the boot disk type the machine type takes,
///     and the day the price list was read.
///     Its sibling is a machine type the list prices in neither model,
///which carries no row.
/// Why:
///     Every printed row and the cheapest-first order read their numbers from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudPriceRow = { spotUsdPerHour?: number; standardUsdPerHour?: number; bootDiskType: string; readOn: string };
/// ```
pub(crate) struct PriceRow {
    /// Spot hourly rate,
    /// absent when the list has none.
    pub(crate) spot_usd_per_hour: Option<f64>,
    /// Standard on-demand hourly rate,
    /// absent when the list has none.
    pub(crate) standard_usd_per_hour: Option<f64>,
    /// Boot disk type the machine type accepts.
    pub(crate) boot_disk_type: &'static str,
    /// Calendar day the price list was read,
    /// as `YYYY-MM-DD`.
    pub(crate) read_on: String,
}

/// One machine type offered in one zone,
/// ready to be priced and sorted.
/// What:
///     `Candidate` holds the type's name,
///vCPUs,
///memory,
///zone and region,
/// its price row when priced,
///     the card it can attach and that card's rates when the job needs one,
///     and the machine-and-card totals for both rental kinds.
///     Its sibling is the machine type record before its price row is built.
/// Why:
///     The sort and the printed row both read one candidate record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudCandidate = { machineType: string; vcpus: number; memoryGiB: number; zone: string; region: string; priceRow?: GcloudPriceRow; graphicsCardType?: string; ... };
/// ```
pub(crate) struct Candidate {
    /// Machine type name.
    pub(crate) machine_type: String,
    /// Virtual CPUs the type has.
    pub(crate) vcpus: f64,
    /// Memory the type has,
    /// in gibibytes.
    pub(crate) memory_gib: f64,
    /// Zone the type is offered in.
    pub(crate) zone: String,
    /// Region the zone belongs to.
    pub(crate) region: String,
    /// Price row for this type in this region,
    /// absent when unpriced.
    pub(crate) price_row: Option<PriceRow>,
    /// Accelerator type the machine can attach,
    /// only when the job needs a card.
    pub(crate) graphics_card_type: Option<String>,
    /// Spot hourly rate of one attached card,
    /// when one is attached and priced.
    pub(crate) graphics_card_spot_usd_per_hour: Option<f64>,
    /// Standard hourly rate of one attached card,
    /// when one is attached and priced.
    pub(crate) graphics_card_standard_usd_per_hour: Option<f64>,
    /// Spot hourly rate of machine and card together,
    /// absent when either part is unpriced.
    pub(crate) total_spot_usd_per_hour: Option<f64>,
    /// Standard hourly rate of machine and card together,
    /// absent when either part is unpriced.
    pub(crate) total_standard_usd_per_hour: Option<f64>,
}


//endregion Value types
