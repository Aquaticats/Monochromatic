/**
 The udev rule that lets every account of a rented machine open `/dev/kvm`.

 Ubuntu gives the device to root and the group `kvm` with mode 0660 and puts its
 login account in no such group (seen on 2026-12-25 on Google's Ubuntu 24.04 and
 on OVHcloud's Ubuntu 26.04). A rule is used in place of a group, because it holds
 for a connection that is already open and also when the device appears later.

 @module
 */

/**
 File the rule is kept in.
 */
export const OPEN_KVM_RULE_PATH = '/etc/udev/rules.d/99-mvm-kvm.rules';

/**
 The rule, which holds no single quote, so a shell takes it between two.
 */
export const OPEN_KVM_RULE = 'KERNEL=="kvm", MODE="0666"';
