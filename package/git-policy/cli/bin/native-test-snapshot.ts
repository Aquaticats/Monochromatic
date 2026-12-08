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
import { PLACEMENT_DATA, } from './the-crate-split-rounds-left-reading.ts';

/**
 Copy the native crate and its path dependencies into the build context, plus the repository files its tests read.
 Every copy settles before this returns or throws, so removing the context afterwards never races an in-flight copy.

 `PLACEMENT_DATA` is the plan's placement data, which stands beside the packages and never inside this crate, so the
 entry names its whole path below the repository. The control that reads it is
 `src/native/source_guard/no_test_changes_the_process_directory_tests.rs`, which holds a release file the plan places in
 a lifted library to the two program paths it may not name.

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
      // The configuration control in `src/native/config/config_repository_tests.rs` reads the repository's own file.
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
      // The control in `src/native/source_guard/no_test_changes_the_process_directory_tests.rs` reads the plan's
      // placement data at run time, and that file stands beside the packages rather than inside this crate. The image
      // copies `image-root` whole to `/work`, which is the repository root the crate stands three folders below, so the
      // entry lands at the path the control resolves from there.
      {
        from: resolve(
          '../../../',
          PLACEMENT_DATA,
        ),
        to: join(
          context,
          imageRootDirectory,
          PLACEMENT_DATA,
        ),
      },
    ],
  });
}
