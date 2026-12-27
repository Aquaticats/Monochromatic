# Why not LightningCSS

This project does not use LightningCSS, and does not file or track LightningCSS
upstream bugs as GitHub issues.

## Why this is out of scope

The CSS build ran a LightningCSS-based pipeline for a while,
then removed LightningCSS entirely;
the [CSS tooling record](../doc/troubleshooting/css-tooling.md#2026-07-22-postcss-replaced-by-the-in-house-css-edit-cst)
holds that history and the in-house parser the build uses now.
LightningCSS no longer appears in any `package.json` or in the
lockfile. Two LightningCSS limitations forced the move:

- `customAtRules` cannot coexist with `var()`. Configuring `@mixin`/`@apply`
  as custom at-rules makes the parser fail on any unrelated declaration that
  uses `var(--x)`, with `failed to deserialize ... Specifier, found ()`. var()
  is foundational to the design system, so this is a hard blocker. Tracked
  upstream at parcel-bundler/lightningcss#1081 (open, no fix).
- `bundle()` has no `node_modules` resolution. It does relative-path
  resolution only: no `node_modules` walk, no `exports`-field support, no
  workspace links. A cross-package monorepo `@import` cannot resolve.

The first workaround stacked PostCSS and oxc-resolver on top of LightningCSS,
ran three tools where one would do,
and carried its own pnpm-isolated-mode symlink loss;
[the CSS tooling record](../doc/troubleshooting/css-tooling.md#css-mixinapply-in-a-pnpm-monorepo-lightningcss-customatrules--var-bug-no-node_modules-resolver)
keeps that history.
No native binary, no LightningCSS and no oxc-resolver remain in the CSS build.

With LightningCSS removed, its bugs no longer affect this workspace. A local
GitHub issue tracking an upstream LightningCSS fix has nothing to act on: even
if #1081 were fixed, re-adopting LightningCSS would be a fresh dependency
decision, not an automatic switch. A perpetual "watch upstream" tracker is
therefore issue clutter.

## What we use instead

- The in-house `@monochromatic-dev/css-cli` package over
  `@monochromatic-dev/css-core-edit`: a pure-JS pipeline, no native binary.
  [The CSS tooling record](../doc/troubleshooting/css-tooling.md#2026-07-22-postcss-replaced-by-the-in-house-css-edit-cst)
  holds the full history of why each candidate (LightningCSS, oxc-resolver under pnpm
  isolated mode, Vite/Astro) was tried and dropped.
- For mixin processing: `package/css/cli/src/mixin.ts`.
- For `@import` resolution: the in-house resolver in
  `package/css/cli/src/package-resolver.ts`.

## Examples of this category

The following local tracking issue was closed as out-of-scope per this policy:

- `#147` Track LightningCSS #1081 (customAtRules broken with var()) for
  potential CSS-tooling re-evaluation. Mooted by removing LightningCSS from the
  CSS build entirely.

## Re-evaluation

Revisit only with a concrete reason to add LightningCSS back as a dependency
(for example a measured performance need the pure-JS pipeline cannot meet), and
only after a fresh dependency-source audit. Tool selection lives in
`docs/philosophy/tool-choices.md`; audit records live under `docs/audit/`. An
upstream LightningCSS fix alone is not the trigger.
