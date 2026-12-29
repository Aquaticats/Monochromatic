// Sample nextest logs the add-suite ran-name claims read: one red test with its summary repeat, and a test in two runs.

/**
 One nextest log with one red test and the repeated FAIL row nextest prints after its summary line.
 */
export const ONE_RED_TEST_LOG: string = [
  '    Starting 1 test across 1 binary',
  '        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a',
  '────────────',
  '     Summary [   0.000s] 1 test run: 0 passed, 1 failed',
  '        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a',
].join('\n',);

/**
 One nextest log holding two runs that each ran the same test, so the test really ran twice.
 */
export const ONE_TEST_RAN_TWICE_LOG: string = [
  '    Starting 1 test across 1 binary',
  '        PASS [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a',
  '────────────',
  '     Summary [   0.000s] 1 test run: 1 passed, 0 failed',
  '    Starting 1 test across 1 binary',
  '        PASS [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary zfs_add_guest::a',
  '────────────',
  '     Summary [   0.000s] 1 test run: 1 passed, 0 failed',
].join('\n',);
