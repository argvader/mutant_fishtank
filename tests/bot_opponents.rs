//! Scenarios from `specs/bot-opponents/spec.md`.

use rules::bots::Bot;
use rules::game::{Game, PLAYER, Recording};
use rules::geometry::{Direction, point};
use rules::pace::Pace;
use rules::ranking::ranking;
use rules::round::{Action, Event, Round, Species};
use rules::tank::Opening;
use rules::tuning::*;
use scenarios::*;

const ONE: usize = 0;
const TWO: usize = 1;
const THREE: usize = 2;

/// Several random inputs, so a test does not pass because of one lucky number.
const SEEDS: std::ops::Range<u64> = 0..200;

/// Asserts that a creature's bot does the same in both situations, for the next second.
fn assert_same_decisions(index: usize, one: &Scene, other: &Scene) {
    for seed in SEEDS {
        let (mut first, mut second) = (Bot::new(seed), Bot::new(seed));
        let (mut one, mut other) = (one.clone(), other.clone());
        for _ in 0..seconds(1) {
            let action = first.decide(&one.known_by(index), &one.tank);
            assert_eq!(action, second.decide(&other.known_by(index), &other.tank));
            one.round.step += 1;
            other.round.step += 1;
        }
    }
}

// Scenario: Five bots join the player
#[test]
fn five_bots_join_the_player() {
    let game = Game::start(Octopus, 1);
    let bots = game.bots.iter().filter(|bot| bot.is_some()).count();
    assert_eq!(bots, 5);
    assert!(game.bots[PLAYER].is_none());
}

// Scenario: Bot continues after being eaten
#[test]
fn bot_continues_after_being_eaten() {
    let mut game = Game::start(Shark, 1);
    game.round.creatures[TWO].returns_at = Some(seconds(3));
    for _ in 0..=seconds(3) {
        game.advance(Action::default());
    }
    assert!(game.round.creatures[TWO].in_play());
    let returned_to = game.round.creatures[TWO].position;
    for _ in 0..seconds(1) {
        game.advance(Action::default());
    }
    assert_ne!(game.round.creatures[TWO].position, returned_to);
}

// Scenario: Bot cannot bite during its pause
#[test]
fn bot_cannot_bite_during_its_pause() {
    let mut game = Game::start(Shark, 1);
    let place = game.round.creatures[TWO].position;
    let action = Action {
        bite: Some(rules::round::Bite::Tap),
        ..Action::default()
    };
    game.round.creatures[TWO].bite_ready_at = tenths(5);
    game.round.creatures[THREE].position = point(place.x, place.y);
    // The bot's action goes through the same rules as a player's.
    let mut actions = [Action::default(); 6];
    actions[TWO] = action;
    let (after, events) = rules::round::advance(&game.round, &game.tank, &actions);
    assert_eq!(after.creatures[THREE].condition, Healthy);
    assert!(!events.contains(&Event::Bit { biter: TWO }));
    // Left to itself, the bot waits for the pause to end.
    while game.round.step < tenths(5) {
        let events = game.advance(Action::default());
        assert!(!events.contains(&Event::Bit { biter: TWO }));
    }
}

// Scenario: Bot scores like a player
#[test]
fn bot_scores_like_a_player() {
    let mut game = Game::start(Shark, 1);
    for (index, creature) in game.round.creatures.iter_mut().enumerate() {
        // Everyone else is far away or waiting to return.
        if index != TWO && index != THREE {
            creature.returns_at = Some(seconds(60));
        }
    }
    let place = game.round.creatures[TWO].position;
    let target = &mut game.round.creatures[THREE];
    target.position = place;
    target.condition = Weakened;
    target.recovers_at = Some(seconds(5));
    target.stunned_until = seconds(5);
    target.bite_ready_at = seconds(5);
    while game.round.creatures[THREE].in_play() {
        game.advance(Action::default());
        assert!(
            game.round.step < seconds(2),
            "the bot bites within 2 seconds"
        );
    }
    assert_eq!(game.round.creatures[TWO].score, 1);
}

// Scenario: Bot shark cannot use the small gap
#[test]
fn bot_shark_cannot_use_the_small_gap() {
    let mut game = Game::start(Octopus, 1);
    let opening = game.tank.opening(Opening::First);
    assert_eq!(game.round.creatures[TWO].species, Shark);
    game.round.creatures[TWO].position = game.tank.outside(Opening::First);
    let mut actions = [Action::default(); 6];
    actions[TWO] = swim(Direction::RIGHT);
    for _ in 0..seconds(2) {
        game.round = rules::round::advance(&game.round, &game.tank, &actions).0;
    }
    assert!(game.round.creatures[TWO].position.x + RADIUS <= opening.x);
    // And in full rounds, no shark is ever inside.
    for _ in 0..seconds(60) {
        game.advance(Action::default());
        for creature in &game.round.creatures {
            let inside = game.tank.inside_gap(creature.position);
            assert!(creature.species == Octopus || !inside);
        }
    }
}

// Scenario: Swapping the player and a bot changes nothing
#[test]
fn swapping_the_player_and_a_bot_changes_nothing() {
    const DECIDER: usize = 4;
    for seed in SEEDS {
        let mut one = Game::start(Shark, seed);
        for _ in 0..seconds(5) {
            one.advance(Action::default());
        }
        let mut other = one.clone();
        other.bots.swap(PLAYER, TWO);
        assert!(one.bots[PLAYER].is_none() && other.bots[TWO].is_none());
        let decide = |game: &mut Game| {
            let known = game.knowledge(DECIDER);
            let bot = game.bots[DECIDER].as_mut().expect("a bot decides");
            bot.decide(&known, &game.tank)
        };
        assert_eq!(decide(&mut one), decide(&mut other));
    }
}

// Scenario: Distant hidden octopus does not affect a bot
#[test]
fn distant_hidden_octopus_does_not_affect_a_bot() {
    for species in [Octopus, Shark] {
        let scene = |tenths: i32| {
            let mut scene = Scene::open_water();
            scene.put(ONE, species, HERE);
            scene.put_hidden(TWO, right_of(HERE, tenths));
            scene
        };
        assert_same_decisions(ONE, &scene(31), &scene(80));
    }
}

// Scenario: Bot may notice a shimmer within range
#[test]
fn bot_may_notice_a_shimmer_within_range() {
    let mut scene = Scene::open_water();
    scene.put(ONE, Shark, HERE);
    scene.put_hidden(TWO, right_of(HERE, 30));
    // `known_by` is exactly what a bot is given.
    assert_eq!(scene.known_by(ONE).shimmers, [right_of(HERE, 30)]);
}

/// A shark bot's view after watching an octopus swim into the first opening.
fn watched_entry(watching: bool) -> Scene {
    let mut scene = Scene::fishtank();
    let outside = scene.tank.outside(Opening::First);
    scene.put(TWO, Octopus, outside);
    let near = point(outside.x - 2 * BODY, outside.y);
    let far = point(25 * BODY, 10 * BODY);
    scene.put(ONE, Shark, if watching { near } else { far });
    scene.keep(TWO, swim(Direction::RIGHT), seconds(1));
    assert!(scene.tank.inside_gap(scene.creature(TWO).position));
    scene
}

// Scenario: Position inside the gap does not affect a bot
#[test]
fn position_inside_the_gap_does_not_affect_a_bot() {
    let scene = watched_entry(true);
    let entry = scene
        .known_by(ONE)
        .saw_entry
        .expect("it saw the octopus enter");
    assert_eq!((entry.octopus, entry.opening), (TWO, Opening::First));
    let at = |opening: Opening, inward: i32| {
        let mut scene = scene.clone();
        let edge = scene.tank.opening(opening);
        scene.round.creatures[TWO].position = point(edge.x + inward, edge.y);
        assert!(scene.tank.inside_gap(scene.creature(TWO).position));
        scene
    };
    let near_first = at(Opening::First, RADIUS);
    let near_second = at(Opening::Second, -RADIUS);
    assert_same_decisions(ONE, &near_first, &near_second);
}

// Scenario: Bot that saw nothing does not know the gap is occupied
#[test]
fn bot_that_saw_nothing_does_not_know_the_gap_is_occupied() {
    let occupied = watched_entry(false);
    assert_eq!(occupied.known_by(ONE).saw_entry, None);
    let mut empty = occupied.clone();
    let elsewhere = point(2 * BODY, 2 * BODY);
    empty.round.creatures[TWO].position = elsewhere;
    assert!(!rules::knowledge::in_sight(
        empty.creature(ONE).position,
        elsewhere
    ));
    assert_same_decisions(ONE, &occupied, &empty);
}

/// Lets a bot decide for this long without anything moving, and counts its bites.
fn bites_in(steps: u32, species: Species, seed: u64, protected: bool) -> usize {
    let mut scene = Scene::open_water();
    scene.put(ONE, species, HERE);
    let target = scene.put(TWO, Shark, right_of(HERE, 5));
    target.protected_until = if protected { steps } else { 0 };
    let mut bot = Bot::new(seed);
    let mut bites = 0;
    for _ in 0..steps {
        let action = bot.decide(&scene.known_by(ONE), &scene.tank);
        bites += usize::from(action.bite.is_some());
        scene.round.step += 1;
    }
    bites
}

// Scenario: Bot bites a creature that stays in reach
#[test]
fn bot_bites_a_creature_that_stays_in_reach() {
    for seed in SEEDS {
        for species in [Octopus, Shark] {
            assert!(bites_in(seconds(2), species, seed, false) >= 1);
        }
    }
}

// Scenario: Bot does not bite a protected creature
#[test]
fn bot_does_not_bite_a_protected_creature() {
    for seed in SEEDS {
        for species in [Octopus, Shark] {
            assert_eq!(bites_in(seconds(1), species, seed, true), 0);
        }
    }
}

/// A full round, with a bot standing in for the player's thumbs.
fn recorded_round() -> (Recording, Round) {
    let (species, seed) = (Octopus, 42);
    let mut game = Game::start(species, seed);
    let mut thumbs = Bot::new(99);
    let mut actions = Vec::new();
    while !game.round.is_over() {
        let action = thumbs.decide(&game.knowledge(PLAYER), &game.tank);
        actions.push(action);
        game.advance(action);
    }
    let recording = Recording {
        species,
        seed,
        actions,
    };
    (recording, game.round)
}

// Scenario: Replaying a round gives the same ranking
#[test]
fn replaying_a_round_gives_the_same_ranking() {
    let (recording, original) = recorded_round();
    assert!(ranking(&original).iter().any(|one| one.score > 0));
    for _ in 0..2 {
        let replayed = recording.replay();
        assert_eq!(replayed, original);
        assert_eq!(ranking(&replayed), ranking(&original));
    }
}

// Scenario: Slower display does not change a round
#[test]
fn slower_display_does_not_change_a_round() {
    let (recording, _) = recorded_round();
    let run = |frames_per_second: u64| {
        let mut game = Game::start(recording.species, recording.seed);
        let mut pace = Pace::default();
        let mut frames = 0;
        while !game.round.is_over() {
            frames += 1;
            for _ in 0..pace.steps(1_000_000 / frames_per_second) {
                let step = game.round.step as usize;
                game.advance(recording.actions.get(step).copied().unwrap_or_default());
            }
        }
        (game.round, frames)
    };
    let (slow, slow_frames) = run(30);
    let (fast, fast_frames) = run(60);
    assert!(fast_frames > slow_frames * 19 / 10);
    assert_eq!(slow, fast);
    assert_eq!(ranking(&slow), ranking(&fast));
}
