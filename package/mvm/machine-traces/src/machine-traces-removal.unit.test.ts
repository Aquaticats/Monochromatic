/**
 Unit tests for the machine traces removal script: what it removes, and how
 pacman's keyring is replaced for a machine that boots or a container image.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  machineTracesRemovalScript,
} from '../dist/final/node/index.mjs';

await describe({
  name: 'the machine traces removal script',
  children: [
    it({
      name: 'removes machine identity, host keys, account SSH folders and cloud-init state, then syncs',
      fn: async () => {
        const script = machineTracesRemovalScript();
        expect(script.startsWith('#!/bin/sh\nset -eu\n',),).toBe(true,);
        expect(script,).toContain(': > /etc/machine-id',);
        expect(script,).toContain('/var/lib/dbus/machine-id',);
        expect(script,).toContain('/var/lib/systemd/credential.secret',);
        expect(script,).toContain('/etc/ssh/ssh_host_ed25519_key',);
        expect(script,).toContain('/etc/ssl/private/ssl-cert-snakeoil.key',);
        expect(script,).toContain('rm --recursive --force /root/.ssh /home/*/.ssh',);
        expect(script,).toContain('/var/lib/cloud/instances',);
        expect(script,).toContain('sync',);
      },
    },),
    it({
      name: 'leaves pacman\'s keyring alone on a system without pacman',
      fn: async () => {
        expect(machineTracesRemovalScript(),).not.toContain('gnupg',);
      },
    },),
    it({
      name: 'for a machine that boots, checks the keyring service, orders the guest agent after it, then removes the keyring',
      fn: async () => {
        const lines = machineTracesRemovalScript({ pacmanKeyringMadeBy: 'boot-service', },)
          .split('\n',);
        const check = lines.indexOf('systemctl is-enabled --quiet cachyos-pacman-init.service',);
        const order = lines.findIndex(function writesTheOrder(line,) {
          return line.includes('After=cachyos-pacman-init.service',)
            && line.endsWith('> /etc/systemd/system/qemu-guest-agent.service.d/mvm-pacman-keyring.conf',);
        },);
        const removal = lines.indexOf('rm --recursive --force /etc/pacman.d/gnupg',);
        expect(check,).toBeGreaterThan(-1,);
        expect(order,).toBeGreaterThan(check,);
        expect(removal,).toBeGreaterThan(order,);
        expect(lines.indexOf('sync',),).toBeGreaterThan(removal,);
      },
    },),
    it({
      name: 'for a container image, makes a new keyring, deletes its private half and asks no service manager',
      fn: async () => {
        const script = machineTracesRemovalScript({ pacmanKeyringMadeBy: 'image-build', },);
        expect(script,).toContain('pacman-key --init',);
        expect(script,).toContain('/etc/pacman.d/gnupg/private-keys-v1.d',);
        expect(script,).not.toContain('systemctl',);
      },
    },),
  ],
},);
