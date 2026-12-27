# Guest names for mvm and vmsync

Both commands use `validateName` before using a guest name as a directory name.
The first character must be an ASCII letter or digit.
The remaining characters can also contain underscores and hyphens.
`isVmNameChar` checks one of those remaining characters when deriving a name from a path.
For example,
`dev_01` is a valid local name and `../dev` is refused.

A provider can impose additional constraints.
An OVHcloud instance cannot use that underscore.
The [mvm backends](../cli/README.md) apply their own rules as well.

The [scope decision](../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md)
keeps [vmsync](../../../package-paused/vmsync/cli/README.md) and mvm separate.
