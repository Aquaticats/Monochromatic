/**
 Passes on the exports of `@monochromatic-dev/github-actions-step-test-fixture`'s stand-in programs.

 The files of `core-exec` that use the stand-ins of the disposable runner import this file under its old name. The
 stand-ins live in a package of their own so that a change to them starts only the tests of the part that uses them.

 @module
 */

export {
  CURL_CALLS_FILE,
  CURL_CONFIG_FILE,
  FAKE_BINSTALL_SOURCE,
  FAKE_CURL_SCENARIO_VARIABLE,
  FAKE_CURL_SOURCE,
  FAKE_NPM_SOURCE,
  FAKE_PODMAN_SOURCE,
  FAKE_POLICY_CLI_SOURCE,
  FAKE_RECORD_DIRECTORY_VARIABLE,
  FAKE_RELEASE_PROGRAM_SOURCE,
  NPM_CALLS_FILE,
  NPM_PROGRAM_CALLS_FILE_SUFFIX,
  PODMAN_CALLS_FILE,
  PODMAN_LOGIN_INPUT_FILE,
} from '../../../github-actions-step/test-fixture/src/github-actions-step-fixture-fake-tools.ts';
