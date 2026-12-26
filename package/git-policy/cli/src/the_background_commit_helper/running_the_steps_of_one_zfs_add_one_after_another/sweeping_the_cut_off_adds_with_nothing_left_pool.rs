//! What:
//!  The two questions the sweep asks the pool before a cut-off add's records may go,
//!  and the release's answer through the kernel's ZFS device.
//! Why:
//!  The commit service's sweep asks the real pool once,
//!  while the controls answer with a stand-in,
//!  and a pool that cannot be asked is no proof that a clone or a snapshot is gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pool = new LivePoolLook(OpenedDevice.open());
//! const absent = pool.objectIsAbsent(name);
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentityReading;

/// What:
///  The two questions the pool is asked before a record may go:
///  whether one named object is absent,
///  and whether the pool answers at all.
/// Why:
///  A pool that cannot be asked is no proof that a clone or a snapshot is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PoolLook { objectIsAbsent(name: string): boolean; poolIsReadable(): void; }
/// ```
pub(crate) trait PoolLook {
    /// Whether the named dataset or snapshot is absent from the pool,
    /// or the pool refused the read.
    fn object_is_absent(
        &self,
        name: &str,
    ) -> Result<bool, String>;
    /// Whether the pool could be opened and read.
    fn pool_is_readable(&self) -> Result<(), String>;
}

/// What:
///  The release's answer to [`PoolLook`],
///  through the kernel's ZFS device.
/// Why:
///  The commit service's sweep asks the real pool once,
///  while the controls answer with a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LivePoolLook implements PoolLook { ... }
/// ```
pub(crate) struct LivePoolLook {
    /// The opened device,
    /// or the refusal that kept it closed.
    device: Result<OpenedDevice, String>,
}

impl LivePoolLook {
    /// Open the kernel's ZFS device once for this sweep.
    pub(crate) fn open() -> LivePoolLook {
        return LivePoolLook {
            device: OpenedDevice::open(),
        };
    }
}

impl PoolLook for LivePoolLook {
    fn object_is_absent(
        &self,
        name: &str,
    ) -> Result<bool, String> {
        let device: &OpenedDevice = match &self.device {
            Ok(device) => device,
            Err(reason) => return Err(reason.clone()),
        };
        return match device.identity_reading(name) {
            ObjectIdentityReading::Present(_identity) => Ok(false),
            ObjectIdentityReading::Absent(_) => Ok(true),
            ObjectIdentityReading::Refused(reason) => Err(reason),
        };
    }

    fn pool_is_readable(&self) -> Result<(), String> {
        return match &self.device {
            Ok(_device) => Ok(()),
            Err(reason) => Err(reason.clone()),
        };
    }
}
