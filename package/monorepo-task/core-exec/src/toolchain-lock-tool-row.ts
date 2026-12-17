/**
 One tool's row in `chromapm.lock.json`, and the function that picks it out of the lock's text.

 Two writers read a row of this lock and restate it in a file that a build cannot read the lock from: the Dylint library's
 `rust-toolchain.toml` (`rust-toolchain-file.ts`) and `playwright.Dockerfile`'s bun pin
 (`playwright-dockerfile-bun-pin.ts`). Both need the same two steps first, parsing the lock and finding the row, and they
differ only in what they then read and in the sentence a lock without that row deserves. So this module answers the first
two steps and nothing else, and the caller hands it the sentence: the row this lock records, or a throw naming what its
absence costs.

 @module
 */

/**
 One archive a tool's row records, as far as these readers read it.

 Only `sha256` is read today (the Dockerfile checks its download against it). `url` is here because a row's archive is
 named by both, and a reader that says which archive a digest belongs to needs it.
 */
export type ToolchainLockArtifact = {
  /**
   Address the archive is fetched from. A row whose archive was never resolved, or which an older lock wrote, may hold
   none.
   */
  readonly url?: unknown;
  /**
   SHA-256 the fetched archive must have, in lowercase hex.
   */
  readonly sha256?: unknown;
};

/**
 One tool's row, as far as these readers read it.

 The lock itself carries more per row (the request that resolved it, its route, its `bins`, its `env`, its options), and
 none of that is read here, so none of it is named: a field this type does not list is a field no reader of this module
 saw, and adding one to a reader means adding it here.
 */
export type ToolchainLockRow = {
  /**
   The version the update resolved, which the lock's `env` entries restate for the tools that export one.
   */
  readonly version?: unknown;
  /**
   The installer's extra options. A `rustup-toolchain` row lists the components and targets it installs here.
   */
  readonly options?: {
    /**
     Components the plan installs on that toolchain, in the lock's spelling (`llvm-tools`, not `llvm-tools-preview`).
     */
    readonly rustComponents?: readonly unknown[];
  };
  /**
   The archives the tool was published as, by the lock's platform id (`linux-x64`, `linux-arm64-musl`, and so on).
   */
  readonly artifacts?: Readonly<Record<string, ToolchainLockArtifact>>;
};

/**
 The lock as far as these readers read it.
 */
export type ToolchainLock = {
  /**
   Every tool the lock records a row for, by its tool id (`rust`, `bun`, `chromapm`, and so on).
   */
  readonly tools?: Readonly<Record<string, ToolchainLockRow>>;
};

/**
 Whether a parsed value is an object whose fields can be read by name.

 @param value - the parsed value

 @returns true when the value is an object whose fields can be read by name
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Whether a parsed value has the lock's own row shape for the readers.

 @param value - the parsed value

 @returns true when the value is an object whose fields can be read by name
 */
function isToolchainLockRow(value: unknown,): value is ToolchainLockRow {
  return isRecord(value,);
}

/**
 Reads one tool's row out of the lock's text, or refuses with the sentence the caller hands it.

 A lock without a reader's own row is the reader's failure to name, not this module's: the sentence says which tool is
 missing and what the file that reader writes is left without.

 @param lockText - the whole text of `chromapm.lock.json`

 @param tool - the row's tool id, such as `rust` or `bun`

 @param absent - the sentence a lock without that row is refused with, naming the row and what its absence costs

 @returns the row

 @throws {@link Error} With `absent` as its message when the lock records no row for that tool

 @throws {@link SyntaxError} When the text is not JSON, which `JSON.parse` reports in its own words

 @example
 ```ts
 const row = toolchainLockRow({
   lockText,
   tool: 'bun',
   absent: 'chromapm.lock.json holds no tools.bun row, so nothing names the bun the image installs',
 });
 ```
 */
export function toolchainLockRow({
  lockText,
  tool,
  absent,
}: {
  readonly lockText: string;
  readonly tool: string;
  readonly absent: string;
},): ToolchainLockRow {
  /**
   The parsed lock, whose shape the readers check field by field.
   */
  const parsed: unknown = JSON.parse(lockText,);
  if (!isRecord(parsed,)) throw new Error(absent,);
  /**
   The tools table the lock's rows sit in.
   */
  const { tools, } = parsed;
  if (!isRecord(tools,)) throw new Error(absent,);
  /**
   The row the reader asked for.
   */
  const row = tools[tool];
  if (!isToolchainLockRow(row,)) throw new Error(absent,);
  return row;
}
