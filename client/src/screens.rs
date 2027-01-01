//! The creature choice, the results, and moving between screens.

use crate::play::Playing;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use rules::game::PLAYER;
use rules::ranking::{Standing, Title, ranking};
use rules::round::Species;
use std::time::Duration;

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Screen {
    #[default]
    Choice,
    Round,
    Results,
}

/// A button on the creature choice or the results.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Pick(Species),
    Start,
    PlayAgain,
}

/// The creature the player picked. It stays picked for the next round.
#[derive(Resource, Default)]
pub struct Picked(pub Option<Species>);

/// What the start button says. It asks for a creature until one is picked.
#[derive(Component)]
pub struct StartLabel;

/// One line of the results.
#[derive(Component, Clone, Copy, Debug)]
pub struct ResultRow {
    pub standing: Standing,
    pub is_player: bool,
}

/// Taps are ignored this long after a screen opens, so a double tap does not press the next one.
const IGNORE_TAPS: Duration = Duration::from_millis(500);

#[derive(Resource, Default)]
struct OpenedAt(Duration);

pub const TEXT: Color = Color::WHITE;
const PANEL: Color = Color::srgba(0.02, 0.12, 0.18, 0.88);
const READY: Color = Color::srgb(0.95, 0.5, 0.15);
const NOT_READY: Color = Color::srgba(0.4, 0.45, 0.5, 0.6);
const CARD: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
const PICKED_CARD: Color = Color::srgba(1.0, 1.0, 1.0, 0.25);

pub struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>()
            .init_resource::<Picked>()
            .init_resource::<OpenedAt>()
            .add_systems(OnEnter(Screen::Choice), (show_choice, note_opening))
            .add_systems(OnEnter(Screen::Results), (show_results, note_opening))
            .add_systems(
                Update,
                (
                    press
                        .run_if(not(in_state(Screen::Round)))
                        .run_if(open_long_enough),
                    update_choice.run_if(in_state(Screen::Choice)),
                )
                    .chain(),
            );
    }
}

fn note_opening(time: Res<Time<Real>>, mut opened: ResMut<OpenedAt>) {
    opened.0 = time.elapsed();
}

fn open_long_enough(time: Res<Time<Real>>, opened: Res<OpenedAt>) -> bool {
    time.elapsed() >= opened.0 + IGNORE_TAPS
}

fn press(
    window: Single<&Window>,
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<(&Button, &ComputedNode, &UiGlobalTransform)>,
    mut picked: ResMut<Picked>,
    mut next: ResMut<NextState<Screen>>,
) {
    let click = mouse
        .just_pressed(MouseButton::Left)
        .then(|| window.cursor_position())
        .flatten();
    let taps = touches.iter_just_pressed().map(|touch| touch.position());
    for tap in taps.chain(click) {
        let physical = tap * window.scale_factor();
        let pressed = buttons
            .iter()
            .find(|(_, node, place)| node.contains_point(**place, physical));
        match pressed.map(|(button, _, _)| *button) {
            Some(Button::Pick(species)) => picked.0 = Some(species),
            Some(Button::Start) if picked.0.is_some() => next.set(Screen::Round),
            Some(Button::PlayAgain) => next.set(Screen::Choice),
            _ => {}
        }
    }
}

pub fn name(species: Species) -> &'static str {
    match species {
        Species::Octopus => "Octopus",
        Species::Shark => "Shark",
    }
}

fn about(species: Species) -> &'static str {
    match species {
        Species::Octopus => {
            "Hides beside rocks, plants and the wreck. A bite from hiding counts as two. \
             Slips through the wreck."
        }
        Species::Shark => {
            "Faster. Charges in a straight line, which counts as a bite. \
             Hitting the wreck stuns it."
        }
    }
}

pub fn text(words: impl Into<String>, size: f32) -> impl Bundle {
    (
        Text::new(words),
        TextFont::from_font_size(size),
        TextColor(TEXT),
    )
}

/// A panel that fills the screen, with its contents in a column.
fn panel(screen: Screen) -> impl Bundle {
    (
        DespawnOnExit(screen),
        BackgroundColor(PANEL),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(12),
            ..default()
        },
    )
}

fn main_button() -> Node {
    Node {
        padding: UiRect::axes(px(36), px(12)),
        border_radius: BorderRadius::all(px(24)),
        ..default()
    }
}

fn show_choice(mut commands: Commands) {
    commands.spawn(panel(Screen::Choice)).with_children(|page| {
        page.spawn(text("Mutant Fishtank", 30.0));
        page.spawn(text(
            "Bite a creature three times to eat it. Eat the most to become Apex Predator.",
            15.0,
        ));
        page.spawn(Node {
            column_gap: px(16),
            ..default()
        })
        .with_children(|cards| {
            for species in [Species::Octopus, Species::Shark] {
                cards.spawn((
                    Button::Pick(species),
                    BackgroundColor(CARD),
                    Node {
                        width: px(260),
                        padding: UiRect::all(px(14)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6),
                        border_radius: BorderRadius::all(px(14)),
                        ..default()
                    },
                    children![text(name(species), 22.0), text(about(species), 13.0)],
                ));
            }
        });
        page.spawn((
            Button::Start,
            BackgroundColor(NOT_READY),
            main_button(),
            children![(StartLabel, text("Pick a creature", 20.0))],
        ));
    });
}

fn update_choice(
    picked: Res<Picked>,
    mut buttons: Query<(&Button, &mut BackgroundColor)>,
    mut label: Single<&mut Text, With<StartLabel>>,
) {
    for (button, mut color) in &mut buttons {
        let wanted = match button {
            Button::Pick(species) if picked.0 == Some(*species) => PICKED_CARD,
            Button::Pick(_) => CARD,
            _ if picked.0.is_some() => READY,
            _ => NOT_READY,
        };
        color.set_if_neq(BackgroundColor(wanted));
    }
    let words = match picked.0 {
        Some(species) => format!("Start as {}", name(species)),
        None => "Pick a creature".to_string(),
    };
    if label.0 != words {
        label.0 = words;
    }
}

fn show_results(mut commands: Commands, playing: Res<Playing>) {
    let round = &playing.game.round;
    let standings = ranking(round);
    let own = standings.iter().find(|one| one.creature == PLAYER);
    let headline = match own.map(|one| (one.title, one.rank)) {
        Some((Some(Title::ApexPredator), _)) => "You are the Apex Predator!".to_string(),
        Some((Some(Title::Chum), _)) => "You are Chum.".to_string(),
        Some((None, rank)) => format!("You finished number {rank}."),
        None => unreachable!("every creature is ranked"),
    };
    commands
        .spawn(panel(Screen::Results))
        .with_children(|page| {
            page.spawn(text(headline, 24.0));
            page.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            })
            .with_children(|rows| {
                for standing in standings {
                    let is_player = standing.creature == PLAYER;
                    let species = name(round.creatures[standing.creature].species);
                    rows.spawn((
                        ResultRow {
                            standing,
                            is_player,
                        },
                        BackgroundColor(if is_player { READY } else { CARD }),
                        Node {
                            width: px(520),
                            padding: UiRect::axes(px(14), px(4)),
                            border_radius: BorderRadius::all(px(8)),
                            ..default()
                        },
                        children![
                            cell(rank_name(&standing), 170),
                            cell(
                                if is_player {
                                    format!("{species} (you)")
                                } else {
                                    species.into()
                                },
                                150
                            ),
                            cell(format!("Ate {}", standing.score), 80),
                            cell(format!("Eaten {}", standing.times_eaten), 90),
                        ],
                    ));
                }
            });
            page.spawn((
                Button::PlayAgain,
                BackgroundColor(READY),
                main_button(),
                children![text("Play Again", 20.0)],
            ));
        });
}

fn cell(words: String, width: u32) -> impl Bundle {
    (
        Node {
            width: px(width),
            ..default()
        },
        children![text(words, 15.0)],
    )
}

pub fn rank_name(standing: &Standing) -> String {
    match standing.title {
        Some(Title::ApexPredator) => "Apex Predator".to_string(),
        Some(Title::Chum) => "Chum".to_string(),
        None => standing.rank.to_string(),
    }
}
