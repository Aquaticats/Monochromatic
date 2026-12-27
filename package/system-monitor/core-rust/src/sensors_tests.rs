//! What:
//!     The controls of `sensors.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Sensors', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './sensors.ts';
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

/// The address of the graphics card.
const CARD: &str = "0000:03:00.0";

/// A computer with a processor,
/// a graphics card,
/// a disk,
/// two memory modules and a board with a fan that stands still.
fn computer() -> AKernel {
    let kernel: AKernel = AKernel::new();
    for (chip, name, device) in [
        (0, "k10temp", "0000:00:18.3"),
        (1, "amdgpu", CARD),
        (2, "nvme", "nvme0"),
        (3, "spd5118", "1-0053"),
        (4, "spd5118", "1-0051"),
        (5, "nct6799", "nct6775.656"),
    ] {
        kernel.write(&format!("sys/class/hwmon/hwmon{chip}/name"), name);
        kernel.link(
            &format!("sys/class/hwmon/hwmon{chip}/device"),
            &format!("sys/devices/{device}"),
        );
    }
    for (file, text) in [
        ("hwmon0/temp1_input", "54500"),
        ("hwmon0/temp1_label", "Tctl"),
        ("hwmon1/temp1_input", "40000"),
        ("hwmon1/temp1_label", "edge"),
        ("hwmon1/temp2_input", "47000"),
        ("hwmon1/temp2_label", "junction"),
        ("hwmon1/fan1_input", "0"),
        ("hwmon1/power1_average", "35000000"),
        ("hwmon1/power1_label", "PPT"),
        ("hwmon1/freq1_input", "2500000000"),
        ("hwmon1/freq1_label", "sclk"),
        ("hwmon1/freq2_input", "1124000000"),
        ("hwmon1/freq2_label", "mclk"),
        ("hwmon2/temp1_input", "43850"),
        ("hwmon2/temp1_crit", "79850"),
        ("hwmon3/temp1_input", "41000"),
        ("hwmon4/temp1_input", "42000"),
        ("hwmon5/fan1_input", "0"),
        ("hwmon5/fan2_input", "900"),
        // The board has a sensor without a cable, which reads far below freezing.
        ("hwmon5/temp1_input", "-128000"),
        ("hwmon5/power1_average", "5000000"),
    ] {
        kernel.write(&format!("sys/class/hwmon/{file}"), text);
    }
    kernel.write("sys/devices/nvme0/model", "Model of the disk");
    return kernel;
}

/// A reader that waits long enough for any computer,
/// however busy it is.
fn patient() -> Sensors {
    return Sensors {
        longest_wait: Duration::from_secs(60),
        ..Sensors::default()
    };
}

/// The names of the graphics cards.
fn cards() -> CardNames {
    // `from` makes the map of a list of pairs.
    return CardNames::from([(
        CARD.to_string(),
        (
            "Radeon".to_string(),
            "Radeon with a longer name".to_string(),
        ),
    )]);
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn every_chip_has_graphs_a_person_knows_the_names_of() {
    let mut sheet: Sheet = Sheet::default();
    patient().read(&computer().folders, &cards(), &mut sheet);
    assert_eq!(
        titles_of(&sheet),
        [
            "Processor temp",
            "Radeon temp",
            "Radeon fans",
            "Radeon power",
            "Radeon clock",
            "Radeon mem clock",
            "Model of the disk temp",
            "Memory 2 temp",
            "Memory 1 temp",
            "Motherboard fans",
        ]
    );
}

#[test]
fn numbers_are_in_the_units_of_their_lines() {
    let mut sheet: Sheet = Sheet::default();
    patient().read(&computer().folders, &cards(), &mut sheet);
    let of_card = |sensor: &str| -> Option<f64> {
        return value_of(&sheet, &format!("sensor/amdgpu-{CARD}/{sensor}"));
    };
    assert_eq!(of_card("temp2"), Some(47.0));
    assert_eq!(of_card("power1"), Some(35.0));
    assert_eq!(of_card("freq1"), Some(2_500.0));
    // The fans of a cool graphics card stand still, and that is worth a line.
    assert_eq!(of_card("fan1"), Some(0.0));
    assert_eq!(
        value_of(&sheet, "sensor/k10temp-0000:00:18.3/temp1"),
        Some(54.5)
    );
}

#[test]
fn a_reading_brings_the_limit_somebody_tells() {
    let kernel: AKernel = computer();
    kernel.write(
        "proc/cpuinfo",
        "model name\t: AMD Ryzen 9 7950X 16-Core Processor\n",
    );
    let mut sheet: Sheet = Sheet::default();
    patient().read(&kernel.folders, &cards(), &mut sheet);
    let limit_of = |key: &str| -> Option<f64> {
        let position: usize = sheet
            .lines()
            .iter()
            .position(|line| return line.key == key)?;
        return sheet.readings()[position]?.top;
    };
    assert_eq!(limit_of("sensor/nvme-nvme0/temp1"), Some(79.85));
    assert_eq!(limit_of("sensor/k10temp-0000:00:18.3/temp1"), Some(95.0));
    // The limit of the processor is nobody else's.
    assert_eq!(limit_of(&format!("sensor/amdgpu-{CARD}/temp1")), None);
    assert_eq!(limit_of("sensor/nct6799-nct6775.656/fan2"), None);
}

#[test]
fn a_fan_without_a_cable_has_no_line_until_it_turns() {
    let kernel: AKernel = computer();
    let mut sensors: Sensors = patient();
    let mut sheet: Sheet = Sheet::default();
    sensors.read(&kernel.folders, &cards(), &mut sheet);
    let key: &str = "sensor/nct6799-nct6775.656/fan1";
    assert!(!sheet.knows(key));
    assert!(!sheet.knows("sensor/nct6799-nct6775.656/temp1"));
    kernel.write("sys/class/hwmon/hwmon5/fan1_input", "500");
    sensors.read(&kernel.folders, &cards(), &mut sheet);
    assert_eq!(value_of(&sheet, key), Some(500.0));
    // Once it has a line, standing still is a reading.
    kernel.write("sys/class/hwmon/hwmon5/fan1_input", "0");
    sensors.read(&kernel.folders, &cards(), &mut sheet);
    assert_eq!(value_of(&sheet, key), Some(0.0));
}

#[test]
fn a_sensor_that_stops_answering_leaves_a_gap() {
    let kernel: AKernel = computer();
    let mut sensors: Sensors = patient();
    let mut sheet: Sheet = Sheet::default();
    sensors.read(&kernel.folders, &cards(), &mut sheet);
    kernel.remove("sys/class/hwmon/hwmon2/temp1_input");
    sheet.start_a_new_moment();
    sensors.read(&kernel.folders, &cards(), &mut sheet);
    assert_eq!(value_of(&sheet, "sensor/nvme-nvme0/temp1"), None);
}

#[test]
fn sensors_say_what_they_measure() {
    for (label, prefix, name) in [
        (None, "fan", "Fan 3"),
        (None, "power", "Power"),
        (None, "temp", "Sensor 3"),
        (Some("sclk"), "freq", "Core"),
        (Some("mclk"), "freq", "Memory"),
        (Some("mem"), "temp", "Memory"),
        (Some("edge"), "temp", "Edge"),
        (Some("junction"), "temp", "Hottest spot"),
        (Some("PPT"), "power", "Power"),
        (Some("Tccd1"), "temp", "Tccd1"),
    ] {
        assert_eq!(sensor_name(label.map(str::to_string), prefix, "3"), name);
    }
}

#[test]
fn a_graphics_card_nobody_named_is_still_one() {
    let mut sheet: Sheet = Sheet::default();
    patient().read(&computer().folders, &CardNames::new(), &mut sheet);
    assert!(titles_of(&sheet).contains(&"Graphics card temp"));
}

#[test]
fn a_computer_without_sensors_has_none() {
    let mut sheet: Sheet = Sheet::default();
    patient().read(&AKernel::new().folders, &cards(), &mut sheet);
    assert!(sheet.lines().is_empty());
}

/// The disk waits with its answer until the first look is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a chip that is slow holds up no other, and its answer counts at the next look', () => ...);
/// ```
#[test]
fn a_chip_that_is_slow_holds_up_no_other_and_its_answer_counts_at_the_next_look() {
    const DISK: &str = "sensor/nvme-nvme0/temp1";
    const FILE_OF_THE_DISK: &str = "sys/class/hwmon/hwmon2/temp1_input";
    let wait: Duration = Duration::from_secs(1);
    let kernel: AKernel = computer();
    kernel.keep_waiting(FILE_OF_THE_DISK);
    let mut sensors: Sensors = Sensors {
        longest_wait: wait,
        ..Sensors::default()
    };
    let mut sheet: Sheet = Sheet::default();
    let start: Instant = Instant::now();
    sensors.read(&kernel.folders, &cards(), &mut sheet);
    // The look waited as long as it may, and then went on without the disk.
    assert!(start.elapsed() >= wait);
    assert_eq!(value_of(&sheet, DISK), None);
    // Chips before and behind the disk have their numbers.
    assert_eq!(
        value_of(&sheet, "sensor/k10temp-0000:00:18.3/temp1"),
        Some(54.5)
    );
    assert_eq!(
        value_of(&sheet, "sensor/nct6799-nct6775.656/fan2"),
        Some(900.0)
    );
    kernel.answer(FILE_OF_THE_DISK, "43850");
    sheet.start_a_new_moment();
    sensors.read(&kernel.folders, &cards(), &mut sheet);
    assert_eq!(value_of(&sheet, DISK), Some(43.85));
}

/// The clock speed of a card's memory says which step was chosen and not how busy it is,
/// so only its graph starts hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('only the clock of the memory starts hidden', () => ...);
/// ```
#[test]
fn only_the_clock_of_the_memory_starts_hidden() {
    let mut sheet: Sheet = Sheet::default();
    patient().read(&computer().folders, &cards(), &mut sheet);
    for line in sheet.lines() {
        assert_eq!(
            line.first_graph.starts_hidden,
            line.first_graph.title == "Radeon mem clock",
            "{}",
            line.first_graph.title
        );
    }
}
