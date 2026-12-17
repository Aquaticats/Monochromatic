/**
 Splits one full mise task name into its package path and local task name.

 @module
 */

/**
 Root task prefix.
 */
const ROOT_PREFIX = '//:';

/**
 Root task name start offset.
 */
const ROOT_NAME_START = ROOT_PREFIX.length;

/**
 Package spec prefix.
 */
const PACKAGE_PREFIX = '//';

/**
 Separator between package path and task name.
 */
const TASK_SEPARATOR = ':';

/**
 Splits a full task name into package path and local name.

 @param name - full mise task name

 @returns package path when present and local name

 @example
 ```ts
 splitTaskName({ name: '//package/demo/app:build' }); // { packagePath: 'package/demo/app', localName: 'build' }
 ```
 */
export function splitTaskName({ name, }: { readonly name: string; },): {
  readonly packagePath?: string;
  readonly localName: string;
} {
  if (name.startsWith(ROOT_PREFIX,))
    return { localName: name.slice(ROOT_NAME_START,), };
  /**
   The separator value.
   */
  const separator = name.indexOf(
    TASK_SEPARATOR,
    PACKAGE_PREFIX.length,
  );
  return {
    packagePath: name.slice(
      PACKAGE_PREFIX.length,
      separator,
    ),
    localName: name.slice(separator + TASK_SEPARATOR.length,),
  };
}
