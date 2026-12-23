/**
 Types and guest limits shared by the recording modules.
 */

import type {
  Scenario,
} from './scenario.ts';

/**
 Milliseconds in one second, for converting between duration units.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 Guest image every recording boots.
 */
export const GUEST_IMAGE = 'windows-desktop';

/**
 Guest name prefix and the one number recordings use.
 */
export const GUEST_NAME_PREFIX = 'readme-win-rec-';

/**
 Number of virtual CPUs every recording guest gets.
 */
export const GUEST_VCPUS = 4;

/**
 Memory in gibibytes every recording guest gets.
 */
export const GUEST_MEMORY_GIB = 6;

/**
 Result of one guest command.
 */
export type GuestCommandResult = {
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 One captured screen picture and when it was taken.
 */
export type CapturedFrame = {
  readonly path: string;
  readonly timeMs: number;
  readonly hash: string;
};

/**
 Captured frames and destination options for one ffmpeg encoding.
 */
export type EncodeVideoOptions = {
  readonly frames: readonly CapturedFrame[];
  readonly endMs: number;
  readonly outputPath: string;
  readonly workFolder: string;
  readonly signal?: AbortSignal;
};

/**
 Host operations a recording needs, replaced by tests with stand-ins.
 */
export type RecordingEnvironment = {
  readonly listGuestNames: () => Promise<readonly string[]>;
  readonly createGuest: (name: string,) => Promise<void>;
  readonly destroyGuest: (name: string,) => Promise<void>;
  readonly exec: (input: {
    readonly name: string;
    readonly command: string;
  },) => Promise<GuestCommandResult>;
  readonly pushFile: (input: {
    readonly name: string;
    readonly hostPath: string;
    readonly guestPath: string;
  },) => Promise<void>;
  readonly sendKey: (input: {
    readonly name: string;
    readonly qemuKey: string;
  },) => Promise<void>;
  readonly screenshot: (input: {
    readonly name: string;
    readonly file: string;
  },) => Promise<void>;
  readonly encodeVideo: (input: EncodeVideoOptions,) => Promise<void>;
  readonly now: () => number;
  readonly sleep: (input: {
    readonly ms: number;
    readonly signal?: AbortSignal;
  },) => Promise<void>;
};

/**
 Options for {@link recordScenarioToVideo}.
 */
export type RecordScenarioOptions = {
  readonly scenario: Scenario;
  readonly scenarioPath: string;
  readonly outputPath: string;
  readonly repositoryRoot: string;
  readonly stillAtMs?: number;
  readonly environment: RecordingEnvironment;
  readonly signal?: AbortSignal;
};

/**
 Result of one successful recording.
 */
export type RecordedVideo = {
  readonly guestName: string;
  readonly outputPath: string;
  readonly stillPath?: string;
  readonly frames: number;
};
