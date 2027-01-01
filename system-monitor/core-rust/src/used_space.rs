//! What:
//!     How full each ZFS pool and each other disk is.
//! Why:
//!     A ZFS file system only answers for itself:
//!     what its snapshots and the other file systems of the pool hold is missing from its own numbers.
//!     The pool's top file system counts all of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class UsedSpace { read({ folders, sheet }): void }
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
/// Where the kernel's files are,
/// and the names in a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders, namesIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    names_in,
};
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
///     This repository's reader of the mount table,
///     and the record of one mounted volume.
/// Why:
///     It reads the kernel's table without asking any volume,
///     so a disk that hangs cannot hang this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs'; // `/proc/self/mountinfo`, split by hand
/// ```
use monochromatic_mounted_volumes::{
    a_mounted_volume::MountedVolume,
    linux_mount_table::volumes_in_the_mount_table,
};
/// What:
///     This repository's requests to the ZFS module of the kernel.
///     `check_module_layout` compares the loaded module with the one the crate was written for,
///     `LayoutRequest` names the files for that,
///     and `ZfsDevice` asks for the properties of a file system.
/// Why:
///     Starting the `zfs` program every second would cost more than everything else here together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process'; // `zfs list -Hp -d 0 -o name,used,avail`
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    LayoutRequest,
    ZfsDevice,
    check_module_layout,
};
/// What:
///     `statvfs` asks the file system of a path how large and how free it is;
///     `StatVfs` is the answer.
/// Why:
///     It is the same question `df` asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statfsSync } from 'node:fs';
/// ```
use rustix::fs::{
    StatVfs,
    statvfs,
};
/// What:
///     A set of values without repeats,
///     like a `Set`.
/// Why:
///     A disk can be mounted at several places and is shown once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;
/// What:
///     A thread whose answer can be waited for,
///     like the `Promise` of a worker.
/// Why:
///     The check of the ZFS module takes about a tenth of a second,
///     and no other reading has to wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Promise<ZfsDevice>`.
/// ```
use std::thread::JoinHandle;

/// The start of the source of a volume that is on a disk of this computer.
const ON_A_DEVICE: &str = "/dev/";

/// The name the mount table gives ZFS.
const ZFS: &str = "zfs";

/// What a person reads about a pool.
const A_POOL: &str = "ZFS pool, with its snapshots";

/// What adding up used space gives.
const SPACE_IN_USE: &str = "space in use";

/// What:
///     Whether the pools can be asked.
///     An `enum` whose values can carry something:
///     `Open` holds the open device.
/// Why:
///     The check reads several megabytes,
///     so it is done once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Zfs = { kind: 'notAsked' } | { kind: 'asking'; answer: Promise<ZfsDevice> }
///   | { kind: 'open'; device: ZfsDevice } | { kind: 'refused' };
/// ```
#[derive(Default)]
enum Zfs {
    /// Nobody asked yet.
    /// `#[default]` marks the value a new one starts with.
    #[default]
    NotAsked,
    /// The check goes on,
    /// on a thread of its own.
    Asking(
        /// The answer to come.
        JoinHandle<Result<ZfsDevice, String>>,
    ),
    /// The module is the one the crate knows,
    /// and its device is open.
    Open(
        /// The open device.
        ZfsDevice,
    ),
    /// The module cannot be asked;
    /// the reason was handed on.
    Refused,
}

/// The reader of used space.
#[derive(Default)]
pub struct UsedSpace {
    /// The way to the pools.
    zfs: Zfs,
    /// Why pools have no line,
    /// until someone takes it.
    missing: Option<String>,
}

/// The line of one volume.
fn line(
    name: &str,
    about: &str,
) -> Line {
    return Line {
        key: format!("space/{name}"),
        name: name.to_string(),
        about: about.to_string(),
        unit: Unit::Bytes,
        adds_up_to: Some(SPACE_IN_USE),
        shares_of_the_whole: 1,
        is_used_space: true,
        is_headline: false,
        first_graph: FirstGraph {
            key: "space".to_string(),
            title: "Used space".to_string(),
            stacked: false,
            starts_hidden: false,
            place: FirstPlace::of(Part::UsedSpace, "", Shows::Amount),
        },
    };
}

/// What:
///     Writes one volume.
/// Why:
///     The amount and the size go together;
///     whoever draws them decides between percent and amounts.
fn put(
    sheet: &mut Sheet,
    name: &str,
    about: &str,
    used: f64,
    size: f64,
) {
    if size <= 0.0 {
        return;
    }
    sheet.put(
        line(name, about),
        Reading {
            value: used,
            top: Some(size),
        },
    );
}

/// What:
///     A number property of a ZFS file system.
///     Each property is a list of its own with the value under `value`.
/// Why:
///     The kernel answers with a list of lists.
fn property(
    properties: &monochromatic_zfs_request_to_openzfs_kernel_device::nvlist::NvList,
    name: &str,
) -> Option<f64> {
    let value: u64 = properties.get_list(name)?.get_u64("value")?;
    return Some(value as f64);
}

/// The methods of the reader.
impl UsedSpace {
    /// What:
    ///     Reads every pool and every other mounted disk.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        sheet: &mut Sheet,
    ) {
        self.read_pools(folders, sheet);
        read_other_disks(folders, sheet);
    }

    /// What:
    ///     Why pools have no line,
    ///     told once.
    ///     `take` hands out what is there and leaves `None` behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeMissing(): string | undefined
    /// ```
    pub fn take_missing(&mut self) -> Option<String> {
        return self.missing.take();
    }

    /// What:
    ///     Asks the kernel for each imported pool.
    /// Why:
    ///     The module makes a folder for each pool it has imported.
    fn read_pools(
        &mut self,
        folders: &KernelFolders,
        sheet: &mut Sheet,
    ) {
        let folder: std::path::PathBuf = folders.proc.join("spl/kstat/zfs");
        for pool in names_in(&folder) {
            if !folder.join(&pool).is_dir() {
                continue;
            }
            let Some(device) = self.device(folders) else {
                // The pool is there, and its numbers come when ZFS was checked.
                sheet.put_when_known(line(&pool, A_POOL), None);
                continue;
            };
            let properties = match device.objset_stats(&pool) {
                Ok(identity) => identity.properties,
                Err(error) => {
                    tracing::debug!(%error, pool, "the pool could not be read");
                    continue;
                }
            };
            let (Some(used), Some(available)) = (
                property(&properties, "used"),
                property(&properties, "available"),
            ) else {
                continue;
            };
            put(sheet, &pool, A_POOL, used, used + available);
        }
    }

    /// What:
    ///     The open device,
    ///     or `None` while the check goes on and when this ZFS cannot be asked.
    ///     It never waits.
    /// Why:
    ///     A module of another release can expect another layout of the question,
    ///     and would read it as something else.
    fn device(
        &mut self,
        folders: &KernelFolders,
    ) -> Option<&ZfsDevice> {
        // `take` moves the state out and leaves `NotAsked`; each arm says what comes in its place.
        self.zfs = match std::mem::take(&mut self.zfs) {
            Zfs::NotAsked => {
                // The thread needs folders of its own.
                let own_folders: KernelFolders = folders.clone();
                let started = std::thread::Builder::new()
                    .name("check-zfs".to_string())
                    .spawn(move || return open_zfs(&own_folders));
                match started {
                    Ok(thread) => Zfs::Asking(thread),
                    Err(error) => {
                        tracing::debug!(%error, "ZFS could not be checked, because no thread could be started");
                        // The next look tries again.
                        Zfs::NotAsked
                    }
                }
            }
            Zfs::Asking(thread) if thread.is_finished() => {
                match thread.join() {
                    Ok(Ok(device)) => Zfs::Open(device),
                    Ok(Err(reason)) => {
                        tracing::warn!(reason);
                        self.missing = Some(reason);
                        Zfs::Refused
                    }
                    Err(_broken_down) => {
                        self.missing = Some("ZFS pools have no used space here, because the check of ZFS broke down.".to_string());
                        Zfs::Refused
                    }
                }
            }
            same => same,
        };
        // `&self.zfs` lends the value, so the device stays where it is.
        return match &self.zfs {
            Zfs::Open(device) => Some(device),
            Zfs::NotAsked | Zfs::Asking(_) | Zfs::Refused => None,
        };
    }
}

/// What:
///     Checks the module and opens its device.
///     An error is a sentence for the person in front of the screen,
///     with the technical reason in a line of its own.
fn open_zfs(folders: &KernelFolders) -> Result<ZfsDevice, String> {
    let checked = check_module_layout(&LayoutRequest {
        base_btf: &folders.sys.join("kernel/btf/vmlinux"),
        module_btf: &folders.sys.join("kernel/btf/zfs"),
    });
    if let Err(refusal) = checked {
        return Err(format!(
            "ZFS pools have no used space here, because this program does not know the ZFS that is running.\n{refusal}"
        ));
    }
    return match ZfsDevice::open() {
        Ok(device) => Ok(device),
        Err(error) => Err(format!(
            "ZFS pools have no used space here, because ZFS could not be asked.\n{error}"
        )),
    };
}

/// What:
///     Whether a volume is on a disk of this computer,
///     can be written to and is not ZFS.
/// Why:
///     A network folder can take forever to answer.
///     The memory's own file systems are not space that fills up,
///     and neither is a read-only image,
///     which is always full.
fn is_on_a_disk(volume: &MountedVolume) -> bool {
    // `matches!` with an `if` is true only for a value that also meets the condition.
    let is_zfs: bool = matches!(&volume.file_system, Some(name) if name == ZFS);
    let is_read_only: bool = volume.read_only == Some(true);
    return !is_zfs && !is_read_only && volume.source.to_string_lossy().starts_with(ON_A_DEVICE);
}

/// The used space of every mounted disk that is not ZFS.
fn read_other_disks(
    folders: &KernelFolders,
    sheet: &mut Sheet,
) {
    let table: Vec<u8> = match std::fs::read(folders.proc.join("self/mountinfo")) {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::debug!(%error, "the mount table could not be read");
            return;
        }
    };
    let volumes: Vec<MountedVolume> = match volumes_in_the_mount_table(&table) {
        Ok(read) => read,
        Err(error) => {
            tracing::debug!(%error, "the mount table has a line this program does not know");
            return;
        }
    };
    let mut seen: HashSet<std::ffi::OsString> = HashSet::new();
    for volume in volumes {
        // `insert` answers `false` when the source was there already.
        if !is_on_a_disk(&volume) || !seen.insert(volume.source.clone()) {
            continue;
        }
        let answer: StatVfs = match statvfs(&volume.mount_point) {
            Ok(space) => space,
            Err(error) => {
                tracing::debug!(%error, "a volume did not say how full it is");
                continue;
            }
        };
        let block: f64 = answer.f_frsize as f64;
        let used: f64 = answer.f_blocks.saturating_sub(answer.f_bfree) as f64 * block;
        // What the system keeps for itself is neither used nor free for a person, so the size leaves it out, as `df` does.
        let size: f64 = used + answer.f_bavail as f64 * block;
        put(
            sheet,
            &volume.mount_point.to_string_lossy(),
            &volume.source.to_string_lossy(),
            used,
            size,
        );
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "used_space_tests.rs"]
mod tests;
