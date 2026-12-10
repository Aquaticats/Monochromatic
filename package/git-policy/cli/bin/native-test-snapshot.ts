/**
 The source snapshot the native wrapper gate builds its test image from.
 */
import {
  join,
  resolve,
} from 'node:path';

import { repositorySettingsFileName, } from './native-test-settings-file.ts';
import { copyWrapperSnapshot, } from './native-wrapper-snapshot.ts';
import { imageRootDirectory, } from './native-layered-build.ts';

/**
 The planning data the placement of every source file is read from, as one path below the repository's root.

 `src/source_guard/no_lifted_library_file_names_a_program_text_helper_tests.rs` reads it to answer which
 library a source file's folder goes to, and `src/checking_the_source_tree_against_the_rules/no_test_changes_the_process_directory_tests.rs`
 reads it to answer which crate a release file's code line belongs to, so the test image carries it beside the crate.
 */
const planningDataName = 'doc/planning/cli-git-source-layout-groups.json';

/**
 Copy the native crate and its path dependencies into the build context, plus the repository files its tests read.
 Every copy settles before this returns or throws, so removing the context afterwards never races an in-flight copy.

 `planningDataName` is the plan's placement data, which stands beside the packages and never inside this crate, so the
 entry names its whole path below the repository.

 @param context - build context directory receiving the repository-shaped snapshot

 @example
 ```ts
 await copySourceSnapshot({ context: context.path });
 ```
 */
export async function copySourceSnapshot({ context, }: {
  readonly context: string;
},): Promise<void> {
  /**
   The repository's settings file name: the current name, or the earlier one this repository keeps until the lock step.
   */
  const settingsFile = await repositorySettingsFileName();
  await copyWrapperSnapshot({
    context,
    additionalEntries: [
      {
        from: resolve('../../../clippy.toml'),
        to: join(
          context,
          'clippy.toml',
        ),
      },
      // The configuration control in `src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/config_repository_tests.rs` reads the repository's own file.
      {
        from: resolve(
          '../../../',
          settingsFile,
        ),
        to: join(
          context,
          settingsFile,
        ),
      },
      // The two `source_guard` checks that place a release file read the plan's placement data at run time, and that
      // file stands beside the packages rather than inside this crate. The image copies `image-root` whole to `/work`,
      // which is the repository root the crate stands three folders below, so the entry lands at the path a check
      // resolves from there.
      {
        from: resolve(
          '../../../',
          planningDataName,
        ),
        to: join(
          context,
          imageRootDirectory,
          planningDataName,
        ),
      },
    ],
  });
}
