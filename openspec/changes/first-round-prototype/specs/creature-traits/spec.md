# Spec Delta

## Purpose

Defines how players control a creature, what all creatures share, and the special abilities that set the octopus and shark apart.

## ADDED Requirements

### Requirement: Touch controls
The left thumb SHALL control swimming. The right thumb SHALL have one bite button and one special ability button. Both thumbs SHALL work at the same time.

#### Scenario: Swimming follows the left thumb
- **GIVEN** a creature in open water
- **WHEN** the player pushes the left control toward the right of the screen, then releases it
- **THEN** the creature swims toward the right of the screen and stops after the release

#### Scenario: Swimming and biting together
- **GIVEN** a player holding the left control toward the right of the screen with a Healthy target in reach
- **WHEN** the player taps bite
- **THEN** the target becomes Hurt and the creature keeps swimming to the right

### Requirement: Flat movement
Creatures SHALL move only along the flat plane of the tank floor.

#### Scenario: Height never changes
- **GIVEN** a creature in open water
- **WHEN** it swims in each of eight directions for 1 second
- **THEN** its height above the tank floor is the same as before

### Requirement: Same size
Every creature SHALL be the same size for the whole round.

#### Scenario: Eating does not change size
- **GIVEN** an octopus and a shark that are both 1 body length long
- **WHEN** the shark eats the octopus and the octopus returns
- **THEN** both are still 1 body length long

### Requirement: Creatures do not block each other
Creatures SHALL be able to overlap, and swimming SHALL NOT be stopped or pushed by another creature.

#### Scenario: Creatures swim through each other
- **GIVEN** an octopus and a shark facing each other in open water, 2 body lengths apart
- **WHEN** both swim straight ahead for 2 seconds
- **THEN** each moves as far as it would with no other creature there

#### Scenario: Parked shark does not trap an octopus
- **GIVEN** an octopus inside the small gap and a shark waiting still at the nearest opening
- **WHEN** the octopus swims out through that opening
- **THEN** it leaves the gap without being stopped

### Requirement: Octopus hiding
The octopus special ability SHALL hide it when it is still and 1 body length or less from cover. Hiding SHALL have no time limit.

#### Scenario: Octopus hides beside cover
- **GIVEN** a still octopus 1.0 body length from cover
- **WHEN** it uses its special ability
- **THEN** it is hidden

#### Scenario: Octopus cannot hide in the open
- **GIVEN** a still octopus 1.1 body lengths from the nearest cover
- **WHEN** it uses its special ability
- **THEN** it is not hidden and can try again at once

#### Scenario: Octopus cannot hide while swimming
- **GIVEN** an octopus swimming 0.5 body lengths from cover
- **WHEN** it uses its special ability
- **THEN** it is not hidden and can try again at once

#### Scenario: Octopus stays hidden without a limit
- **GIVEN** an octopus that hid 60 seconds ago and has not moved, bitten or been hit
- **WHEN** it uses its special ability again
- **THEN** it is still hidden

### Requirement: Revealing the octopus
A hidden octopus SHALL be revealed when it swims, bites or is hit. It SHALL then wait 3 seconds before it can hide again.

#### Scenario: Swimming reveals the octopus
- **GIVEN** a hidden octopus
- **WHEN** it starts to swim
- **THEN** it is no longer hidden

#### Scenario: Missed ambush reveals the octopus
- **GIVEN** a hidden octopus with no target in reach
- **WHEN** it bites
- **THEN** it is no longer hidden

#### Scenario: Charge reveals the octopus
- **GIVEN** a hidden Healthy octopus in the path of a charging shark
- **WHEN** the charge connects
- **THEN** the octopus becomes Hurt and is no longer hidden

#### Scenario: Octopus cannot hide again at 2.9 seconds
- **GIVEN** a still octopus beside cover that was revealed 2.9 seconds ago
- **WHEN** it uses its special ability
- **THEN** it is not hidden

#### Scenario: Octopus can hide again at 3 seconds
- **GIVEN** a still octopus beside cover that was revealed 3.0 seconds ago
- **WHEN** it uses its special ability
- **THEN** it is hidden

### Requirement: Octopus shimmer
A hidden octopus SHALL show a shimmer to players whose creature is 3 body lengths away or less, and SHALL show nothing to players farther away. Its own player SHALL always see it.

#### Scenario: Shimmer shows at 3 body lengths
- **GIVEN** a hidden octopus exactly 3.0 body lengths from the player's creature
- **WHEN** the player looks at its hiding spot
- **THEN** the shimmer is shown

#### Scenario: Nothing shows beyond 3 body lengths
- **GIVEN** a hidden octopus 3.1 body lengths from the player's creature
- **WHEN** the player looks at its hiding spot
- **THEN** no octopus, shimmer, condition mark or other sign of it is shown

#### Scenario: Octopus player sees their own hidden creature
- **GIVEN** the player's octopus
- **WHEN** it hides
- **THEN** the player still sees it, with a sign that it is hidden

### Requirement: Shark charge
The shark special ability SHALL charge in a straight line in the direction the shark faces. The charge SHALL end at its full distance, at the first creature it hits, or at an obstacle or tank wall.

#### Scenario: Charge cannot be steered
- **GIVEN** a shark charging toward the right of the screen
- **WHEN** the player pushes the left control upward during the charge
- **THEN** the shark keeps moving straight to the right until the charge ends

#### Scenario: Charge stops at the first creature
- **GIVEN** two Healthy creatures in line ahead of a shark, both within charge distance
- **WHEN** the shark charges
- **THEN** the nearer creature becomes Hurt and the farther one stays Healthy

### Requirement: Charge damage
A charge that connects SHALL move its target one step toward Weakened. A charge SHALL NOT eat a creature.

#### Scenario: Charge weakens a Hurt creature
- **GIVEN** a Hurt creature in the path of a charge
- **WHEN** the charge connects
- **THEN** the creature becomes Weakened

#### Scenario: Charge does not eat a Weakened creature
- **GIVEN** a creature that became Weakened 4 seconds ago and is in the path of a charge
- **WHEN** the charge connects
- **THEN** the creature stays Weakened, is not eaten, and recovers to Hurt 5.0 seconds after the charge

#### Scenario: Charge does nothing to a protected creature
- **GIVEN** a protected Healthy creature in the path of a charge
- **WHEN** the charge reaches it
- **THEN** the creature stays Healthy

### Requirement: Charge wait
A shark SHALL wait 8 seconds from the start of a charge before it can charge again.

#### Scenario: Charge is unavailable at 7.9 seconds
- **GIVEN** a shark that started a charge 7.9 seconds ago
- **WHEN** it uses its special ability
- **THEN** it does not charge and the remaining wait is still 0.1 seconds

#### Scenario: Charge is available at 8 seconds
- **GIVEN** a shark that started a charge 8.0 seconds ago
- **WHEN** it uses its special ability
- **THEN** it charges

### Requirement: Shark stun
A shark that charges into the wreck SHALL be stunned for 1 second. A stunned shark SHALL NOT swim, bite or charge, and can still be hit.

#### Scenario: Stunned shark cannot act
- **GIVEN** a shark that charged into the wreck 0.9 seconds ago with a Healthy target in reach
- **WHEN** it tries to swim and bite
- **THEN** it does not move and the target stays Healthy

#### Scenario: Stun ends after 1 second
- **GIVEN** a shark that charged into the wreck 1.0 second ago with a Healthy target in reach
- **WHEN** it bites
- **THEN** the target becomes Hurt

#### Scenario: Stunned shark can be bitten
- **GIVEN** a Healthy shark that charged into the wreck 0.5 seconds ago
- **WHEN** another creature bites it
- **THEN** the shark becomes Hurt

#### Scenario: Swimming into the wreck does not stun
- **GIVEN** a shark that is not charging
- **WHEN** it swims into the wreck
- **THEN** it stops at the wreck and can still bite

#### Scenario: Charging into the tank wall does not stun
- **GIVEN** a shark facing the tank wall
- **WHEN** it charges into the wall
- **THEN** the charge ends and the shark can swim at once
