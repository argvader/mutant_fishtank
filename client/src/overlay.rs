//! What is written over the tank during a round: time, score, conditions and the two buttons.

use crate::controls::{BITE_BUTTON, BUTTON_RADIUS, SPECIAL_BUTTON};
use crate::play::Playing;
use crate::screens::{Screen, text};
use crate::tank_view::{Draw, camera_at};
use bevy::prelude::*;
use rules::game::PLAYER;
use rules::knowledge::Knowledge;
use rules::round::{CREATURES, Condition, Species};
use rules::tuning::STEPS_PER_SECOND;

#[derive(Component)]
pub struct TimeText;

#[derive(Component)]
pub struct ScoreText;

/// Says what is happening to the player's creature, when that is not obvious.
#[derive(Component)]
pub struct MessageText;

#[derive(Component)]
pub struct SpecialText;

/// The marks above the creature at this place in the line-up.
#[derive(Component, Clone, Copy, Debug)]
pub struct Marks(pub usize);

/// One of the three marks: how many bites the creature can still take.
#[derive(Component, Clone, Copy, Debug)]
pub struct Mark {
    pub creature: usize,
    pub number: usize,
}

/// Shows the player where their own octopus is inside the small gap, through the wreck.
#[derive(Component)]
pub struct OwnOutline;

const MARKS: usize = 3;
const MARK_SIZE: f32 = 9.0;
const OUTLINE_SIZE: f32 = 40.0;
const BEHIND_TEXT: Color = Color::srgba(0.0, 0.0, 0.0, 0.5);
pub const LEFT: Color = Color::srgb(0.35, 0.95, 0.45);
pub const LAST: Color = Color::srgb(1.0, 0.25, 0.15);
pub const LOST: Color = Color::srgba(0.0, 0.0, 0.0, 0.5);
pub const SAFE: Color = Color::srgb(0.5, 0.8, 1.0);

pub struct OverlayPlugin;

impl Plugin for OverlayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Round), build).add_systems(
            Update,
            (write, place_marks, color_marks, place_outline)
                .after(Draw)
                .run_if(in_state(Screen::Round)),
        );
    }
}

fn build(mut commands: Commands) {
    let round_only = || DespawnOnExit(Screen::Round);
    commands.spawn((
        round_only(),
        Node {
            position_type: PositionType::Absolute,
            top: px(8),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            BackgroundColor(BEHIND_TEXT),
            Node {
                column_gap: px(28),
                padding: UiRect::axes(px(18), px(2)),
                border_radius: BorderRadius::all(px(16)),
                ..default()
            },
            children![(TimeText, text("", 24.0)), (ScoreText, text("", 24.0))],
        )],
    ));
    commands.spawn((
        round_only(),
        Node {
            position_type: PositionType::Absolute,
            top: percent(28),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            MessageText,
            text("", 22.0),
            TextShadow {
                offset: Vec2::splat(2.0),
                color: Color::BLACK,
            },
        )],
    ));
    commands.spawn((
        round_only(),
        round_button(BITE_BUTTON),
        children![text("Bite", 17.0)],
    ));
    commands.spawn((
        round_only(),
        round_button(SPECIAL_BUTTON),
        children![(SpecialText, text("", 15.0))],
    ));
    for creature in 0..CREATURES {
        commands
            .spawn((
                round_only(),
                Marks(creature),
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    column_gap: px(3),
                    ..default()
                },
            ))
            .with_children(|marks| {
                for number in 0..MARKS {
                    marks.spawn((
                        Mark { creature, number },
                        BackgroundColor(LEFT),
                        Node {
                            width: px(MARK_SIZE),
                            height: px(MARK_SIZE),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                    ));
                }
            });
    }
    commands.spawn((
        round_only(),
        OwnOutline,
        Visibility::Hidden,
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.7)),
        Node {
            position_type: PositionType::Absolute,
            width: px(OUTLINE_SIZE),
            height: px(OUTLINE_SIZE),
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
    ));
}

fn round_button(center: Vec2) -> impl Bundle {
    (
        BackgroundColor(BEHIND_TEXT),
        Node {
            position_type: PositionType::Absolute,
            right: px(center.x - BUTTON_RADIUS),
            bottom: px(center.y - BUTTON_RADIUS),
            width: px(BUTTON_RADIUS * 2.0),
            height: px(BUTTON_RADIUS * 2.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
    )
}

/// Whole seconds until a step, rounded up, so 0 is never shown while there is time left.
fn seconds_until(step: u32, now: u32) -> u32 {
    step.saturating_sub(now).div_ceil(STEPS_PER_SECOND)
}

type Texts<'a> = (
    Has<TimeText>,
    Has<ScoreText>,
    Has<MessageText>,
    Has<SpecialText>,
);

fn write(playing: Res<Playing>, mut texts: Query<(Texts, &mut Text)>) {
    let known = &playing.now;
    for ((time, score, message, special), mut text) in &mut texts {
        let words = match () {
            () if time => {
                let left = known.steps_left.div_ceil(STEPS_PER_SECOND);
                format!("{}:{:02}", left / 60, left % 60)
            }
            () if score => format!("Ate {}", known.own.score),
            () if message => what_is_happening(known),
            () if special => special_words(known),
            () => continue,
        };
        if text.0 != words {
            text.0 = words;
        }
    }
}

fn what_is_happening(known: &Knowledge) -> String {
    let own = &known.own;
    if let Some(returns_at) = own.returns_at {
        return format!(
            "You were eaten. Back in {}",
            seconds_until(returns_at, known.step)
        );
    }
    if own.is_stunned(known.step) {
        return "Stunned".to_string();
    }
    if known.inside_gap {
        return "Safe inside the wreck".to_string();
    }
    String::new()
}

fn special_words(known: &Knowledge) -> String {
    let own = &known.own;
    let wait = seconds_until(own.special_ready_at, known.step);
    match own.species {
        _ if own.hidden => "Hidden".to_string(),
        _ if wait > 0 => wait.to_string(),
        Species::Octopus => "Hide".to_string(),
        Species::Shark => "Charge".to_string(),
    }
}

/// Where a place in the tank is on the screen.
fn on_screen(camera: &Camera, playing: &Playing, place: Vec3) -> Option<Vec2> {
    let from = GlobalTransform::from(camera_at(playing.own_place()));
    camera.world_to_viewport(&from, place).ok()
}

fn place_marks(
    playing: Res<Playing>,
    camera: Single<&Camera, With<Camera3d>>,
    mut marks: Query<(&Marks, &mut Node, &mut Visibility)>,
) {
    let width = MARKS as f32 * MARK_SIZE + (MARKS - 1) as f32 * 3.0;
    for (marks, mut node, mut visibility) in &mut marks {
        let place = playing
            .place(marks.0)
            .and_then(|place| on_screen(&camera, &playing, place + Vec3::Y * 1.5));
        visibility.set_if_neq(shown(place.is_some()));
        if let Some(place) = place {
            node.left = px(place.x - width / 2.0);
            node.top = px(place.y - MARK_SIZE);
        }
    }
}

fn shown(show: bool) -> Visibility {
    if show {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn color_marks(playing: Res<Playing>, mut marks: Query<(&Mark, &mut BackgroundColor)>) {
    let known = &playing.now;
    for (mark, mut color) in &mut marks {
        let state = if mark.creature == PLAYER {
            let protected = known.own.is_protected(known.step);
            Some((known.own.condition, protected))
        } else {
            let seen = known.seen.iter().find(|seen| seen.index == mark.creature);
            seen.map(|seen| (seen.condition, seen.protected))
        };
        if let Some((condition, protected)) = state {
            color.set_if_neq(BackgroundColor(mark_color(
                mark.number,
                condition,
                protected,
            )));
        }
    }
}

fn mark_color(number: usize, condition: Condition, protected: bool) -> Color {
    let left = match condition {
        Condition::Healthy => 3,
        Condition::Hurt => 2,
        Condition::Weakened => 1,
    };
    match () {
        () if number >= left => LOST,
        () if protected => SAFE,
        () if left == 1 => LAST,
        () => LEFT,
    }
}

fn place_outline(
    playing: Res<Playing>,
    camera: Single<&Camera, With<Camera3d>>,
    outline: Single<(&mut Node, &mut Visibility), With<OwnOutline>>,
) {
    let (mut node, mut visibility) = outline.into_inner();
    let place = playing
        .now
        .inside_gap
        .then(|| on_screen(&camera, &playing, playing.own_place() + Vec3::Y * 0.5))
        .flatten();
    visibility.set_if_neq(shown(place.is_some()));
    if let Some(place) = place {
        node.left = px(place.x - OUTLINE_SIZE / 2.0);
        node.top = px(place.y - OUTLINE_SIZE / 2.0);
    }
}
