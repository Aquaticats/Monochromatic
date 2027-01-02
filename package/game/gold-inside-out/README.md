# Gold Inside Out

Fly through a valley,
wreck the factories and bring your squadron home.
A shader draws the valley and its shadows from a height map.
The game lights the planes and vehicles as they turn,
choosing from pictures drawn at different angles.
Built with Rust and Bevy 0.20.

![Kestrel over a river between the towers as the computer flies a demo](https://monochromatic-lfs.aquaticat.workers.dev/a91b1c89db6c6f51b28cad27e8f6bb3506585896ae6ce359d181eb0b16448ac5/package/game/gold-inside-out/flight.png)

## Play on Linux

From the repository root,
run `pants --no-pantsd run //package/game/gold-inside-out:run`.
To watch a flight before taking the controls,
append `-- --demo`.
Press **C** to take over.
See [Keys](#keys) for the keyboard,
mouse and controller bindings.

The first build in a fresh checkout draws the pictures,
the letters and the phone icons,
which takes a minute or two
([the art](#the-art)).

The executable contains the pictures,
letters and shaders.
It runs on a Wayland desktop and needs a graphics card with a Vulkan driver.
It takes about 700 MB of the card's memory in a window of 1900x1060,
about 1100 MB at 3840x2160,
and 600 MB of the computer's.

With more than one graphics card,
it picks one by how much memory is free,
once,
at the start:
the usual card if there is enough,
or else another real card that has enough,
or else the usual one with half-size pictures,
or else the graphics built into the processor.
It prints one line that says which card and why,
and Settings shows it.
`--gpu name` or the variable `WGPU_ADAPTER_NAME` choose one yourself.

The picture is put together in layers.
Planes,
shots,
smoke and writing are always drawn at the full size of the window,
over a land that starts small and light.
While the frames come on time,
the land gets finer,
then lights glow,
then water mirrors what stands beside it.
When the card falls behind,
they go again in the other order.
Settings can fix each of them:
"Land detail",
"Glow" and "Water reflections".

On a screen with many pixels,
what comes close is larger than the pictures that come with the game.
So the game draws larger ones itself while you fly,
from the same formulas they were made from:
only the sides that are seen,
on one to three threads that step back for every other program,
and only if the card has the memory to spare
(up to 230 MB).
`--no-closeups` leaves them out.

The picture keeps a shape between 16:10 and 2.2:1.
In any other window,
such as an upright screen,
black bars fill the rest.

### On a busy computer

On Linux the game asks the desktop for real time for its two threads that make each picture,
so that they do not wait behind other programs.
It uses RealtimeKit,
as sound does,
at the lowest rank,
and changes no settings.
If one of them ever works for a tenth of a second without a pause,
it gives real time back and asks again later.
`--no-realtime` leaves that out.

When it closes after a flight,
it prints how its frames came:
how many were late,
why,
when,
and what the processor and the card did.
`--compare` tries four ways of drawing in turn,
ten seconds each,
for as long as you fly,
and adds a line for each of them.

On an Android phone,
install `gold-inside-out.apk`.
It needs Android 11 or later,
a 64-bit phone with Vulkan 1.0.3 or later,
and no permissions at all.
It is signed with a test key,
so the phone asks whether you trust it.
It shows the same full-size pictures as a computer,
packed for the phone's chip at every start.
A phone with less
than about 5 GB of memory gets them at half size.

If the ground shimmers,
check that "Steady ground" is on:
it blends each frame with the ones before.

## The game

Wreck 18 of the valley's 23 buildings,
then land every plane you have in the air on its own pad.

You lose when your last plane is lost,
when you land with an empty tank,
no gold for fuel and no other plane that can fly on,
or when you are in the air and no pad is open any more.
Losing planes on the way is part of the game:
a win counts however many it took.

- Pads:
  slow down over a pad and sink onto it.
  The first landing on an enemy pad pays gold.
  Every pad takes one landing.
  You can repair,
  load and buy there for as long as you stay,
  and when you take off it shuts
  for good:
  it goes dark and cracks,
  with a big X on it,
  on the land and on the map.
  The one you start from counts,
  so six are left.
  Two planes at the end need two.
  The top of the screen says how many are open.
- Gold:
  breaking what stood in the valley when the game began pays:
  buildings,
  factories,
  towers
  and machines.
  A wreck is scrap:
  it pays a third of what the thing cost to build.
  A hangar cost 480 and pays 160,
  one of the enemy's copies of your planes cost 360 and pays 120.
  New pads pay by the same rule.
  What a factory makes pays nothing:
  it wears plain grey and a number.
  Fuel,
  shots,
  bombs,
  repairs,
  better gear and planes cost gold,
  and nothing is free.
  Unloading pays nothing back.
- What a plane costs:
  600,
  more than any factory in the valley,
  and more than the enemy's copies,
  because yours has the better gear.
  The first part of the valley pays for one.
  Mending a plane that is nearly gone costs at most 84,
  whatever its kind,
  so bring it down in time.
- Factories:
  five kinds of building keep making tanks,
  planes,
  gunboats,
  mines and gun towers from the first second on,
  one every 6 to 18 seconds,
  stronger ones as time goes by,
  until you wreck them.
  On the map they are the orange squares.
  What can move comes for you from anywhere,
  but water stops tanks,
  land stops boats,
  and nothing fires before you can see it.
  Flyers deep in the valley set out later.
- Planes:
  eight kinds,
  each with a weapon and a way of fighting of its own,
  all as strong as each other and at the same price.
  There is one of each:
  a kind can be bought once in a game,
  and a plane that is lost is gone
  for good,
  with everything bought for its weapon.
  - Kestrel:
    twin guns,
    and their bullets bounce.
    You start in it.
  - Tempest:
    lightning that jumps from enemy to enemy.
  - Cinder:
    a flamethrower,
    short but lasting.
  - Anvil:
    a heavy bomber with no gun at all and 60 bombs.
    Slow when full,
    quick when empty.
    Its bombs steer a little to where you point.
    It can't hurt what flies,
    so give it company.
  - Longbow:
    one big shell at a time.
    It goes through everything in line and loses force each time.
    The kick takes speed off the plane.
    It hardly turns its gun,
    so point the plane.
  - Scythe:
    a long blade on a jointed arm that swings around the plane.
    It needs no shots,
    only targets
    that are close and about as high.
    It does not stop shots.
  - Broadside:
    rows of guns on both sides that point sideways and a little down,
    for what you fly along.
  - Falcon:
    a few heavy,
    costly missiles that follow their target for as long as you keep it in front.
- Aiming:
  the guns point where your mouse points,
  heights included,
  but every kind of plane can turn them only so far.
  The dashed line on the land shows what they reach,
  and past it they stop at the edge.
  The computer's planes and the enemy's have such limits too.
- Upgrades:
  every kind of plane has three upgrades of its own for its weapon,
  with three steps each,
  and you see and feel each step.
  Kestrel's bullets bounce off land,
  walls and armour and can hit again:
  buy more guns,
  more bounces or heavier bullets.
  Tempest's lightning jumps from enemy to enemy:
  buy more jumps,
  faster strikes or a longer reach.
  Cinder's flame:
  longer,
  hotter or stickier.
  Anvil:
  quicker racks,
  heavier bombs or bigger fins.
  Longbow:
  faster loading,
  a bigger or a harder shell.
  Scythe:
  a longer arm,
  a faster or a wider swing.
  Broadside:
  more guns,
  bursting shells or guns that turn farther.
  Falcon:
  more missiles at once,
  a bigger warhead or sharper fins.
  Bombs,
  hull,
  wings and tanks get better for all planes at once,
  and each hull step adds a quarter of the plane's own hull.
- Fire:
  Cinder is a flamethrower.
  It has no shots to load:
  it burns fuel from the tank that also feeds its engine,
  and stops while there is just enough left to get home.
  The flame is short and slows down in the air,
  but what it touches burns on.
  Trees and meadows burn down once and carry the fire along,
  buildings and machines near it catch it too,
  and flying low over a fire burns you.
- Enemy copies:
  late in the valley,
  and late from the hangar,
  black and red copies of your own planes come for you.
  They fight as yours do when they fly by themselves,
  with slightly weaker gear.
  They glow before they let go,
  and they turn away afterwards.
  There are none of Kestrel,
  and none of Anvil:
  a bomber would have to fly right above your plane,
  and hide it.
- Fuel:
  fast enough,
  a plane is carried by its wings,
  and that costs nothing.
  The cheapest way to fly is a speed of about 41,
  where 76 is the most.
  The slower you go below that,
  the more the engine has to carry.
  Hanging still takes nearly twice as much fuel,
  and flying backwards a little more than twice.
  A Kestrel's full tank lasts 1 minute 57 seconds at a cruise,
  1 minute 36 at top speed,
  62 seconds of hovering and 56 tail first.
  The same holds for every plane of yours,
  whoever flies it.
  So come in fast,
  stay in front of a building only until it falls,
  and wreck what you can on the way forward.
- Leaks:
  damage lets fuel out,
  a little at first and much more as the hull gets worse.
  A pale trail shows it,
  and only repairs on a pad stop it.
- Loading:
  on a pad you choose which planes fly and how much each one carries.
  Every plane keeps its own fuel,
  shots and bombs.
  The price of everything stands beside "Take off",
  and you pay when you leave.
- Two planes:
  at most two are in the air.
  The one you do not fly flies,
  dodges,
  shoots and bombs by itself,
  but only you can land it.
  A landed plane stays parked and safe.
- Marks of the fight:
  every plane,
  yours and theirs,
  shows how much of its hull is gone:
  holes and scratches first,
  then soot and torn skin,
  in the end glowing edges and sparks.
  Repairs clear them.
  So does everything else that has a hull.
  Tanks,
  golems,
  gunboats and mines get holes,
  soot and dead lamps,
  and burn when they are nearly gone.
  Crystals crack,
  and one splinter after the other goes dull.
  Buildings get holes,
  then cracks and broken corners while their lamps go out,
  then soot and smoke,
  in the end fire.
  They are looks only.
- Gold paint:
  on a pad,
  each plane that stands there can be painted gold,
  inside and out,
  for 60 gold.
  An enemy that can hit two of your planes mostly picks the golden one,
  so one of them flies in peace.
  Which one to paint is up to you:
  the one that can take it,
  or the one that slips away.
  The paint belongs to that plane and goes with it.
  With both golden,
  or none,
  nothing changes.
- Pairs:
  alone all planes are as strong as each other,
  but which two fly together makes a real difference.
  One
  that is quick with buildings wants another beside it that clears the sky.
- Spares:
  other planes that you bought wait on the ground.
  When you lose the plane you fly and no other is in the air,
  a spare takes off from the last pad you took.
  The valley stays as it is.
  Planes
  that are still in the shop don't keep you in the game.
- Momentum:
  speed builds up and wears off.
  Diving gains speed and climbing costs it.
  Without fuel you glide:
  a fast,
  high plane reaches the next pad,
  a slow,
  low one does not.
  Shots and bombs take the movement of the plane that lets them go.
- Weight:
  fuel,
  shots and bombs make a plane heavy,
  in the proportions of a real P-51D Mustang.
  A heavy plane gains speed later and answers later.
  The loading screen says how much.
- Day and night:
  a new game starts at eight in the morning,
  and a whole day takes six minutes.
  It only changes how things look.
  Nights are dark:
  only planes,
  enemies,
  their buildings,
  landing pads,
  shots,
  fire and a thin moon out of sight give light.
  Nose lamps,
  headlights and neon go on at dusk,
  one after the other,
  and off at dawn.
- Computer flies:
  with this setting,
  or the key C at any time,
  the computer does all that you do,
  with the same keys,
  the same rules and only what is on the screen.
  It also buys and loads.

## Keys

- Steer:
  A and D.
  Gamepad:
  left stick.
- Faster,
  slower:
  W and S.
  Hold S at a standstill and you fly tail first.
  Gamepad:
  right and left trigger.
- Climb,
  dive:
  Space and Shift.
  Gamepad:
  left stick up and down.
- Aim:
  point with the mouse.
  Gamepad:
  right stick.
- Guns:
  left mouse button.
  Gamepad:
  right bumper or A.
- Bombs:
  right mouse button.
  Gamepad:
  left bumper or B.
- Swap planes:
  Tab.
  Gamepad:
  Y.
- Computer flies,
  on and off:
  C.
  Gamepad:
  Select.
- Pause:
  Esc.
  Gamepad:
  Start.
- Full screen:
  F11.

On a phone,
held sideways:

- Steer,
  climb,
  dive:
  the stick under your left thumb.
- Speed:
  the lever under your right thumb.
  The plane keeps the speed you leave it at.
  The line on it is a standstill,
  and below that you fly tail first.
- Guns:
  touch what you want to hit.
  They fire at it for exactly as long as your finger is down,
  and the quickest tap is one shot.
  A finger that rests on an enemy follows it.
  There is no fire button,
  and nothing fires by itself.
- Bombs:
  the red button.
- Swap plane,
  Computer,
  Pause:
  the buttons at the top.
  The phone's back gesture pauses too.
- On pages:
  tap a row,
  drag a bar sideways,
  and drag up or down to see the rest of a long list.

## Options

    pants --no-pantsd run //package/game/gold-inside-out:run -- --help

- `--fullscreen`,
  `--size 1600x900`:
  the window.
- `--scale 0.75`:
  draw the land at a share of the window's size,
  0.2 to 2.
  Above 1 everything is drawn bigger.
- `--no-reflections`,
  `--no-glow`,
  `--no-steady`,
  `--small-pictures`,
  `--no-closeups`,
  `--no-vsync`,
  `--no-realtime`:
  for slow cards and for measuring.
- `--compare`:
  four ways of drawing in turn,
  compared when the game closes.
- `--computer`:
  the computer flies your plane too.
- `--touch`:
  the controls of the Android app,
  with the mouse as a finger.
  `--phone`:
  as on a phone with little memory,
  with small pictures.
- `--gpu name`:
  draw with the card that has this in its name.
  `--memory` prints how much of its memory the game takes.
- `--record my.tape`:
  write down the keys of a game.
  The same keys always give the same game.
- `--replay my.tape`,
  `--from 90`:
  watch it again,
  here from second 90.

Settings are kept in `~/.config/gold-inside-out/settings.txt`.
The game was called Skylock before,
and settings from then still count until you change one.

## How the computer plays

It sees what is on the screen and follows every shot,
beam,
missile and mine there for the next second and a half.
Then it tries out some fifty ways to hold the stick,
with a second move after each,
and takes the one that costs least.
It wrecks the near parts of the valley before it goes where the enemy's copies wait.

It saves up for a second plane first,
goes back for a pad as soon as there is gold for one,
and picks what goes best with the plane it flies:
a Cinder for the Kestrel.
Then it buys plates and better weapons.
Gold paint it leaves to you:
in more than a thousand games it won no more with it than without.
A plane that has nothing left to fire is parked for good,
and the other one finishes.

It pays for hanging still and for flying backwards as you do.
So it counts how long the tank will last,
puts the next buildings in an order that leaves a pad for the way,
and turns for one while there is still enough to land.
A Scythe has to stay close to what it cuts,
so it buys bigger tanks sooner than the others.

A new game flown by the computer alone starts with one Kestrel.
It won 129 of 144 such games,
in a bit over three minutes,
with one plane lost on the way.
When it has to buy planes in an order drawn by lot,
it won 114 of 144.
The tests play eight new games and want at least six of them won.

Alone,
without a single other plane,
seven of the eight kinds wreck 14 to 18 buildings on average.
Of 48 games each,
six of them won 32 to 44 and the Falcon 21.
The Anvil wrecks 13 and wins one in five:
it can't hit what flies,
so nobody clears the sky for it.
In a pair with a Cinder it is as good as any,
and with every upgrade all eight are level:
they win at least 22 of 24 games each.
The `test.balance` target compares the planes after a change to their numbers.

Pairs differ much more,
and that is meant to be so.
Over twelve games each,
four pairs won every one:
Broadside with Tempest,
with Cinder or with Falcon,
and Tempest with Scythe.
The worst was Falcon with Anvil,
3 of 12.

## Build and test locally

The game is a private Rust package.
Run its [Pants tasks](BUILD) from the repository root.
[Games run locally](../../monorepo-task/core-exec/README.md#games-run-locally),
including when another package changes on the same branch.

Use Rust 1.97.1 or newer.
On Linux the build needs the development files for Wayland,
xkbcommon (keyboard layouts) and udev.
On Arch install `wayland`,
`libxkbcommon`,
`systemd-libs` and `pkgconf`.
The desktop renderer needs Vulkan.

- `pants --no-pantsd export-codegen //package/game/gold-inside-out:build` builds the playable desktop binary
  at `package/game/gold-inside-out/target/debug/gold-inside-out`.
- `pants --no-pantsd export-codegen //package/game/gold-inside-out:lint` checks every desktop and generator target.
- `pants --no-pantsd export-codegen //package/game/gold-inside-out:lint.clippy` runs the clippy rules of `Cargo.toml` on both.
- `pants --no-pantsd export-codegen //package/game/gold-inside-out:lint.clippy.phone` runs them on the Android library,
  for which it needs the Android NDK.
- `pants --no-pantsd export-codegen //package/game/gold-inside-out:test` runs the generator and game tests with nextest.
- `pants --no-pantsd export-codegen //package/game/gold-inside-out:test.speed` measures image loading and close-ups.
- `pants --no-pantsd run //package/game/gold-inside-out:test.graphics` compares frames in different window shapes.
  Use a desktop that lets the game choose the window size.
- `pants --no-pantsd run //package/game/gold-inside-out:test.balance` simulates flights with each plane and its upgrades.

The game,
the [generator](bake/Cargo.toml) and the [Android library](phone/Cargo.toml) have separate Cargo workspaces.
After changing the manifests,
run `pants --no-pantsd run //package/game/gold-inside-out:lock` and review all affected locks.

What did not look right when the code was explained,
and was left as it is:
[the list](doc/what-looked-wrong-while-the-code-was-explained.md).

### Android

Run `pants --no-pantsd export-codegen //package/game/gold-inside-out:build.android` on Linux.
It writes `package/game/gold-inside-out/target/gold-inside-out.apk` for ARM64 phones.
Install the Rust target `aarch64-linux-android`,
a JDK and `zip`.
Point `ANDROID_HOME` at an SDK containing the NDK (r28 or newer),
build tools and a platform with `android.jar` for API 36 or newer.
The task picks the newest installed versions.
To select specific directories,
set `ANDROID_NDK`,
`ANDROID_TOOLS` or `ANDROID_PLATFORM`.

The task creates a local debug key at `target/android-debug.keystore` and verifies the signed APK.
Keep the key to install updates over your own test builds.
A build signed with a different key requires uninstalling the existing app first,
which removes its local data.
The debug key and APK stay out of Git.

### The art

Git holds no picture,
letter or icon of the game,
because programs in this package draw them all from formulas:
the WebP sheets,
their layout in `src/render/pictures.rs`,
the font and the phone icons.
`pants --no-pantsd export-codegen //package/game/gold-inside-out:generate.art` draws them.
Every task that builds or runs the game starts it first.
It draws only when the models,
the lettering or a tool changed,
or when a file is gone.
To draw everything again,
delete `assets/`.
The task uses `uv` for Pillow,
FontTools and Shapely.

Cargo alone does not draw.
Without the art it stops and names the task above.

Two computers can draw pictures that differ by one step in a color channel.
`flight.png` is a screenshot for the README files and no part of the game.

## Source guide

- `src/tuning.rs`:
  every number of the game in one place,
  planes and enemies included.
- `src/game`:
  the rules.
  They run 60 times a second,
  without chance,
  and know nothing about the picture.
  `arms.rs` holds what each weapon does and how its plane fights by itself,
  `bot.rs` the computer as a player.
- `src/render`:
  the shaders and what feeds them.
  `src/show.rs` puts the moving things in the picture.
- `src/world`:
  the valley,
  its buildings and the scars of the fight.
- `src/ui`:
  the display in flight and the menus.
- `src/touch.rs`:
  what fingers do.
  `phone`:
  the Android app around the same game.
- `src/bin/autoplay.rs`:
  plays the stage without a window and prints how it went.
  `trials.rs` plays hundreds of such games on all cores and compares squadrons,
  and `tune.rs` looks for the best way to fly a kind of plane.
- `bake`:
  the shapes of planes and enemies as formulas,
  and the program that draws all pictures of them.
  The game draws larger ones with it too:
  `src/render/closeups.rs`.
  `tools/pack.py` packs the others for the program.
