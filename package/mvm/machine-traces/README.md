# @monochromatic-dev/mvm-machine-traces

What mvm removes from a machine before sealing its image:
machine identity and host keys,
shell histories and account SSH folders,
cloud-init's instance state,
and pacman's keyring on a system with pacman.

The lines are shared between mvm's image bakers and the recipe generator's digest,
which covers the removal script because every image carries the same check.
