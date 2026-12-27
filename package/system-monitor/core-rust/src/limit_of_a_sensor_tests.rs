//! What:
//!     The controls of `limit_of_a_sensor.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('limitOf', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './limit_of_a_sensor.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::AKernel;

/// The limit of the processor in these tests.
const OF_THE_PROCESSOR: Option<f64> = Some(95.0);

/// What:
///     The limit of the first sensor of a kind,
///     on a chip with these files.
fn limit_with(
    prefix: &str,
    label: Option<&str>,
    divide: f64,
    of_the_processor: Option<f64>,
    files: &[(&str, &str)],
) -> Option<f64> {
    let kernel: AKernel = AKernel::new();
    for (file, text) in files {
        kernel.write(&format!("sys/chip/{file}"), text);
    }
    return limit_of(&AskedSensor {
        folder: &kernel.folders.sys.join("chip"),
        prefix,
        number: "1",
        label,
        divide,
        of_the_processor,
    });
}

/// The chip's own limit counts before the one of the processor's model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a temperature ends where the device says', () => ...);
/// ```
#[test]
fn a_temperature_ends_where_the_device_says() {
    let told: [(&str, &str); 1] = [("temp1_crit", "79850")];
    assert_eq!(limit_with("temp", None, 1_000.0, None, &told), Some(79.85));
    assert_eq!(
        limit_with("temp", Some("Core 0"), 1_000.0, OF_THE_PROCESSOR, &told),
        Some(79.85)
    );
    assert_eq!(
        limit_with("temp", Some("Tccd1"), 1_000.0, OF_THE_PROCESSOR, &[]),
        OF_THE_PROCESSOR
    );
    assert_eq!(limit_with("temp", None, 1_000.0, None, &[]), None);
    assert_eq!(
        limit_with("temp", None, 1_000.0, None, &[("temp1_crit", "0")]),
        None
    );
}

/// A temperature made for fans is not held against the limit of the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the temperature for fans has no limit beside the real one', () => ...);
/// ```
#[test]
fn the_temperature_for_fans_has_no_limit_beside_the_real_one() {
    let both: [(&str, &str); 2] = [("temp1_label", "Tctl"), ("temp2_label", "Tdie")];
    for (label, files, limit) in [
        ("Tctl", &both[..], None),
        ("Tdie", &both[..], OF_THE_PROCESSOR),
        ("Tctl", &both[..1], OF_THE_PROCESSOR),
    ] {
        assert_eq!(
            limit_with("temp", Some(label), 1_000.0, OF_THE_PROCESSOR, files),
            limit,
            "{label}"
        );
    }
}

/// Power,
/// fans and clocks have limits in files of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('power, fans and clocks have limits of their own', () => ...);
/// ```
#[test]
fn power_fans_and_clocks_have_limits_of_their_own() {
    assert_eq!(
        limit_with(
            "power",
            Some("PPT"),
            1_000_000.0,
            None,
            &[("power1_cap", "145000000")]
        ),
        Some(145.0)
    );
    assert_eq!(
        limit_with("fan", None, 1.0, None, &[("fan1_max", "3500")]),
        Some(3_500.0)
    );
    let levels: [(&str, &str); 1] = [(
        "device/pp_dpm_sclk",
        "0: 255Mhz\n1: 1111Mhz *\n2: 2356Mhz\n",
    )];
    assert_eq!(
        limit_with("freq", Some("sclk"), 1_000_000.0, None, &levels),
        Some(2_356.0)
    );
    assert_eq!(
        limit_with("freq", Some("mclk"), 1_000_000.0, None, &levels),
        None
    );
    assert_eq!(
        limit_with("freq", None, 1_000_000.0, None, &[("device/pp_dpm_", "?")]),
        None
    );
}
