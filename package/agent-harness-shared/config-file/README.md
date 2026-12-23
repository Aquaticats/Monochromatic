# Pi configuration for the extensions and their clients

`piAgentDirectory` reads the current agent directory on every call.
A supplied home resolves to `<home>/.pi/agent` even in a process with a custom agent directory.
With no explicit home the Linux rules follow Pi's `PI_CODING_AGENT_DIR`,
including `~`,
`~/` and file URLs.
An empty setting uses the normal `.pi/agent` under the user's home.

`piExtensionConfigPath` locates an extension file.
`piConfigPaths` returns both paths for the caller's chosen filename.
Project files stay under `<cwd>/.pi`.
Each caller retains its own project precedence and validation.

`readOptionalConfigJson` treats only `ENOENT` as absence.
The optional reader can supply text directly.
`readJsonFileOrAbsent` preserves a caller's label for a global or project file.
A file containing `null` is a present file.
A malformed file is identified by its path.
The reader discards parser details that could include input text,
including in the error's cause.

The [scope decision](../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md)
keeps this package usable without a Pi installation.

## Consumer checks at 2026-12-21T16:36:08-05:00

The owner chose “Share a lightweight configuration package under `agent-harness-shared`”
and “Preserve explicit home overrides and project precedence.”
Pi measured the differing paths and implemented the initial parser diagnostic fixes.
Codex added this package,
moved the consumers and ran the checks.

The built advisor,
model selection,
guardrail,
search,
bash-poke and question readers
matched absolute and tilde profiles selected after import and the empty override fallback.
A project model selection still won against the selected global settings.
Invalid JSON in disposable files identified the file without exposing a marker in the rendered error or cause.
The extension check leaked the caller's synthetic profile before isolation.
Its regression test now verifies that the check clears the override and restores it afterward.
The registration checks passed for the extensions and the real Pi guardrail session passed.
No separate owner acceptance of the implementation is recorded.
