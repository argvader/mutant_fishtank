//! Scenarios from `specs/creature-traits/spec.md`. Touch controls are tested in `client.rs`.

use rules::geometry::{Circle, Direction, Point, point};
use rules::round::{Action, Event};
use rules::tank::{Layout, Opening, Tank};
use rules::tuning::*;
use scenarios::*;

const ONE: usize = 0;
const TWO: usize = 1;
const THREE: usize = 2;

/// Open water with one plant, whose edge is this far to the right of an octopus at `HERE`.
fn beside_plant(tenths: i32) -> Scene {
    let mut scene = Scene::open_water();
    let radius = 700;
    let plant = Circle {
        center: point(HERE.x + RADIUS + tenths * BODY / 10 + radius, HERE.y),
        radius,
    };
    scene.tank = Tank::new(Layout {
        plants: vec![plant],
        ..scene.tank.layout
    });
    scene.put(ONE, Octopus, HERE);
    scene
}

// Scenario: Height never changes
#[test]
fn height_never_changes() {
    // A position has only the two directions of the tank floor, so there is no height to change.
    let mut scene = Scene::open_water();
    let directions = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    for (x, y) in directions {
        scene.put(ONE, Octopus, HERE);
        scene.keep(ONE, swim(Direction { x, y }.full()), seconds(1));
        let Point { x: to_x, y: to_y } = scene.creature(ONE).position;
        assert_eq!(((to_x - HERE.x).signum(), (to_y - HERE.y).signum()), (x, y));
    }
}

// Scenario: Eating does not change size
#[test]
fn eating_does_not_change_size() {
    // Two creatures touch when their centers are 1 body length apart, so each is that wide.
    let touch_at_one_body = |scene: &Scene| {
        let from = scene.creature(ONE).position;
        let limit = i64::from(BITE_REACH + BODY);
        let edge = point(from.x + limit as i32, from.y);
        let mut probe = scene.clone();
        probe.round.creatures[ONE].bite_ready_at = 0;
        probe.put(THREE, Octopus, edge);
        probe.act(ONE, aim(Direction::RIGHT));
        let reached = probe.condition(THREE) == Hurt;
        probe.round.creatures[ONE].bite_ready_at = 0;
        probe.put(THREE, Octopus, point(edge.x + 1, edge.y));
        probe.act(ONE, aim(Direction::RIGHT));
        reached && probe.condition(THREE) == Healthy
    };
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    assert!(touch_at_one_body(&scene));
    scene.put_as(TWO, Octopus, right_of(HERE, 5), Weakened);
    scene.act(ONE, tap());
    assert!(scene.was_eaten(TWO));
    scene.wait(seconds(3));
    assert!(scene.creature(TWO).in_play());
    assert!(touch_at_one_body(&scene));
}

// Scenario: Creatures swim through each other
#[test]
fn creatures_swim_through_each_other() {
    let mut scene = Scene::open_water();
    let apart = right_of(HERE, 20);
    scene.put(ONE, Octopus, HERE);
    scene.put(TWO, Shark, apart);
    for _ in 0..seconds(2) {
        scene.act_together(&[(ONE, swim(Direction::RIGHT)), (TWO, swim(Direction::LEFT))]);
    }
    let steps = seconds(2) as i32;
    assert_eq!(
        scene.creature(ONE).position.x,
        HERE.x + OCTOPUS_SPEED * steps
    );
    assert_eq!(
        scene.creature(TWO).position.x,
        apart.x - SHARK_SPEED * steps
    );
}

// Scenario: Parked shark does not trap an octopus
#[test]
fn parked_shark_does_not_trap_an_octopus() {
    let mut scene = Scene::fishtank();
    let opening = scene.tank.opening(Opening::First);
    scene.put(ONE, Octopus, point(opening.x + BODY, opening.y));
    scene.put(TWO, Shark, point(opening.x - RADIUS, opening.y));
    assert!(scene.tank.inside_gap(scene.creature(ONE).position));
    scene.keep(ONE, swim(Direction::LEFT), seconds(1));
    assert_eq!(scene.creature(ONE).position.x, opening.x + BODY - 3 * BODY);
}

// Scenario: Octopus hides beside cover
#[test]
fn octopus_hides_beside_cover() {
    let mut scene = beside_plant(10);
    scene.act(ONE, special());
    assert!(scene.creature(ONE).hidden);
}

// Scenario: Octopus cannot hide in the open
#[test]
fn octopus_cannot_hide_in_the_open() {
    let mut scene = beside_plant(11);
    scene.act(ONE, special());
    assert!(!scene.creature(ONE).hidden);
    assert!(scene.creature(ONE).special_ready_at <= scene.now());
}

// Scenario: Octopus cannot hide while swimming
#[test]
fn octopus_cannot_hide_while_swimming() {
    let mut scene = beside_plant(5);
    let both = Action {
        swim: Direction::UP,
        ..special()
    };
    scene.act(ONE, both);
    assert!(!scene.creature(ONE).hidden);
    scene.act(ONE, special());
    assert!(scene.creature(ONE).hidden);
}

// Scenario: Octopus stays hidden without a limit
#[test]
fn octopus_stays_hidden_without_a_limit() {
    let mut scene = beside_plant(5);
    scene.act(ONE, special());
    scene.wait(seconds(60));
    assert!(scene.creature(ONE).hidden);
    scene.act(ONE, special());
    assert!(scene.creature(ONE).hidden);
}

// Scenario: Swimming reveals the octopus
#[test]
fn swimming_reveals_the_octopus() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.act(ONE, swim(Direction::RIGHT));
    assert!(!scene.creature(ONE).hidden);
}

// Scenario: Missed ambush reveals the octopus
#[test]
fn missed_ambush_reveals_the_octopus() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.act(ONE, tap());
    assert!(!scene.creature(ONE).hidden);
}

// Scenario: Charge reveals the octopus
#[test]
fn charge_reveals_the_octopus() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, right_of(HERE, 20));
    scene.put(TWO, Shark, HERE);
    scene.act(TWO, special());
    scene.wait(CHARGE_STEPS);
    assert_eq!(scene.condition(ONE), Hurt);
    assert!(!scene.creature(ONE).hidden);
}

/// An octopus beside cover that was revealed by a missed bite. Returns when that happened.
fn revealed_beside_plant() -> (Scene, u32) {
    let mut scene = beside_plant(5);
    scene.act(ONE, special());
    let revealed = scene.now();
    scene.act(ONE, tap());
    assert!(!scene.creature(ONE).hidden);
    (scene, revealed)
}

// Scenario: Octopus cannot hide again at 2.9 seconds
#[test]
fn octopus_cannot_hide_again_at_2_9_seconds() {
    let (mut scene, revealed) = revealed_beside_plant();
    scene.wait_until(revealed + tenths(29));
    scene.act(ONE, special());
    assert!(!scene.creature(ONE).hidden);
}

// Scenario: Octopus can hide again at 3 seconds
#[test]
fn octopus_can_hide_again_at_3_seconds() {
    let (mut scene, revealed) = revealed_beside_plant();
    scene.wait_until(revealed + seconds(3));
    scene.act(ONE, special());
    assert!(scene.creature(ONE).hidden);
}

// Scenario: Shimmer shows at 3 body lengths
#[test]
fn shimmer_shows_at_3_body_lengths() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_hidden(TWO, right_of(HERE, 30));
    assert_eq!(scene.known_by(ONE).shimmers, [right_of(HERE, 30)]);
}

// Scenario: Nothing shows beyond 3 body lengths
#[test]
fn nothing_shows_beyond_3_body_lengths() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    let without = scene.known_by(ONE);
    scene.put_hidden(TWO, right_of(HERE, 31));
    assert_eq!(scene.known_by(ONE), without);
}

// Scenario: Octopus player sees their own hidden creature
#[test]
fn octopus_player_sees_their_own_hidden_creature() {
    let mut scene = beside_plant(5);
    scene.act(ONE, special());
    let own = scene.known_by(ONE).own;
    assert_eq!(own.position, HERE);
    assert!(own.hidden, "the screen can show the sign that it is hidden");
}

// Scenario: Charge cannot be steered
#[test]
fn charge_cannot_be_steered() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.act(ONE, special());
    scene.keep(ONE, swim(Direction::UP), CHARGE_STEPS - 1);
    assert_eq!(
        scene.creature(ONE).position,
        point(HERE.x + 5 * BODY, HERE.y)
    );
    assert_eq!(scene.creature(ONE).charge, None);
}

// Scenario: Charge stops at the first creature
#[test]
fn charge_stops_at_the_first_creature() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 30));
    scene.put(THREE, Octopus, right_of(HERE, 15));
    scene.act(ONE, special());
    scene.wait(CHARGE_STEPS);
    assert_eq!(scene.condition(THREE), Hurt);
    assert_eq!(scene.condition(TWO), Healthy);
    assert!(scene.creature(ONE).position.x < right_of(HERE, 15).x);
}

/// Charges at a creature 2 body lengths away and returns the step in which it connected.
fn charge_at(scene: &mut Scene, target: usize) -> u32 {
    scene.put(ONE, Shark, HERE);
    scene.act(ONE, special());
    while scene.creature(ONE).charge.is_some() {
        scene.wait(1);
    }
    let gap = scene.creature(target).position.x - scene.creature(ONE).position.x;
    assert!(gap <= BODY, "the charge reached its target");
    scene.now() - 1
}

// Scenario: Charge weakens a Hurt creature
#[test]
fn charge_weakens_a_hurt_creature() {
    let mut scene = Scene::open_water();
    scene.put_as(TWO, Octopus, right_of(HERE, 20), Hurt);
    charge_at(&mut scene, TWO);
    assert_eq!(scene.condition(TWO), Weakened);
}

// Scenario: Charge does not eat a Weakened creature
#[test]
fn charge_does_not_eat_a_weakened_creature() {
    let mut scene = Scene::open_water();
    scene.put_as(TWO, Octopus, right_of(HERE, 20), Weakened);
    scene.wait(seconds(4));
    charge_at(&mut scene, TWO);
    assert_eq!(scene.condition(TWO), Weakened);
    scene.wait(seconds(5) - 1);
    assert_eq!(scene.condition(TWO), Weakened);
    scene.wait(1);
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Charge does nothing to a protected creature
#[test]
fn charge_does_nothing_to_a_protected_creature() {
    let mut scene = Scene::open_water();
    scene.put(TWO, Octopus, right_of(HERE, 20)).protected_until = seconds(2);
    charge_at(&mut scene, TWO);
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Charge is unavailable at 7.9 seconds
#[test]
fn charge_is_unavailable_at_7_9_seconds() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    let first = scene.now();
    scene.act(ONE, special());
    scene.wait_until(first + tenths(79));
    let remaining = scene.creature(ONE).special_ready_at - scene.now();
    scene.act(ONE, special());
    assert_eq!(scene.creature(ONE).charge, None);
    assert_eq!(remaining, tenths(1));
    assert_eq!(scene.creature(ONE).special_ready_at, first + seconds(8));
}

// Scenario: Charge is available at 8 seconds
#[test]
fn charge_is_available_at_8_seconds() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    let first = scene.now();
    scene.act(ONE, special());
    scene.wait_until(first + seconds(8));
    scene.act(ONE, special());
    assert!(scene.creature(ONE).charge.is_some());
}

/// A shark that has just charged into the top of the wreck. Returns when it was stunned.
fn stunned_shark() -> (Scene, u32) {
    let mut scene = Scene::fishtank();
    let wreck = scene.tank.layout.wreck;
    let place = point(15 * BODY, wreck.min.y - 2 * BODY);
    scene.put(ONE, Shark, place).facing = Direction::DOWN;
    scene.act(ONE, special());
    while !scene.events.contains(&Event::Stunned { shark: ONE }) {
        scene.wait(1);
    }
    let stunned = scene.now() - 1;
    scene.put(TWO, Octopus, right_of(scene.creature(ONE).position, 5));
    (scene, stunned)
}

// Scenario: Stunned shark cannot act
#[test]
fn stunned_shark_cannot_act() {
    let (mut scene, stunned) = stunned_shark();
    scene.wait_until(stunned + tenths(9));
    let before = scene.creature(ONE).position;
    let both = Action {
        swim: Direction::LEFT,
        ..tap()
    };
    scene.act(ONE, both);
    assert_eq!(scene.creature(ONE).position, before);
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Stun ends after 1 second
#[test]
fn stun_ends_after_1_second() {
    let (mut scene, stunned) = stunned_shark();
    scene.wait_until(stunned + seconds(1));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Stunned shark can be bitten
#[test]
fn stunned_shark_can_be_bitten() {
    let (mut scene, stunned) = stunned_shark();
    scene.wait_until(stunned + tenths(5));
    scene.act(TWO, tap());
    assert_eq!(scene.condition(ONE), Hurt);
}

// Scenario: Swimming into the wreck does not stun
#[test]
fn swimming_into_the_wreck_does_not_stun() {
    let mut scene = Scene::fishtank();
    let wreck = scene.tank.layout.wreck;
    scene.put(ONE, Shark, point(15 * BODY, wreck.min.y - BODY));
    scene.keep(ONE, swim(Direction::DOWN), seconds(1));
    let place = scene.creature(ONE).position;
    assert!((0..SHARK_SPEED).contains(&(wreck.min.y - RADIUS - place.y)));
    scene.put(TWO, Octopus, right_of(place, 5));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Charging into the tank wall does not stun
#[test]
fn charging_into_the_tank_wall_does_not_stun() {
    let mut scene = Scene::fishtank();
    scene.put(ONE, Shark, point(15 * BODY, 2 * BODY)).facing = Direction::UP;
    scene.act(ONE, special());
    while scene.creature(ONE).charge.is_some() {
        scene.wait(1);
    }
    let at_wall = scene.creature(ONE).position;
    assert_eq!(at_wall.y, RADIUS);
    scene.act(ONE, swim(Direction::RIGHT));
    assert_eq!(scene.creature(ONE).position.x, at_wall.x + SHARK_SPEED);
}
