# Spec Delta

## Purpose

Defines how creatures bite, weaken and eat each other during a round, and how an eaten creature returns. In this capability, a "hit" is a bite or a shark charge that connects.

## ADDED Requirements

### Requirement: Distance between creatures
Distance SHALL be measured between the nearest edges, whether to another creature or to cover. Touching or overlapping creatures SHALL be 0 body lengths apart.

#### Scenario: Reach is measured from edges, not centers
- **GIVEN** two creatures, each 1 body length wide, with their centers 2.0 body lengths apart
- **WHEN** one bites the other, which is Healthy
- **THEN** the distance is 1.0 body length and the target becomes Hurt

#### Scenario: Overlapping creatures are 0 apart
- **GIVEN** two creatures whose centers are 0.5 body lengths apart
- **WHEN** the distance between them is measured
- **THEN** it is 0 body lengths

### Requirement: Bite reach
A bite SHALL connect only with a creature that is 1 body length away or less.

#### Scenario: Bite connects at exactly 1 body length
- **GIVEN** a Healthy target 1.0 body length away
- **WHEN** a creature bites it
- **THEN** the target becomes Hurt

#### Scenario: Bite misses beyond its reach
- **GIVEN** a Healthy target 1.1 body lengths away
- **WHEN** a creature bites toward it
- **THEN** the target stays Healthy

### Requirement: Bites worsen condition one step
A normal bite SHALL move its target one step along Healthy, Hurt, Weakened, Eaten. A creature SHALL be eaten only by a bite, and only if it was already Weakened.

#### Scenario: Three normal bites eat a Healthy creature
- **GIVEN** a Healthy target that does not recover between bites
- **WHEN** it receives three normal bites
- **THEN** it is Hurt after the first, Weakened after the second and Eaten after the third

#### Scenario: Two simultaneous bites do not eat a Hurt creature
- **GIVEN** a Hurt target
- **WHEN** two creatures bite it at the same moment
- **THEN** it becomes Weakened and is not eaten

### Requirement: Ambush bites
A bite made by a hidden octopus SHALL be an ambush. An ambush SHALL move a Healthy or Hurt target to Weakened, and SHALL count as a normal bite on a Weakened target.

#### Scenario: Ambush weakens a Healthy creature
- **GIVEN** a hidden octopus with a Healthy target in reach
- **WHEN** the octopus bites the target
- **THEN** the target becomes Weakened

#### Scenario: Ambush weakens a Hurt creature without eating it
- **GIVEN** a hidden octopus with a Hurt target in reach
- **WHEN** the octopus bites the target
- **THEN** the target becomes Weakened and is not eaten

#### Scenario: Ambush eats a creature that was already Weakened
- **GIVEN** a hidden octopus with a Weakened target in reach
- **WHEN** the octopus bites the target
- **THEN** the target is eaten

#### Scenario: Second octopus bite after revealing is a normal bite
- **GIVEN** an octopus that was revealed by its ambush 1.0 second ago
- **WHEN** it bites a different Healthy target
- **THEN** that target becomes Hurt

### Requirement: Pause between bites
A creature SHALL wait 1 second after a bite before it can bite again, whether or not the bite connected.

#### Scenario: Bite pressed during the pause is ignored
- **GIVEN** a creature that bit 0.9 seconds ago
- **WHEN** it tries to bite a Healthy target in reach
- **THEN** the target stays Healthy and the remaining pause is still 0.1 seconds

#### Scenario: Bite works when the pause ends
- **GIVEN** a creature that bit 1.0 second ago
- **WHEN** it bites a Healthy target in reach
- **THEN** the target becomes Hurt

#### Scenario: Missed bite still starts the pause
- **GIVEN** a creature with no target in reach
- **WHEN** it bites, then bites a Healthy target that came into reach 0.5 seconds later
- **THEN** the second bite is ignored and the target stays Healthy

### Requirement: Recovery
A creature SHALL recover one step for every 5 seconds that pass without it being hit. Every hit SHALL restart this time.

#### Scenario: Weakened creature has not recovered at 4.9 seconds
- **GIVEN** a creature that became Weakened 4.9 seconds ago
- **WHEN** it has not been hit since
- **THEN** it is still Weakened

#### Scenario: Weakened creature recovers fully in two steps
- **GIVEN** a creature that became Weakened and is not hit again
- **WHEN** 10 seconds pass
- **THEN** it becomes Hurt at 5.0 seconds and Healthy at 10.0 seconds

#### Scenario: Another hit restarts recovery
- **GIVEN** a Healthy creature that is bitten and becomes Hurt
- **WHEN** it is bitten again 4.0 seconds later
- **THEN** it becomes Weakened, and becomes Hurt 5.0 seconds after the second bite

#### Scenario: Healthy creature does not recover further
- **GIVEN** a Healthy creature
- **WHEN** 5 seconds pass without it being hit
- **THEN** it is still Healthy

### Requirement: Tapped bite target
A tapped bite SHALL choose from creatures in reach that are not hidden, protected, behind an obstacle or inside the small gap. It SHALL choose a Weakened creature first, then the nearest. If two are equally suitable, it SHALL choose the one listed first in the round line-up.

#### Scenario: Tap prefers a Weakened creature over a nearer one
- **GIVEN** a Healthy creature 0.4 body lengths away and a Weakened creature 0.9 body lengths away
- **WHEN** the player taps bite
- **THEN** the Weakened creature is eaten and the Healthy creature stays Healthy

#### Scenario: Tap picks the nearest when none are Weakened
- **GIVEN** a Healthy creature 0.4 body lengths away and a Hurt creature 0.9 body lengths away
- **WHEN** the player taps bite
- **THEN** the Healthy creature becomes Hurt and the other creature stays Hurt

#### Scenario: Tap picks the nearest of two Weakened creatures
- **GIVEN** two Weakened creatures, 0.5 and 0.8 body lengths away
- **WHEN** the player taps bite
- **THEN** the creature 0.5 body lengths away is eaten

#### Scenario: Tap settles equal distances by line-up order
- **GIVEN** two Healthy creatures, both 0.5 body lengths away, listed second and fourth in the line-up
- **WHEN** the player taps bite
- **THEN** the creature listed second becomes Hurt

#### Scenario: Tap never targets a hidden octopus
- **GIVEN** a hidden octopus 0.5 body lengths away and no other creature in reach
- **WHEN** the player taps bite
- **THEN** the octopus stays hidden and Healthy

### Requirement: Aimed bite target
A dragged bite SHALL hit the nearest creature in reach whose body is crossed by the aimed line, including a hidden octopus. It SHALL ignore the tapped bite's choice of target.

#### Scenario: Aimed bite overrides the tap choice
- **GIVEN** a Weakened creature in reach to the left and a Healthy creature in reach to the right
- **WHEN** the player drags bite to the right and releases
- **THEN** the creature on the right becomes Hurt and the creature on the left stays Weakened

#### Scenario: Aimed bite hits a hidden octopus
- **GIVEN** a hidden Healthy octopus in reach to the left
- **WHEN** the player drags bite to the left and releases
- **THEN** the octopus becomes Hurt and is revealed

#### Scenario: Aimed bite at empty water hits nobody
- **GIVEN** a Healthy creature in reach to the left and none to the right
- **WHEN** the player drags bite to the right and releases
- **THEN** the creature on the left stays Healthy

### Requirement: Next bite marker
The game SHALL show one marker on the creature that a tapped bite would choose, and no marker when a tapped bite would choose nobody.

#### Scenario: Marker moves when a nearer creature arrives
- **GIVEN** the marker is on a Healthy creature 0.9 body lengths away
- **WHEN** another Healthy creature moves to 0.5 body lengths away
- **THEN** the marker is on the nearer creature only

#### Scenario: Marker does not reveal a hidden octopus
- **GIVEN** a hidden octopus 0.5 body lengths away and no other creature in reach
- **WHEN** the player looks for a target
- **THEN** no marker is shown

#### Scenario: Marker skips a protected creature
- **GIVEN** a protected creature 0.4 body lengths away and an unprotected Healthy creature 0.9 body lengths away
- **WHEN** the player looks for a target
- **THEN** the marker is on the unprotected creature

### Requirement: Simultaneous final bites
Bites at the same moment SHALL be judged by each creature's condition just before that moment. Only one creature SHALL be credited for eating a target: the closest one, or the one listed first in the line-up if they are equally close.

#### Scenario: Two Weakened creatures eat each other
- **GIVEN** two Weakened creatures in reach of each other
- **WHEN** they bite each other at the same moment
- **THEN** both are eaten and both are credited with one eaten creature

#### Scenario: Closer biter is credited for a shared target
- **GIVEN** a Weakened target with one creature 0.4 and another 0.8 body lengths away
- **WHEN** both bite the target at the same moment
- **THEN** only the creature 0.4 body lengths away is credited

#### Scenario: Line-up order settles equally close biters
- **GIVEN** a Weakened target with two creatures 0.5 body lengths away, listed first and third in the line-up
- **WHEN** both bite the target at the same moment
- **THEN** only the creature listed first is credited

### Requirement: Respawn timing and place
An eaten creature SHALL be out of play for 3 seconds. It SHALL then return at the spawn point whose nearest creature in play is farthest away, or the lowest-numbered such point if several are equal.

#### Scenario: Eaten creature cannot act while waiting
- **GIVEN** a creature eaten 2.9 seconds ago
- **WHEN** its player swims, bites or uses its special ability
- **THEN** nothing happens and the creature is not in play

#### Scenario: Eaten creature returns at 3 seconds
- **GIVEN** a creature that has just been eaten
- **WHEN** 3.0 seconds pass
- **THEN** it is in play again

#### Scenario: Respawn uses the emptiest spawn point
- **GIVEN** the nearest creature in play is 2 body lengths from spawn point 1 and 9 body lengths from spawn point 2
- **WHEN** an eaten creature returns
- **THEN** it returns at spawn point 2

#### Scenario: Equal spawn points use the lowest number
- **GIVEN** spawn points 2 and 5 are equally far from their nearest creature, and farther than all other spawn points
- **WHEN** an eaten creature returns
- **THEN** it returns at spawn point 2

### Requirement: Respawn condition
A returning creature SHALL be Healthy, with its special ability ready and its score unchanged.

#### Scenario: Returning shark is fully reset but keeps its score
- **GIVEN** a shark with a score of 2 that charged 1 second before it was eaten
- **WHEN** it returns 3 seconds later
- **THEN** it is Healthy, can charge at once and still has a score of 2

### Requirement: Respawn protection
A returning creature SHALL be protected for 2 seconds. A hit on a protected creature SHALL have no effect. Protection SHALL end at once if the creature bites or charges. Creatures SHALL NOT be protected at the start of a round.

#### Scenario: Protected creature ignores a bite
- **GIVEN** a creature that returned 1.9 seconds ago and has not attacked
- **WHEN** it is bitten
- **THEN** it stays Healthy

#### Scenario: Protection ends after 2 seconds
- **GIVEN** a creature that returned 2.0 seconds ago
- **WHEN** it is bitten
- **THEN** it becomes Hurt

#### Scenario: Attacking ends protection early
- **GIVEN** a creature that returned 0.5 seconds ago
- **WHEN** it bites, and is then bitten 0.1 seconds later
- **THEN** it becomes Hurt

#### Scenario: Round start gives no protection
- **GIVEN** a round that started 0.1 seconds ago
- **WHEN** a creature is bitten
- **THEN** it becomes Hurt
