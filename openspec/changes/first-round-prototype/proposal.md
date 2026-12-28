# Proposal

## Why

The game depends on hunting, ambushing and eating being fun on a phone, and nobody has tested that yet. One playable round against bots tests it cheaply. It also shows whether Bevy runs well enough on a real phone before more is built on it.

## What Changes

- Add one complete 3-minute round that a player can start, play and finish on a phone against five bots.
- Add a free-for-all where every creature starts at the same size.
- Add touch controls: the left thumb swims, and the right thumb uses one bite and one special ability.
- Add two playable creatures:
  - **Octopus:** blends in to ambush others, and squeezes through a gap that is too small for the other creatures.
  - **Shark:** charges in a straight line, but cannot use that gap and must swim around the obstacle.
- Add eating. All creatures are the same size in this slice, so a target must be weakened before it can be eaten. That takes three bites, or two when the first is an ambush.
- Add quick respawns, so an eaten creature returns to the same round.
- Add a ranking at the end of the round, from Apex Predator (most eaten) to Chum (least eaten), with a clear action to play again.
- Add one grey-box fishtank with a pirate ship wreck as its main obstacle, seen from a fixed isometric camera.

### Out of scope

- Rounds 2 and 3, upgrade points and upgrades
- Growth, size differences and swallowing smaller creatures outright
- Online play, the game server, matchmaking and accounts
- Rewards, currency, purchases and ads
- Creatures other than the octopus and shark
- Final art, animation, sound and music
- Store release

## Capabilities

### New Capabilities

- `eating`: How a bite chooses its target, how a target becomes weakened and is eaten, and how an eaten creature respawns.
- `round-ranking`: How a round starts and ends, how eating is scored, and how players are ranked from Apex Predator to Chum.
- `creature-traits`: What each creature can do, starting with the octopus and shark.
- `arena-passage`: Which obstacles block movement and which creatures fit through each gap.
- `bot-opponents`: How computer-controlled creatures take part in a round under the same rules as the player.

### Modified Capabilities

None.

## Impact

- This is the first game code in the repository. It adds a rules library, a phone client and their tests.
- The rules stay separate from the client, so the client engine can be replaced without rewriting them.
- Testing uses a Samsung Galaxy S25. Bevy also needs a later check on a mid-range Android phone and an iPhone. Building for an iPhone needs a Mac.
- Known risk: open Bevy reports describe unstable frame rates on Android ([#26282](https://github.com/bevyengine/bevy/issues/26282)) and failed rendering on an iPhone ([#26511](https://github.com/bevyengine/bevy/issues/26511)).

## Later direction

These decisions are recorded for context. This change does not build them.

- A match has three rounds. After a round, Apex gets the most upgrade points and Chum the least.
- Upgrades make a creature bigger.
- Smaller creatures can be eaten outright. Creatures of the same size or bigger must be weakened first.
- If playtests show players dislike being eaten outright, reconsider requiring every target to be weakened first.

## Design decisions

The numbers are starting values to tune after playtests.

### Round and controls

- A round has six creatures and lasts 3 minutes. The line-up is three octopuses and three sharks, including the player.
- Creatures move on a flat plane, shown with 3D visuals.
- Tapping bite attacks a Weakened target in reach first, then the nearest. Dragging aims the bite instead.
- A marker shows which creature the next tap will bite. It never appears on a hidden or protected creature.
- A bite that lands at 3:00 or later does not count.
- Bots follow the same rules as the player. They cannot notice a hidden octopus beyond shimmer range.

### Eating

- A creature goes from Healthy to Hurt to Weakened to Eaten. Each normal bite moves it one step.
- An ambush is a bite made while hidden. It moves a Healthy or Hurt target to Weakened. On a Weakened target it counts as a normal bite.
- Only a bite can eat a creature, and only one that is already Weakened. A charge can hurt or weaken a creature, but never eat it.
- A creature waits 1 second between its bites.
- A creature recovers one step after 5 seconds without being hit.
- Whoever lands the final bite gets the point.
- If two creatures finish each other at the same moment, both are eaten and both score.
- If two creatures bite the same Weakened target at the same moment, the closer one gets the point.
- There is no smaller prey in this slice.

### Respawning and ranking

- An eaten creature returns after 3 seconds, at the spawn point farthest from other creatures.
- It returns Healthy, with its special ability ready and its score kept.
- It is protected for 2 seconds. Bites and charges do nothing to it. Protection ends early if it attacks.
- Ties go to the creature eaten fewer times, then to the one that reached the score first. If still tied, they share the rank.

### Octopus

- It can hide only while still and beside cover, with no time limit.
- Swimming, biting or being hit reveals it. It then waits 3 seconds before it can hide again.
- A hidden octopus shows a faint shimmer within 3 body lengths. A bite reaches 1 body length.
- Auto-aim ignores a hidden octopus. An aimed bite or a charge can still hit it.

### Small gap

- The gap runs through the wreck, with an opening at each end. Only the octopus fits.
- An octopus inside is safe from bites and charges, but cannot bite. It can recover there.
- The wreck hides it from everyone else. Its own player sees a faint outline.
- Bots know which end it entered, but not where it is inside or which end it will leave from.

### Shark

- Its special ability is a fast charge in a straight line, usable every 8 seconds. A charge that connects counts as one hit.
- Charging into the wreck stuns the shark for 1 second.

### Phone test for Bevy

The test device is a Samsung Galaxy S25. It is a flagship, so the bar is set to leave room for slower phones.

- With the game capped at 60 frames per second, three rounds in a row average 60, with 99% of frames under 20 ms.
- CPU and GPU work each average 8 ms or less per frame, counted at the chip's full speed. Phones slow their chips to save power, which makes the same work look longer.
- 10 out of 10 launches draw the scene correctly.
- 10 out of 10 returns from the background continue working.
- Missing any of these means trying Godot for the client.
- Passing is enough to finish this slice. Bevy is not the final choice until it also passes on a mid-range Android phone and an iPhone.
- A run at 120 frames per second is recorded for information only.

## Playtest questions

Only people can judge these:

- Is hunting and eating another creature satisfying?
- Does an octopus ambush feel clever to the attacker and fair to the target?
- Do the octopus and shark feel different, and does either seem like the obvious pick?
- Does the wreck change where players choose to go?
- Can players tell when a target is ready to eat?
- Can players see the shimmer on small or dim screens?
- Do stolen kills feel fun or unfair?
- Is the shark's charge too strong in open water?
- Does losing prey to the small gap feel fair?
- After being eaten, do players want to keep playing?
- Do players choose to start another round?
