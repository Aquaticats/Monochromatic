//! What:
//! Gathers every segment whose value is known at once into one answer.
//! Why:
//! The prompt's start step asks for all of them together,
//! and the design lists the folder,
//! the branch,
//! the operation in progress,
//! the user and host,
//! and the container or network-namespace marker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type SegmentsKnownAtOnce = {
//!   folder: string;
//!   gitBranch?: BranchFromHead;
//!   gitOperation?: OperationInProgress;
//!   userAndHost: UserAndHost;
//!   containerOrNetworkNamespace?: ContainerOrNetworkNamespaceMarker;
//! };
//! function readSegmentsKnownAtOnce(workingFolder: string, machine: MachineThePromptRunsOn): SegmentsKnownAtOnce;
//! ```

/// Import the path that is only lent.
/// What:
/// `Path` is a file path lent to a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The caller lends the working folder and this file copies it into the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function readSegmentsKnownAtOnce(workingFolder: string, machine: MachineThePromptRunsOn): SegmentsKnownAtOnce;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is only lent.
/// Why:
/// The answer owns the working folder and the found Git folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root and environment variables.
/// Why:
/// Every reader takes the same view for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from './the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the Git folder finder.
/// What:
/// `find_gits_folder` locates the Git folder from the working folder and environment.
/// Why:
/// The branch and operation readers both need that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findGitsFolder } from './finding_gits_folder.ts';
/// ```
use crate::reading_what_is_known_at_once::finding_gits_folder::find_gits_folder;

/// Import the branch type and reader.
/// What:
/// `BranchFromHead` and `read_branch_from_head` read the branch or detached short id.
/// Why:
/// The at-once answer carries the branch value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BranchFromHead, readBranchFromHead } from './reading_the_branch_from_head.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_branch_from_head::{
    BranchFromHead,
    read_branch_from_head,
};

/// Import the operation reader.
/// What:
/// `read_operation_in_progress` reads Git's marker files.
/// Why:
/// The at-once answer carries the operation in progress.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readOperationInProgress } from './reading_the_operation_in_progress.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_operation_in_progress::read_operation_in_progress;

/// Import the operation type.
/// What:
/// `OperationInProgress` describes the operation and its progress.
/// Why:
/// The at-once answer's field has this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperationInProgress } from './what_operation_is_in_progress.ts';
/// ```
use crate::reading_what_is_known_at_once::what_operation_is_in_progress::OperationInProgress;

/// Import the user-and-host reader.
/// What:
/// `UserAndHost` and `read_user_and_host` return Starship's user and host conditions.
/// Why:
/// The at-once answer carries both values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UserAndHost, readUserAndHost } from './reading_the_user_and_host.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_user_and_host::{
    UserAndHost,
    read_user_and_host,
};

/// Import the container-or-namespace marker reader.
/// What:
/// `ContainerOrNetworkNamespaceMarker` and its reader return Starship's marker.
/// Why:
/// The at-once answer carries the marker when one exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ContainerOrNetworkNamespaceMarker, readContainerOrNetworkNamespaceMarker } from './reading_the_container_or_network_namespace_marker.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_container_or_network_namespace_marker::{
    ContainerOrNetworkNamespaceMarker,
    read_container_or_network_namespace_marker,
};

/// What:
/// Every segment value that is known when the prompt appears.
/// Why:
/// The start step needs one value that holds all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SegmentsKnownAtOnce = {
///   folder: string;
///   gitBranch?: BranchFromHead;
///   gitOperation?: OperationInProgress;
///   userAndHost: UserAndHost;
///   containerOrNetworkNamespace?: ContainerOrNetworkNamespaceMarker;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentsKnownAtOnce {
    /// The working folder the prompt shows.
    pub folder: PathBuf,
    /// The branch name or detached short id from Git's `HEAD`,
    /// when in a repository.
    pub git_branch: Option<BranchFromHead>,
    /// The operation Git's marker files report,
    /// when one is in progress.
    pub git_operation: Option<OperationInProgress>,
    /// Starship's user and host values.
    pub user_and_host: UserAndHost,
    /// Starship's container or network-namespace marker.
    pub container_or_network_namespace: Option<ContainerOrNetworkNamespaceMarker>,
}

/// What:
/// Reads all at-once segment values for one working folder and machine view.
/// Why:
/// The prompt's start step asks for the values known without waiting for a child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSegmentsKnownAtOnce(workingFolder: string, machine: MachineThePromptRunsOn): SegmentsKnownAtOnce {
///   const gitFolder = findGitsFolder(workingFolder, machine);
///   return {
///     folder: workingFolder,
///     gitBranch: gitFolder === undefined ? undefined : readBranchFromHead(gitFolder),
///     gitOperation: gitFolder === undefined ? undefined : readOperationInProgress(gitFolder),
///     userAndHost: readUserAndHost(machine),
///     containerOrNetworkNamespace: readContainerOrNetworkNamespaceMarker(machine),
///   };
/// }
/// ```
pub fn read_segments_known_at_once(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
) -> SegmentsKnownAtOnce {
    // What:
    // `find_gits_folder` walks up from the working folder and honors Git's variables.
    // Why:
    // The branch and operation both come from this folder, as the owner chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitFolder = findGitsFolder(workingFolder, machine);
    // ```
    let git_folder: Option<PathBuf> = find_gits_folder(working_folder, machine);
    // What:
    // `.as_deref()` lends the optional folder path to the reader when present.
    // `match` returns `None` when there is no Git folder.
    // Why:
    // Outside a repository there is no branch value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitBranch = gitFolder === undefined ? undefined : readBranchFromHead(gitFolder);
    // ```
    let git_branch: Option<BranchFromHead> = match git_folder.as_deref() {
        // What: `Some(folder)` lends the found Git folder.
        // Why: The branch reader reads `HEAD` inside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readBranchFromHead(folder);
        // ```
        Some(folder) => read_branch_from_head(folder),
        // What: `None` means the working folder is in no repository.
        // Why: There is no branch to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // undefined;
        // ```
        None => None,
    };
    // What:
    // `.as_deref()` lends the optional folder path again.
    // Why:
    // The operation reader reuses the same folder and runs no second Git process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitOperation = gitFolder === undefined ? undefined : readOperationInProgress(gitFolder);
    // ```
    let git_operation: Option<OperationInProgress> = match git_folder.as_deref() {
        // What: `Some(folder)` lends the found Git folder to the marker reader.
        // Why: Marker files live in the same Git folder as `HEAD`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readOperationInProgress(folder);
        // ```
        Some(folder) => read_operation_in_progress(folder),
        // What: `None` means the working folder is in no repository.
        // Why: There is no operation to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // undefined;
        // ```
        None => None,
    };
    // The user and host values depend only on the machine view.
    let user_and_host: UserAndHost = read_user_and_host(machine);
    // The container or network-namespace marker depends only on the machine view.
    let container_or_network_namespace: Option<ContainerOrNetworkNamespaceMarker> =
        read_container_or_network_namespace_marker(machine);
    // What:
    // `.to_path_buf()` copies the borrowed working folder into an owned path.
    // Why:
    // The answer owns its folder value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = workingFolder;
    // ```
    let folder: PathBuf = working_folder.to_path_buf();
    // What:
    // The struct literal builds the complete answer and returns it.
    // Why:
    // The caller receives all known-at-once segments in one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { folder, gitBranch, gitOperation, userAndHost, containerOrNetworkNamespace };
    // ```
    return SegmentsKnownAtOnce {
        folder,
        git_branch,
        git_operation,
        user_and_host,
        container_or_network_namespace,
    };
}
