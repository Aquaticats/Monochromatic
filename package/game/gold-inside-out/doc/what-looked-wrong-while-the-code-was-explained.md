# What looked wrong while the code was explained

Written by Claude on 2027-01-02.
While every part of the game got its comments and short files,
the writers named what did not look right to them.
Nothing of it was changed,
because the game had to come out exactly as before.
Each entry was read in the code,
and none was tried in a running game.
An entry leaves this page when it is repaired or found to be meant that way.

- `clear_air` in `src/game/foes/mustering_the_valley_and_touching_machines.rs` removes every shot in the air,
  your own included.
  Its comment says "what is flying at you".
- `src/render/closeups/choosing_pictures.rs` starts a thread that draws a larger picture,
  and drops the answer.
  If the thread does not start,
  that picture counts as being drawn for good and never comes.
- `src/ui/hud/valley_map.rs` shows at most `FOE_MARKS` enemies.
  Further ones are missing on the map.
- `src/ui/hud/news_line.rs` shows two urgent warnings of the same moment in reverse order.
- `pass_x` of a ridge in `src/world/level.rs` is set and never read.
  The land puts each pass where the river is.
- The marker `ValleyMap` of the instruments is attached to the map and never asked for.
