# Pi configuration for the extensions and their clients

`piAgentDirectory` reads the current agent directory on every call.
A supplied home resolves to `<home>/.pi/agent` even in a process with a custom agent directory.
With no explicit home the Linux rules follow Pi's `PI_CODING_AGENT_DIR`,
including `~`, `~/` and file URLs.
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
