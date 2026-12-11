/**
 Compile the selected wrapper tests from the manifest-checked snapshot using the guest's compiler.

 @example
 ```ts
 await buildWrapperTests({ chosen, suite: 'add' });
 ```
 */

//region Compile the same target with the same features the tests use

/**
 The guest and log folder the recipe selected.
 */
type BuildGuest = {
  readonly name: string;
  readonly logDir: string;
};

/**
 The wrapper command owns the build and its output paths.
 */
type WrapperBuilder = {
  readonly buildInGuest: (input: {
    readonly chosen: BuildGuest;
    readonly suite: 'add' | 'batch';
  },) => Promise<void>;
};

/**
 Check the entry point before calling a module loaded from outside this crate's TypeScript root.

 @param command - module loaded from the wrapper package

 @returns whether the wrapper exposes its build command

 @example
 ```ts
 isWrapperBuilder({ buildInGuest });
 ```
 */
function isWrapperBuilder(command: unknown,): command is WrapperBuilder {
  if ((typeof command) !== 'object')
    return false;
  if (command === null)
    return false;
  if (!('buildInGuest' in command))
    return false;
  return (typeof command.buildInGuest) === 'function';
}

/**
 Ask the wrapper's own guest builder for its snapshot, locked compiler and detached build.
 Load the command only for this step so the ZFS binding's other commands remain independent of the wrapper package.

 @param chosen - guest and log folder selected by the recipe

 @param suite - wrapper target and build location

 @throws Error when the snapshot, upload or guest build fails

 @example
 ```ts
 await buildWrapperTests({ chosen: { name, logDir }, suite: 'batch' });
 ```
 */
export async function buildWrapperTests({
  chosen,
  suite,
}: {
  readonly chosen: BuildGuest;
  readonly suite: 'add' | 'batch';
},): Promise<void> {
  /**
   The two commands have separate TypeScript roots.
   Resolve this path relative to the recipe so the caller's working directory never chooses the builder.
   */
  const source = new URL(
    '../../../git-policy/cli/e2e/adoption-guest-arms/crate-build.ts',
    import.meta.url,
  );
  /**
   Verify the export at the point the recipe needs the wrapper.
   */
  const command: unknown = await import(source.href,);
  if (!isWrapperBuilder(command,))
    throw new TypeError(`The Git wrapper's build command is missing from ${source.href}. Check out both packages from the same commit.`,);
  await command.buildInGuest({
    chosen,
    suite,
  },);
}

//endregion Compile the same target with the same features the tests use
