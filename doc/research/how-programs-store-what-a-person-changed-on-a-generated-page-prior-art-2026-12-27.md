# How programs store what a person changed on a page they generate

Read on 2026-12-27 for the settings file of `package/system-monitor/app`,
after the owner had called its organization "very roundabout and backwards"
and asked for prior art before any new design.
Every link points at the source as it was that day.
**Written by Claude.**

## The question

The system monitor makes its page by itself,
with a graph for everything the computer reports.
A person then moves,
resizes,
hides and merges some of them.
What should the file say?

Today it says everything:
the owner's file of 2026-12-26 had 583 lines for 107 graphs,
and one of them differed from the first start.

## Programs that write the whole page

The person builds the page,
so there is nothing else to say it relative to.

- [Grafana][grafana-pos]:
  each panel has `x`,
  `y`,
  `w` and `h` in a grid of 24 columns.
- [bottom][bottom-rows]:
  rows,
  columns and widgets as nested TOML lists,
  `[[row.child.child]]` for the third level.
- KDE's System Monitor,
  for the content of one page:
  `overview.page` has 168 lines without its translations,
  and calls a graph `Face-101427258480848`.
- [htop][htop-rewrites]:
  the file says of itself that htop rewrites it.

## Programs that generate the page and store the changes

- [Home Assistant's dashboard of areas][ha-order]:
  `hidden` and `order` are lists of names,
  and [`areas_options`][ha-options] has options by name.
  An area that `order` does not name [comes after those it names][ha-compare].
  Whoever edits single cards has to "take control" of the page first,
  and then it ["no longer updates on its own, and you can't undo this step"][ha-control].
- [KDE's System Monitor, for its list of pages][kde-order]:
  `pageOrder` and `hiddenPages`,
  both lists of names.
- Windows Terminal:
  its menu is a list in which one entry,
  [`remainingProfiles`][wt-remaining],
  stands for every profile the list does not name.
  A profile it found by itself is hidden with [`"hidden": true`][wt-hidden] at the profile.
- [Glances][glances-menu]:
  a list of names for the left side,
  and a section with options for each part.
- [btop][btop-boxes]:
  `shown_boxes` is a list of names.
- [Waybar][waybar-list]:
  lists of names for the order,
  and the options of each part under its name.
  [A second one of a kind][waybar-second] is `battery#bat2`.

## Settings files that hold only differences

- Visual Studio Code calls a setting [modified][vsc-modified] when it differs from the default,
  and a `-` in front of a name [takes a default away][vsc-remove].
- [Zed][zed-defaults] shows all defaults in a file one can only read,
  to look names up in.
- webpack writes [`"..."`][webpack-dots] in a list for "what would be there anyway".

## What follows for the system monitor

- Its page belongs to the second group and its file to the first.
  That is why one change writes everything,
  and why a better first arrangement never reaches a page somebody has touched.
  Home Assistant has the same state,
  asks before it begins,
  and calls it final.
- All of the second group that store an order do it with one list of names.
  None says at the moved thing what it stands before or after.
- The list does not have to be complete.
  The rest follows by itself in Home Assistant,
  and stands where a placeholder is in Windows Terminal and webpack.
- Hiding is a list of names in Home Assistant and KDE's System Monitor,
  and a mark at the thing in Windows Terminal and Glances.
- Options stand under the name of the thing.
- Someone who changes such a file needs a place to look names up.

## What was not found

- None of these merges two generated graphs into one.
  The form for that has to be our own.
- A list cannot say "only this one moved,
  into the middle":
  it has to name what stands before it.
  Home Assistant and KDE's System Monitor accept that.
- Closed programs were not looked at,
  because their files are not documented.

[grafana-pos]: https://github.com/grafana/grafana/blob/135da22061b1e665b8e7871186b179b2923ca87d/docs/sources/visualizations/dashboards/build-dashboards/view-dashboard-json-model/index.md?plain=1#L235
[bottom-rows]: https://github.com/ClementTsang/bottom/blob/3b04192ea45ed053595990a7e614f3709dadc7a3/docs/content/configuration/config-file/layout.md?plain=1#L12
[htop-rewrites]: https://github.com/htop-dev/htop/blob/069c4dda0a630a5cf06be363700c63bba85ee7ab/Settings.c#L831
[ha-order]: https://github.com/home-assistant/frontend/blob/d4e8337112790d9a79797f86b468ac7c2033beb4/src/panels/lovelace/strategies/areas/areas-dashboard-strategy.ts#L25
[ha-options]: https://github.com/home-assistant/frontend/blob/d4e8337112790d9a79797f86b468ac7c2033beb4/src/panels/lovelace/strategies/areas/areas-dashboard-strategy.ts#L32
[ha-compare]: https://github.com/home-assistant/frontend/blob/d4e8337112790d9a79797f86b468ac7c2033beb4/src/common/string/compare.ts#L64
[ha-control]: https://github.com/home-assistant/home-assistant.io/blob/58d4a1f1720571af6744ff5ca3431c65de2398c1/source/dashboards/dashboards.markdown?plain=1#L345
[kde-order]: https://github.com/KDE/plasma-systemmonitor/blob/721707bccf1ae6943e1d3123e3b820589dc8a7b1/src/page/systemmonitor.kcfg#L18
[wt-remaining]: https://github.com/microsoft/terminal/blob/105bb39c99541ebe0e3a52ba4e8815b6d2bac2b9/doc/cascadia/profiles.schema.json#L773
[wt-hidden]: https://github.com/MicrosoftDocs/terminal/blob/886e4d1083adcf5d0ea6bd80a33d499a87b01da0/TerminalDocs/dynamic-profiles.md?plain=1#L21
[glances-menu]: https://github.com/nicolargo/glances/blob/61ab3c08de42857c18c29a4cb6ce1bb65d64b63f/conf/glances.conf#L57
[btop-boxes]: https://github.com/aristocratos/btop/blob/d6bc536030fb0485a0cc944f47a18ee61c258aa3/README.md?plain=1#L1383
[waybar-list]: https://github.com/Alexays/Waybar/blob/5be86bc23f09cb9ae8d73cff5c56aa50c669e1cc/resources/config.jsonc#L9
[waybar-second]: https://github.com/Alexays/Waybar/blob/5be86bc23f09cb9ae8d73cff5c56aa50c669e1cc/resources/config.jsonc#L175
[vsc-modified]: https://github.com/microsoft/vscode-docs/blob/98fd20ed40dfda56a143a4f10fa7f244e70ad07a/docs/configure/settings.md?plain=1#L88
[vsc-remove]: https://github.com/microsoft/vscode-docs/blob/98fd20ed40dfda56a143a4f10fa7f244e70ad07a/docs/configure/keybindings.md?plain=1#L312
[zed-defaults]: https://github.com/zed-industries/zed/blob/653d9b9fb1201edc55902db5996e190e260f720c/docs/src/configuring-zed.md?plain=1#L41
[webpack-dots]: https://github.com/webpack/webpack.js.org/blob/406a169f92d7c6b11cbf929289ef2c9bd1b26ba9/src/content/configuration/optimization.mdx?plain=1#L819
