# monochromatic-dependent-version-bump-check

Plans a version bump for every package that depends on a package whose version was raised.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
This crate stands at `0.1.0` and no release is registered for it:
the four libraries round 11 lifts are registered together by the round after the last lift
(`doc/planning/cli-git-source-layout-target-tree.md`,
"Which libraries are lifted").

## What it reads and what it answers

The crate reads a workspace through one seam,
`WorkspaceContent`:
the tracked paths of a candidate state,
the bytes a path holds at that state,
and the bytes the base state holds.
Nothing here opens a file or starts a process.
A caller hands it that seam and gets back a plan:
which dependents need a bump,
from which version to which,
and the exact manifest bytes before and after each bump.

`read_manifest_facts` reads one manifest's name,
version and dependency names from its exact text.
`imports_package` answers whether a source file imports a package.
`plan_dependent_bumps` walks the dependency graph of a listed workspace.
`plan_workspace_bumps` reads every workspace manifest at both states and plans the bumps over them.
`read_publishable_names` reads the publish set out of the generated registry configuration.

## The seam

`WorkspaceContent` has three calls:
`tracked_paths`,
`candidate_bytes` and `base_bytes`.
A failed read is a `ContentUnavailable` naming the path it could not read and why,
because the planner's answer depends on whether a manifest is new,
changed or gone.
The crate's own tests answer that seam from memory,
which is how they prove which files a plan read and in what order.

## Where its files stand

Every file of this crate stands under `src/planning_version_bumps_of_dependents/`,
the one folder the placement data gives it.
The folder's index,
`src/planning_version_bumps_of_dependents/mod.rs`,
lists the files in the order each depends on the ones before it.
