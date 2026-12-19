/**
 Local QEMU/KVM backend.
 
 Wraps the existing standalone libvirt functions into a {@link Backend} object
 without changing their behaviour. This is the only host-local backend today, and no command takes
 it for want of a word: `mvm` refuses a command that names no backend
 (`../registry.ts`, `resolveBackendKind`).
 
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
import { screenshot, } from '../../screenshot.ts';
import { shell, } from '../../shell.ts';
import { sizes, } from '../../sizes.ts';
import type { Backend, } from '../types.ts';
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
  clone,
  create,
  destroy,
  destroyAll,
  exec,
  leftovers,
  list,
  pullFile,
  pushFile,
  run,
  screenshot,
  shell,
  sizes,
  update,
};
