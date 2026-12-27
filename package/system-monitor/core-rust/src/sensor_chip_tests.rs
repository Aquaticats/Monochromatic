//! What:
//!     The controls of `sensor_chip.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('chipsIn', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './sensor_chip.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::AKernel;

/// What:
///     The title and the longer text of a chip with this name on this device.
///     `files` are written beside the device.
fn known_as(
    name: &str,
    files: &[&str],
) -> (String, String) {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/class/hwmon/hwmon0/name", name);
    kernel.link("sys/class/hwmon/hwmon0/device", "sys/devices/it");
    for file in files {
        kernel.write(&format!("sys/devices/it/{file}"), "Model");
    }
    let chip: Chip = chip_in(
        &kernel.folders.sys.join("class/hwmon/hwmon0"),
        &CardNames::new(),
    )
    .expect("a chip with a name");
    return (chip.title, chip.about);
}

/// Names of drivers turn into names of things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('known chips have plain names', () => ...);
/// ```
#[test]
fn known_chips_have_plain_names_and_others_keep_the_kernels() {
    for (name, title) in [
        ("k10temp", "Processor"),
        ("amdgpu", "Graphics card"),
        ("spd5118", "Memory"),
        ("nct6687", "Board"),
        ("nct6799", "Board"),
        ("it8689", "Board"),
        ("asusec", "Board"),
        ("ath12k_hwmon", "Wi-Fi"),
        ("iwlwifi_1", "Wi-Fi"),
        ("mt7921_phy0", "Wi-Fi"),
        ("prom21_xhci", "Chipset USB"),
        ("acpitz", "acpitz"),
    ] {
        let (known, about) = known_as(name, &[]);
        assert_eq!(known, title);
        // The kernel's name stays within reach.
        assert!(about.contains(name), "{about}");
    }
    // A title that was shortened to fit is written out in the longer text.
    let (_title, about) = known_as("nct6687", &[]);
    assert!(about.contains("motherboard"), "{about}");
}

/// A disk's temperature goes by the same name as its speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the chip of a disk is named after the disk', () => ...);
/// ```
#[test]
fn the_chip_of_a_disk_is_named_after_the_disk() {
    let model: String = "Model".to_string();
    for (name, files, disk) in [
        ("nvme", vec!["model", "nvme0n1/size"], "nvme0n1"),
        // The path to the disk stands between the numbers.
        ("nvme", vec!["model", "nvme10c0n2/size"], "nvme10n2"),
        ("drivetemp", vec!["model", "block/sda/size"], "sda"),
    ] {
        assert_eq!(known_as(name, &files), (disk.to_string(), model.clone()));
    }
    // `ng0n1` is another way to the same disk and `nvme-subsystem` is none.
    assert_eq!(
        known_as("nvme", &["model", "ng0n1/dev", "nvme-subsystem/x"]).0,
        "Model"
    );
}

/// A network card's chip goes by the name of its connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the chip of a network card is named after its connection', () => ...);
/// ```
#[test]
fn the_chip_of_a_network_card_is_named_after_its_connection() {
    assert_eq!(known_as("r8169_0_800:00", &["net/enp8s0/mtu"]).0, "enp8s0");
}

/// A Wi-Fi card's chip hangs two folders below the card that has the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the chip of a Wi-Fi card belongs to its connection', () => ...);
/// ```
#[test]
fn the_chip_of_a_wifi_card_belongs_to_its_connection() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/class/hwmon/hwmon9/name", "ath12k_hwmon");
    kernel.link(
        "sys/class/hwmon/hwmon9/device",
        "sys/devices/0000:09:00.0/ieee80211/phy0",
    );
    kernel.write("sys/devices/0000:09:00.0/net/wlan0/mtu", "1500");
    let chip: Chip = chip_in(
        &kernel.folders.sys.join("class/hwmon/hwmon9"),
        &CardNames::new(),
    )
    .expect("a chip with a name");
    assert_eq!(chip.title, "wlan0");
    assert_eq!(
        chip.place(Shows::Temperature),
        FirstPlace::of(Part::Network, "wlan0", Shows::Temperature)
    );
}

/// A folder without a name is no chip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a folder without a name is left out', () => ...);
/// ```
#[test]
fn a_folder_without_a_name_is_left_out() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/class/hwmon/hwmon0/temp1_input", "1");
    let all: PathBuf = kernel.folders.sys.join("class/hwmon");
    assert!(chips_in(&all, &["hwmon0".to_string()], &CardNames::new()).is_empty());
}
