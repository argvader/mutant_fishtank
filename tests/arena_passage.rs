//! Scenarios from `specs/arena-passage/spec.md`.

use rules::geometry::{Direction, Point, point};
use rules::round::Species;
use rules::tank::Opening;
use rules::tuning::*;
use scenarios::*;

const ONE: usize = 0;
const TWO: usize = 1;

/// The tank, with an octopus in the middle of the small gap.
fn octopus_in_gap() -> (Scene, Point) {
    let mut scene = Scene::fishtank();
    let middle = point(15 * BODY, scene.tank.opening(Opening::First).y);
    scene.put(ONE, Octopus, middle);
    (scene, middle)
}

/// An octopus wholly inside, as close to the first opening as it can be, and a shark outside
/// whose edge is 0.5 body lengths away.
fn octopus_near_opening() -> Scene {
    let mut scene = Scene::fishtank();
    let opening = scene.tank.opening(Opening::First);
    let place = point(opening.x + RADIUS, opening.y);
    scene.put(ONE, Octopus, place);
    scene.put(TWO, Shark, left_of(place, 5));
    assert!(scene.tank.inside_gap(place));
    scene
}

// Scenario: Wreck blocks swimming
#[test]
fn wreck_blocks_swimming() {
    let mut scene = Scene::fishtank();
    let wreck = scene.tank.layout.wreck;
    scene.put(ONE, Shark, point(15 * BODY, wreck.min.y - RADIUS));
    scene.keep(ONE, swim(Direction::DOWN), seconds(2));
    assert_eq!(scene.creature(ONE).position.y, wreck.min.y - RADIUS);
}

// Scenario: Tank wall keeps creatures inside
#[test]
fn tank_wall_keeps_creatures_inside() {
    let mut scene = Scene::fishtank();
    let at_wall = point(RADIUS, 13 * BODY);
    scene.put(ONE, Octopus, at_wall);
    scene.keep(ONE, swim(Direction::LEFT), seconds(2));
    assert_eq!(scene.creature(ONE).position, at_wall);
}

// Scenario: Plants can be swum through
#[test]
fn plants_can_be_swum_through() {
    let mut scene = Scene::fishtank();
    let plant = scene.tank.layout.plants[0];
    let start = point(plant.center.x - 2 * BODY, plant.center.y);
    scene.put(ONE, Shark, start);
    scene.keep(ONE, swim(Direction::RIGHT), seconds(1));
    let end = scene.creature(ONE).position;
    assert_eq!(end, point(start.x + SHARK_SPEED * 60, start.y));
}

// Scenario: Bite does not pass through the wreck
#[test]
fn bite_does_not_pass_through_the_wreck() {
    // Around a corner of the wreck, close enough to reach.
    let mut scene = Scene::fishtank();
    let corner = scene.tank.layout.wreck.min;
    let left = point(corner.x - RADIUS, corner.y + 700);
    let above = point(corner.x + 842, corner.y - RADIUS);
    scene.put(ONE, Shark, left);
    scene.put(TWO, Octopus, above);
    let apart = left.rough_distance(above) - BODY;
    assert_eq!(apart, 8 * BODY / 10);
    scene.act(ONE, aim(Direction::toward(left, above)));
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Marker ignores a creature behind a rock
#[test]
fn marker_ignores_a_creature_behind_a_rock() {
    let mut scene = Scene::fishtank();
    let rock = scene.tank.layout.rocks[0];
    // 1.8 body lengths between centers, across the edge of the rock.
    let aside = 700;
    scene.put(
        ONE,
        Shark,
        point(rock.center.x - 900, rock.center.y - aside),
    );
    scene.put(
        TWO,
        Octopus,
        point(rock.center.x + 900, rock.center.y - aside),
    );
    assert_eq!(scene.marker(ONE), None);
    // The same distance apart in open water, it is a target.
    scene.put(ONE, Shark, point(5 * BODY, 2 * BODY));
    scene.put(TWO, Octopus, point(5 * BODY + 1_800, 2 * BODY));
    assert_eq!(scene.marker(ONE), Some(TWO));
}

fn hides_at(place: Point) -> bool {
    let mut scene = Scene::fishtank();
    scene.put(ONE, Octopus, place);
    scene.act(ONE, special());
    scene.creature(ONE).hidden
}

// Scenario: Each kind of cover allows hiding
#[test]
fn each_kind_of_cover_allows_hiding() {
    let tank = Scene::fishtank().tank;
    let room = BODY / 2 + RADIUS;
    let wreck = tank.layout.wreck;
    let rock = tank.layout.rocks[0];
    let plant = tank.layout.plants[2];
    let above = |center: Point, radius: i32| point(center.x, center.y - radius - room);
    assert!(hides_at(point(15 * BODY, wreck.min.y - room)), "the wreck");
    assert!(hides_at(above(rock.center, rock.radius)), "a rock");
    assert!(hides_at(above(plant.center, plant.radius)), "a plant");
}

// Scenario: Tank wall does not allow hiding
#[test]
fn tank_wall_does_not_allow_hiding() {
    assert!(!hides_at(point(RADIUS + BODY / 2, 14 * BODY)));
}

// Scenario: Octopus passes through the small gap
#[test]
fn octopus_passes_through_the_small_gap() {
    let mut scene = Scene::fishtank();
    let second = scene.tank.opening(Opening::Second);
    let start = scene.tank.outside(Opening::First);
    scene.put(ONE, Octopus, start);
    scene.keep(ONE, swim(Direction::RIGHT), seconds(4));
    let end = scene.creature(ONE).position;
    assert_eq!(end.y, second.y);
    assert!(end.x - RADIUS > second.x);
}

// Scenario: Octopus turns back inside the small gap
#[test]
fn octopus_turns_back_inside_the_small_gap() {
    let mut scene = Scene::fishtank();
    let first = scene.tank.opening(Opening::First);
    scene.put(ONE, Octopus, scene.tank.outside(Opening::First));
    scene.keep(ONE, swim(Direction::RIGHT), seconds(1));
    assert!(scene.tank.inside_gap(scene.creature(ONE).position));
    scene.keep(ONE, swim(Direction::LEFT), seconds(1));
    assert!(scene.creature(ONE).position.x + RADIUS < first.x);
}

// Scenario: Shark cannot enter the small gap
#[test]
fn shark_cannot_enter_the_small_gap() {
    let mut scene = Scene::fishtank();
    let opening = scene.tank.opening(Opening::First);
    scene.put(ONE, Shark, scene.tank.outside(Opening::First));
    scene.keep(ONE, swim(Direction::RIGHT), seconds(2));
    assert!(scene.creature(ONE).position.x + RADIUS <= opening.x);
}

// Scenario: Shark charging an opening hits the wreck
#[test]
fn shark_charging_an_opening_hits_the_wreck() {
    let mut scene = Scene::fishtank();
    let opening = scene.tank.opening(Opening::First);
    scene.put(ONE, Shark, point(opening.x - 3 * BODY, opening.y));
    scene.act(ONE, special());
    scene.wait(CHARGE_STEPS);
    let shark = scene.creature(ONE);
    assert_eq!(shark.position.x + RADIUS, opening.x);
    // It touches the wreck after 2.5 body lengths, in the thirteenth step.
    assert_eq!(shark.stunned_until, 12 + seconds(1));
}

// Scenario: Bite cannot reach an octopus inside
#[test]
fn bite_cannot_reach_an_octopus_inside() {
    let mut scene = octopus_near_opening();
    scene.round.creatures[ONE].condition = Weakened;
    scene.act(TWO, aim(Direction::RIGHT));
    assert_eq!(scene.condition(ONE), Weakened);
}

// Scenario: Octopus partly outside can be bitten
#[test]
fn octopus_partly_outside_can_be_bitten() {
    let mut scene = octopus_near_opening();
    let place = scene.creature(ONE).position;
    scene.put_as(ONE, Octopus, point(place.x - 100, place.y), Weakened);
    scene.act(TWO, tap());
    assert!(scene.was_eaten(ONE));
}

// Scenario: Octopus inside cannot bite out
#[test]
fn octopus_inside_cannot_bite_out() {
    let mut scene = octopus_near_opening();
    scene.act(ONE, aim(Direction::LEFT));
    assert_eq!(scene.condition(TWO), Healthy);
    assert!(scene.creature(ONE).bite_ready_at <= scene.now());
}

// Scenario: Octopus recovers inside the small gap
#[test]
fn octopus_recovers_inside_the_small_gap() {
    let mut scene = Scene::fishtank();
    scene.put_as(ONE, Octopus, scene.tank.outside(Opening::First), Weakened);
    scene.keep(ONE, swim(Direction::RIGHT), seconds(1));
    assert!(scene.tank.inside_gap(scene.creature(ONE).position));
    scene.wait_until(seconds(10));
    assert_eq!(scene.condition(ONE), Hurt);
    scene.wait(1);
    assert_eq!(scene.condition(ONE), Healthy);
}

// Scenario: Two octopuses inside cannot hurt each other
#[test]
fn two_octopuses_inside_cannot_hurt_each_other() {
    let (mut scene, middle) = octopus_in_gap();
    scene.put(TWO, Octopus, right_of(middle, 5));
    scene.act_together(&[(ONE, aim(Direction::RIGHT)), (TWO, aim(Direction::LEFT))]);
    assert_eq!(scene.condition(ONE), Healthy);
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Nearby shark sees nothing inside the gap
#[test]
fn nearby_shark_sees_nothing_inside_the_gap() {
    let scene = octopus_near_opening();
    let mut empty = scene.clone();
    empty.round.creatures[ONE].returns_at = Some(seconds(3));
    assert_eq!(scene.known_by(TWO), empty.known_by(TWO));
}

// Scenario: Octopus player sees their outline inside the gap
#[test]
fn octopus_player_sees_their_outline_inside_the_gap() {
    let (scene, middle) = octopus_in_gap();
    let known = scene.known_by(ONE);
    assert!(known.inside_gap);
    assert_eq!(known.own.position, middle);
}

// Scenario: Octopus appears when it starts to leave
#[test]
fn octopus_appears_when_it_starts_to_leave() {
    let mut scene = Scene::fishtank();
    let opening = scene.tank.opening(Opening::Second);
    scene.put(ONE, Octopus, point(opening.x - RADIUS, opening.y));
    scene.put(TWO, Shark, point(opening.x + 4 * BODY, opening.y));
    let sees = |scene: &Scene| {
        scene
            .known_by(TWO)
            .seen
            .iter()
            .any(|seen| seen.index == ONE)
    };
    assert!(!sees(&scene));
    scene.act(ONE, swim(Direction::RIGHT));
    assert!(sees(&scene));
}

// Scenario: Every spawn point is usable by every creature
#[test]
fn every_spawn_point_is_usable_by_every_creature() {
    let mut scene = Scene::fishtank();
    let spawn_points = scene.tank.layout.spawn_points.clone();
    assert!(spawn_points.len() >= 6);
    let directions = [
        Direction::UP,
        Direction::DOWN,
        Direction::LEFT,
        Direction::RIGHT,
    ];
    for place in spawn_points {
        for species in [Species::Octopus, Species::Shark] {
            assert_eq!(scene.tank.blocker(species, place), None);
            let leaves = directions.iter().any(|direction| {
                scene.put(ONE, species, place);
                scene.keep(ONE, swim(*direction), seconds(1));
                scene.creature(ONE).position.rough_distance(place) >= 3 * BODY
            });
            assert!(leaves, "{species:?} can leave {place:?}");
        }
    }
}
