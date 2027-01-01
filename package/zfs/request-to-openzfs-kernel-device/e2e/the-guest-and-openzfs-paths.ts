// The guest paths, releases and bounds every step of the guest recipe shares.
//
// What:  the values more than one step of the recipe names, in one module of their own, so a step module and
//        run-fixture.ts read the same value instead of each carrying a copy.

//region The guest and OpenZFS paths


/**
 The guest user mvm's Ubuntu image creates; the delegated arms run as it.
 */
export const ACCOUNT = 'ubuntu';
/**
 Where OpenZFS 2.4.4 is installed inside the guest.
 */
export const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/**
 Where the release tarball is unpacked inside the guest.
 */
export const OPENZFS_SOURCE = '/root/zfs-2.4.4';
/**
 The release the design pins, which the module and userspace must report.
 */
export const OPENZFS_RELEASE = '2.4.4-1';
/**
 The fixture's own directory inside the guest, above its pools' images.
 */
export const FIXTURE_ROOT = '/home/zfs-step-2-fixture';
/**
 Where the crate is unpacked and built inside the guest.
 `/root` is unreadable to the delegated account,
 so the tree lives under `/opt`,
 which every account may traverse.
 */
export const CRATE_DIR = '/opt/zfs-step-2-crate';
/**
 The pool the delegated-account arms use, which the root suite prepares.
 */
export const ACCOUNT_POOL = 'zfsstep2-account';

/**
 The `PATH` the guest's OpenZFS 2.4.4 userspace needs.
 */
export const OPENZFS_PATH: string = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/**
 The OpenZFS userspace's library and program paths for a prebuilt run, with no compiler or cargo directory on PATH.
 */
export const STEP10_OPENZFS_PREBUILT: string = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/**
 The kernel release a prepared template (`--image`) must boot when the run names none.
 The module BTF the kernel exposes at {@link MODULE_BTF} exists only for the kernel whose headers the module is built
 against, and such a template brings its module along, so another release is refused here.
 `--kernel-release` names another one, which is what step 23's custom CachyOS template passes.
 */
export const EXPECTED_KERNEL_RELEASE = '6.8.0-147-generic';
/**
 The running kernel's own BTF, which module BTF is built against.
 */
export const KERNEL_BTF = '/sys/kernel/btf/vmlinux';
/**
 The file in a stored module folder naming the OpenZFS release the module and userspace were built for.
 */
export const OPENZFS_MODULE_RELEASE_MARKER = 'openzfs-release';
/**
 Where the running kernel exposes each loaded module's BTF.
 */
export const MODULE_BTF = '/sys/kernel/btf/zfs';
/**
 sha256 of `zfs-2.4.4.tar.gz`,
 from the project's signed `zfs-2.4.4.sha256.asc` asset
 (`https://github.com/openzfs/zfs/releases/download/zfs-2.4.4/zfs-2.4.4.sha256.asc`).
 */
export const OPENZFS_TARBALL_SHA256 = '2a3c70d55a37cc71618a95a60e81ad66530201eb118d37741dc92efcf848c8b1';
/**
 This step runs a prebuilt test without looking for a compiler or installing one.
 */
export const PREPARE_FOR_PREBUILT_TESTS = 'prepare-zfs';
/**
 Seconds one guest download may take before `curl` gives up.
 */
export const DOWNLOAD_TIMEOUT_SECONDS = 300;
/**
 How often `curl` retries a download that failed mid-transfer.
 */
export const DOWNLOAD_RETRIES = 2;
/**
 Milliseconds the package install may take on a cold mirror.
 */
export const PREPARE_PACKAGES_TIMEOUT_MS = 1_900_000;
/**
 Milliseconds the OpenZFS userspace and module build may take.
 */
export const PREPARE_BUILD_TIMEOUT_MS = 2_500_000;
/**
 Milliseconds the Rust toolchain and `cargo-nextest` install may take.
 */
export const PREPARE_TOOLCHAIN_TIMEOUT_MS = 1_600_000;
/**
 Milliseconds the crate's test build inside the guest may take.
 Measured 2026-12-17 in a two-vCPU guest with the one compiling job and swap file this recipe gives it: the cold
 release test build was still compiling after 24 minutes, and the same build on the tree it left finished in 13m 16s.
 The unoptimized test build finished in 2.556 s on a rented 8-vCPU machine on 2026-12-31 (wall, user 7.990 s, sys 1.043 s).
 45 minutes leaves room for the cold build on the smallest guest.
 */
export const CRATE_BUILD_TIMEOUT_MS = 2_700_000;
/**
 Milliseconds one live suite may take.
 */
export const SUITE_TIMEOUT_MS = 1_200_000;
/**
 Milliseconds the version and teardown records may take.
 */
export const RECORD_TIMEOUT_MS = 180_000;
/**
 Seconds the guest's own `timeout` fires before mvm's kill,
 so an overrun is written to
 the guest's log instead of losing the transport.
 */
export const GUEST_TIMEOUT_MARGIN_SECONDS = 60;

//endregion The guest and OpenZFS paths
