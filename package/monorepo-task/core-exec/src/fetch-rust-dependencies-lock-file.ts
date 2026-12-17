
/**
 What `value` holds at this step.
 */
export type LockPackage = {
  readonly name: string;
  readonly version: string;
  readonly source?: string;
};

/**
 What `NOT_A_LOCK` holds at this step.
 */
export const NOT_A_LOCK: unique symbol = Symbol('NOT_A_LOCK: the lock file was not understood',);

/**
 What `NO_SOURCE` holds at this step.
 */
export const NO_SOURCE: unique symbol = Symbol('NO_SOURCE: the package has no source text',);

/**
 What `value` holds at this step.

 @param block - The block input.

 @returns The result of this step.
 */
function fieldsOfBlock(block: string,): Map<string, string> {
  /**
   What `fields` holds at this step.
   */
  const fields = new Map<string, string>();
  for (const rawLine of block.split('\n',)) {
    /**
     What `line` holds at this step.
     */
    const line = rawLine.trim();
    if (line.startsWith('[',))
      break;
    /**
     What `marker` holds at this step.
     */
    const marker = ' = "';
    /**
     What `at` holds at this step.
     */
    const at = line.indexOf(marker,);
    if (at === (-1))
      continue;
    /**
     What `key` holds at this step.
     */
    const key = line.slice(
      0,
      at,
    );
    /**
     What `rest` holds at this step.
     */
    const rest = line.slice(at + marker.length,);
    if (!rest.endsWith('"'))
      continue;
    /**
     What `value` holds at this step.
     */
    const value = rest.slice(
      0,
      -1,
    );
    if ((!value.includes('"')) && ((key === 'name') || (key === 'version')
      || (key === 'source')))
      fields.set(
        key,
        value,
      );
  }
  return fields;
}

/**
 What `value` holds at this step.

 @param fields - The fields input.

 @returns The result of this step.
 */
function packageOfFields(fields: Map<string, string>,): LockPackage | typeof NO_SOURCE {
  /**
   What `name` holds at this step.
   */
  const name = fields.get('name',);
  /**
   What `version` holds at this step.
   */
  const version = fields.get('version',);
  if ((name === undefined) || (version === undefined))
    return NO_SOURCE;
  /**
   What `source` holds at this step.
   */
  const source = fields.get('source',);
  return {
    name,
    version,
    ...(source === undefined ? {} : { source, }),
  };
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = lockPackages;
 ```

 @param text - The text input.

 @returns The result of this step.
 */
export function lockPackages(text: string,): readonly LockPackage[] | typeof NOT_A_LOCK {
  /**
   What `blocks` holds at this step.
   */
  const blocks = text.split('[[package]]',)
    .slice(1,);
  /**
   What `packages` holds at this step.
   */
  const packages: LockPackage[] = [];
  for (const block of blocks) {
    /**
     What `parsed` holds at this step.
     */
    const parsed = packageOfFields(fieldsOfBlock(block,),);
    if (parsed === NO_SOURCE)
      return NOT_A_LOCK;
    packages.push(parsed,);
  }
  return packages;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isRegistryPackage;
 ```

 @param entry - The entry input.

 @returns The result of this step.
 */
export function isRegistryPackage(entry: LockPackage,): boolean {
  return entry.source
    ?.startsWith('registry+',)
    === true;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = isGitPackage;
 ```

 @param entry - The entry input.

 @returns The result of this step.
 */
export function isGitPackage(entry: LockPackage,): boolean {
  return entry.source
    ?.startsWith('git+',)
    === true;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = sourceOf;
 ```

 @param entry - The entry input.

 @returns The result of this step.
 */
export function sourceOf(entry: LockPackage,): string | typeof NO_SOURCE {
  return entry.source ?? NO_SOURCE;
}
