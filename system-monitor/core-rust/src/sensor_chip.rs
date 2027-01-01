//! What:
//!     Tells what a sensor chip measures,
//!     in words a person knows.
//! Why:
//!     The kernel names chips after their drivers.
//!     `nct6687` and `prom21_xhci` mean nothing to someone who wants to know how hot the board is.
//!     The names below were read from the drivers' own source on 2026-12-25.
//!     A chip this file does not know keeps the kernel's name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Chip = { key: string; title: string; about: string; owner: Owner };
//! export const chipsIn = ({ folder, cards }: Args): { folder: string; chip: Chip }[] => ...;
//! ```

/// Where a graph stands at first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirstPlace, Part, Shows } from './a_line.ts';
/// ```
use crate::a_line::{
    FirstPlace,
    Part,
    Shows,
};
/// The number after names that are there more than once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tellApart } from './equal_names.ts';
/// ```
use crate::equal_names::tell_apart;
/// The readers of small files and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { namesIn, textIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    names_in,
    text_in,
};
/// The names of graphics cards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CardNames } from './graphics_cards.ts';
/// ```
use crate::graphics_cards::CardNames;
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Chips inside the processor.
const PROCESSOR_CHIPS: [&str; 4] = ["k10temp", "zenpower", "coretemp", "cpu_thermal"];

/// Chips on a memory module.
const MEMORY_CHIPS: [&str; 2] = ["spd5118", "jc42"];

/// What:
///     The starts of the names of chips that watch a motherboard:
///     Nuvoton's (`nct6683.c`,
///     `nct6687.c`,
///     `nct6775-core.c`),
///     ITE's (`it87.c`) and the one ASUS puts on its boards (`asus-ec-sensors.c`).
/// Why:
///     The rest of such a name is the exact model,
///     like the 6687 of `nct6687`.
const BOARD_CHIPS: [&str; 4] = ["nct6", "it87", "it86", "asusec"];

/// What:
///     The starts of the names of Wi-Fi cards' chips:
///     Qualcomm's (`thermal.c` of `ath10k`,
///     `ath11k` and `ath12k`),
///     Intel's (`tt.c` of `iwlwifi`) and MediaTek's (`init.c` of `mt7921` and its relatives).
const WIFI_CHIPS: [&str; 5] = ["ath10k", "ath11k", "ath12k", "iwlwifi", "mt7"];

/// The USB controller inside the chipset of newer AMD boards
/// (`prom21-xhci.c`).
const CHIPSET_USB: &str = "prom21_xhci";

/// The chip of AMD graphics cards.
const GRAPHICS_CHIP: &str = "amdgpu";

/// What:
///     The device a chip is on.
///     An `enum` whose values can carry something:
///     `Disk` holds the name of the disk.
/// Why:
///     It decides which readings are worth a line,
///     and puts the graphs of the chip beside the others of its device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Owner = { kind: 'processor' } | { kind: 'disk'; name: string } | ...;
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owner {
    /// The processor.
    Processor,
    /// A graphics card.
    GraphicsCard(
        /// The address of its slot.
        String,
    ),
    /// A memory module.
    Memory,
    /// A disk.
    Disk(
        /// Its name.
        String,
    ),
    /// A network card.
    Network(
        /// The name of its connection.
        String,
    ),
    /// The motherboard,
    /// and whatever this file does not know.
    Board,
}

/// What:
///     A chip as a person knows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Chip = { key: string; title: string; about: string; owner: Owner };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chip {
    /// The same after a restart.
    pub key: String,
    /// What a person reads.
    pub title: String,
    /// The whole name of the device,
    /// or the kernel's name of the chip when there is none.
    pub about: String,
    /// The device it is on.
    pub owner: Owner,
}

/// The methods of a chip.
impl Chip {
    /// Where a graph of this chip stands at first:
    /// beside the other graphs of its device.
    pub fn place(
        &self,
        shows: Shows,
    ) -> FirstPlace {
        return match &self.owner {
            Owner::Processor => FirstPlace::of(Part::Processor, "", shows),
            Owner::GraphicsCard(address) => {
                FirstPlace::of(Part::GraphicsCard, address.as_str(), shows)
            }
            Owner::Memory => FirstPlace::of(Part::Memory, self.key.as_str(), shows),
            Owner::Disk(name) => FirstPlace::of(Part::Disk, name.as_str(), shows),
            Owner::Network(name) => FirstPlace::of(Part::Network, name.as_str(), shows),
            Owner::Board => FirstPlace::of(Part::Board, self.key.as_str(), shows),
        };
    }
}

/// Whether a text is made of digits and of these other characters.
fn has_only_digits_and(
    text: &str,
    others: &str,
) -> bool {
    for character in text.chars() {
        if !character.is_ascii_digit() && !others.contains(character) {
            return false;
        }
    }
    return true;
}

/// What:
///     The disk behind the name of an NVMe folder,
///     which can hold a path to the disk too:
///     `nvme0c0n1` is the disk `nvme0n1`.
///     Any other name gives `None`.
fn nvme_disk(name: &str) -> Option<String> {
    let (controller, rest) = name.strip_prefix("nvme")?.split_at_checked(1)?;
    let (path, space) = rest.split_once('n')?;
    // Between the controller's number and the disk's there is nothing, more digits, or a path like `c0`.
    if space.is_empty() || !has_only_digits_and(space, "") || !has_only_digits_and(path, "c") {
        return None;
    }
    // `split` at `c` keeps what stands before the path.
    let number: &str = path.split('c').next().unwrap_or_default();
    return Some(format!("nvme{controller}{number}n{space}"));
}

/// What:
///     The disk behind a chip,
///     by the name its other graphs have.
///     An NVMe drive's chip has the disk as a folder beside it,
///     and a SATA drive's has it below `block`.
/// Why:
///     The kernel can also file an NVMe disk as `nvme0c0n1`,
///     with the number of the path to it in the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const diskOf = (device: string): string | undefined => ...;
/// ```
fn disk_of(device: &Path) -> Option<String> {
    if let Some(name) = names_in(&device.join("block")).into_iter().next() {
        return Some(name);
    }
    for name in names_in(device) {
        let disk: Option<String> = nvme_disk(&name);
        if disk.is_some() {
            return disk;
        }
    }
    return None;
}

/// How many folders up from a chip its network card can be:
/// a Wi-Fi chip hangs below `ieee80211/phy0` of the card.
const FOLDERS_UP_TO_A_CARD: usize = 3;

/// What:
///     The network connection of the card a chip is on.
///     `ancestors` yields a folder and then each one above it.
/// Why:
///     The card's temperature belongs beside its speed,
///     and both are found by the same device and not by a name that looks alike.
fn connection_of(device: &Path) -> Option<String> {
    for folder in device.ancestors().take(FOLDERS_UP_TO_A_CARD) {
        if let Some(name) = names_in(&folder.join("net")).into_iter().next() {
            return Some(name);
        }
    }
    return None;
}

/// Whether a chip's name starts like one of these.
fn starts_like(
    name: &str,
    starts: &[&str],
) -> bool {
    for start in starts {
        if name.starts_with(start) {
            return true;
        }
    }
    return false;
}

/// What:
///     Describes the chip of one folder,
///     or `None` when it does not even have a name.
///     `cards` holds the names of graphics cards by the address of their slot.
fn chip_in(
    folder: &Path,
    cards: &CardNames,
) -> Option<Chip> {
    let name: String = text_in(&folder.join("name"))?;
    let device: PathBuf = folder.join("device");
    // `device` is a link to the device the chip is on; its last part is the device's address.
    let place: PathBuf = std::fs::canonicalize(&device).unwrap_or_default();
    let address: String = place
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let chip: String = format!("Sensor chip {name}");
    // Each branch gives a title, the longer text and the device.
    // `as_str` lends the text for comparing with built-in text.
    let (title, about, owner): (String, String, Owner) = if PROCESSOR_CHIPS.contains(&name.as_str())
    {
        ("Processor".to_string(), chip, Owner::Processor)
    } else if name == GRAPHICS_CHIP {
        let (title, model) = cards
            .get(&address)
            .cloned()
            .unwrap_or(("Graphics card".to_string(), chip));
        (title, model, Owner::GraphicsCard(address.clone()))
    } else if MEMORY_CHIPS.contains(&name.as_str()) {
        ("Memory".to_string(), chip, Owner::Memory)
    } else if let Some(disk) = disk_of(&device) {
        let model: String = text_in(&device.join("model")).unwrap_or(chip);
        (disk.clone(), model, Owner::Disk(disk))
    } else if let Some(model) = text_in(&device.join("model")) {
        (model, chip, Owner::Board)
    } else if starts_like(&name, &BOARD_CHIPS) {
        // The whole word leaves no room for the value in a graph of the first size.
        (
            "Board".to_string(),
            format!("On the motherboard, sensor chip {name}"),
            Owner::Board,
        )
    } else if let Some(connection) = connection_of(&place) {
        (connection.clone(), chip, Owner::Network(connection))
    } else if starts_like(&name, &WIFI_CHIPS) {
        ("Wi-Fi".to_string(), chip, Owner::Board)
    } else if name == CHIPSET_USB {
        (
            "Chipset USB".to_string(),
            "The USB controller in the motherboard's chipset, sensor chip prom21_xhci".to_string(),
            Owner::Board,
        )
    } else {
        (name.clone(), chip, Owner::Board)
    };
    return Some(Chip {
        key: format!("{name}-{address}"),
        title,
        about,
        owner,
    });
}

/// What:
///     Every chip below `/sys/class/hwmon` with its folder.
///     Chips with the same title get numbers,
///     in the order of their devices' addresses.
/// Why:
///     The kernel does not always find two memory modules in the same order,
///     and the address of their slots,
///     like `1-0051`,
///     tells a person nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chipsIn = ({ all, folders, cards }: Args): { folder: string; chip: Chip }[] => ...;
/// ```
pub fn chips_in(
    all: &Path,
    folders: &[String],
    cards: &CardNames,
) -> Vec<(PathBuf, Chip)> {
    let mut chips: Vec<(PathBuf, Chip)> = Vec::new();
    // Pairs are sorted by their first part.
    let mut order: Vec<(String, usize)> = Vec::new();
    for name in folders {
        let folder: PathBuf = all.join(name);
        if let Some(chip) = chip_in(&folder, cards) {
            order.push((chip.key.clone(), chips.len()));
            chips.push((folder, chip));
        }
    }
    order.sort();
    let mut titles: Vec<String> = Vec::new();
    for (_key, position) in &order {
        titles.push(chips[*position].1.title.clone());
    }
    for ((_key, position), title) in order.into_iter().zip(tell_apart(&titles)) {
        chips[position].1.title = title;
    }
    return chips;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "sensor_chip_tests.rs"]
mod tests;
