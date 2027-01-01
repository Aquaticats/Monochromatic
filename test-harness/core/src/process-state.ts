/**
 Node-only disposables for process-global state: environment variables,
 argument vectors, working directory, and one property value on an object.

 Each helper snapshots what it replaces and puts the snapshot back when its
 scope exits, including when the scope exits through an error and when the
 replaced state was absent before.

 Import it by its own subpath, `@monochromatic-dev/test-harness-core/process-state`
 (the built Node entry) or `@monochromatic-dev/test-harness-core/ts/process-state.ts`
 (the TypeScript source entry).
 It is not re-exported from `index.ts`, because the platform-neutral build must
 load in browsers, where `node:` imports and `process` do not exist.

 @module
 */

//region Environment variables

/**
 One environment variable change: setting a value, or removing the variable
 when `value` is omitted.
 */
export type EnvironmentVariableChange = {
  /**
   Variable name to change, kept as given so a caller's spelling reaches the
   environment unchanged.
   */
  readonly name: string;
  /**
   Replacement value, or omitted to delete the variable for the scope.
   */
  readonly value?: string;
};

/**
 Sets or removes several environment variables for a scope; disposing restores
 every previous value or absence, in reverse order.

 @param changes - variable changes applied in order

 @returns disposable restoring the previous state

 @example
 ```ts
 using _home = withEnvironmentVariables({
   changes: [
     { name: 'HOME', value: '/scratch/home' },
     { name: 'MONOCHROMATIC_LOG_DIRECTORY' },
   ],
 });
 ```
 */
export function withEnvironmentVariables({
  changes,
}: {
  readonly changes: readonly EnvironmentVariableChange[];
},): Disposable {
  /**
   Previous value of every changed variable, absent when it was unset, captured
   before any change so restoring cannot read a partly changed environment.
   */
  const previous = changes.map(function capture(change,): {
    readonly name: string;
    readonly present: boolean;
    readonly value: string;
  } {
    /**
     Value of the variable before the scope, read once so capture and restore
     cannot disagree.
     */
    const current = process.env[change.name];
    if (current === undefined)
      return {
        name: change.name,
        present: false,
        value: '',
      };
    return {
      name: change.name,
      present: true,
      value: current,
    };
  },);
  for (const change of changes) {
    if (change.value === undefined)
      Reflect.deleteProperty(
        process.env,
        change.name,
      );
    else
      process.env[change.name] = change.value;
  }
  return {
    [Symbol.dispose](): void {
      for (const entry of previous.toReversed()) {
        if (!entry.present)
          Reflect.deleteProperty(
            process.env,
            entry.name,
          );
        else
          process.env[entry.name] = entry.value;
      }
    },
  };
}

/**
 Sets or removes one environment variable for a scope; disposing restores the
 previous value or absence.

 @param change - variable name and replacement, omitted to delete it

 @returns disposable restoring the previous state

 @example
 ```ts
 using _verbose = withEnvironmentVariable({ name: 'MONOCHROMATIC_VERBOSE', value: 'true' });
 ```
 */
export function withEnvironmentVariable(change: EnvironmentVariableChange,): Disposable {
  return withEnvironmentVariables({ changes: [change,], },);
}

//endregion Environment variables

//region Process arguments

/**
 Appends arguments to `process.argv` for a scope; disposing restores the whole
 argument vector from before the scope.

 The vector is restored as a snapshot rather than by removing the appended
 entries, because another writer may change it during the scope and only the
 snapshot puts back exactly what the scope found.

 @param append - arguments appended in order

 @returns disposable restoring the arguments from before the scope

 @example
 ```ts
 using _verbose = withProcessArguments({ append: ['--verbose'] });
 ```
 */
export function withProcessArguments({
  append,
}: {
  readonly append: readonly string[];
},): Disposable {
  /**
   Argument vector from before the scope, restored as a whole.
   */
  const before = [...process.argv,];
  process.argv
    .push(...append,);
  return {
    [Symbol.dispose](): void {
      process.argv = [...before,];
    },
  };
}

//endregion Process arguments

//region Working directory

/**
 Changes the working directory for a scope; disposing returns to the directory
 the scope started in.

 @param path - absolute directory to enter

 @returns disposable restoring the previous working directory

 @example
 ```ts
 using _workspace = withWorkingDirectory({ path: directory });
 ```
 */
export function withWorkingDirectory({ path, }: { readonly path: string; },): Disposable {
  /**
   Working directory from before the scope, restored on disposal.
   */
  const previous = process.cwd();
  process.chdir(path,);
  return {
    [Symbol.dispose](): void {
      process.chdir(previous,);
    },
  };
}

//endregion Working directory

//region Property values

/**
 Replaces one property value on an object for a scope; disposing restores the
 original own descriptor, or removes the property again when the object had no
 own property of that name.

 Setting `value` to `undefined` keeps the property present with no value, which
 stages an absent capability a probe checks with `in` or `typeof`.

 @param target - object whose property is replaced

 @param name - property key replaced

 @param value - replacement value, or omitted for a present `undefined`

 @returns disposable restoring the previous property descriptor or absence

 @example
 ```ts
 using _deno = replacePropertyValue({ target: globalThis, name: 'Deno', value: {} });
 ```
 */
export function replacePropertyValue({
  target,
  name,
  value,
}: {
  readonly target: object;
  readonly name: PropertyKey;
  readonly value?: unknown;
},): Disposable {
  /**
   Own descriptor from before the replacement, absent when the property came
   from the prototype or did not exist.
   */
  const original = Object.getOwnPropertyDescriptor(
    target,
    name,
  );
  Object.defineProperty(
    target,
    name,
    {
      configurable: true,
      value,
      writable: true,
    },
  );
  return {
    [Symbol.dispose](): void {
      if (original === undefined)
        Reflect.deleteProperty(
          target,
          name,
        );
      else
        Object.defineProperty(
          target,
          name,
          original,
        );
    },
  };
}

//endregion Property values

//region Disposal contract

/**
 What ending a scope does to the capability it owned: `releases` leaves the
 shared owner and other capabilities intact, while `cancels` requests that work
 stop. Naming the effect on the disposable keeps the choice visible at both the
 producer and its callers.
 */
export type DisposalEffect = 'releases' | 'cancels';

/**
 Disposable whose stated effect tells callers whether ending the scope releases
 membership or cancels work.
 */
export type DisposableWithEffect<Effect extends DisposalEffect,> = Disposable & {
  /**
   Effect ending the scope has, readable by callers and tests.
   */
  readonly disposalEffect: Effect;
};

/**
 Builds one disposable that states whether disposal releases or cancels.

 @param effect - effect disposal has on the owned capability

 @param dispose - action run when the scope ends

 @returns disposable carrying the stated effect

 @example
 ```ts
 using _request = disposableWithEffect({
   effect: 'releases',
   dispose: () => { registry.delete(controller); },
 });
 ```
 */
export function disposableWithEffect<const Effect extends DisposalEffect,>({
  effect,
  dispose,
}: {
  readonly effect: Effect;
  readonly dispose: () => void;
},): DisposableWithEffect<Effect> {
  return {
    disposalEffect: effect,
    [Symbol.dispose]: dispose,
  };
}

//endregion Disposal contract
