//! What:
//!     The use and the memory of each graphics card.
//! Why:
//!     Each maker answers in another way:
//!     AMD in files,
//!     Nvidia through its own library and the rest through Vulkan.
//!     `sysinfo` knows all three.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class GraphicsCards { names(): Map<string, string>; read(sheet: Sheet): void }
//! ```

/// The description of a line and the place of its first graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstGraph, FirstPlace, type Line, Part, Shows, type Unit } from './a_line.ts';
/// ```
use crate::a_line::{
    FirstGraph,
    FirstPlace,
    Line,
    Part,
    Shows,
    Unit,
};
/// The number after names that are there more than once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tellApart } from './equal_names.ts';
/// ```
use crate::equal_names::tell_apart;
/// The kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders, numberIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    number_in,
};
/// What adding up memory gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MEMORY_IN_USE } from './memory.ts';
/// ```
use crate::memory::MEMORY_IN_USE;
/// The sheet the readings go to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Reading, type Sheet } from './sheet_of_readings.ts';
/// ```
use crate::sheet_of_readings::{
    Reading,
    Sheet,
};
/// What:
///     `HashMap` is the standard library's `Map`.
/// Why:
///     The sensors of a card are named after it by the address of its slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, string>()`.
/// ```
use std::collections::HashMap;
/// What:
///     `sysinfo` reads facts about a computer on every system.
///     `Gpus` is the list of graphics cards and `Gpu` one of them.
/// Why:
///     See the top of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import si from 'systeminformation'; // `await si.graphics()`
/// ```
use sysinfo::{
    Gpu,
    Gpus,
};

/// The largest percentage.
const WHOLE: f64 = 100.0;

/// The reader of graphics cards.
#[derive(Default)]
pub struct GraphicsCards {
    /// The cards,
    /// once they were looked for.
    cards: Option<Gpus>,
}

/// What:
///     Brands with the names of a series that says the brand by itself.
/// Why:
///     Everyone knows whose card an RX 7600 is,
///     and a graph with the first size has room for about twenty letters.
///     `Radeon 610M` keeps its brand,
///     because 610M alone could be anything.
const BRANDS: [(&str, &str); 3] = [
    ("Radeon ", "RX "),
    ("GeForce ", "RTX "),
    ("GeForce ", "GTX "),
];

/// What:
///     A short name and the whole model of each card,
///     by the address of its slot.
///     `(String, String)` is a pair,
///     like `[string, string]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CardNames = Map<string, [name: string, model: string]>;
/// ```
pub type CardNames = HashMap<String, (String, String)>;

/// What:
///     The name of a card as a person knows it.
///     The list of devices writes `Navi 33 [Radeon RX 7600/7600 XT/7600M XT]`:
///     the chip and then every card sold with it.
/// Why:
///     The whole text does not fit over a graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortName(model: string | undefined): string
/// ```
fn short_name(model: Option<&str>) -> String {
    let Some(text) = model else {
        return "Graphics card".to_string();
    };
    // The text between the brackets up to the first slash, or all of it when there are no brackets.
    let mut sold_as: &str = text;
    if let Some((_chip, rest)) = text.split_once('[')
        && let Some((inside, _after)) = rest.split_once(']')
    {
        sold_as = inside;
    }
    let first: &str = sold_as.split('/').next().unwrap_or(sold_as).trim();
    for (brand, series) in &BRANDS {
        if let Some(rest) = first.strip_prefix(brand)
            && rest.starts_with(series)
        {
            return rest.to_string();
        }
    }
    return first.to_string();
}

/// The methods of the reader.
impl GraphicsCards {
    /// What:
    ///     Reads every card.
    ///     `None` from the crate means the driver does not tell.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        sheet: &mut Sheet,
    ) {
        if self.cards.is_none() {
            self.cards = match Gpus::new() {
                Ok(cards) => Some(cards),
                Err(error) => {
                    tracing::debug!(%error, "graphics cards could not be looked for");
                    return;
                }
            };
        }
        if let Some(cards) = self.cards.as_mut() {
            // `true` drops cards that are no longer there.
            cards.refresh(true);
        }
        let names: CardNames = self.names();
        let Some(cards) = &self.cards else {
            return;
        };
        for card in cards {
            put(card, &names, sheet);
            put_memory_use(&card.pci().to_string(), folders, &names, sheet);
        }
    }

    /// What:
    ///     The names of the cards by the address of their slot,
    ///     like `0000:03:00.0`.
    ///     Two cards of the same model get a number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// names(): CardNames
    /// ```
    pub fn names(&self) -> CardNames {
        let mut cards: Vec<(String, String, String)> = Vec::new();
        // `flatten` gives nothing when the cards were not looked for yet.
        for card in self.cards.iter().flatten() {
            cards.push((
                card.pci().to_string(),
                short_name(card.model()),
                card.model().unwrap_or_default().to_string(),
            ));
        }
        cards.sort();
        let mut names: Vec<String> = Vec::new();
        for (_address, name, _model) in &cards {
            names.push(name.clone());
        }
        let mut known: CardNames = CardNames::new();
        for ((address, _name, model), name) in cards.into_iter().zip(tell_apart(&names)) {
            known.insert(address, (name, model));
        }
        return known;
    }
}

/// What:
///     Whether the memory in use is that of the whole card.
///     AMD's driver writes it into a file,
///     and Nvidia's own library tells it together with the use of the card.
///     For every other card `sysinfo` asks Vulkan,
///     which only knows what the asking program itself has allocated.
/// Why:
///     The graph of such a card would stay at zero however full the card is.
///     With a chip without memory of its own,
///     a total would also count the computer's memory twice.
///     The kernel tells the real number of an Intel card only to programs with more rights
///     (`CAP_PERFMON`,
///     see `drm_xe_mem_region` in its `xe_drm.h`),
///     so there is nothing better to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const knowsTheWholeCard = ({ vendor, use }: { vendor?: string; use?: number }): boolean => ...;
/// ```
fn knows_the_whole_card(
    vendor: Option<&str>,
    usage: Option<f32>,
) -> bool {
    let Some(name) = vendor else {
        return false;
    };
    return name.contains("AMD") || (name.contains("NVIDIA") && usage.is_some());
}

/// What:
///     The line for the memory of a card.
///     Memory that the firmware sets aside for a chip inside the processor is no part of the kernel's `MemTotal`,
///     so adding it to the computer's own counts nothing twice.
fn memory_line(
    address: &str,
    name: &str,
    about: String,
) -> Line {
    return Line {
        key: format!("graphics/{address}/memory"),
        name: "In use".to_string(),
        about,
        unit: Unit::Bytes,
        adds_up_to: Some(MEMORY_IN_USE),
        shares_of_the_whole: 1,
        is_used_space: false,
        is_headline: false,
        first_graph: FirstGraph {
            key: format!("graphics/{address}/memory"),
            title: format!("{name} memory"),
            stacked: false,
            starts_hidden: false,
            place: FirstPlace::of(Part::GraphicsCard, address, Shows::Amount),
        },
    };
}

/// What:
///     A line in the graph that shows how busy a card is.
///     No line has the key of the graph,
///     because the settings file has to tell the two apart when the graph is split.
fn use_line(
    address: &str,
    name: &str,
    about: String,
    what: &str,
    line_name: &str,
) -> Line {
    return Line {
        key: format!("graphics/{address}/{what}"),
        name: line_name.to_string(),
        about,
        unit: Unit::Percent,
        adds_up_to: None,
        shares_of_the_whole: 1,
        is_used_space: false,
        is_headline: false,
        first_graph: FirstGraph {
            key: format!("graphics/{address}/use"),
            title: format!("{name} use"),
            stacked: false,
            starts_hidden: false,
            place: FirstPlace::of(Part::GraphicsCard, address, Shows::Use),
        },
    };
}

/// What:
///     How busy the memory of a card is,
///     which AMD's driver writes into a file of its own.
/// Why:
///     It tells whether the memory holds the card back.
///     The clock speed of the memory does not:
///     with several screens it stays at its highest step while the card has nothing to do.
///     `sysinfo` does not read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const putMemoryUse = ({ address, folders, names, sheet }: Args): void => ...;
/// ```
fn put_memory_use(
    address: &str,
    folders: &KernelFolders,
    names: &CardNames,
    sheet: &mut Sheet,
) {
    let file: std::path::PathBuf = folders
        .sys
        .join(format!("bus/pci/devices/{address}/mem_busy_percent"));
    // Other makers have no such file.
    let Some(busy) = number_in(&file) else {
        return;
    };
    let (name, about): (String, String) = names.get(address).cloned().unwrap_or_default();
    sheet.put(
        use_line(address, &name, about, "memory-use", "Memory"),
        Reading {
            value: busy,
            top: Some(WHOLE),
        },
    );
}

/// The lines of one card.
fn put(
    card: &Gpu,
    names: &CardNames,
    sheet: &mut Sheet,
) {
    let address: String = card.pci().to_string();
    let (name, about): (String, String) = names.get(&address).cloned().unwrap_or_default();
    if let Some(usage) = card.usage() {
        sheet.put(
            use_line(&address, &name, about.clone(), "busy", "In use"),
            Reading {
                value: f64::from(usage),
                top: Some(WHOLE),
            },
        );
    }
    if let Some(used) = card.used_memory()
        && knows_the_whole_card(card.vendor(), card.usage())
    {
        let mut top: Option<f64> = None;
        if let Some(total) = card.total_memory() {
            top = Some(total as f64);
        }
        sheet.put(
            memory_line(&address, &name, about),
            Reading {
                value: used as f64,
                top,
            },
        );
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "graphics_cards_tests.rs"]
mod tests;
