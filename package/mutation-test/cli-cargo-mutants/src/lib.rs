//! Shared Rust support for mutation testing.
//!
//! Keeps the shared mutation operations separate from the Git-specific controls.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `container_options_constants.rs`:
//!   defaults,
//!   option flags and protocol names.
//! - `container_options_errors.rs`:
//!   typed tooling failure and exact diagnostics.
//! - `container_options_disk_weight_types.rs`:
//!   disk-weight records and injected options.
//! - `container_options_cgroup_files.rs`:
//!   read-only cgroup file probes.
//! - `container_options_cgroup_support.rs`:
//!   rootful and rootless io.weight support checks.
//! - `container_options_disk_weight.rs`:
//!   disk-weight builder and support dispatch.
//! - `container_options_limits.rs`:
//!   container limits,
//!   arithmetic and argument builders.
//! - `container_options_limit_options.rs`:
//!   container limit option parser.
//! - `container_options_clap.rs`:
//!   reusable clap command-line limit options.
//! - `container_options_user.rs`:
//!   Podman keep-id user namespace argument.
//! - `container_options_systemd_run.rs`:
//!   capped transient systemd user unit arguments.
//! - `container_options_task_arguments.rs`:
//!   campaign task argument builder.

/// What:
///  Fixed defaults,
///  option flags and protocol names of the mutation container helpers.
/// Why:
///  Callers share one spelling of every flag and numeric bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as constants from './constants.ts';
/// ```
pub mod container_options_constants;

/// What:
///  The typed tooling error with the exact TypeScript diagnostic sentences.
/// Why:
///  Rejected options branch by variant and compare one rendered message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod container_options_errors;

/// What:
///  Records and injected inputs for the disk-weight and cgroup checks.
/// Why:
///  File probes,
///  support checks and the public builder share one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DiskWeightOptions, DiskWeightSupport } from './disk-weight-options.ts';
/// ```
pub mod container_options_disk_weight_types;

/// What:
///  Read-only cgroup filesystem probes and kernel io.weight detection.
/// Why:
///  Disk-weight support is observed without starting a container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as files from './disk-weight-files.ts';
/// ```
pub mod container_options_cgroup_files;

/// What:
///  Rootful and rootless cgroup hierarchy support checks.
/// Why:
///  Only a proved absence drops the disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hierarchyVersionOf, rootfulSupportOf, rootlessSupportOf } from './disk-weight-support.ts';
/// ```
pub mod container_options_cgroup_support;

/// What:
///  Public disk-weight support dispatch and Podman weight arguments.
/// Why:
///  Started containers take the least weight unless the switch or cgroup tree proves otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diskWeightArguments, diskWeightSupportOf } from '@monochromatic-dev/container-limit-core/ts';
/// ```
pub mod container_options_disk_weight;

/// What:
///  Container limits,
///  validation,
///  arithmetic and Podman argument builders.
/// Why:
///  Defaults and overrides stay pure and testable before any container starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as limits from './container-limits.ts';
/// ```
pub mod container_options_limits;

/// What:
///  Parser for the memory,
///  CPU and process limit options.
/// Why:
///  Tasks strip these options before their own grammar sees the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseContainerLimitOptions } from './container-limits.ts';
/// ```
pub mod container_options_limit_options;

/// What:
///  Reusable clap command-line options for container limits.
/// Why:
///  Rust commands get generated usage while validation keeps the shared exact diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Args } from 'clap';
/// ```
pub mod container_options_clap;

/// What:
///  Podman keep-id user namespace argument builder.
/// Why:
///  Bind-mounted output belongs to the host user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepIdArguments } from './container-user.ts';
/// ```
pub mod container_options_user;

/// What:
///  Capped transient systemd user unit argument builder.
/// Why:
///  Unit bounds,
///  expansion and the shell body stay in one argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildSystemdRunArguments } from './systemd-run-arguments.ts';
/// ```
pub mod container_options_systemd_run;

/// What:
///  Campaign task argument builder for timeouts,
///  scopes and container limits.
/// Why:
///  Forwarding order matches what the task parser reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTaskArguments } from './task-arguments.ts';
/// ```
pub mod container_options_task_arguments;
