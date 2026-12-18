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
the tracked paths of the base state,
the bytes a path holds at the candidate state,
the bytes the base state holds,
and each merge side parent's bytes of a path.
Nothing here opens a file or starts a process.
A caller hands it that seam and gets back a plan:
which packages need a bump,
from which version to which,
and the exact manifest bytes before and after each bump.

`read_manifest_facts` reads one manifest's name,
version and dependency names from its exact text.
`read_package_content_facts` reads a manifest's name,
version,
`files` list and whether its entries name built output.
`path_is_shipped` answers whether a tracked path is part of the shipped content of a package.
`choose_version_rise` keeps a higher hand-written version,
rises an equal or lower plain release by one patch above the first parent,
and reports an unsupported version.
`imports_package` answers whether a source file imports a package.
`plan_dependent_bumps` walks the dependency graph of a listed workspace.
`plan_workspace_bumps` reads every workspace manifest at both states and plans the bumps over them.
`plan_changed_package_bumps` plans the patch rise of registry packages whose shipped content changed,
comparing each against its base version.
`read_publishable_names` reads the publish set out of the generated registry configuration.

## The seam

`WorkspaceContent` has these calls:
`tracked_paths`,
`base_tracked_paths`,
`candidate_bytes`,
`base_bytes` and `merge_side_bytes`,
which defaults to empty when the candidate is not a merge's result.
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
