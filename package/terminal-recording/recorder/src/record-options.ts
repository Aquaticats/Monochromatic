/**
 What recording one scenario needs and gives.
 */

import type { ContainerLimits, } from '@monochromatic-dev/container-limit-core/ts';

import type { BashCommandPartsReader, } from './bash-command-coloring.ts';
import type { RecordingEnvironment, } from './environment.ts';
import type { PrivateDataScanOptions, } from './private-data-scan.ts';
import type { RecordedShellName, } from './recorded-shell.ts';

/**
 Result of one successful recording.
 */
export type RecordedCast = {
  readonly castPath: string;
  readonly imageReference: string;
};

/**
 Options for {@link recordScenarioToReadme}.
 */
export type RecordScenarioOptions = {
  readonly scenarioFilePath: string;
  readonly cliExecutablePath: string;
  readonly commandName: string;
  readonly commandAliases?: readonly string[];
  readonly outputPath: string;
  readonly recorderBundlePath: string;
  readonly image?: string;
  readonly limits?: ContainerLimits;
  readonly environment?: RecordingEnvironment;
  readonly scanOptions?: PrivateDataScanOptions;
  readonly stagingRoot?: string;
  readonly installInHome?: boolean;
  readonly stagePackageSource?: boolean;
  readonly readBashCommandParts?: BashCommandPartsReader;
  /**
   Shell to record in, needed when the scenario names none.
   */
  readonly shell?: RecordedShellName;
};
