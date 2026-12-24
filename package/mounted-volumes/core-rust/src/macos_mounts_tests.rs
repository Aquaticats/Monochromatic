//! What:
//!     The controls of `macos_mounts.rs`,
//!     on records rebuilt from what `mount` printed on a Mac.
//! Why:
//!     The words `mount` prints name the flag bits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('volumeOfTheRecord', () => { ... });
//! ```

/// The code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FLAG_NAMES, type MacosRecord, volumeOfTheRecord } from './macos_mounts.ts';
/// ```
use super::{
    FLAG_NAMES,
    MacosRecord,
    volume_of_the_record,
};
/// The record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type MountedVolume } from './a_mounted_volume.ts';
/// ```
use crate::a_mounted_volume::MountedVolume;
/// What:
///     `Path` is a borrowed path.
/// Why:
///     Mount points are compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string.
/// ```
use std::path::Path;

/// What `mount` printed,
/// with the names of a person's volumes replaced.
const MOUNT: &str = include_str!("captured/macos-mount.txt");

/// Takes a line `<from> on <point> (<type>, <words>)` apart into the record the call would give.
fn record_of(line: &str) -> MacosRecord {
    // `split_once` cuts at the first occurrence; `expect` fails the test on a line without it.
    let (from, rest) = line.split_once(" on ").expect("a mount line");
    let (point, listed) = rest.rsplit_once(" (").expect("a mount line");
    let mut words = listed.trim_end_matches(')').split(", ");
    let file_system: &str = words.next().expect("a type");
    let mut flags: u32 = 0;
    for word in words {
        for &(bit, name) in FLAG_NAMES {
            if word == name {
                // `|=` sets the bit.
                flags |= bit;
            }
        }
    }
    // `into()` makes an owned list of the text's bytes.
    return MacosRecord {
        mounted_on: point.into(),
        mounted_from: from.into(),
        file_system: file_system.into(),
        flags,
    };
}

#[test]
fn each_record_of_a_mac_becomes_a_volume() {
    let volumes: Vec<MountedVolume> = MOUNT
        .lines()
        .map(record_of)
        .map(volume_of_the_record)
        .collect();
    assert_eq!(volumes.len(), MOUNT.lines().count());
    assert_eq!(volumes[0].mount_point, Path::new("/"));
    assert_eq!(volumes[0].source, "/dev/disk3s1s1");
    assert_eq!(volumes[0].read_only, Some(true));
    assert_eq!(volumes[0].options, ["read-only", "local", "journaled"]);
    assert_eq!(volumes[4].source, "map auto_home");
    assert_eq!(volumes[5].mount_point, Path::new("/Volumes/Drive A"));
    assert_eq!(volumes[5].file_system.as_deref(), Some("exfat".as_ref()));
    assert_eq!(volumes[5].read_only, Some(false));
}
