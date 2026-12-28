# Design

## Context

See `proposal.md` for the motivation and `specs/` for the behavior. This is the first code in the repository, so there is nothing to migrate or stay compatible with.

What shapes the approach:

- The engine is undecided, and Bevy has open mobile bugs (see the proposal's Impact section). The rules must survive a change of engine.
- The specs use exact limits, such as 1.0 and 1.1 body lengths, and need rounds that replay exactly.
- Bots and players must not learn where an unseen octopus is.
- This slice is offline. A server comes later and should be able to reuse the rules.

## Goals / Non-Goals

**Goals:**

- Test Bevy on the Galaxy S25 before building the full client on it.
- Keep every game rule testable without an engine, screen or phone.
- Make every tuning number easy to find and change after a playtest.

**Non-Goals:**

- Networking code, or an interface designed around a future server.
- A general engine layer that supports Bevy and Godot at the same time.
- Tools for editing tanks or creatures.

## Decisions

### Decision: Rules are a plain Rust library

- **Problem:** the rules must outlive the engine choice and be tested without it.
- **Options compared:**
  - *Rules written as Bevy systems (simplest with Bevy):* less code to connect the parts, but changing engine means rewriting the rules.
  - *Plain Rust library:* one function takes the current round, everyone's actions and the random state, and returns the next round and a list of events, such as "eaten" or "revealed".
- **Chosen:** plain library. The engine may change during this slice.
- **Makes worse:** the client must copy positions and events from the rules into the engine every frame.
- **Would change this decision:** nothing in this slice.

```
  player touch --> action --+
                            v
  bot --> action ------> rules: next step --> round state --> events
   ^                                              |             |
   |                                              v             v
   +------------------ what a creature knows <----+          client
                              |                             (draws)
                              +---------------------------------^
```

### Decision: Bevy first, with a gate

- **Problem:** choose a client engine that runs well on phones.
- **Options compared:**

| Option | Better | Worse |
|---|---|---|
| Bevy 0.20 | One language, and the rules are called directly | Open Android and iOS bugs, few visual tools |
| Godot 4.8 with Rust rules | Mature phone export and a full editor | The Rust binding calls its phone support experimental; two languages |
| Godot 4.8 with GDScript only (simplest) | Fewest moving parts for this offline slice | Rules would be rewritten for a Rust server, or kept in two languages |

- **Chosen:** Bevy. It is the owner's preference and shares the rules directly.
- **Decided by the owner on 28 December 2026** after the first phone test on the S25 (`phone-test.md`): smooth at 60 and 120 frames per second, all launches and returns worked, and no patched code was needed. CPU and GPU work missed the original 8 ms limits as measured, so the owner changed them to count work at the chip's full speed: 6.0 ms and 2.0 ms.
- **Still provisional:** an empty Bevy app already takes 3.6 of those 6.0 ms, so a slower phone could be tight. Test a mid-range Android phone as early as possible, ideally after task 9.1.
- **If Bevy fails:** run the same small test with Godot and the Rust rules. If the Rust binding also fails on the phone, stop and ask the owner before moving the rules to GDScript.
- **Makes worse:** a failed test costs the time spent on it. The rules are not lost.
- **Would change this decision:** failing on the S25 now, or later on a mid-range Android phone or an iPhone.

### Decision: Fixed steps of 1/60 second

- **Problem:** the same actions must give the same round, whatever the frame rate.
- **Options compared:**
  - *Advance by the time since the last frame (simplest):* results depend on the frame rate, so replays fail.
  - *Fixed steps:* the rules always advance by the same amount, and the client draws positions between the last two steps.
- **Chosen:** fixed steps, 60 per second. Every time in the specs is then a whole number of steps: 0.1 seconds is 6 and a round is 10,800. The rules library turns frame times into steps itself, so this works the same in either engine. After a stall, at most 12 steps run, so the round continues instead of rushing ahead.
- **Makes worse:** drawing between steps shows the game up to one step (about 17 ms) late.
- **Would change this decision:** controls that feel late in playtests.

### Decision: Whole numbers for positions

- **Problem:** the specs need exact distance limits, and replays must match across devices.
- **Options compared:**
  - *Decimal numbers (simplest):* natural in both engines, but rounding can blur an exact 1.0 limit, and results can differ between devices.
  - *Whole numbers:* 1 body length is 1,000 units.
- **Chosen:** whole numbers. Distances are compared as squares, so no rounding is involved. The client turns the thumb position into a whole-number direction before it becomes an action.
- **Makes worse:** movement code is less familiar, and positions must be converted for drawing.
- **Would change this decision:** needing real physics, such as currents or pushing.

### Decision: Everything in a step is judged from its start

- **Problem:** the specs define what happens when creatures act at the same moment.
- **Options compared:**
  - *Handle creatures one after another (simplest):* whoever is handled first wins, so two creatures could never eat each other.
  - *Judge every action from the state at the start of the step, then apply all results.*
- **Chosen:** judge from the start of the step. "The same moment" in the specs means the same step.
- **Order within a step:**
  1. End the round if step 10,800 has been reached.
  2. Update recovery, waits, stuns and protection, and return eaten creatures.
  3. Move creatures and charges.
  4. Find every bite and charge that connects, using each creature's condition and hidden state from the start of the step.
  5. Apply conditions, scores, reveals and protection ending.
- **Makes worse:** the code must keep the old and new state side by side for each step. With six creatures, that is small.
- **Would change this decision:** nothing in this slice.

### Decision: One function decides what a creature knows

- **Problem:** hidden octopuses must not leak through bots, the marker or the screen.
- **Options compared:**
  - *Give everything the full round and hide things where needed (simplest):* every new feature is another chance to leak a hidden octopus.
  - *One function returns what a given creature is allowed to know.* Bots, the marker and the screen use only that.
- **Chosen:** one function. A future server can use the same function to choose what to send each player.
- **How far a creature sees:** 8 body lengths to each side and 5 up and down the screen, which is about what the camera shows. Bots and players therefore see equally far.
- **It includes:** the creature's own full state, visible creatures, shimmers within 3 body lengths, the tapped bite's target, and which small gap opening it saw an octopus enter.
- **Makes worse:** the screen cannot take shortcuts, even for debugging. A debug view must be a separate, development-only option.
- **Would change this decision:** nothing. It protects a core rule.

### Decision: Bots follow a short, ordered list

- **Problem:** five bots must give a fair test of hunting and ambushing.
- **Options compared:**
  - *Move at random and bite when possible (simplest):* easy, but says nothing about whether hunting is fun.
  - *A short list, where the first rule that fits is used.*
  - *A behavior tree or planner:* more flexible, but more than two creatures need.
- **Chosen:** the ordered list. Each bot receives only what its creature knows, its own memory and random input, and returns the same kind of action as a player.

| Order | Octopus bot | Shark bot |
|---|---|---|
| 1 | Bite a creature in reach, after a random 0.2 to 0.8 second reaction time | Same |
| 2 | If Weakened, go to the small gap or the nearest cover | If Weakened, swim away from the nearest creature |
| 3 | Go after a Weakened creature within 4 body lengths | Go after a Weakened creature within 4 body lengths, then the nearest within 5, charging when lined up |
| 4 | Hide beside cover and wait, up to a random limit | Guard a guessed end of the small gap for up to 10 seconds |
| 5 | Move to other cover | Swim between spawn points |

- **Makes worse:** bots become predictable after several rounds.
- **Would change this decision:** playtesters beating bots by habit instead of by hunting.

### Decision: Simple shapes and no blocking between creatures

- **Problem:** movement and distance need exact rules that the specs leave open.
- **Options compared:**
  - *The engine's physics:* less code, but it ties the rules to the engine and does not replay exactly across engines.
  - *Simple shapes in the rules:* each creature is a circle 1 body length wide, and obstacles are circles and rectangles.
- **Chosen:** simple shapes.
  - Distance between creatures is the space between their edges, so touching creatures are 0 apart.
  - Creatures can overlap and do not block each other. Otherwise a shark could trap an octopus by parking in an opening.
  - The small gap is a lane through the wreck that only an octopus may enter. Its body counts as narrower while in the lane.
- **Makes worse:** creatures can visibly overlap in a crowded fight. The client may draw them slightly apart.
- **Would change this decision:** playtesters finding overlapping creatures hard to read.

### Decision: Three screens, one main action each

- **Problem:** a player should always know what to do next.
- **Options compared:**
  - *Restart immediately with the same creature (simplest):* fast, but hides the choice this slice needs to test.
  - *Creature choice, round, results.*
- **Chosen:** three screens, in landscape.

| Screen | Player's goal | Main action | Leads to |
|---|---|---|---|
| Creature choice | Pick a creature | Start | Round |
| Round | Eat the most | Bite | Results, when time runs out |
| Results | See the ranking | Play Again | Creature choice, with the last creature already picked |

- The camera keeps a fixed angle and follows the player's creature, showing about 16 body lengths across. A creature is then about 9 mm wide on the S25. Showing the whole tank would make it about 5 mm.
- **Left out:** settings, menus, a tutorial and a minimap. Condition marks, the target marker and button labels must explain the round on their own.
- **Makes worse:** players cannot see the whole tank, so they can be surprised from off screen.
- **Would change this decision:** new players not understanding how to eat something.

### Decision: One place for tuning numbers

- **Problem:** playtests will change many numbers.
- **Options compared:**
  - *Numbers written where they are used (simplest):* hard to find, and easy to change in one place but not another.
  - *One list of named values in the rules library.*
  - *A file loaded while the game runs:* faster to adjust, but adds loading and error handling.
- **Chosen:** one list in code. The specs' numbers and the starting values below live there together.
- **Makes worse:** every change needs a new build.
- **Would change this decision:** rebuilding for the phone slowing playtests down.

| Value | Start | Note |
|---|---|---|
| Octopus swim speed | 3.0 body lengths per second | 50 units per step |
| Shark swim speed | 3.3 body lengths per second | 55 units per step |
| Charge speed | 12 body lengths per second | 200 units per step |
| Charge distance | 5 body lengths | Lasts about 0.4 seconds |
| Tank | 30 by 20 body lengths | An octopus crosses the long side in 10 seconds |
| Wreck | 10 by 4 body lengths, in the center | The small gap runs along its length |
| Rocks and plants | 4 rocks and 6 plants | Placed away from spawn points |
| Spawn points | 6 | Four near the corners, two midway along the long sides |

With these values, an octopus swims through the small gap in about 3.3 seconds, and a shark needs about 4.5 seconds to go around. A shark that guesses wrong arrives about 1.2 seconds late.

### Decision: Repository layout and tests

- **Problem:** keep the rules separate, and let `check-scenarios.sh` find a test for every scenario.
- **Options compared:**
  - *One package (simplest):* nothing stops the rules from using the engine by accident.
  - *Separate packages in one repository.*
- **Chosen:** separate packages.

```
  rules/    game rules, bots, and what a creature knows; no engine
  client/   Bevy app: input, drawing, screens, sound off
  tests/    one file per spec
```

- The script looks for each exact scenario name in `tests/`. Rust test names cannot contain spaces, so each test has the exact name in a comment directly above it and the same words in its function name.
- Most scenarios run against `rules/`. Scenarios about touch and screens run against the client without drawing, and are also checked by hand on the phone.
- `loop.sh` calls `check.sh`, which does not exist yet. The tasks must add it: formatting, lint, tests and `check-scenarios.sh`.
- **Makes worse:** a comment can name a scenario that its test does not really check, so reviews must compare them.
- **Would change this decision:** nothing in this slice.

## Phone test

The limits are in the proposal, under "Phone test for Bevy". The test runs twice.

1. **Before the client is built:** a small Bevy scene with six moving creatures, the wreck, rocks and plants, one light with shadows, a see-through shimmer and both thumb controls. It decides whether to continue with Bevy.
2. **On the finished slice:** the same limits in real rounds.

Both runs use a release build on battery power, for 9 minutes without a break. That equals three rounds and shows whether the phone slows down as it heats up. The app records frame times itself. CPU work is the time Android counts for the whole app on all threads, which is stricter than timing one thread. GPU work comes from the phone's own counters, because Bevy reported less GPU work when there was more (see `phone-test.md`). Until someone touches the screen, a bot plays for the player, so the camera follows real fights.

The open Bevy reports suggest what to try before calling a failure: anti-aliasing off, running on one thread, audio off, and simpler graphics limits. Record which settings were needed. If it passes only with patched copies of Bevy or its libraries, stop and ask the owner, because those patches become ongoing work.

## Order of work

1. Set up the tools and get an empty Bevy app onto the S25.
2. Run the first phone test and record the engine decision.
3. Build the rules with their tests. This does not depend on step 2 and can start at the same time.
4. Build the client on Bevy, and test a mid-range Android phone as soon as one is available.
5. Run the second phone test, then playtest.

## Risks / Trade-offs

- **[The S25 hides problems that slower phones would have]** -> The limits leave about half of each frame unused, and Bevy stays provisional until it passes on a mid-range phone.
- **[The iPhone rendering bug affects this game]** -> It cannot be tested without a Mac. Run Bevy's official example on an iPhone before starting a second slice.
- **[GPU time is hard to measure on Android]** -> Prove the measuring method on the empty app first. If GPU time cannot be read, stop and agree on another limit.
- **[The small scene passes but the finished slice fails]** -> Run the test again on the finished slice. The rules can move to Godot unchanged.
- **[Android's newer app base crashes above 8 touches in Bevy ([#16798](https://github.com/bevyengine/bevy/issues/16798))]** -> Use the older `NativeActivity`, which does not have this bug.
- **[Bevy's default drawing method hides see-through objects on the Adreno 830, and others report it can hang the GPU ([#26405](https://github.com/bevyengine/bevy/pull/26405), [#26691](https://github.com/bevyengine/bevy/issues/26691))]** -> Turn off indirect drawing with Bevy's own settings. Keep it off until both are fixed and tested on the phone.
- **[Bevy changes often between versions]** -> Pin version 0.20.1 for the whole slice.
- **[The project is on a Windows drive used from WSL]** -> Builds there can be slow, and the phone may not be visible over USB. Put build output on the Linux drive, and connect to the phone over Wi-Fi or from Windows.
- **[Rust, Godot and Android tools were not found in WSL]** -> Setting them up is the first task.

## Open Questions

- Which mid-range Android phone and iPhone will be used for the later Bevy check? This does not affect the slice.
- Which starting values change after the first playtest?
