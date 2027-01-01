# Tasks

Names in backticks under "Covers" are requirements in `specs/`. A task is done only when every scenario of those requirements has a passing test, unless the task says a scenario is tested elsewhere. Each test has the exact scenario name in a comment directly above it and the same words in its function name.

Tasks marked **(owner)** need a person with the phone or a decision.

Groups 3 to 8 do not depend on group 2 and can start as soon as 1.3 is done. Group 9 must wait for the decision in 2.4.

## 1. Setup

- [x] 1.1 Install Rust, the Android SDK and NDK, and `adb`. Write the exact steps in `README.md`. Verify that `rustc --version`, `cargo --version` and `adb version` all work by following only the README.
- [x] 1.2 Create the `rules/`, `client/` and `tests/` packages, with Bevy pinned to 0.20.1 in `client/` only, and ignore build output and `runs/` in git. Verify that the workspace builds and that the dependency list of `rules/` contains no Bevy package.
- [x] 1.3 Add `check.sh`, which `loop.sh` calls: formatting, lint, tests, then `check-scenarios.sh`. Until task 10.1 it lists scenarios without a test but does not fail because of them. Verify that it passes on the empty workspace, and fails when a failing test is added temporarily. Do this task outside `loop.sh`, which does not allow changes to `check.sh`.
- [x] 1.4 **(owner)** Turn on developer mode on the Galaxy S25 and connect it. Install a release build of an empty Bevy app. Verify that it opens on the phone and shows a colored screen, and add the steps to `README.md`.
- [x] 1.5 **(owner)** Prove how CPU and GPU time per frame are measured on the S25 using the empty app. Verify that both numbers rise when extra work is added. If GPU time cannot be read, stop and agree on another limit.

## 2. First phone test

- [x] 2.1 Add recording of frame times to the client, with a summary of the average frame rate and the share of frames under 20 ms. Verify with tests on known lists of frame times, including an empty list and a frame of exactly 20 ms.
- [x] 2.2 Build the test scene from the design: six moving creatures, the wreck, 4 rocks, 6 plants, one light with shadows, a see-through shimmer and both thumb controls. Verify that it runs on the development computer.
- [x] 2.3 **(owner)** Run the scene on the S25 on battery for 9 minutes at 60 frames per second, then do 10 launches and 10 returns from the background. Run it once more at 120 for information. Verify by saving every result and the settings used in `phone-test.md` in this change's folder.
- [x] 2.4 **(owner)** Compare the results with the limits in the proposal and record the engine decision in `design.md`. If Bevy fails or needs patched code, stop here and revise the design and group 9 before building the client. Verify that `design.md` names the chosen engine and the reason.

## 3. Rules: round, tank and movement

- [x] 3.1 Add the list of tuning numbers, whole-number positions, the round state and the function that advances a round by one step. Verify with a test that every time in the specs is a whole number of steps and every starting speed is a whole number of units per step.
- [x] 3.2 Set up a round with six creatures. Covers `Round line-up` and `Round start`. `Round does not start without a creature` is tested in 9.3.
- [x] 3.3 Add swimming, the tank, solid obstacles and spawn points. Covers `Flat movement`, `Same size`, `Creatures do not block each other`, `Solid obstacles` and `Spawn points`. `Eating does not change size` is tested in 4.5, and `Parked shark does not trap an octopus` in 3.4.
- [x] 3.4 Add the small gap. Covers `Small gap access` and the scenario `Parked shark does not trap an octopus`. `Shark charging an opening hits the wreck` is tested in 5.4.

## 4. Rules: eating

- [x] 4.1 Add distance, biting, conditions and the pause between bites. Covers `Distance between creatures`, `Bite reach`, `Bites worsen condition one step` and `Pause between bites`.
- [x] 4.2 Add recovery. Covers `Recovery`.
- [x] 4.3 Judge every action from the start of the step, credit the eater and keep score. Covers `Simultaneous final bites` and `Scoring`. `Eating the same creature twice scores twice` is tested in 4.5.
- [x] 4.4 Add tapped and aimed bites. Covers `Tapped bite target` and `Aimed bite target`. Their two scenarios about a hidden octopus are tested in 5.1.
- [x] 4.5 Add respawning and protection. Covers `Respawn timing and place` and `Respawn protection`, and the scenarios `Eating does not change size` and `Eating the same creature twice scores twice`.
- [x] 4.6 Block attacks through obstacles and make the small gap safe. Covers `Obstacles block attacks` and `Safety inside the small gap`. `Marker ignores a creature behind a rock` is tested in 7.2.

## 5. Rules: special abilities

- [x] 5.1 Add hiding and revealing. Covers `Octopus hiding`, `Cover` and `Revealing the octopus`, and the scenarios `Tap never targets a hidden octopus` and `Aimed bite hits a hidden octopus`. `Charge reveals the octopus` is tested in 5.3.
- [x] 5.2 Add the ambush. Covers `Ambush bites`.
- [x] 5.3 Add the shark's charge. Covers `Shark charge`, `Charge damage`, `Charge wait` and `Respawn condition`, and the scenario `Charge reveals the octopus`.
- [x] 5.4 Add the stun. Covers `Shark stun`, and the scenario `Shark charging an opening hits the wreck`.

## 6. Rules: ending and ranking

- [x] 6.1 End the round at step 10,800. Covers `Round end`.
- [x] 6.2 Rank the creatures and give titles. Covers `Ranking order`, `Shared ranks` and `Rank titles`.

## 7. Rules: what a creature knows

- [x] 7.1 Add the function that returns only what a given creature is allowed to know, including which opening it saw an octopus enter. Covers `Octopus shimmer` and `Hidden inside the small gap`.
- [x] 7.2 Add the target marker, using only that function. Covers `Next bite marker`, and the scenario `Marker ignores a creature behind a rock`.

## 8. Rules: bots

- [x] 8.1 Add bots that receive only what their creature knows, their own memory and random input, and return the same kind of action as a player. Covers `Bots fill the round`, `Bots follow the same rules` and `Bots treat all creatures alike`.
- [x] 8.2 Add the octopus and shark lists from the design. Covers `Bots take part`, `Bots do not know about unseen octopuses` and `Bots guess at the small gap`.
- [x] 8.3 Add recording and replaying of a full round. Covers `Repeatable rounds`.

## 9. Client

Written for Bevy. Revise this group first if 2.4 chooses another engine.

- [x] 9.1 Run the rules at 60 steps per second, draw positions between steps, and show the grey-box tank with the following camera. Verify that a round with six bots plays from start to end on the development computer.
- [ ] 9.2 Add the thumb controls, including dragging to aim. Covers `Touch controls`. Verify both thumbs together on the S25.
- [x] 9.3 Add the creature choice screen. Verify the scenario `Round does not start without a creature`, and that Start opens a round with the picked creature.
- [x] 9.4 Show the time left, score, condition marks, target marker, shimmer and the player's own outline, using only what the player's creature knows. Covers `Round display`. Verify with a test that a hidden octopus 3.1 body lengths away creates nothing on screen.
- [ ] 9.5 Pause when the app goes to the background and continue on return. Covers `Leaving the app pauses the round`. Verify on the S25 by leaving the app for 60 seconds.
- [x] 9.6 Add the results screen, with Play Again returning to the creature choice and the last creature already picked. Covers `Results and playing again`.

## 10. Whole slice

- [ ] 10.1 Make `check.sh` fail when any scenario has no test, outside `loop.sh`. Verify that `./check.sh` passes, and compare each test with the scenario it names.
- [ ] 10.2 **(owner)** Repeat the phone test from 2.3 with three real rounds in a row. Verify that every limit in the proposal is met, and add the results to `phone-test.md`.
- [ ] 10.3 **(owner)** Playtest on the S25 with at least three people who have not seen the game. Verify that `playtest.md` in this change's folder answers every playtest question in the proposal and lists the tuning numbers to change.

## Workflow follow-up

- Test Bevy on a mid-range Android phone as early as possible, ideally after 9.1, and on an iPhone before starting a second slice.
- Archive this change after the owner accepts the playtest results.

## Resume here

Saved 2027-01-01. The round is playable on a computer, and `./check.sh` passes. The game has not been run on the S25 yet.

Next, in this order:

1. Unlock the S25 and set its screen timeout to 10 minutes. Connect it using the README, then build and install again: the phone still has an older version that can draw a picked octopus as a shark.
2. Finish 9.2 (needs the owner's thumbs), 9.5 and 10.2.
3. Finish 10.1: compare each test with its scenario. `check-scenarios.sh` only looks for the name, so a comment containing it passes.
4. Playtest (10.3). Watch the balance: in the one bot round watched on screen, sharks took the top three places and octopuses the bottom three.

Proposed for `loop.sh`, not yet agreed or done. It has never been run:

- Use it only for building against committed specs, throwaway experiments with a numeric limit, and measurements. Discovery, design choices and playtests stay with people.
- Write and commit the tests in one run, then lock `tests/` and `env.sh` while a second run writes the code. Today the agent can change both.
- Add a spending limit with `--max-cost`. The owner must choose the amount.
- Save screenshots for a person to review after each pass.
- Update `openspec/config.yaml`, which still says the engine and language are undecided.
- Start with one small task from the next change, such as shark and octopus balance, after the playtest.
