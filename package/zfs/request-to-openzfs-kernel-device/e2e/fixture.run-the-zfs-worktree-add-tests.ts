/**
 Build and exercise the wrapper's ZFS worktree add inside a prepared guest.
 The restricted account takes ownership of the fixture so its test has a separate invocation.

 @example
 ```ts
 await buildAddTests({ name, logDir });
 const commands = addTestSteps('checkout');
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
    readonly suite: 'add';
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

 @throws Error when the snapshot, upload or guest build fails

 @example
 ```ts
 await buildAddTests({ name, logDir });
 ```
 */
export async function buildAddTests(chosen: BuildGuest,): Promise<void> {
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
    suite: 'add',
  },);
}

/**
 Reuse the exact Cargo selection of the build. An unqualified nextest run would rebuild a wrapper
 without the test switches and let the interrupted adds go to completion.
 */
export const addNextest = 'cargo nextest run --release --locked --features test-only-switches --test native_binary --test-threads 1 --no-capture --run-ignored all --color never';

//endregion Compile the same target with the same features the tests use

//region Require evidence from the tests that apply to this invocation

/**
 The add that hands the checkout to the delegated account runs alone.
 */
const asAccount = 'grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy';

/**
 The tests that exercise the live checkout while the guest's administrator owns it.
 */
const asRoot = [
  'the_add_makes_a_verified_clone_and_a_second_add_refuses',
  'a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes',
  'a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration',
  'a_dirty_checkout_is_restored_to_the_commit_the_add_asks_for',
  'grants::every_withheld_permission_refuses_or_warns_as_the_record_says',
  'grants::the_whole_delegation_prints_no_line',
  'grants::the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld',
] as const;

/**
 A nextest PASS must name the exact test. A filtered test, an ordinary libtest line
 and the start of a longer name cannot satisfy the check.

 @param name - fixed test name from this recipe

 @returns shell command checking the pass row in the selected log

 @example
 ```ts
 passed('the_add_makes_a_verified_clone_and_a_second_add_refuses');
 ```
 */
function passed(name: string,): string {
  return `grep --quiet --extended-regexp '^[[:space:]]*PASS[[:space:]].*::native_binary zfs_add_guest::${name}$' "$log"`;
}

/**
 Require proof for the requested tests even when nextest exits successfully.
 A test that prints SKIP or UNRUN and returns can still receive a pass row.

 @param role - fixture owner for this invocation

 @returns shell lines checking the guest's captured nextest log under `set -eu`

 @example
 ```ts
 checkAddLog('checkout');
 ```
 */
export function checkAddLog(role: 'checkout' | 'account',): readonly string[] {
  return [
    'if grep --quiet "^SKIP binary_zfs_add_guest:" "$log"; then echo "an add test returned without running"; exit 1; fi',
    ...((role === 'account')
      ? [
        'if grep --quiet "^UNRUN " "$log"; then echo "the delegated add did not run"; exit 1; fi',
        passed(asAccount,),
      ]
      : [
        ...asRoot.map(passed,),
        'grep --quiet "^UNRUN the boot arm" "$log"',
        'grep --quiet "^UNRUN the power-loss arm" "$log"',
        'grep --quiet "^UNRUN the delegated account arm" "$log"',
      ]),
  ];
}

/**
 Run the checkout tests together or the delegated add by itself.
 The split tests return successfully when no phase was requested, so check their explicit accounts of that too.

 @param role - fixture owner for this invocation

 @returns guest shell lines after entering the wrapper's crate and setting the guest variables

 @example
 ```ts
 addTestSteps('account');
 ```
 */
export function addTestSteps(role: 'checkout' | 'account',): readonly string[] {
  /**
   The two invocations leave separate logs even when one of them fails.
   */
  const account = role === 'account';
  /**
   Ask only for the delegated test when its fixture has to change hands.
   */
  const selection = account ? `test(=zfs_add_guest::${asAccount})` : 'test(zfs_add_guest::)';
  return [
    account ? 'export CLI_GIT_ZFS_ADD_ACCOUNT_ARM=1' : 'unset CLI_GIT_ZFS_ADD_ACCOUNT_ARM',
    'unset CLI_GIT_ZFS_ADD_PHASE CLI_GIT_ZFS_ADD_PLANT',
    account ? 'log=/root/step10-account.log' : 'log=/root/step10-suite.log',
    `if ${addNextest} --no-fail-fast --status-level pass --filterset "${selection}" > "$log" 2>&1; then status=0; else status=$?; fi`,
    'tail --lines=100 "$log"',
    'test "$status" = 0',
    ...checkAddLog(role,),
  ];
}

//endregion Require evidence from the tests that apply to this invocation
