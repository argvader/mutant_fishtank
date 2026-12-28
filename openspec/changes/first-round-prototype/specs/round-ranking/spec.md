# Spec Delta

## Purpose

Defines how a round starts, runs and ends, how eating is scored, and how creatures are ranked from Apex Predator to Chum.

## ADDED Requirements

### Requirement: Round start
A round SHALL start only after the player picks the octopus or the shark. It SHALL start with 3:00 on the clock and six creatures at different spawn points, each Healthy, with a score of 0 and its special ability ready.

#### Scenario: Picking a creature starts the round
- **WHEN** the player picks the shark and starts the round
- **THEN** the player controls a shark, the clock shows 3:00, and six Healthy creatures with a score of 0 stand at six different spawn points

#### Scenario: Round does not start without a creature
- **GIVEN** the player has not picked a creature
- **WHEN** the player looks at the start screen
- **THEN** the start action is unavailable and the screen asks the player to pick a creature

### Requirement: Round line-up
Every round SHALL have three octopuses and three sharks, including the player.

#### Scenario: Octopus player gets a balanced line-up
- **WHEN** the player starts a round as the octopus
- **THEN** the bots are two octopuses and three sharks

#### Scenario: Shark player gets a balanced line-up
- **WHEN** the player starts a round as the shark
- **THEN** the bots are three octopuses and two sharks

### Requirement: Round end
A round SHALL end when 3 minutes of play have passed. Bites and charges at or after that moment SHALL have no effect.

#### Scenario: Final bite just before the end counts
- **GIVEN** a Weakened target in reach and 2 minutes 59.9 seconds of play
- **WHEN** a creature bites the target
- **THEN** the creature's score rises by 1

#### Scenario: Final bite exactly at the end does not count
- **GIVEN** a Weakened target in reach and 3 minutes 0.0 seconds of play
- **WHEN** a creature bites the target
- **THEN** no score changes and the target is not eaten

#### Scenario: Waiting creature is still ranked
- **GIVEN** a creature with a score of 2 that was eaten 1 second before the round ends
- **WHEN** the round ends
- **THEN** the creature appears in the ranking with a score of 2

### Requirement: Leaving the app pauses the round
The round SHALL pause while the app is in the background and SHALL continue from the same state when the player returns.

#### Scenario: Clock does not run in the background
- **GIVEN** a round with 1:30 left
- **WHEN** the player leaves the app for 60 seconds and returns
- **THEN** the clock shows 1:30 and every creature has the same position, condition and score as before

### Requirement: Round display
During a round, the game SHALL show the time left, the player's score and the condition of every creature the player can see.

#### Scenario: Display updates after the player eats
- **GIVEN** the player has a score of 1 and a Weakened target in reach
- **WHEN** the player eats the target
- **THEN** the display shows a score of 2

#### Scenario: Condition mark changes after a bite
- **GIVEN** a visible creature marked as Healthy
- **WHEN** it is bitten once
- **THEN** its mark shows Hurt

### Requirement: Scoring
A creature SHALL score 1 point each time it is credited with eating another creature. Nothing else SHALL change its score.

#### Scenario: Only the final biter scores
- **GIVEN** one creature moved a target from Healthy to Weakened
- **WHEN** a second creature eats that target
- **THEN** the second creature scores 1 point and the first scores 0 points

#### Scenario: Eating the same creature twice scores twice
- **GIVEN** a creature that eats a target, which then returns to the round
- **WHEN** it eats the same target again
- **THEN** it has scored 2 points in total

#### Scenario: Being eaten does not lower a score
- **GIVEN** a creature with a score of 3
- **WHEN** it is eaten
- **THEN** its score is still 3

### Requirement: Ranking order
Creatures SHALL be ranked by highest score, then by fewest times eaten, then by who reached their final score first. A score of 0 counts as reached at the start of the round.

#### Scenario: Higher score ranks higher
- **GIVEN** one creature with a score of 4 that was eaten 5 times and one with a score of 3 that was never eaten
- **WHEN** the round ends
- **THEN** the creature with a score of 4 ranks higher

#### Scenario: Fewer times eaten breaks a tied score
- **GIVEN** two creatures with a score of 3, one eaten once and the other eaten twice
- **WHEN** the round ends
- **THEN** the creature eaten once ranks higher

#### Scenario: Earlier score breaks a remaining tie
- **GIVEN** two creatures with a score of 3 that were each eaten once, one reaching 3 at 1:40 of play and the other at 2:10
- **WHEN** the round ends
- **THEN** the creature that reached 3 at 1:40 ranks higher

### Requirement: Shared ranks
Creatures that are still tied after every tie-break SHALL share the same rank. The next rank SHALL be skipped for each extra creature sharing.

#### Scenario: Two creatures share a rank
- **GIVEN** two creatures tied for second place after every tie-break
- **WHEN** the round ends
- **THEN** both are ranked 2 and the next creature is ranked 4

### Requirement: Rank titles
Every creature ranked 1 SHALL be titled Apex Predator. Every creature sharing the lowest rank SHALL be titled Chum, unless that rank is 1. Other creatures SHALL show their rank number.

#### Scenario: First and last receive titles
- **GIVEN** six creatures with ranks 1 to 6
- **WHEN** the results are shown
- **THEN** rank 1 is titled Apex Predator, rank 6 is titled Chum, and the others show 2, 3, 4 and 5

#### Scenario: Two creatures share last place
- **GIVEN** two creatures sharing rank 5 and none ranked lower
- **WHEN** the results are shown
- **THEN** both are titled Chum

#### Scenario: Nobody eats anyone
- **GIVEN** a round in which no creature was eaten
- **WHEN** the results are shown
- **THEN** all six creatures are ranked 1 and titled Apex Predator, and nobody is titled Chum

### Requirement: Results and playing again
When a round ends, the game SHALL list all six creatures in rank order with their score and times eaten, mark the player's own entry, and offer Play Again as the main action.

#### Scenario: Results list every creature
- **WHEN** a round ends
- **THEN** the results show six entries in rank order, each with a score and times eaten, and exactly one entry marked as the player

#### Scenario: Play Again starts from a clean state
- **GIVEN** the results of a finished round in which the player was a shark
- **WHEN** the player chooses Play Again and starts as the shark
- **THEN** the clock shows 3:00 and all six creatures are Healthy with a score of 0

#### Scenario: Pressing Play Again twice opens one new game
- **GIVEN** the results of a finished round
- **WHEN** the player presses Play Again twice within 0.5 seconds
- **THEN** the creature choice opens once and no round has started
