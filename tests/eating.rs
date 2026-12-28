//! Scenarios from `specs/eating/spec.md`.

use rules::geometry::{Direction, point};
use rules::round::{Event, within};
use rules::tuning::BODY;
use scenarios::*;

const ONE: usize = 0;
const TWO: usize = 1;
const THREE: usize = 2;
const FOUR: usize = 3;

// Scenario: Reach is measured from edges, not centers
#[test]
fn reach_is_measured_from_edges_not_centers() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Shark, point(HERE.x + 2 * BODY, HERE.y));
    assert!(within(HERE, scene.creature(TWO).position, BODY));
    assert!(!within(HERE, scene.creature(TWO).position, BODY - 1));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Overlapping creatures are 0 apart
#[test]
fn overlapping_creatures_are_0_apart() {
    assert!(within(HERE, point(HERE.x + BODY / 2, HERE.y), 0));
    assert!(within(HERE, right_of(HERE, 0), 0), "touching");
    assert!(!within(HERE, point(HERE.x + BODY + 1, HERE.y), 0));
}

// Scenario: Bite connects at exactly 1 body length
#[test]
fn bite_connects_at_exactly_1_body_length() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 10));
    scene.act(ONE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Bite misses beyond its reach
#[test]
fn bite_misses_beyond_its_reach() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 11));
    scene.act(ONE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Three normal bites eat a Healthy creature
#[test]
fn three_normal_bites_eat_a_healthy_creature() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 5));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Hurt);
    scene.wait_until(seconds(1));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Weakened);
    scene.wait_until(seconds(2));
    scene.act(ONE, tap());
    assert!(scene.was_eaten(TWO));
}

// Scenario: Two simultaneous bites do not eat a Hurt creature
#[test]
fn two_simultaneous_bites_do_not_eat_a_hurt_creature() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, left_of(HERE, 5));
    scene.put(TWO, Shark, right_of(HERE, 5));
    scene.put_as(THREE, Octopus, HERE, Hurt);
    scene.act_together(&[(ONE, aim(Direction::RIGHT)), (TWO, aim(Direction::LEFT))]);
    assert_eq!(scene.condition(THREE), Weakened);
}

// Scenario: Ambush weakens a Healthy creature
#[test]
fn ambush_weakens_a_healthy_creature() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.put(TWO, Shark, right_of(HERE, 5));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Weakened);
}

// Scenario: Ambush weakens a Hurt creature without eating it
#[test]
fn ambush_weakens_a_hurt_creature_without_eating_it() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.put_as(TWO, Shark, right_of(HERE, 5), Hurt);
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Weakened);
}

// Scenario: Ambush eats a creature that was already Weakened
#[test]
fn ambush_eats_a_creature_that_was_already_weakened() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.put_as(TWO, Shark, right_of(HERE, 5), Weakened);
    scene.act(ONE, tap());
    assert!(scene.was_eaten(TWO));
    assert_eq!(scene.creature(ONE).score, 1);
}

// Scenario: Second octopus bite after revealing is a normal bite
#[test]
fn second_octopus_bite_after_revealing_is_a_normal_bite() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.put(TWO, Shark, right_of(HERE, 5));
    scene.put(THREE, Shark, left_of(HERE, 5));
    let ambush = scene.now();
    scene.act(ONE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(TWO), Weakened);
    scene.wait_until(ambush + seconds(1));
    scene.act(ONE, aim(Direction::LEFT));
    assert_eq!(scene.condition(THREE), Hurt);
}

// Scenario: Bite pressed during the pause is ignored
#[test]
fn bite_pressed_during_the_pause_is_ignored() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 5));
    let first = scene.now();
    scene.act(ONE, aim(Direction::LEFT));
    scene.wait_until(first + tenths(9));
    let remaining = scene.creature(ONE).bite_ready_at - scene.now();
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Healthy);
    assert_eq!(remaining, tenths(1));
    assert_eq!(scene.creature(ONE).bite_ready_at, first + seconds(1));
}

// Scenario: Bite works when the pause ends
#[test]
fn bite_works_when_the_pause_ends() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 5));
    let first = scene.now();
    scene.act(ONE, aim(Direction::LEFT));
    scene.wait_until(first + seconds(1));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Missed bite still starts the pause
#[test]
fn missed_bite_still_starts_the_pause() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    let first = scene.now();
    scene.act(ONE, tap());
    scene.wait_until(first + tenths(5));
    scene.put(TWO, Octopus, right_of(HERE, 5));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Weakened creature has not recovered at 4.9 seconds
#[test]
fn weakened_creature_has_not_recovered_at_4_9_seconds() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.put(TWO, Shark, right_of(HERE, 5));
    scene.act(ONE, tap());
    scene.wait(tenths(49));
    assert_eq!(scene.condition(TWO), Weakened);
}

// Scenario: Weakened creature recovers fully in two steps
#[test]
fn weakened_creature_recovers_fully_in_two_steps() {
    let mut scene = Scene::open_water();
    scene.put_hidden(ONE, HERE);
    scene.put(TWO, Shark, right_of(HERE, 5));
    scene.act(ONE, tap());
    scene.wait(seconds(5) - 1);
    assert_eq!(scene.condition(TWO), Weakened);
    scene.wait(1);
    assert_eq!(scene.condition(TWO), Hurt);
    scene.wait(seconds(5) - 1);
    assert_eq!(scene.condition(TWO), Hurt);
    scene.wait(1);
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Another hit restarts recovery
#[test]
fn another_hit_restarts_recovery() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 5));
    let first = scene.now();
    scene.act(ONE, tap());
    scene.wait_until(first + seconds(4));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Weakened);
    scene.wait(seconds(5) - 1);
    assert_eq!(scene.condition(TWO), Weakened);
    scene.wait(1);
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Healthy creature does not recover further
#[test]
fn healthy_creature_does_not_recover_further() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    let before = *scene.creature(ONE);
    scene.wait(seconds(5) + 1);
    assert_eq!(*scene.creature(ONE), before);
}

// Scenario: Tap prefers a Weakened creature over a nearer one
#[test]
fn tap_prefers_a_weakened_creature_over_a_nearer_one() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, left_of(HERE, 4));
    scene.put_as(THREE, Octopus, right_of(HERE, 9), Weakened);
    scene.act(ONE, tap());
    assert!(scene.was_eaten(THREE));
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Tap picks the nearest when none are Weakened
#[test]
fn tap_picks_the_nearest_when_none_are_weakened() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, Octopus, right_of(HERE, 9), Hurt);
    scene.put(THREE, Octopus, left_of(HERE, 4));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(THREE), Hurt);
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Tap picks the nearest of two Weakened creatures
#[test]
fn tap_picks_the_nearest_of_two_weakened_creatures() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, Octopus, right_of(HERE, 8), Weakened);
    scene.put_as(THREE, Octopus, left_of(HERE, 5), Weakened);
    scene.act(ONE, tap());
    assert!(scene.was_eaten(THREE));
    assert_eq!(scene.condition(TWO), Weakened);
}

// Scenario: Tap settles equal distances by line-up order
#[test]
fn tap_settles_equal_distances_by_line_up_order() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(FOUR, Octopus, left_of(HERE, 5));
    scene.put(TWO, Octopus, right_of(HERE, 5));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Hurt);
    assert_eq!(scene.condition(FOUR), Healthy);
}

// Scenario: Tap never targets a hidden octopus
#[test]
fn tap_never_targets_a_hidden_octopus() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_hidden(TWO, right_of(HERE, 5));
    scene.act(ONE, tap());
    assert!(scene.creature(TWO).hidden);
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Aimed bite overrides the tap choice
#[test]
fn aimed_bite_overrides_the_tap_choice() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, Octopus, left_of(HERE, 5), Weakened);
    scene.put(THREE, Octopus, right_of(HERE, 5));
    scene.act(ONE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(THREE), Hurt);
    assert_eq!(scene.condition(TWO), Weakened);
}

// Scenario: Aimed bite hits a hidden octopus
#[test]
fn aimed_bite_hits_a_hidden_octopus() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_hidden(TWO, left_of(HERE, 5));
    scene.act(ONE, aim(Direction::LEFT));
    assert_eq!(scene.condition(TWO), Hurt);
    assert!(!scene.creature(TWO).hidden);
}

// Scenario: Aimed bite at empty water hits nobody
#[test]
fn aimed_bite_at_empty_water_hits_nobody() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, left_of(HERE, 5));
    scene.act(ONE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Marker moves when a nearer creature arrives
#[test]
fn marker_moves_when_a_nearer_creature_arrives() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 9));
    assert_eq!(scene.marker(ONE), Some(TWO));
    scene.put(THREE, Octopus, left_of(HERE, 5));
    assert_eq!(scene.marker(ONE), Some(THREE));
}

// Scenario: Marker does not reveal a hidden octopus
#[test]
fn marker_does_not_reveal_a_hidden_octopus() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_hidden(TWO, right_of(HERE, 5));
    assert_eq!(scene.marker(ONE), None);
}

// Scenario: Marker skips a protected creature
#[test]
fn marker_skips_a_protected_creature() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, left_of(HERE, 4)).protected_until = seconds(2);
    scene.put(THREE, Octopus, right_of(HERE, 9));
    assert_eq!(scene.marker(ONE), Some(THREE));
}

// Scenario: Two Weakened creatures eat each other
#[test]
fn two_weakened_creatures_eat_each_other() {
    let mut scene = Scene::open_water();
    scene.put_as(ONE, Shark, HERE, Weakened);
    scene.put_as(TWO, Octopus, right_of(HERE, 5), Weakened);
    scene.act_together(&[(ONE, tap()), (TWO, tap())]);
    for creature in [ONE, TWO] {
        assert!(scene.was_eaten(creature));
        assert_eq!(scene.creature(creature).score, 1);
    }
}

// Scenario: Closer biter is credited for a shared target
#[test]
fn closer_biter_is_credited_for_a_shared_target() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, right_of(HERE, 8));
    scene.put(TWO, Shark, left_of(HERE, 4));
    scene.put_as(THREE, Octopus, HERE, Weakened);
    scene.act_together(&[(ONE, tap()), (TWO, tap())]);
    assert!(scene.was_eaten(THREE));
    assert_eq!(scene.creature(TWO).score, 1);
    assert_eq!(scene.creature(ONE).score, 0);
}

// Scenario: Line-up order settles equally close biters
#[test]
fn line_up_order_settles_equally_close_biters() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, right_of(HERE, 5));
    scene.put(THREE, Shark, left_of(HERE, 5));
    scene.put_as(TWO, Octopus, HERE, Weakened);
    scene.act_together(&[(ONE, tap()), (THREE, tap())]);
    assert!(scene.was_eaten(TWO));
    assert_eq!(scene.creature(ONE).score, 1);
    assert_eq!(scene.creature(THREE).score, 0);
}

/// Creature one eats creature two at this moment.
fn eat(scene: &mut Scene, eaten: rules::round::Species) {
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, eaten, right_of(HERE, 5), Weakened);
    scene.act(ONE, tap());
    assert!(scene.was_eaten(TWO));
}

// Scenario: Eaten creature cannot act while waiting
#[test]
fn eaten_creature_cannot_act_while_waiting() {
    let mut scene = Scene::open_water();
    let eaten_at = scene.now();
    eat(&mut scene, Octopus);
    scene.put(THREE, Shark, right_of(right_of(HERE, 5), 5));
    scene.wait_until(eaten_at + tenths(29));
    let before = *scene.creature(TWO);
    let everything = rules::round::Action {
        swim: Direction::RIGHT,
        special: true,
        ..tap()
    };
    scene.act(TWO, everything);
    assert_eq!(*scene.creature(TWO), before);
    assert!(scene.was_eaten(TWO));
    assert_eq!(scene.condition(THREE), Healthy);
}

// Scenario: Eaten creature returns at 3 seconds
#[test]
fn eaten_creature_returns_at_3_seconds() {
    let mut scene = Scene::open_water();
    eat(&mut scene, Octopus);
    scene.wait(seconds(3) - 1);
    assert!(scene.was_eaten(TWO));
    scene.wait(1);
    assert!(scene.creature(TWO).in_play());
    assert!(scene.events.contains(&Event::Returned { creature: TWO }));
}

/// Leaves only two spawn points, numbered 1 and 2 in the spec, and returns where TWO comes back.
fn return_place(scene: &mut Scene) -> rules::geometry::Point {
    eat(scene, Octopus);
    scene.wait(seconds(3));
    scene.creature(TWO).position
}

// Scenario: Respawn uses the emptiest spawn point
#[test]
fn respawn_uses_the_emptiest_spawn_point() {
    let mut scene = Scene::open_water();
    let crowded = point(20 * BODY, 90 * BODY);
    let empty = point(40 * BODY, 90 * BODY);
    scene.tank.layout.spawn_points = vec![crowded, empty];
    scene.put(THREE, Shark, right_of(crowded, 20));
    scene.put(FOUR, Shark, right_of(empty, 90));
    assert_eq!(return_place(&mut scene), empty);
}

// Scenario: Equal spawn points use the lowest number
#[test]
fn equal_spawn_points_use_the_lowest_number() {
    let mut scene = Scene::open_water();
    let near = point(HERE.x, HERE.y + 2 * BODY);
    let second = point(HERE.x - 25 * BODY, HERE.y);
    let fifth = point(HERE.x + 25 * BODY, HERE.y);
    scene.tank.layout.spawn_points = vec![near, second, near, near, fifth, near];
    assert_eq!(return_place(&mut scene), second);
}

// Scenario: Returning shark is fully reset but keeps its score
#[test]
fn returning_shark_is_fully_reset_but_keeps_its_score() {
    let mut scene = Scene::open_water();
    scene.put(TWO, Shark, right_of(HERE, 5)).score = 2;
    scene.act(TWO, special());
    let charged_at = 0;
    scene.wait_until(charged_at + seconds(1));
    scene.put(ONE, Shark, left_of(scene.creature(TWO).position, 5));
    scene.round.creatures[TWO].condition = Weakened;
    scene.act(ONE, tap());
    assert!(scene.was_eaten(TWO));
    scene.wait(seconds(3));
    let shark = *scene.creature(TWO);
    assert_eq!(scene.condition(TWO), Healthy);
    assert_eq!(shark.score, 2);
    scene.act(TWO, special());
    assert!(scene.events.contains(&Event::Charged { shark: TWO }));
}

/// Creature two has just returned, with creature three in reach. Returns when it came back.
fn just_returned(scene: &mut Scene) -> u32 {
    eat(scene, Octopus);
    scene.wait(seconds(3));
    let place = scene.creature(TWO).position;
    scene.put(THREE, Shark, left_of(place, 5));
    scene.now() - 1
}

// Scenario: Protected creature ignores a bite
#[test]
fn protected_creature_ignores_a_bite() {
    let mut scene = Scene::open_water();
    let returned = just_returned(&mut scene);
    scene.wait_until(returned + tenths(19));
    scene.act(THREE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(TWO), Healthy);
}

// Scenario: Protection ends after 2 seconds
#[test]
fn protection_ends_after_2_seconds() {
    let mut scene = Scene::open_water();
    let returned = just_returned(&mut scene);
    scene.wait_until(returned + seconds(2));
    scene.act(THREE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Attacking ends protection early
#[test]
fn attacking_ends_protection_early() {
    let mut scene = Scene::open_water();
    let returned = just_returned(&mut scene);
    scene.wait_until(returned + tenths(5));
    scene.act(TWO, aim(Direction::RIGHT));
    scene.wait_until(returned + tenths(6));
    scene.act(THREE, aim(Direction::RIGHT));
    assert_eq!(scene.condition(TWO), Hurt);
}

// Scenario: Round start gives no protection
#[test]
fn round_start_gives_no_protection() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put(TWO, Octopus, right_of(HERE, 5));
    scene.wait_until(tenths(1));
    scene.act(ONE, tap());
    assert_eq!(scene.condition(TWO), Hurt);
}
