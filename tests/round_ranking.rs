//! Scenarios from `specs/round-ranking/spec.md`. Screens are tested in `client.rs`.

use rules::game::{Game, PLAYER};
use rules::ranking::{Standing, Title, ranking};
use rules::round::{Creature, Species};
use rules::tuning::ROUND_LENGTH;
use scenarios::*;

const ONE: usize = 0;
const TWO: usize = 1;
const THREE: usize = 2;

// Scenario: Picking a creature starts the round
#[test]
fn picking_a_creature_starts_the_round() {
    let game = Game::start(Shark, 7);
    assert_eq!(game.round.creatures[PLAYER].species, Shark);
    assert_eq!(game.knowledge(PLAYER).steps_left, seconds(3 * 60));
    let creatures = game.round.creatures;
    for creature in creatures {
        let fresh = Creature::new(creature.species, creature.position, creature.facing);
        assert_eq!(creature, fresh, "Healthy, 0 points and ready");
        assert!(game.tank.layout.spawn_points.contains(&creature.position));
        let sharing = creatures
            .iter()
            .filter(|other| other.position == creature.position);
        assert_eq!(sharing.count(), 1);
    }
}

fn bots(player: Species) -> (usize, usize) {
    let game = Game::start(player, 7);
    let count = |species: Species| {
        (0..6)
            .filter(|index| game.bots[*index].is_some())
            .filter(|index| game.round.creatures[*index].species == species)
            .count()
    };
    (count(Octopus), count(Shark))
}

// Scenario: Octopus player gets a balanced line-up
#[test]
fn octopus_player_gets_a_balanced_line_up() {
    assert_eq!(bots(Octopus), (2, 3));
}

// Scenario: Shark player gets a balanced line-up
#[test]
fn shark_player_gets_a_balanced_line_up() {
    assert_eq!(bots(Shark), (3, 2));
}

/// Bites a Weakened target at this step of the round.
fn final_bite_at(step: u32) -> Scene {
    let mut scene = Scene::open_water();
    scene.round.step = step;
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, Octopus, right_of(HERE, 5), Weakened);
    scene.act(ONE, tap());
    scene
}

// Scenario: Final bite just before the end counts
#[test]
fn final_bite_just_before_the_end_counts() {
    let scene = final_bite_at(ROUND_LENGTH - tenths(1));
    assert_eq!(scene.creature(ONE).score, 1);
}

// Scenario: Final bite exactly at the end does not count
#[test]
fn final_bite_exactly_at_the_end_does_not_count() {
    let scene = final_bite_at(ROUND_LENGTH);
    assert!(scene.round.is_over());
    assert_eq!(scene.creature(ONE).score, 0);
    assert_eq!(scene.condition(TWO), Weakened);
}

// Scenario: Waiting creature is still ranked
#[test]
fn waiting_creature_is_still_ranked() {
    let mut scene = Scene::open_water();
    scene.round.step = ROUND_LENGTH - seconds(1);
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, Octopus, right_of(HERE, 5), Weakened);
    scene.round.creatures[TWO].score = 2;
    scene.act(ONE, tap());
    scene.wait_until(ROUND_LENGTH);
    assert!(scene.round.is_over() && scene.was_eaten(TWO));
    let standings = ranking(&scene.round);
    assert!(
        standings
            .iter()
            .any(|one| one.creature == TWO && one.score == 2)
    );
}

// Scenario: Only the final biter scores
#[test]
fn only_the_final_biter_scores() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, left_of(HERE, 5));
    scene.put(TWO, Shark, right_of(HERE, 5));
    scene.put(THREE, Octopus, HERE);
    scene.act(ONE, aim(rules::geometry::Direction::RIGHT));
    scene.wait_until(seconds(1));
    scene.act(ONE, aim(rules::geometry::Direction::RIGHT));
    assert_eq!(scene.condition(THREE), Weakened);
    scene.act(TWO, tap());
    assert!(scene.was_eaten(THREE));
    assert_eq!(
        (scene.creature(ONE).score, scene.creature(TWO).score),
        (0, 1)
    );
}

// Scenario: Eating the same creature twice scores twice
#[test]
fn eating_the_same_creature_twice_scores_twice() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, Octopus, right_of(HERE, 5), Weakened);
    scene.act(ONE, tap());
    scene.wait(seconds(3));
    assert!(scene.creature(TWO).in_play());
    let place = scene.creature(ONE).position;
    scene.put_as(TWO, Octopus, right_of(place, 5), Weakened);
    scene.act(ONE, tap());
    assert_eq!(scene.creature(ONE).score, 2);
}

// Scenario: Being eaten does not lower a score
#[test]
fn being_eaten_does_not_lower_a_score() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_as(TWO, Octopus, right_of(HERE, 5), Weakened);
    scene.round.creatures[TWO].score = 3;
    scene.act(ONE, tap());
    assert!(scene.was_eaten(TWO));
    assert_eq!(scene.creature(TWO).score, 3);
}

/// Ranks six creatures given as (score, times eaten, second of play the score was reached).
fn ranked(results: [(u32, u32, u32); 6]) -> Vec<Standing> {
    let mut scene = Scene::open_water();
    for (creature, (score, eaten, reached)) in scene.round.creatures.iter_mut().zip(results) {
        creature.score = score;
        creature.times_eaten = eaten;
        creature.score_reached_at = seconds(reached);
    }
    ranking(&scene.round)
}

fn rank_of(standings: &[Standing], creature: usize) -> usize {
    let found = standings.iter().find(|one| one.creature == creature);
    found.expect("every creature is ranked").rank
}

const LAST: (u32, u32, u32) = (0, 9, 0);

// Scenario: Higher score ranks higher
#[test]
fn higher_score_ranks_higher() {
    let standings = ranked([(3, 0, 10), (4, 5, 170), LAST, LAST, LAST, LAST]);
    assert_eq!((rank_of(&standings, TWO), rank_of(&standings, ONE)), (1, 2));
}

// Scenario: Fewer times eaten breaks a tied score
#[test]
fn fewer_times_eaten_breaks_a_tied_score() {
    let standings = ranked([(3, 2, 10), (3, 1, 170), LAST, LAST, LAST, LAST]);
    assert_eq!((rank_of(&standings, TWO), rank_of(&standings, ONE)), (1, 2));
}

// Scenario: Earlier score breaks a remaining tie
#[test]
fn earlier_score_breaks_a_remaining_tie() {
    let standings = ranked([(3, 1, 130), (3, 1, 100), LAST, LAST, LAST, LAST]);
    assert_eq!((rank_of(&standings, TWO), rank_of(&standings, ONE)), (1, 2));
}

// Scenario: Two creatures share a rank
#[test]
fn two_creatures_share_a_rank() {
    let standings = ranked([
        (5, 0, 9),
        (3, 1, 100),
        (3, 1, 100),
        (2, 0, 9),
        (1, 0, 9),
        LAST,
    ]);
    let ranks: Vec<usize> = standings.iter().map(|one| one.rank).collect();
    assert_eq!(ranks, [1, 2, 2, 4, 5, 6]);
}

// Scenario: First and last receive titles
#[test]
fn first_and_last_receive_titles() {
    let standings = ranked([
        (6, 0, 1),
        (5, 0, 1),
        (4, 0, 1),
        (3, 0, 1),
        (2, 0, 1),
        (1, 0, 1),
    ]);
    let shown: Vec<_> = standings.iter().map(|one| (one.rank, one.title)).collect();
    let expected = [
        (1, Some(Title::ApexPredator)),
        (2, None),
        (3, None),
        (4, None),
        (5, None),
        (6, Some(Title::Chum)),
    ];
    assert_eq!(shown, expected);
}

// Scenario: Two creatures share last place
#[test]
fn two_creatures_share_last_place() {
    let standings = ranked([(6, 0, 1), (5, 0, 1), (4, 0, 1), (3, 0, 1), LAST, LAST]);
    let last: Vec<_> = standings[4..]
        .iter()
        .map(|one| (one.rank, one.title))
        .collect();
    assert_eq!(last, [(5, Some(Title::Chum)); 2]);
}

// Scenario: Nobody eats anyone
#[test]
fn nobody_eats_anyone() {
    let mut scene = Scene::open_water();
    scene.wait_until(ROUND_LENGTH);
    let standings = ranking(&scene.round);
    assert_eq!(standings.len(), 6);
    for one in standings {
        assert_eq!((one.rank, one.title), (1, Some(Title::ApexPredator)));
    }
}
