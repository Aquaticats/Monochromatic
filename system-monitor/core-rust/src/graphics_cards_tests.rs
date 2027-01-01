//! What:
//!     The controls of `graphics_cards.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('GraphicsCards', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './graphics_cards.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::{
    AKernel,
    titles_of,
    value_of,
};

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_card_goes_by_the_name_it_is_sold_under() {
    for (model, name) in [
        (
            Some("Navi 33 [Radeon RX 7600/7600 XT/7600M XT/7600S/7700S / PRO W7600]"),
            "RX 7600",
        ),
        (Some("GeForce RTX 4070"), "RTX 4070"),
        // Without its brand this could be anything.
        (Some("Granite Ridge [Radeon 610M]"), "Radeon 610M"),
        (Some("Raphael"), "Raphael"),
        (Some("AD104 [unclosed"), "AD104 [unclosed"),
        (None, "Graphics card"),
    ] {
        assert_eq!(short_name(model), name);
    }
}

#[test]
fn only_the_memory_of_a_whole_card_is_shown() {
    const AMD: Option<&str> = Some("Advanced Micro Devices, Inc. [AMD/ATI]");
    const NVIDIA: Option<&str> = Some("NVIDIA Corporation");
    for (vendor, usage, is_whole) in [
        (AMD, Some(12.0), true),
        // Some of its older chips have no file for the use, and the one for the memory still counts.
        (AMD, None, true),
        (NVIDIA, Some(0.0), true),
        // Without Nvidia's own driver the number is from Vulkan.
        (NVIDIA, None, false),
        (Some("Intel Corporation"), None, false),
        (None, Some(1.0), false),
    ] {
        assert_eq!(knows_the_whole_card(vendor, usage), is_whole, "{vendor:?}");
    }
}

#[test]
fn the_memory_of_a_card_adds_up_with_the_computers_own() {
    let line: Line = memory_line("0000:03:00.0", "RX 7600", "Navi 33".to_string());
    assert_eq!(line.adds_up_to, Some(MEMORY_IN_USE));
    assert_eq!(line.first_graph.title, "RX 7600 memory");
    assert_eq!(line.key, "graphics/0000:03:00.0/memory");
}

#[test]
fn every_card_of_this_computer_has_a_name_for_its_sensors() {
    let mut cards: GraphicsCards = GraphicsCards::default();
    assert!(cards.names().is_empty(), "nothing was looked for yet");
    let mut sheet: Sheet = Sheet::default();
    cards.read(&KernelFolders::default(), &mut sheet);
    // A test computer may have no card, and then there is no line either.
    for line in sheet.lines() {
        let address: &str = line.key.split('/').nth(1).unwrap_or_default();
        assert!(cards.names().contains_key(address));
    }
}

/// The load of the memory stands beside that of the card,
/// and a card that does not tell it gets no line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the memory of a card says how busy it is', () => ...);
/// ```
#[test]
fn the_memory_of_a_card_says_how_busy_it_is() {
    const ADDRESS: &str = "0000:03:00.0";
    let kernel: AKernel = AKernel::new();
    let mut sheet: Sheet = Sheet::default();
    let names: CardNames = CardNames::from([(
        ADDRESS.to_string(),
        ("RX 7600".to_string(), "Navi 33".to_string()),
    )]);
    put_memory_use(ADDRESS, &kernel.folders, &names, &mut sheet);
    assert!(sheet.lines().is_empty());
    kernel.write(
        &format!("sys/bus/pci/devices/{ADDRESS}/mem_busy_percent"),
        "37",
    );
    put_memory_use(ADDRESS, &kernel.folders, &names, &mut sheet);
    assert_eq!(titles_of(&sheet), ["RX 7600 use"]);
    for what in ["busy", "memory-use"] {
        let one: Line = use_line(ADDRESS, "RX 7600", String::new(), what, "In use");
        assert_ne!(one.key, one.first_graph.key);
    }
    assert_eq!(
        value_of(&sheet, &format!("graphics/{ADDRESS}/memory-use")),
        Some(37.0)
    );
}
