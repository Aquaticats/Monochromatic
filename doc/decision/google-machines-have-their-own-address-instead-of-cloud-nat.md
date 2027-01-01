# Google machines have their own address instead of Cloud NAT

The owner,
on 2027-01-01 at about 16:12 (UTC-5):
"Just found out:
Google Cloud NAT charges for every gb my VMs fetch.
It was 162 out of 263 before tax last billing period."
"At that time we thought NAT costs nothing and didn't go with the IPs."
"Wrong choice."
"160 or so CAD,
just gone."

So a machine `mvm` rents at Google gets an external address of its own,
and no Cloud NAT carries what it downloads.
This replaces [the answer of 2026-12-20](owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#mvm-makes-the-router-and-cloud-nat-a-region-lacks-and-keeps-them),
which had `mvm` make a router and a NAT in each region and keep them.

## What each way costs

Read on 2027-01-01 from Google's price pages,
in USD:

- Through [Cloud NAT](https://cloud.google.com/nat/pricing?hl=en#:~:text=Up%20to%2032%20VM%20instances):
  0.045 for each GiB in either direction,
  0.0014 an hour for each machine,
  and 0.005 an hour for each address the NAT holds.
- With [an address of its own](https://cloud.google.com/vpc/network-pricing?hl=en):
  0.0025 an hour for a spot machine and 0.005 for another one.
  What comes in from the internet costs nothing.

A machine that downloads one GiB and stands for half an hour costs about 4.6 cents of network the first way
and about 0.1 to 0.3 cents the second.

The price was on our own page when the first way was chosen,
and no one computed what it comes to for machines that fetch gigabytes each.
`mvm` printed nothing of it.
These two sentences are **Written by Claude**.

## How it works

- `MVM_GCLOUD_NETWORK` is `iap-external-ip` when nobody sets it:
  SSH and file transfer go through Google's IAP tunnel as before,
  and the address serves only what the machine asks for.
- Google allows 8 addresses at once in a region (`IN_USE_ADDRESSES`,
  read on 2027-01-01,
  43 regions).
  A region without a free one is left out whole,
  and the next cheapest region is asked.
- `iap-nat` can still be named.

## Nobody gets in from outside

With an address of its own a machine can be reached from the internet,
and Google's default network lets everybody in at port 22 (SSH) and 3389 (remote desktop).
Asked whether `mvm` may close them for its own machines,
the owner answered:
"Close them for not just mvm."

So both of Google's rules,
`default-allow-ssh` and `default-allow-rdp`,
are switched off in the project since 2027-01-01 16:16.
What is left is `mvm-iap-ssh`:
port 22,
from Google's tunnel (35.235.240.0/20),
for machines with the tag `mvm-ssh`.
Undo:
`gcloud compute firewall-rules update default-allow-ssh --no-disabled`.
