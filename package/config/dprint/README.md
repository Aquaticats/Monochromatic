# config-dprint

Ready to publish.

Shared [dprint](https://dprint.dev/) configuration for Monochromatic repositories.

## What it configures

- **Line width**:
   90 characters,
   LF line endings,
   2-space indentation
- **CSS** (Malva):
   single quotes,
   short hex colors,
   trailing commas
- **Markup** (HTML/Astro/Vue):
   single quotes,
   1 attribute per line
- **YAML**:
   single quotes,
   no indented block sequences
- **TOML**:
   default settings with optional leading spaces in comments,
   using the plugin's TOML 1.1 parser for multi-line inline tables and trailing commas
- **JSON**:
   trailing commas in `tsconfig.json` and editor settings
- **Post-format linting**:
   handled by the root `format` Pants targets,
   not a dprint Exec plugin

## Usage

Create a `dprint.json` in your project root:

```json
{
  "extends": ["./node_modules/@monochromatic-dev/config-dprint/index.json"]
}
```

See `example.dprint.json` for a working reference.

## Why `dprint` is not a package dependency

The `dprint` binary is managed by [chromapm](../../chromapm/cli/README.md) (pinned in `chromapm.lock.json`),
not by pnpm.
This package therefore does **not** declare `dprint` as a `peerDependency` or `dependency`,
and the root `package.json` does not depend on it either.

The reason:
the npm distribution of `dprint` is a Node wrapper that re-execs the real native binary,
adding multi-second startup overhead per invocation
even when the native binary itself returns in under 100ms.
Running the chromapm-managed `dprint` binary bypasses the wrapper.
See
[`TROUBLESHOOTING.dprint.md`](../../../doc/troubleshooting/dprint.md#bug-1-dprint-installed-as-a-workspace-dev-dependency-causes-5-second-startup-overhead)
for the full diagnosis and measurements.

To enforce this decision,
`pnpm-workspace.yaml` includes the override `'dprint': '-'`.
Any attempt to add `dprint` as a direct or transitive dependency will be stripped at install time.
If you find yourself reaching for
that addition,
read the troubleshooting doc first;
the workflow already covers the cases that motivate it.

## VSCode dprint extension setup

The VSCode dprint extension resolves the `dprint` binary from `PATH` at extension activation.
On a mutable Linux the distribution package supplies `dprint` there;
where chromapm installs `dprint` itself its link lives in the checkout's `.cache/chromapm-bin/`
(not in the workspace's `node_modules/.bin/`).
The extension cannot find it on some setups (notably WSL,
where the extension server starts before login-shell rc files run).

Point the extension at `dprint` by name in `.vscode/settings.json`:

```json
{
  "dprint.path": "dprint"
}
```

Or run `./node_modules/.bin/launcher exec -- sh -c 'command -v dprint'`
and paste the absolute path,
which follows the checkout's installation wherever it lives.
Reload the VSCode window after editing.

See
[`TROUBLESHOOTING.dprint.md`](../../../doc/troubleshooting/dprint.md#bug-2-dprint-vs-code-extension-cannot-find-dprint-in-wsl-with-pnpm-isolated-installs)
for the full diagnosis and alternative workarounds.
