//! Scenarios about touch and screens, from `specs/creature-traits/spec.md` and
//! `specs/round-ranking/spec.md`. They run the whole game without a window or graphics chip.

use client::app_without_screen;
use client::bevy::input::touch::{TouchInput, TouchPhase};
use client::bevy::prelude::*;
use client::bevy::time::TimeUpdateStrategy;
use client::bevy::ui::UiGlobalTransform;
use client::bevy::window::{AppLifecycle, PrimaryWindow};
use client::controls::{BITE_BUTTON, SPECIAL_BUTTON};
use client::overlay::{LAST, LEFT, LOST, Mark, Marks, ScoreText, TimeText};
use client::play::Playing;
use client::screens::{Button, ResultRow, Screen, StartLabel};
use client::tank_view::{Body, OwnBubble, Shimmer, TargetRing};
use rules::game::PLAYER;
use rules::geometry::point;
use rules::ranking::ranking;
use rules::round::{Condition, Creature, Species};
use rules::tuning::{BODY, ROUND_LENGTH, seconds};
use scenarios::right_of;
use std::time::Duration;

const OTHER: usize = 1;
const LEFT_THUMB: u64 = 1;
const RIGHT_THUMB: u64 = 2;

struct Phone {
    app: App,
}

impl Phone {
    fn turned_on() -> Phone {
        let mut app = app_without_screen();
        app.finish();
        app.cleanup();
        let mut phone = Phone { app };
        phone.set_frame_time(Duration::from_micros(16_667));
        // Longer than a screen ignores taps after it opens.
        phone.frames(40);
        phone
    }

    /// A round in which nobody else is in play.
    fn in_quiet_round(species: Species) -> Phone {
        let mut phone = Phone::turned_on();
        phone.press(Button::Pick(species));
        phone.press(Button::Start);
        assert_eq!(phone.screen(), Screen::Round);
        for creature in &mut phone.round().creatures[OTHER..] {
            creature.returns_at = Some(u32::MAX);
        }
        phone.round().creatures[PLAYER].position = point(15 * BODY, 15 * BODY);
        phone.frames(1);
        phone
    }

    fn set_frame_time(&mut self, time: Duration) {
        self.app
            .insert_resource(TimeUpdateStrategy::ManualDuration(time));
    }

    fn frames(&mut self, count: u32) {
        for _ in 0..count {
            self.app.update();
        }
    }

    fn screen(&self) -> Screen {
        *self.app.world().resource::<State<Screen>>().get()
    }

    fn playing(&self) -> &Playing {
        self.app.world().resource::<Playing>()
    }

    fn round(&mut self) -> &mut rules::round::Round {
        let playing = self.app.world_mut().resource_mut::<Playing>();
        &mut playing.into_inner().game.round
    }

    fn window(&mut self) -> (Entity, Vec2) {
        let mut windows = self
            .app
            .world_mut()
            .query_filtered::<(Entity, &Window), With<PrimaryWindow>>();
        let (entity, window) = windows.single(self.app.world()).unwrap();
        (entity, window.size())
    }

    fn touch(&mut self, phase: TouchPhase, finger: u64, position: Vec2) {
        let window = self.window().0;
        self.app.world_mut().write_message(TouchInput {
            phase,
            position,
            window,
            force: None,
            id: finger,
        });
    }

    fn tap(&mut self, finger: u64, position: Vec2) {
        self.touch(TouchPhase::Started, finger, position);
        self.frames(1);
        self.touch(TouchPhase::Ended, finger, position);
        self.frames(1);
    }

    fn center_of(&mut self, wanted: Button) -> Vec2 {
        let mut buttons = self
            .app
            .world_mut()
            .query::<(&Button, &UiGlobalTransform)>();
        let world = self.app.world();
        let (_, place) = buttons
            .iter(world)
            .find(|(button, _)| **button == wanted)
            .expect("the button is on the screen");
        place.translation
    }

    fn press(&mut self, button: Button) {
        let place = self.center_of(button);
        self.tap(RIGHT_THUMB, place);
        self.frames(1);
    }

    fn words<T: Component>(&mut self) -> String {
        let mut texts = self.app.world_mut().query_filtered::<&Text, With<T>>();
        texts.single(self.app.world()).unwrap().0.clone()
    }

    fn is_shown<T: Component>(&mut self, wanted: impl Fn(&T) -> bool) -> bool {
        let mut things = self.app.world_mut().query::<(&T, &Visibility)>();
        things
            .iter(self.app.world())
            .any(|(thing, visibility)| wanted(thing) && *visibility != Visibility::Hidden)
    }

    fn marks_of(&mut self, creature: usize) -> Vec<Color> {
        assert!(self.is_shown::<Marks>(|marks| marks.0 == creature));
        let mut marks = self.app.world_mut().query::<(&Mark, &BackgroundColor)>();
        let mut found: Vec<_> = marks
            .iter(self.app.world())
            .filter(|(mark, _)| mark.creature == creature)
            .map(|(mark, color)| (mark.number, color.0))
            .collect();
        found.sort_by_key(|(number, _)| *number);
        found.into_iter().map(|(_, color)| color).collect()
    }

    fn results(&mut self) -> Vec<ResultRow> {
        let mut rows = self.app.world_mut().query::<&ResultRow>();
        let mut rows: Vec<_> = rows.iter(self.app.world()).copied().collect();
        rows.sort_by_key(|row| row.standing.rank);
        rows
    }

    /// Puts a creature that cannot move or bite to the right of the player.
    fn put_target(&mut self, species: Species, condition: Condition) {
        let player = self.playing().game.round.creatures[PLAYER];
        let now = self.playing().game.round.step;
        let mut target = Creature::new(species, right_of(player.position, 5), player.facing);
        target.condition = condition;
        target.recovers_at = (condition != Condition::Healthy).then_some(now + seconds(5));
        target.stunned_until = now + seconds(60);
        target.bite_ready_at = now + seconds(60);
        self.round().creatures[OTHER] = target;
        self.frames(1);
    }

    fn tap_bite(&mut self) {
        let corner = self.window().1;
        self.tap(RIGHT_THUMB, corner - BITE_BUTTON);
    }

    fn end_round(&mut self) {
        self.round().step = ROUND_LENGTH - 1;
        self.frames(3);
        assert_eq!(self.screen(), Screen::Results);
    }
}

// Scenario: Round does not start without a creature
#[test]
fn round_does_not_start_without_a_creature() {
    let mut phone = Phone::turned_on();
    assert_eq!(phone.words::<StartLabel>(), "Pick a creature");
    phone.press(Button::Start);
    assert_eq!(phone.screen(), Screen::Choice);
    phone.press(Button::Pick(Species::Octopus));
    assert_eq!(phone.words::<StartLabel>(), "Start as Octopus");
    phone.press(Button::Start);
    assert_eq!(phone.screen(), Screen::Round);
    let player = phone.playing().game.round.creatures[PLAYER];
    assert_eq!(player.species, Species::Octopus);
}

// Scenario: Swimming follows the left thumb
#[test]
fn swimming_follows_the_left_thumb() {
    let mut phone = Phone::in_quiet_round(Species::Octopus);
    let start = phone.playing().now.own.position;
    let thumb = Vec2::new(150.0, 250.0);
    phone.touch(TouchPhase::Started, LEFT_THUMB, thumb);
    phone.frames(1);
    phone.touch(TouchPhase::Moved, LEFT_THUMB, thumb + Vec2::X * 80.0);
    phone.frames(30);
    let swum = phone.playing().now.own.position;
    assert!(swum.x >= start.x + BODY, "it swims to the right");
    assert_eq!(swum.y, start.y);
    phone.touch(TouchPhase::Ended, LEFT_THUMB, thumb + Vec2::X * 80.0);
    phone.frames(2);
    let stopped = phone.playing().now.own.position;
    phone.frames(30);
    assert_eq!(phone.playing().now.own.position, stopped);
}

// Scenario: Swimming and biting together
#[test]
fn swimming_and_biting_together() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    phone.put_target(Species::Octopus, Condition::Healthy);
    let thumb = Vec2::new(150.0, 250.0);
    phone.touch(TouchPhase::Started, LEFT_THUMB, thumb);
    phone.frames(1);
    phone.touch(TouchPhase::Moved, LEFT_THUMB, thumb + Vec2::X * 80.0);
    phone.frames(2);
    let before = phone.playing().now.own.position;
    phone.tap_bite();
    phone.frames(5);
    let creatures = phone.playing().game.round.creatures;
    assert_eq!(creatures[OTHER].condition, Condition::Hurt);
    assert!(creatures[PLAYER].position.x > before.x);
}

// Scenario: Clock does not run in the background
#[test]
fn clock_does_not_run_in_the_background() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    phone.put_target(Species::Octopus, Condition::Hurt);
    phone.round().step = ROUND_LENGTH - seconds(90);
    phone.round().creatures[OTHER].recovers_at = Some(ROUND_LENGTH - seconds(88));
    // Bevy reports leaving the app, then runs no frames until the player is back.
    phone.app.world_mut().write_message(AppLifecycle::Suspended);
    phone.frames(1);
    let before = phone.playing().game.round;
    phone.set_frame_time(Duration::from_secs(60));
    phone.app.world_mut().write_message(AppLifecycle::Running);
    phone.frames(1);
    assert_eq!(phone.playing().game.round, before);
    assert_eq!(before.step, ROUND_LENGTH - seconds(90));
    phone.set_frame_time(Duration::from_micros(16_667));
    phone.frames(1);
    assert_eq!(phone.words::<TimeText>(), "1:30");
    assert_eq!(phone.playing().game.round.step, before.step + 1);
}

// Scenario: Display updates after the player eats
#[test]
fn display_updates_after_the_player_eats() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    phone.round().creatures[PLAYER].score = 1;
    phone.put_target(Species::Octopus, Condition::Weakened);
    assert_eq!(phone.words::<ScoreText>(), "Ate 1");
    phone.tap_bite();
    phone.frames(1);
    assert_eq!(phone.words::<ScoreText>(), "Ate 2");
}

// Scenario: Condition mark changes after a bite
#[test]
fn condition_mark_changes_after_a_bite() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    phone.put_target(Species::Octopus, Condition::Healthy);
    assert_eq!(phone.marks_of(OTHER), [LEFT, LEFT, LEFT]);
    phone.tap_bite();
    phone.frames(1);
    assert_eq!(phone.marks_of(OTHER), [LEFT, LEFT, LOST]);
    phone.round().creatures[OTHER].condition = Condition::Weakened;
    phone.frames(1);
    assert_eq!(phone.marks_of(OTHER), [LAST, LOST, LOST]);
}

// Scenario: Results list every creature
#[test]
fn results_list_every_creature() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    for (index, creature) in phone.round().creatures.iter_mut().enumerate() {
        creature.score = 10 + index as u32;
        creature.times_eaten = index as u32;
    }
    phone.end_round();
    let expected = ranking(&phone.playing().game.round);
    let rows = phone.results();
    let standings: Vec<_> = rows.iter().map(|row| row.standing).collect();
    assert_eq!(standings, expected);
    assert_eq!(rows.len(), 6);
    let own: Vec<_> = rows.iter().filter(|row| row.is_player).collect();
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].standing.creature, PLAYER);
}

// Scenario: Play Again starts from a clean state
#[test]
fn play_again_starts_from_a_clean_state() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    for creature in &mut phone.round().creatures {
        creature.score = 4;
        creature.condition = Condition::Hurt;
    }
    phone.end_round();
    phone.frames(40);
    phone.press(Button::PlayAgain);
    assert_eq!(phone.screen(), Screen::Choice);
    phone.frames(40);
    assert_eq!(phone.words::<StartLabel>(), "Start as Shark");
    let start = phone.center_of(Button::Start);
    phone.touch(TouchPhase::Started, RIGHT_THUMB, start);
    phone.frames(2);
    assert_eq!(phone.screen(), Screen::Round);
    assert_eq!(phone.words::<TimeText>(), "3:00");
    for creature in phone.playing().game.round.creatures {
        assert_eq!(
            (creature.score, creature.condition),
            (0, Condition::Healthy)
        );
    }
}

// Scenario: Pressing Play Again twice opens one new game
#[test]
fn pressing_play_again_twice_opens_one_new_game() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    phone.end_round();
    phone.frames(40);
    let place = phone.center_of(Button::PlayAgain);
    // Every place on the next screen that a second tap could hit by accident.
    phone.tap(RIGHT_THUMB, place);
    phone.frames(1);
    assert_eq!(phone.screen(), Screen::Choice);
    let start = phone.center_of(Button::Start);
    for second_tap in [place, start] {
        phone.tap(RIGHT_THUMB, second_tap);
    }
    phone.frames(10);
    assert_eq!(phone.screen(), Screen::Choice);
}

#[test]
fn every_creature_looks_like_its_species() {
    for picked in [Species::Octopus, Species::Shark] {
        let mut phone = Phone::in_quiet_round(picked);
        for next in [Species::Shark, Species::Octopus] {
            let creatures = phone.playing().game.round.creatures;
            let mut bodies = phone.app.world_mut().query::<&Body>();
            let bodies: Vec<Body> = bodies.iter(phone.app.world()).copied().collect();
            assert_eq!(bodies.len(), creatures.len());
            for body in bodies {
                assert_eq!(body.species, creatures[body.creature].species);
            }
            phone.end_round();
            phone.frames(40);
            phone.press(Button::PlayAgain);
            phone.frames(40);
            phone.press(Button::Pick(next));
            phone.press(Button::Start);
        }
    }
}

#[test]
fn a_distant_hidden_octopus_creates_nothing_on_screen() {
    let mut phone = Phone::in_quiet_round(Species::Shark);
    let hide_at = |phone: &mut Phone, tenths: i32| {
        let player = phone.playing().now.own.position;
        let place = point(player.x - BODY - tenths * BODY / 10, player.y);
        let mut octopus = Creature::new(Species::Octopus, place, phone.playing().now.own.facing);
        octopus.hidden = true;
        octopus.stunned_until = u32::MAX;
        phone.round().creatures[OTHER] = octopus;
        // Its bot must not swim away.
        phone.app.world_mut().resource_mut::<Playing>().game.bots[OTHER] = None;
        phone.frames(1);
    };
    hide_at(&mut phone, 31);
    assert!(!phone.is_shown::<Shimmer>(|_| true));
    assert!(!phone.is_shown::<Body>(|body| body.creature != PLAYER));
    assert!(!phone.is_shown::<Marks>(|marks| marks.0 != PLAYER));
    assert!(!phone.is_shown::<TargetRing>(|_| true));
    // Slightly closer, only the shimmer appears.
    hide_at(&mut phone, 30);
    assert!(phone.is_shown::<Shimmer>(|_| true));
    assert!(!phone.is_shown::<Body>(|body| body.creature != PLAYER));
    assert!(!phone.is_shown::<Marks>(|marks| marks.0 != PLAYER));
}

#[test]
fn the_player_sees_their_own_hidden_octopus() {
    let mut phone = Phone::in_quiet_round(Species::Octopus);
    let plant = phone.playing().game.tank.layout.plants[0].center;
    phone.round().creatures[PLAYER].position = plant;
    phone.frames(2);
    assert!(!phone.is_shown::<OwnBubble>(|_| true));
    let corner = phone.window().1;
    phone.tap(RIGHT_THUMB, corner - SPECIAL_BUTTON);
    phone.frames(1);
    assert!(phone.playing().now.own.hidden);
    assert!(phone.is_shown::<Body>(|body| body.creature == PLAYER));
    assert!(phone.is_shown::<OwnBubble>(|_| true));
}
