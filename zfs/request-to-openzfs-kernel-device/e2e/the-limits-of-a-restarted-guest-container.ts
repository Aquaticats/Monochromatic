// The limits the container of a restarted guest test runs with.
//
// What:  the memory, processor and process bounds, and the lowest disk weight where the machine can set one.
// Why:   a container that ran away would take the whole runner with it, and the job would end without its log.

/**
 The bounds of the container: the runner's four processors, and the memory and process counts the build of these same
 programs is given in `fixture.build-the-zfs-add-tests-outside-the-guest.ts`, which needs more than the test does.
 */
const RESTARTED_GUEST_LIMITS = {
  memory: '6g',
  cpus: 4,
  pidsLimit: 4_096,
} as const;

/**
 What the dynamic import of `package/container-limit/core` answered. It is loaded at run time because this package's
 TypeScript project holds only its own files (its `rootDir` is the package directory).
 */
const loadedContainerLimits: unknown = await import(
  new URL(
    '../../../container-limit/core/src/index.ts',
    import.meta.url,
  ).href,
);

/**
 The `podman run` words that bound the container of a restarted guest test.

 @returns the limit words, without a disk weight on a machine that offers none

 @throws Error when the shared module exports no limit builder, or the builder answers no word list

 @example
 ```ts
 limitArgumentsOfARestartedGuest(); // ['--memory=6g', '--cpus=4', '--pids-limit=4096']
 ```
 */
export function limitArgumentsOfARestartedGuest(): readonly string[] {
  if (((typeof loadedContainerLimits) !== 'object') || (loadedContainerLimits === null)
    || (!('containerLimitArguments' in loadedContainerLimits))
    || ((typeof loadedContainerLimits.containerLimitArguments) !== 'function'))
    throw new Error('the container limit module exports no containerLimitArguments',);
  /**
   What the shared builder answered, checked as a word list before use.
   */
  const words: unknown = Reflect.apply(
    loadedContainerLimits.containerLimitArguments,
    undefined,
    [RESTARTED_GUEST_LIMITS,],
  );
  if (!Array.isArray(words,))
    throw new Error('containerLimitArguments answered no word list',);
  return words.filter(function isWord(word: unknown,): word is string {
    return (typeof word) === 'string';
  },);
}
