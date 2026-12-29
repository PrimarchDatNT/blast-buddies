# Mounts: one system for everything a hero rides

## Why

The jetpack is a fuel counter on the hero (`Player::wings`), read in about 45
places across the rules, the bots, the drawing, the HUD and the sounds. The next
rideable things (a plane now, others later) should each be a few lines that say
what kind of ride it is, not another 45 edits. The user asked for the shared
system first, with the plane as its second kind so it is proven general and
there is something to play.

## Goals

- One `Mount` on the hero, of a `MountKind`, whose numbers come from one table.
- The jetpack becomes the first kind with its rules unchanged, tick for tick:
  the recorded rounds (golden replays) replay with the same fingerprints.
- The plane is the second kind, steered freely like the jetpack.
- Bots pick planes up and fly them like jetpacks.
- One HUD slot for whatever is ridden: icon, fuel, hits left.

## Non-goals

- A plane that only flies forward and turns (rejected by the user: option b).
- Ground mounts, mounts with their own attacks, two riders on one mount.
- New plane art: the 15 planes of `web/assets/planes.webp` are reused.

## Approaches

- **(a) Free steering, like the jetpack (chosen by the user).** Same movement,
  same bot search; the plane differs only in numbers and looks.
- (b) Always flying forward, turning only. Feels like a plane, but bots would
  need a new way to steer and the work is several times larger.

In code: one `Option<Mount>` on the player replacing `wings` (chosen), rather
than a second counter per kind, which would repeat every rule per kind.

## Rules (sim)

- `Player::mount: Option<Mount>`; `Mount { kind: MountKind, fuel: u16, hits: u8 }`.
  `MountKind::{Jetpack, Plane}`; `kind.spec()` gives `MountSpec { fuel, hits, speed }`:

  | Kind | fuel (ticks) | hits it takes | extra speed levels |
  |---|---|---|---|
  | Jetpack | 600 (10 s) | 1 | 0 |
  | Plane | 900 (15 s) | 2 | 3 |

- Every mount flies: only the board's edge stops it (`solid_for`), it does not
  kick, stairs and holes do not move it between layers, it places bombs only
  over plain floor of its layer (the rule bombs already follow).
- Its pace is `speed_units(speed + spec.speed)`; it may go past `MAX_SPEED`
  (the plane at top speed: 119 units a tick, under `CORNER_MIN` 170). A
  skull's slowness still wins.
- Picking up a mount item: the same kind fills fuel and hits again; another kind
  replaces the ride with a fresh one of the new kind.
- A hit (fire, monster, ice spike) on a hero riding costs one of the mount's
  hits before any shield and gives `INVULN_TICKS`; at 0 hits left the fuel goes
  to 1 and it comes down on the next tick (`land`), as the jetpack does now.
- Fuel runs down each tick; at 0 the mount is gone and the hero lands (`land`,
  unchanged).
- Mounts are not among the things a hero who is out for good scatters.
- Drop odds: Plane 2 in both modes. Battle: BombUp 21→20, RangeUp 18→17.
  Boss: BombUp 23→22, RangeUp 18→17. Jetpack stays 3.
- `PROTOCOL` goes to 20.

## Bots

The bot search reads the fuel from the mount and its speed from `pace()`, so a
plane needs no new bot rules. Planes are picked up like any item.

## Client

- Plane item: an icon in `items.webp` (drawn by
  `art-direction/cutout/item_icons.py`), a colour and a vector glyph.
- A hero on a plane sits on one of the 15 raid planes (`hero % 15`), drawn
  under the hero, turned to where it faces, about 1.4 cells long, propellers
  and jets moving. After its first hit it trails smoke. Like the jetpack, it
  sputters (blinks) in its last 3 s.
- How high each kind is drawn: jetpack 24 px (as now), plane 30 px. Its shadow
  shrinks as the jetpack's does.
- HUD: one slot for the ride: its kind's icon, a fuel bar over its kind's full
  fuel, a dot per hit left when the kind takes more than one.
- Sounds: picking up a plane is a rare pick-up (Power); a hit on a ride is the
  shield's sound; running dry is the landing sound.

## Left to the builder

The plane's exact draw size and smoke look; how the fingerprint of the golden
replays shows the kind and hits once the plane exists (the jetpack-only step
must keep the old fingerprints).
