/**
 Constants, types and builders the local resource probe adds to the shared
 computer load readings: the job threshold, the local toolchain check, and the
 probe answer.

 @module
 */

import type { ToolCommand, } from '../libvirt-tools.ts';

export * from '@monochromatic-dev/computer-load-core/ts';

//region Constants

/**
 Path of the KVM device a usable local hypervisor needs.
 */
export const KVM_DEVICE_PATH = '/dev/kvm';

//endregion Constants

//region Types

/**
 What one local resource probe answered.
 */
export type LocalResourceProbe = {
  readonly readings: readonly import('@monochromatic-dev/computer-load-core/ts').ResourceReading[];
  readonly atOrAboveThreshold: boolean;
  readonly thresholdResource?: import('@monochromatic-dev/computer-load-core/ts').ResourceReading;
};

/**
 What the local toolchain check answered.
 */
export type LocalToolchainCheck = {
  readonly usable: boolean;
  readonly platform: NodeJS.Platform;
  readonly kvm: boolean;
  readonly virsh: boolean;
  readonly qemuImg: boolean;
  readonly reason: string;
};

/**
 Sources the local toolchain check reads, injectable for tests.
 */
export type LocalToolchainSources = {
  readonly platform?: NodeJS.Platform;
  readonly kvmUsable: () => Promise<boolean>;
  readonly tools: () => Promise<{
    readonly virsh: ToolCommand;
    readonly qemuImg: ToolCommand;
  }>;
  readonly executableExists: (command: ToolCommand,) => Promise<boolean>;
};

//endregion Types
