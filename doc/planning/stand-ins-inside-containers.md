# Stand-ins that count inside containers

## Status

Being built since 2026-12-27.
The owner first chose "Only the fix for now,
but I suspect there are better ways"
([what was fixed](../decision/secret-store-first-version.md),
section "Containers started from a terminal with stand-ins").
The best way then found needed a program of ours in front of `podman`.
On 2026-12-27 the owner wrote about that:
"that is fine.
Just one more shadow like all the other shadows we maintain.
This also gives us opportunity to auto deal with podman quirks."
and then "Do it."
The design here is by Claude,
and nobody has accepted its details.
The program in front has [a page of its own](a-podman-of-ours-in-front.md).

## What a person sees

In a terminal with stand-ins,
`podman run --env GH_TOKEN IMAGE` and `podman build --build-arg GH_TOKEN .` work with the stand-in,
as every other program there does.
A container that gets no stand-in is not touched at all.

## How it works

1.  **Podman asks us before it starts a container.**
    A folder of hooks,
    which the file in `CONTAINERS_CONF_OVERRIDE` names,
    holds one for the stage `precreate`.
    It gets everything the container will be started with and may change it.
2.  **We look for a stand-in in the variables of the container.**
    There is none:
    everything goes back unchanged.
3.  **Otherwise the container gets three things.**
    The variables that a terminal with stand-ins has,
    where it does not set them itself.
    A folder with two lists of certificates at `/dev/secret-store`,
    which is in memory and never in an image.
    And one more hook,
    which opens the door.
4.  **The door** listens on `127.0.0.1` inside of the container's own network,
    at the port of the service.
    A site in the rules goes to the service.
    Every other site is connected to from the network of the container itself,
    with its own settings for names.
    It closes when the container ends.
5.  **For a build** Podman does not know that stage.
    There the program in front of `podman` names one of ours as the one that starts each step.
    It does the same with the settings of the step and then becomes `crun`.

The service gets one new thing:
a connection can say that it wants only sites in the rules,
and is told when a site is not in them.

## What must never happen

- **A container must not reach more than without us.**
  The service connects to any address it is asked for,
  also to other programs on `127.0.0.1` of this computer.
  So the door never asks it for a site that is not in the rules.
- `--network=none` stays without a network:
  no door,
  and nothing else changes either.
  Podman gives such a container a network without a path,
  which is how it is told apart.
- With `--network=host` the service is in reach already,
  so there is no door,
  only the variables and the certificates.
- **An image is a stranger.**
  Its list of certificates is read up to a limit.
  In images of Arch and Fedora that list is a link,
  so links are followed,
  and the kernel keeps every one of them inside of the image.
  What is no ordinary file or too large is passed over for the next usual place,
  and without any the list of this computer counts.
- **Nothing stays in an image:**
  no variable,
  no file,
  no empty folder.
- **A mistake of ours must not stop a container.**
  On any problem the settings go back unchanged,
  and the journal says why.

- **Only a stand-in of an open terminal counts.**
  An image can carry a made-up one,
  and that changes nothing.
- **The door writes its request to the service anew**
  from a name that it took apart strictly.
- **The service says that it understood the condition.**
  An older one would connect to any address,
  so without that answer the door refuses.
- **The certificates lie in memory,**
  in a folder of their own for each container,
  and that folder goes when the container ends.
  One folder for all containers with the same certificates was built first,
  and it was still there after the last container and after `secret uninstall`.
  A container that never starts must not leave its folder either.
- **A container in the network of this computer has no door,**
  so nothing could remove a folder for it.
  It gets the certificates of this computer,
  and not those of its image with ours added.
- **Podman without root asks us as somebody else.**
  Its hooks run where the person has the number 0.
  Places on this computer go by the number outside of there,
  and the owner of a running program by the one inside,
  because that is how the kernel shows each.
- **Every connection at the door stands for itself.**
  None gets the answer of another one,
  and none waits for a slow one.
  When there are too many,
  they wait instead of failing.
- **A container without files for names,**
  as with `--no-hosts`,
  gets a stand-in all the same,
  and the door works with empty ones.

## What a reviewer broke

Muse Ember 1.1 attacked the prototype on 2026-12-27
([its report](stand-ins-inside-containers-evidence/review-of-the-design-by-muse-ember-2026-12-27.txt)).
Its verdict is "Build it with these changes".
An image from a stranger could read files of this computer,
a program could write headers of its own into the request to the service,
`--network=none` got a door,
a mistake in the hook stopped the container,
`--network=host` got nothing,
and one overlong name blocked the door.
All of these are requirements now.

Claude read the code that was built after it,
before anything was tried with real images,
and found more:
the number of the person,
the lists that are links,
the shared folder,
and connections that got each other's answers.
They stand in the list as well.

Two of its points stay as they are:

- A rule names a site and no port.
  So another port of that site is reached through the service as well,
  as it is from a terminal.
- A program that pays no attention to the settings for a go-between does not meet the door.
  It sends the stand-in to the site,
  which refuses it.

A step of a build with `--isolation=chroot` does not start any program of ours,
so a stand-in is worth nothing there.

## What was tried

On 2026-12-27 with Podman 6.2.1,
real containers and a made-up service.
[The trial](stand-ins-inside-containers-evidence/trial-of-the-precreate-hook-2026-12-27.txt)
has the programs and what came out.

- `podman build`:
  a step used the stand-in,
  another step reached another site,
  and the finished image had no variable,
  file or folder of ours.
- `podman run` on the usual network,
  on one made with `podman network create`,
  as another person with `--read-only`,
  and without a stand-in.
- The name of another container in a network of its own was found through the door.
- Another program on `127.0.0.1` of this computer stayed out of reach.
- No helper was left when the containers had ended.
- The stage `precreate` in a build:
  refused with `unknown stage "precreate"`,
  although the source of the builder asks for it.

Not tried yet:
`podman-compose`,
`podman start` of an older container,
pods,
the real service,
and a container that runs as root of the computer.

### With real containers

On 2026-12-27 both halves together were tried on a rented machine,
with a real installation,
Podman 6.2.1 and images of Debian,
Alpine,
Fedora and Arch
([report](stand-ins-inside-containers-evidence/trial-with-real-containers-by-deepseek-2026-12-27.txt)).
The site in the rules got the real key,
another site got the stand-in,
and the container never held the real key.
That was so with curl,
Python and Node.js,
as another person,
with `--read-only`,
`--no-hosts` and `--network=host`,
in a pod,
with `podman-compose`,
after a second start and in each step of a build.
`--network=none` stayed without anything,
a container without a stand-in was the same as without us,
and after `secret uninstall` nothing was left.
With a stand-in `podman run` took 1.03 times as long,
which is less than one start differs from the next.

## What stays as it is

- A stand-in counts only while its terminal is open.
  A container that goes on after that needs an app password.
- A secret of Podman's own that becomes a variable (`--secret NAME,type=env`) is put in after our hook,
  so such a container is not recognized.
- A program with its own list of certificates does not trust the service,
  in a container as anywhere else.
- `podman exec` starts a program with the variables that Podman wrote down,
  and ours are not among them.
  So such a program does not meet the door.
  `podman-shadow` could add them,
  which nobody has decided.
- Node.js pays attention to the settings for a go-between only in newer versions:
  22.23.4 did,
  and the 20.19.2 of Debian did not.
- `podman build --env NAME` writes the stand-in into the image,
  as it writes every variable.
  `--build-arg` and `--secret` do not.

## The way that came before

DeepSeek designed and tried a hook at the stage `createRuntime` with a helper for each container.
The door is that helper.
Two things stood in its way:
variables and certificates had to come from the command line,
and the changed list of certificates stayed in finished images.
Both are gone with `precreate` and a program that starts each step.
A second door for the service,
which it wanted,
is not needed.

## Other ways that were tried

- Leading the port through with `pasta_options`:
  simple,
  but not for networks of their own and not for `--network=none`.
- A helper as the first program of the container (`--init-path`):
  it cannot write the certificates when the image runs as somebody other than its administrator,
  and a build has no such program.
- A second container that shares its network:
  containers of one project would lose their separate addresses.
- Mapping all of `127.0.0.1` into the container:
  refused,
  because every service on this computer would be in reach.

## The wider question

Muse Ember looked at every program that a terminal with stand-ins could mislead,
because it has another network or other files than the terminal.
It ranks what was built as the right base
and would do the same for each other program that starts containers.
Its other wish,
an address that never changes,
is true already:
the installation chooses the port once.

## The reports

They are word for word in [the folder beside this page](stand-ins-inside-containers-evidence/README.md).
