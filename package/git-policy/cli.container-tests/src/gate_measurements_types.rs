//! What:
//!  The shared records of the gate container resource readings.
//! Why:
//!  The memory reader,
//!  watch,
//!  process reader and peak recorder exchange one typed sample,
//!  one role and one ordered counter record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GateContainerRole = 'suite' | 'clippy';
//! type ContainerMemorySample = { ... };
//! type ContainerMemoryRead = ContainerMemorySample | typeof CGROUP_NOT_THERE | typeof READING_NOT_WHOLE;
//! ```

/// Import serde's map serializer to preserve counter insertion order.
use serde::ser::SerializeMap;
/// Import serde's serializer and error types for the ordered counter record.
use serde::{
    Serialize,
    Serializer,
};
/// Import the ordered map used when a sample is compared as whole-reading parts.
use std::collections::BTreeMap;
/// Import owned path type for a control group's location.
use std::path::PathBuf;

/// Root of this host's control group hierarchy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cgroupRoot = '/sys/fs/cgroup';
/// ```
pub const CGROUP_ROOT: &str = "/sys/fs/cgroup";
/// Bytes in one gibibyte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytesPerGibibyte = 1_073_741_824;
/// ```
pub const BYTES_PER_GIBIBYTE: u64 = 1_073_741_824;
/// Bytes in one mebibyte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytesPerMebibyte = 1_048_576;
/// ```
pub const BYTES_PER_MEBIBYTE: u64 = 1_048_576;

/// Which of a gate run's two containers one reading belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerRole = 'suite' | 'clippy';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GateContainerRole {
    /// The suite container's role.
    Suite,
    /// Clippy's container role.
    Clippy,
}

/// Methods naming and reading one container role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role === 'suite' ? 'suite' : 'clippy'
/// ```
impl GateContainerRole {
    /// The role's word used in evidence file names and JSON lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// role
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            GateContainerRole::Suite => "suite",
            GateContainerRole::Clippy => "clippy",
        };
    }

    /// Read a role word,
    /// answering nothing for an unknown word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// word === 'suite' ? 'suite' : word === 'clippy' ? 'clippy' : undefined
    /// ```
    pub fn from_name(text: &str) -> Option<GateContainerRole> {
        return match text {
            "suite" => Some(GateContainerRole::Suite),
            "clippy" => Some(GateContainerRole::Clippy),
            _ => None,
        };
    }
}

/// A counter file's named whole numbers in the order the kernel's lines held them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counters: Record<string, number> = {};
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NamedCounters {
    /// Each counter name and value,
    /// with a repeated name updating its value in place.
    entries: Vec<(String, u64)>,
}

/// Methods building,
/// reading and serializing one ordered counter record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// counters[name] = value; Object.keys(counters);
/// ```
impl NamedCounters {
    /// Build an empty counter record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// {}
    /// ```
    pub fn new() -> NamedCounters {
        return NamedCounters {
            entries: Vec::new(),
        };
    }

    /// Set one counter,
    /// keeping the first insertion position of a repeated name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// counters[name] = value;
    /// ```
    pub fn insert(
        &mut self,
        name: String,
        value: u64,
    ) {
        for entry in &mut self.entries {
            if entry.0 == name {
                entry.1 = value;
                return;
            }
        }
        self.entries.push((name, value));
    }

    /// Read one counter's value by name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// counters[name]
    /// ```
    pub fn get(
        &self,
        name: &str,
    ) -> Option<u64> {
        for (key, value) in &self.entries {
            if key == name {
                return Some(*value);
            }
        }
        return None;
    }

    /// Count the named counters this record holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.keys(counters).length
    /// ```
    pub fn len(&self) -> usize {
        return self.entries.len();
    }

    /// Tell whether this record holds no counter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.keys(counters).length === 0
    /// ```
    pub fn is_empty(&self) -> bool {
        return self.entries.is_empty();
    }

    /// Borrow every counter in insertion order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.entries(counters)
    /// ```
    pub fn entries(&self) -> &[(String, u64)] {
        return self.entries.as_slice();
    }

    /// Copy the counters into an ordered map for whole-reading comparison.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Map(Object.entries(counters))
    /// ```
    pub fn to_ordered_map(&self) -> BTreeMap<String, u64> {
        let mut map: BTreeMap<String, u64> = BTreeMap::new();
        for (key, value) in &self.entries {
            map.insert(key.clone(), *value);
        }
        return map;
    }
}

/// Serialize the counters as a JSON object in their original insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(counters)
/// ```
impl Serialize for NamedCounters {
    /// Write every counter entry into the serializer's map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const [name, value] of Object.entries(counters)) write(name, value);
    /// ```
    fn serialize<Writer>(
        &self,
        serializer: Writer,
    ) -> Result<Writer::Ok, Writer::Error>
    where
        Writer: Serializer,
    {
        let mut map = serializer.serialize_map(Some(self.entries.len()))?;
        for (name, value) in &self.entries {
            map.serialize_entry(name, value)?;
        }
        return map.end();
    }
}

/// One container's figures as the kernel held them at one reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerMemorySample = { cgroupPath: string; readAt: string; ... }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContainerMemorySample {
    /// The scope the figures came from.
    pub cgroup_path: PathBuf,
    /// When the figures were read,
    /// in ISO 8601.
    pub read_at: String,
    /// Memory charged to the container and its children now,
    /// in bytes.
    pub current_bytes: Option<u64>,
    /// The highest charge since the container started,
    /// in bytes.
    pub peak_bytes: Option<u64>,
    /// The memory bound the kernel held the container at,
    /// in bytes.
    pub max_bytes: Option<u64>,
    /// Swap charged to the container now,
    /// in bytes.
    pub swap_current_bytes: Option<u64>,
    /// The container's swap bound,
    /// in bytes.
    pub swap_max_bytes: Option<u64>,
    /// Processes in the container's control group now.
    pub pids_current: Option<u64>,
    /// The most processes the group held since it started.
    pub pids_peak: Option<u64>,
    /// Every counter of `memory.stat`,
    /// by name.
    pub stat: NamedCounters,
    /// Every counter of `memory.events`,
    /// by name.
    pub events: NamedCounters,
}

/// One container's own accounting,
/// the statement that its scope is absent,
/// or the statement that the reading was not whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContainerMemoryRead = ContainerMemorySample | typeof CGROUP_NOT_THERE | typeof READING_NOT_WHOLE;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContainerMemoryRead {
    /// The container's control group is not there to read.
    CgroupNotThere,
    /// The group answered no figure or lost a part of the reading it would replace.
    ReadingNotWhole,
    /// The whole sample held at the moment of reading.
    Sample(
        /// The whole sample boxed so the reading enum stays small.
        Box<ContainerMemorySample>,
    ),
}

/// Methods reading the sample out of one container reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof read === 'symbol' ? undefined : read
/// ```
impl ContainerMemoryRead {
    /// Borrow the sample when the reading is one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// typeof read === 'symbol' ? undefined : read
    /// ```
    pub fn as_sample(&self) -> Option<&ContainerMemorySample> {
        return match self {
            ContainerMemoryRead::Sample(sample) => Some(sample.as_ref()),
            ContainerMemoryRead::CgroupNotThere => None,
            ContainerMemoryRead::ReadingNotWhole => None,
        };
    }
}
