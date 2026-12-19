# Changesets

Release tooling for the npm packages in this workspace,
decided in `doc/decision/npm-publishing.md`.

- Add a changeset for a user-visible change:
   `pants --no-pantsd export-codegen //:changeset.add`,
   or write `.changeset/<slug>.md` by hand with a frontmatter of package names to bump levels.
- See what the pending changesets will do:
   `pants --no-pantsd export-codegen //:changeset.status`.
- The release workflow (`.github/workflows/npm-release.yml`) opens or updates a "Version Packages" pull request
  when changesets are pending and publishes nothing;
  publishing is a hand-started run of `.github/workflows/npm-publish.yml`.
- The pnpr policy `mono/changed-package-version-bump`,
  when enabled,
  raises manifest versions on `main`
  without writing changeset files.
  Public packages also listed in pnpr keep this changesets flow for npmjs;
  a pending changeset later versions from the manifest's current version,
  and a manifest-only push with no changeset opens no version pull request.
- The first publish of any package is a manual step:
   `doc/runbook/publish-npm-package-first-time.md`.

`format` is `false`:
changesets would otherwise auto-detect dprint and run it through `pnpm exec`,
but this workspace removes the npm dprint package and provides dprint through the locked toolchain,
so the detected command fails on a runner.
Write changeset summaries one sentence per line;
the repository markdown lint checks generated changelogs like any other Markdown.

`ignore` in `config.json` lists every public package that is not yet cleared for release.
Remove a package from that list when it is ready to ship;
private packages need no entry.
