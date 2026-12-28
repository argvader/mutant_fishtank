# Spec Delta

## Purpose

Defines how computer-controlled creatures fill a round and compete under the same rules and with the same knowledge as a player.

## ADDED Requirements

### Requirement: Bots fill the round
Bots SHALL control every creature that the player does not, from the start of the round until it ends.

#### Scenario: Five bots join the player
- **WHEN** the player starts a round
- **THEN** exactly five creatures are controlled by bots and one by the player

#### Scenario: Bot continues after being eaten
- **GIVEN** a bot creature that was eaten with more than 3 seconds of the round left
- **WHEN** it returns after 3 seconds
- **THEN** a bot still controls it

### Requirement: Bots follow the same rules
Bots SHALL be bound by every rule for biting, recovery, abilities, movement, respawning and scoring that applies to the player.

#### Scenario: Bot cannot bite during its pause
- **GIVEN** a bot creature that bit 0.5 seconds ago
- **WHEN** it tries to bite a Healthy target in reach
- **THEN** the target stays Healthy

#### Scenario: Bot scores like a player
- **GIVEN** a bot creature with a score of 0 and a Weakened target in reach
- **WHEN** it eats the target
- **THEN** its score is 1

#### Scenario: Bot shark cannot use the small gap
- **GIVEN** a bot shark at an opening of the small gap
- **WHEN** it tries to swim in
- **THEN** no part of it enters the gap

### Requirement: Bots treat all creatures alike
A bot SHALL NOT use whether a creature is controlled by the player when it decides what to do.

#### Scenario: Swapping the player and a bot changes nothing
- **GIVEN** two identical situations, except that the player and another bot have swapped creatures
- **WHEN** a bot decides its next action in each, with the same random input
- **THEN** it chooses the same action in both

### Requirement: Bots do not know about unseen octopuses
A bot SHALL NOT use the position of a hidden octopus that is more than 3 body lengths from its creature.

#### Scenario: Distant hidden octopus does not affect a bot
- **GIVEN** two identical situations, except that a hidden octopus is 3.1 body lengths from the bot in one and 8 body lengths away in the other
- **WHEN** the bot decides its next action in each, with the same random input
- **THEN** it chooses the same action in both

#### Scenario: Bot may notice a shimmer within range
- **GIVEN** a hidden octopus 3.0 body lengths from a bot creature
- **WHEN** the bot decides its next action
- **THEN** the octopus's position is part of the information given to the bot

### Requirement: Bots guess at the small gap
A bot SHALL know which opening an octopus entered only if it saw the octopus enter. It SHALL NOT know where the octopus is inside or which opening it will leave from.

#### Scenario: Position inside the gap does not affect a bot
- **GIVEN** two identical situations, except that an octopus is near the first opening in one and near the second in the other, wholly inside the gap in both
- **WHEN** a bot shark that saw it enter decides its next action in each, with the same random input
- **THEN** it chooses the same action in both

#### Scenario: Bot that saw nothing does not know the gap is occupied
- **GIVEN** two identical situations, except that an octopus the bot did not see enter is inside the gap in one, and the gap is empty with that octopus unseen elsewhere in the other
- **WHEN** the bot decides its next action in each, with the same random input
- **THEN** it chooses the same action in both

### Requirement: Bots take part
A bot SHALL bite within 2 seconds when it is able to bite and a creature that it can target stays in reach for that time.

#### Scenario: Bot bites a creature that stays in reach
- **GIVEN** a bot creature that is able to bite and a visible, unprotected Healthy creature 0.5 body lengths away
- **WHEN** neither is moved, hit or blocked for 2 seconds
- **THEN** the bot has bitten at least once

#### Scenario: Bot does not bite a protected creature
- **GIVEN** a bot creature whose only creature in reach is protected
- **WHEN** 1 second passes while the creature stays protected
- **THEN** the bot has not bitten

### Requirement: Repeatable rounds
A round SHALL give the same result each time it is run with the same line-up, random input, player actions and action times.

#### Scenario: Replaying a round gives the same ranking
- **GIVEN** a recorded 3-minute round
- **WHEN** it is run twice more from the same recording
- **THEN** all three runs have the same scores, times eaten and ranks

#### Scenario: Slower display does not change a round
- **GIVEN** a recorded 3-minute round
- **WHEN** it is run once while drawing 30 frames per second and once while drawing 60
- **THEN** both runs have the same scores, times eaten and ranks
