# Spec Delta

## Purpose

Defines what blocks movement and attacks in the fishtank, what counts as cover, and how the small gap through the wreck works.

## ADDED Requirements

### Requirement: Solid obstacles
Tank walls, the pirate ship wreck and rocks SHALL block every creature's movement. Plants SHALL NOT block movement.

#### Scenario: Wreck blocks swimming
- **GIVEN** a shark touching the solid side of the wreck
- **WHEN** it swims toward the wreck for 2 seconds
- **THEN** no part of the shark enters the wreck

#### Scenario: Tank wall keeps creatures inside
- **GIVEN** an octopus touching the tank wall
- **WHEN** it swims toward the wall for 2 seconds
- **THEN** no part of the octopus leaves the tank

#### Scenario: Plants can be swum through
- **GIVEN** a shark on one side of a plant with open water on the other side
- **WHEN** it swims straight through the plant
- **THEN** it reaches the other side without being blocked

### Requirement: Obstacles block attacks
A bite or charge SHALL NOT connect with a creature on the far side of the wreck or a rock.

#### Scenario: Bite does not pass through the wreck
- **GIVEN** a Healthy target 0.8 body lengths away with a solid part of the wreck in between
- **WHEN** a creature bites toward it
- **THEN** the target stays Healthy

#### Scenario: Marker ignores a creature behind a rock
- **GIVEN** a Healthy creature 0.8 body lengths away with a rock in between and no other creature in reach
- **WHEN** the player looks for a target
- **THEN** no marker is shown

### Requirement: Cover
The outside of the wreck, rocks and plants SHALL count as cover for hiding. Tank walls SHALL NOT count as cover.

#### Scenario: Each kind of cover allows hiding
- **GIVEN** a still octopus 0.5 body lengths from the wreck, a rock or a plant
- **WHEN** it uses its special ability
- **THEN** it is hidden in each of the three cases

#### Scenario: Tank wall does not allow hiding
- **GIVEN** a still octopus 0.5 body lengths from a tank wall and more than 1 body length from any cover
- **WHEN** it uses its special ability
- **THEN** it is not hidden

### Requirement: Small gap access
The small gap SHALL run through the wreck with one opening at each end. Only an octopus SHALL be able to enter it, and it SHALL be able to leave from either end.

#### Scenario: Octopus passes through the small gap
- **GIVEN** an octopus at the first opening
- **WHEN** it swims through the gap
- **THEN** it leaves from the second opening

#### Scenario: Octopus turns back inside the small gap
- **GIVEN** an octopus inside the gap that entered from the first opening
- **WHEN** it swims back the way it came
- **THEN** it leaves from the first opening

#### Scenario: Shark cannot enter the small gap
- **GIVEN** a shark facing an opening
- **WHEN** it swims toward the opening for 2 seconds
- **THEN** no part of the shark enters the gap

#### Scenario: Shark charging an opening hits the wreck
- **GIVEN** a shark facing an opening within charge distance
- **WHEN** it charges at the opening
- **THEN** it stops at the wreck and is stunned for 1 second

### Requirement: Safety inside the small gap
An octopus SHALL count as inside the gap only while its whole body is between the two openings. While inside, it SHALL NOT be hit and SHALL NOT bite. Its recovery SHALL continue.

#### Scenario: Bite cannot reach an octopus inside
- **GIVEN** a Weakened octopus wholly inside the gap and 0.5 body lengths from a shark at the opening
- **WHEN** the shark bites toward it
- **THEN** the octopus is not eaten and stays Weakened

#### Scenario: Octopus partly outside can be bitten
- **GIVEN** a Weakened octopus with part of its body outside an opening and a shark in reach
- **WHEN** the shark bites it
- **THEN** the octopus is eaten

#### Scenario: Octopus inside cannot bite out
- **GIVEN** an octopus wholly inside the gap and a Healthy shark 0.5 body lengths away at the opening
- **WHEN** the octopus tries to bite
- **THEN** the shark stays Healthy and the octopus's pause between bites does not start

#### Scenario: Octopus recovers inside the small gap
- **GIVEN** an octopus that became Weakened just before it entered the gap
- **WHEN** it stays inside until 10 seconds have passed since the last hit
- **THEN** it is Healthy

#### Scenario: Two octopuses inside cannot hurt each other
- **GIVEN** two Healthy octopuses wholly inside the gap, 0.5 body lengths apart
- **WHEN** both try to bite
- **THEN** both stay Healthy

### Requirement: Hidden inside the small gap
An octopus wholly inside the gap SHALL NOT be shown to any other player at any distance. Its own player SHALL see its outline.

#### Scenario: Nearby shark sees nothing inside the gap
- **GIVEN** an octopus wholly inside the gap and the player's shark 0.5 body lengths away
- **WHEN** the player looks at the wreck
- **THEN** no octopus, shimmer, outline, condition mark or target marker is shown

#### Scenario: Octopus player sees their outline inside the gap
- **GIVEN** the player's octopus
- **WHEN** it is wholly inside the gap
- **THEN** the player sees its outline through the wreck

#### Scenario: Octopus appears when it starts to leave
- **GIVEN** an octopus inside the gap and the player's shark with a clear view of the second opening
- **WHEN** part of the octopus's body passes out of the second opening
- **THEN** the player sees the octopus

### Requirement: Spawn points
The tank SHALL have at least six spawn points, each in open water and outside the small gap.

#### Scenario: Every spawn point is usable by every creature
- **WHEN** a shark and an octopus are each placed at every spawn point in turn
- **THEN** neither touches an obstacle or tank wall, and both can swim away in at least one direction
