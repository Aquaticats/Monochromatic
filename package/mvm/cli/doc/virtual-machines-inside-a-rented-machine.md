# Virtual machines inside a rented machine

`--needs-vm kvm` gives a machine on which `/dev/kvm` works for the account the commands run as:

```sh
# package/mvm/cli: a rented machine that can start virtual machines of its own
mvm --backend auto run --needs-vm kvm -- ls -l /dev/kvm
```

- **This workstation** (`libvirt`) hands its guests the real processor,
   so KVM works in them while the host allows nesting.
- **Google Cloud** is asked for nested virtualization,
   and only for machine series whose guests were seen to have `/dev/kvm`
   ([which ones](which-google-machines-can-run-virtual-machines-inside.md)).
   A named machine type of another series is refused before anything is rented,
   because Google Cloud makes such a machine without a word about the missing KVM.
- **OVHcloud** is looked at after the machine answers:
   `mvm` opens `/dev/kvm` to the login account,
   and deletes a machine that has none and says so.
   Its `d2-4` was seen to have the device.
- **AWS** offers nested virtualization,
   per Amazon's EC2 API documentation of `CpuOptions.NestedVirtualization`,
   only on eighth-generation Intel types
   (`c8i`,
   `m8i`,
   `r8i` and their flex variants):
   a create asking for `kvm` offers only those types and enables nested virtualization in its launch template,
   and a request naming any other type is refused before anything is rented.
   No machine at AWS was yet tried with `/dev/kvm`.
- **Beam** and **Hetzner** have no `/dev/kvm` on any machine that was tried,
   so `--backend beam` and `--backend hetzner` refuse the job before anything is rented,
   and `--backend auto` does not send it to Beam.
