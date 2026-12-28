// The native_binary guest test modules the ZFS add suite selects.
//
// What:  the module names, source files, test-name prefixes and the nextest list filterset every user of the add
//        suite reads.
// Why one place: the archive list, the plan, the narrowing word, the source list check, the rented archive script
//        and the measured-time keys must select the same modules or a test runs in none of them.

//region The selected modules

/**
 One selected guest test module of the add suite.
 */
export type AddSuiteModule = {
  readonly name: string;
  readonly sourceFile: string;
};

/**
 The guest test modules the add suite runs, in list order.
 */
export const ADD_SUITE_MODULES: readonly AddSuiteModule[] = [
  {
    name: 'zfs_add_guest',
    sourceFile: 'binary_zfs_add_guest_tests.rs',
  },
  {
    name: 'zfs_add_changed_kind_guest',
    sourceFile: 'binary_zfs_add_changed_kind_guest_tests.rs',
  },
  {
    name: 'zfs_add_large_files_guest',
    sourceFile: 'binary_zfs_add_large_files_guest_tests.rs',
  },
  {
    name: 'zfs_landed_untouched_ignored_file_guest',
    sourceFile: 'binary_zfs_landed_untouched_ignored_file_guest_tests.rs',
  },
] as const;

/**
 The module holding the ordinary add tests and the delegated account test.
 */
export const ADD_SUITE_MAIN_MODULE: string = ADD_SUITE_MODULES[0]?.name ?? '';

/**
 The `test(<module>::)` terms that list the selected modules with nextest.

 @returns the nextest filterset expression selecting every selected module

 @example
 ```ts
 addSuiteListFilterset();
 ```
 */
export function addSuiteListFilterset(): string {
  return ADD_SUITE_MODULES
    .map(function moduleTerm({ name, }: AddSuiteModule,): string {
      return `test(${name}::)`;
    },)
    .join(' | ',);
}

/**
 The module a full nextest name belongs to when it is selected.

 @param name - a full nextest test name

 @returns the selected module name, or undefined when no selected module owns the name

 @example
 ```ts
 addSuiteModuleOfTest('zfs_add_guest::a_test');
 ```
 */
export function addSuiteModuleOfTest(name: string,): string | undefined {
  for (const { name: module, } of ADD_SUITE_MODULES) {
    if (name.startsWith(`${module}::`,))
      return module;
  }
  return undefined;
}

/**
 Whether a full nextest name belongs to a selected module.

 @param name - a full nextest test name

 @returns whether the add suite selects the name

 @example
 ```ts
 isAddSuiteTestName('zfs_add_guest::a_test');
 ```
 */
export function isAddSuiteTestName(name: string,): boolean {
  return addSuiteModuleOfTest(name,) !== undefined;
}

/**
 The measured-time key of a full nextest name, without its selected module prefix.

 @param name - a full nextest test name

 @returns the name below its module prefix, unchanged when no selected module owns it

 @example
 ```ts
 addSuiteMeasuredKeyOf('zfs_add_guest::a_test');
 ```
 */
export function addSuiteMeasuredKeyOf(name: string,): string {
  const module = addSuiteModuleOfTest(name,);
  return (module === undefined) ? name : name.slice(module.length + 2,);
}

//endregion The selected modules
