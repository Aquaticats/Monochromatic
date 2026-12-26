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
//! export type Chip = { key: string; title: string; about: string; kind: ChipKind };
//! export const chipsIn = ({ folder, cards }: Args): { folder: string; chip: Chip }[] => ...;
//! ```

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

/// The device a chip is on.
/// It decides which readings are worth a line and which graphs come first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChipKind {
    /// The processor.
    Processor,
    /// A graphics card.
    Graphics,
    /// Everything else.
    Other,
}

/// What:
///     A chip as a person knows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Chip = { key: string; title: string; about: string; kind: ChipKind };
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
    pub kind: ChipKind,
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
    // Each branch gives a title, the longer text and the kind.
    // `as_str` lends the text for comparing with built-in text.
    let (title, about, kind): (String, String, ChipKind) = if PROCESSOR_CHIPS
        .contains(&name.as_str())
    {
        ("Processor".to_string(), chip, ChipKind::Processor)
    } else if name == GRAPHICS_CHIP {
        let (title, model) = cards
            .get(&address)
            .cloned()
            .unwrap_or(("Graphics card".to_string(), chip));
        (title, model, ChipKind::Graphics)
    } else if MEMORY_CHIPS.contains(&name.as_str()) {
        ("Memory".to_string(), chip, ChipKind::Other)
    } else if let Some(disk) = disk_of(&device) {
        let model: String = text_in(&device.join("model")).unwrap_or(chip);
        (disk, model, ChipKind::Other)
    } else if let Some(model) = text_in(&device.join("model")) {
        (model, chip, ChipKind::Other)
    } else if starts_like(&name, &BOARD_CHIPS) {
        ("Motherboard".to_string(), chip, ChipKind::Other)
    } else if starts_like(&name, &WIFI_CHIPS) {
        ("Wi-Fi".to_string(), chip, ChipKind::Other)
    } else if name == CHIPSET_USB {
        (
            "Chipset USB".to_string(),
            "The USB controller in the motherboard's chipset, sensor chip prom21_xhci".to_string(),
            ChipKind::Other,
        )
    } else if let Some(connection) = names_in(&device.join("net")).into_iter().next() {
        (connection, chip, ChipKind::Other)
    } else {
        (name.clone(), chip, ChipKind::Other)
    };
    return Some(Chip {
        key: format!("{name}-{address}"),
        title,
        about,
        kind,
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
