# A graphics card on a rented machine

`--needs-vm graphics-card` gives a Google Cloud machine with one attached
`nvidia-tesla-t4` on an N1 series machine type,
or one `nvidia-l4` on a G2 series type,
whichever priced offer meeting the processor and memory floors costs least,
spot first.
The card is asked for with `--accelerator=type=<card>,count=1`,
and the size line names the card and what an hour of machine and card costs together.

The account holds one graphics card at a time.
When that card is in use,
`create` is refused with the mvm machine named that holds it,
and `--quota-wait-seconds` works as it does for any other Google Cloud quota refusal.
Beam's own command takes `--gpu` and Amazon's EC2 API sells graphics-card instances,
but mvm's backends for Beam,
Amazon,
OVHcloud,
Hetzner,
libvirt and Cloud Run jobs have not built graphics-card machines,
so `--needs-vm graphics-card` is refused on those backends before anything is rented;
only `--backend gcloud` and `--backend auto` meet it.

```sh
# package/mvm/cli: a Google Cloud machine with one graphics card, ending itself after 20 minutes
mvm --backend gcloud create gv-demo --needs-vm graphics-card --delete-after 20m
```
