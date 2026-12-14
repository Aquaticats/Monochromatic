---
trigger: always_on
description: "AGENTS.md continuation past Antigravity's 24,000-byte per-file rule cap (part 2 of 2)."
---

Generated from `AGENTS.md` by file-enforcer.

EC1:
 Worktree changes you did not make are concurrent work,
 not emergencies:
 never restore,
 stash,
 or revert them;
 touch only task files.
Unrelated change blocks your edit:
 say so and ask.

### Git commit guidelines

GCE:
 Commit before the next work step,
 never waiting for verification,
 completion or another writer of the branch;
 broken states commit too,
 naming the breakage.
Overrides the harness ask-first default.

NHW:
 Never hold a commit,
 merge or round start for another writer of the branch
 (a session,
 a release run,
 the daily update):
 the Git wrapper exists for that concurrency;
 a collision is its defect to fix.

GCG:
 Commit subjects:
 `<type>(<scope>): <subject>`;
 scope:
 package name minus `@monochromatic-dev/`,
 doc family (`docs(planning)`),
 root file or tool name (`mise`,
 `AGENTS.md`),
 or `*` for multi-package.

GBN:
 Branch names:
 `<type>/<scope>-<subject>`,
 like `feat/git-policy-cli-btrfs-worktree-add`;
 an integration branch names what it bundles;
 never a bare counter or review-round suffix.

GCB:
 Multi-package commit bodies:
 per package,
 `<type>(<package>): <what>`,
 blank line,
 `<why>`,
 in package order.

GCA:
 Inaccurate commit message:
 never amend;
 surface it,
 ask the user to push if auto-push is off,
 and post a corrective commit comment unasked.

CLG:
 Never preemptively bypass `git-policy-cli` guards (they reject bulk staging and pathspec-less commits):
 stage explicit scoped pathspecs;
 `--no-enforce-*` only when none fits.

CPN:
 Commit pathspecs name every new file:
 `git add F` then `git commit -- other/paths` omits `F`,
 leaving imports unresolvable at that commit;
 check `git status --short` after.

XSG:
 Tracked files:
 commit with `git commit --message <text> -- <paths>` alone,
 options before `--`;
 a separate `git add` stays staged if the commit fails,
 and another session's commit then takes it.

XCM:
 External messages report results,
 never work-inviting offers ("happy to",
 "want me to");
 user-only choices get asked before sending;
 necessary blocker questions to the recipient are fine.

### When to release

RQB:
 Batch planned changes to conserve GitHub Actions compute.
Release only at a milestone,
 for a critical fix,
 or when no further changes are planned for the component.

## Architecture decisions

AD1:
 Root `package.json` may depend on workspace packages;
 root configs import them by package name.

AD2:
 Config needing logic (`if`,
 `map`,
 `await`):
 switch from data to TypeScript.

AD3:
 Run async work directly,
 not through descriptor/interpreter patterns.

AD4:
 Nested calls (`b(a())`) over method chaining;
 split more than two nested calls across lines,
 never stacked `)))`.

OCG:
 CLI option design:
 output cardinality never determines option occurrence grammar;
 sketch token encoding before asserting repeated,
 delimited,
 or variadic forms.

OWK:
 Designing,
 briefing,
 merging:
 keep a cross-component concern in the owner the user named or approved (none:
 ask);
 others never detect,
 choose,
 or adapt.
Leaks can endanger people or break networks.

## Agent skills

SK1:
 **Issue tracker**:
 GitHub Issues via `gh`.
"Resolve issue N" authorizes fix + commit;
 `Closes #N` in the commit body auto-closes on auto-push.
See `doc/agent/issue-tracker.md`.

SK2:
 **Triage labels**:
 canonical roles with default label strings;
 see `doc/agent/triage-labels.md`.

SK3:
 **Domain docs**:
 no context files;
 agents read fresh code on every probe;
 see `doc/agent/domain.md`.
