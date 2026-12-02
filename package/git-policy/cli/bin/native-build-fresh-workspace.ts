/**
 What one `cargo metadata` answer says about the workspace a build runs in: the directories Cargo builds in and puts
 programs in, and the members of that workspace.

 Cargo's own answer is the only source for these, because this step must not decide a directory itself: a person's
 `~/.cargo/config.toml` can key the build directory by workspace path, cargo-shadow keys its own by toolchain
 (`package/cargo-shadow/cli/src/lean_keyed_folder.rs`), and `CARGO_TARGET_DIR` moves the target directory. A step that
 guessed would name a program nobody built.
 */

/**
 One workspace member as `cargo metadata` describes it.
 */
export type CargoMember = {
  /**
   The package's name, which is what `cargo clean --package` takes.
   */
  readonly name: string;
  /**
   The package's manifest, which is how this crate is told from its siblings.
   */
  readonly manifestPath: string;
};

/**
 The facts this step reads out of `cargo metadata`.
 */
export type CargoWorkspace = {
  /**
   The workspace root, which a refusal names.
   */
  readonly workspaceRoot: string;
  /**
   Where final artifacts go, which this step requires to be the package's own `target/`.
   */
  readonly targetDirectory: string;
  /**
   Where intermediate build state goes, when this Cargo names it at all.
   */
  readonly buildDirectory?: string;
  /**
   The workspace's members.
   */
  readonly members: readonly CargoMember[];
};

/**
 Reads one field of a parsed JSON value, which this module reads without trusting its shape.

 @param value - the object to read

 @param key - the field's name

 @returns the field's value, as anything

 @example
 ```ts
 fieldOf({ value: parsed, key: 'workspace_root' });
 ```
 */
function fieldOf({
  value,
  key,
}: {
  readonly value: object;
  readonly key: string;
}): unknown {
  return Reflect.get(
    value,
    key,
  );
}

/**
 Reads a field this step expects to be text.

 @param value - the value read from Cargo's JSON

 @param field - the field's name, for the failure that names it

 @returns the text

 @throws Error when the field is absent or is not text

 @example
 ```ts
 const root = textFieldOf({ value: seen.workspace_root, field: 'workspace_root' });
 ```
 */
function textFieldOf({
  value,
  field,
}: {
  readonly value: unknown;
  readonly field: string;
}): string {
  if ((typeof value) !== 'string')
    throw new Error(`cargo metadata named no ${field}, so this build cannot say where its program belongs`);
  return value;
}

/**
 Reads one member of Cargo's `packages` list, as the member it describes or nothing.

 An absent member is an empty list rather than a value that may be missing, which is how this repository models absence.

 @param value - the entry read from Cargo's JSON

 @returns the member, or an empty list when the entry does not describe one

 @example
 ```ts
 const members = listed.flatMap(memberOrNothing);
 ```
 */
function memberOrNothing(value: unknown): readonly CargoMember[] {
  if (((typeof value) !== 'object') || (value === null)) return [];
  /**
   The entry's own name and manifest, which are the two fields this step reads.
   */
  const name: unknown = fieldOf({
    value,
    key: 'name',
  });
  /**
   The manifest Cargo reported for the entry.
   */
  const manifest: unknown = fieldOf({
    value,
    key: 'manifest_path',
  });
  if (((typeof name) !== 'string') || ((typeof manifest) !== 'string')) return [];
  return [
    {
      name,
      manifestPath: manifest,
    },
  ];
}

/**
 Reads `cargo metadata`'s answer for the facts this step uses.

 @param printed - what the metadata command wrote on standard output

 @returns the facts this step reads

 @throws Error when the answer is not the JSON object this step reads

 @example
 ```ts
 const seen = workspaceOf(described.stdout);
 ```
 */
export function workspaceOf(printed: string): CargoWorkspace {
  /**
   The value the text holds, which is Cargo's own JSON.
   */
  const parsed: unknown = JSON.parse(printed,);
  if (((typeof parsed) !== 'object') || (parsed === null))
    throw new Error('cargo metadata wrote an answer that is not one JSON object, so this build cannot say where its program belongs');
  /**
   The members Cargo named, which the manifest lookup below reads.
   */
  const listed: unknown = fieldOf({
    value: parsed,
    key: 'packages',
  });
  if (!Array.isArray(listed))
    throw new Error('cargo metadata named no packages, so this build cannot tell this crate from its siblings');
  /**
   The build directory as a field Cargo may leave out, which a refusal names when it is there.
   */
  const buildDirectory: unknown = fieldOf({
    value: parsed,
    key: 'build_directory',
  });
  return {
    workspaceRoot: textFieldOf({
      value: fieldOf({
        value: parsed,
        key: 'workspace_root',
      }),
      field: 'workspace_root',
    },),
    targetDirectory: textFieldOf({
      value: fieldOf({
        value: parsed,
        key: 'target_directory',
      }),
      field: 'target_directory',
    },),
    ...((typeof buildDirectory) === 'string' ? { buildDirectory, } : {}),
    members: listed.flatMap(memberOrNothing,),
  };
}

/**
 Finds this crate among the workspace's members, by the manifest beside the directory the build runs in.

 @param workspace - the workspace Cargo described

 @param packageDirectory - the directory the build runs in

 @returns the member's package name, which `cargo clean --package` takes

 @throws Error when no member holds that directory's own manifest

 @example
 ```ts
 const member = memberOf({ workspace: seen, packageDirectory: '/repo/package/git-policy/cli' });
 ```
 */
export function memberOf({
  workspace,
  packageDirectory,
}: {
  readonly workspace: CargoWorkspace;
  readonly packageDirectory: string;
}): string {
  /**
   The manifest this step expects, as Cargo names a manifest.
   */
  const wanted = `${packageDirectory}/Cargo.toml`;
  /**
   The member whose manifest is that one, which is this crate.
   */
  const found = workspace.members
    .find(function holdsTheManifest(member: CargoMember,): boolean {
      return member.manifestPath === wanted;
    },);
  if (found === undefined) {
    throw new Error(
      `no member of the workspace at ${workspace.workspaceRoot} holds the manifest ${wanted}, so this build cannot say which crate to clean and build`,
    );
  }
  return found.name;
}
