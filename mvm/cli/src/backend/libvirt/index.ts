/**
 Local QEMU/KVM backend.
 
 Wraps the existing standalone libvirt functions into a {@link Backend} object
 without changing their behaviour, and adds the local `run-commit` port over the
 provider-neutral core. This is the only host-local virtual-machine backend
 today, and no command takes it for want of a word: `mvm` refuses a command that
 names no backend (`../registry.ts`, `resolveBackendKind`).
 
 @module
 */

import { clone, } from '../../clone.ts';
import { create, } from '../../create.ts';
import {
  destroy,
  destroyAll,
  leftovers,
} from '../../destroy.ts';
import { exec, } from '../../exec.ts';
import {
  pullFile,
  pushFile,
} from '../../file-transfer.ts';
import { list, } from '../../list.ts';
import { run, } from '../../run.ts';
import { removeLibvirtRunCommitTemplate, } from './remove-template.ts';
import { libvirtRunCommit, } from './run-commit.ts';
import { screenshot, } from '../../screenshot.ts';
import { shell, } from '../../shell.ts';
import { sizes, } from '../../sizes.ts';
import type { Backend, } from '../types.ts';
import { bakeDevToolsTemplate, } from '../../dev-tools-template-bake.ts';
import { update, } from '../../update.ts';

/**
 Local libvirt/KVM backend assembled from the package's standalone functions.
 The cloud-only `serverType`/`location` hints on {@link create} are ignored here.
 
 @example
 ```ts
 await libvirtBackend.create({ name: 'dev-01' });
 await libvirtBackend.exec({ command: 'uname -a', name: 'dev-01' });
 ```
 */
export const libvirtBackend: Backend = {
  bakeDevToolsTemplate,
  clone,
  create,
  destroy,
  destroyAll,
  exec,
  leftovers,
  list,
  pullFile,
  pushFile,
  removeTemplate: removeLibvirtRunCommitTemplate,
  run,
  runCommit: libvirtRunCommit,
  screenshot,
  shell,
  sizes,
  update,
};
