//! The fishtank: what blocks movement and attacks, what is cover, and the small gap.

use crate::geometry::{Circle, Direction, Point, Rectangle, point};
use crate::round::Species;
use crate::tuning::{BODY, COVER_REACH, GAP_DRIFT, GAP_GUIDE, RADIUS};

/// An end of the small gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Opening {
    First,
    Second,
}

/// What stopped a creature from moving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocker {
    Wall,
    Wreck,
    Rock,
}

/// The parts that make up a tank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub size: Point,
    /// The small gap runs through the middle, from the left side to the right.
    pub wreck: Rectangle,
    pub rocks: Vec<Circle>,
    pub plants: Vec<Circle>,
    pub spawn_points: Vec<Point>,
}

/// A layout, with the routes around its obstacles worked out once.
#[derive(Clone, Debug)]
pub struct Tank {
    pub layout: Layout,
    corners: Vec<Point>,
    routes: Vec<Vec<i32>>,
}

/// Room left between a route and an obstacle.
const ROUTE_ROOM: i32 = 150;
const NO_ROUTE: i32 = i32::MAX / 4;

impl Default for Layout {
    /// The grey-box tank. It looks the same after half a turn, so no side is better.
    fn default() -> Self {
        let place = |x: i32, y: i32| point(x * BODY / 10, y * BODY / 10);
        let circles = |radius: i32, places: &[(i32, i32)]| {
            places
                .iter()
                .map(|(x, y)| Circle {
                    center: place(*x, *y),
                    radius,
                })
                .collect()
        };
        Layout {
            size: place(300, 200),
            wreck: Rectangle {
                min: place(100, 80),
                max: place(200, 120),
            },
            rocks: circles(800, &[(60, 60), (240, 140), (80, 150), (220, 50)]),
            plants: circles(
                700,
                &[
                    (110, 45),
                    (190, 155),
                    (35, 100),
                    (265, 100),
                    (185, 50),
                    (115, 150),
                ],
            ),
            spawn_points: vec![
                place(30, 30),
                place(150, 30),
                place(270, 30),
                place(270, 170),
                place(150, 170),
                place(30, 170),
            ],
        }
    }
}

impl Default for Tank {
    fn default() -> Self {
        Tank::new(Layout::default())
    }
}

impl Tank {
    pub fn new(layout: Layout) -> Tank {
        let mut tank = Tank {
            corners: route_corners(&layout),
            layout,
            routes: Vec::new(),
        };
        tank.routes = tank.plan_routes();
        tank
    }

    /// What stops this creature from being at `place`, if anything does.
    pub fn blocker(&self, species: Species, place: Point) -> Option<Blocker> {
        let inside_walls = (RADIUS..=self.layout.size.x - RADIUS).contains(&place.x)
            && (RADIUS..=self.layout.size.y - RADIUS).contains(&place.y);
        if !inside_walls {
            return Some(Blocker::Wall);
        }
        if self.touches_wreck(place) && !(species == Species::Octopus && self.in_gap_lane(place)) {
            return Some(Blocker::Wreck);
        }
        self.layout
            .rocks
            .iter()
            .any(|rock| rock.grown(RADIUS).contains(place))
            .then_some(Blocker::Rock)
    }

    /// Where a swimming creature ends up. It slides along whatever is in its way.
    pub fn swim(&self, species: Species, from: Point, direction: Direction, speed: i32) -> Point {
        let to = from.moved(direction, speed);
        let guided = self.guide_into_gap(species, from, direction, speed);
        [
            Some(to),
            guided,
            Some(point(to.x, from.y)),
            Some(point(from.x, to.y)),
        ]
        .into_iter()
        .flatten()
        .find(|place| self.blocker(species, *place).is_none())
        .unwrap_or(from)
    }

    /// Whether the whole body is between the two openings.
    pub fn inside_gap(&self, place: Point) -> bool {
        let wreck = self.layout.wreck;
        self.in_gap_lane(place) && (wreck.min.x + RADIUS..=wreck.max.x - RADIUS).contains(&place.x)
    }

    /// The middle of an opening, on the edge of the wreck.
    pub fn opening(&self, opening: Opening) -> Point {
        let x = match opening {
            Opening::First => self.layout.wreck.min.x,
            Opening::Second => self.layout.wreck.max.x,
        };
        point(x, self.gap_middle())
    }

    /// A place in open water just outside an opening.
    pub fn outside(&self, opening: Opening) -> Point {
        let edge = self.opening(opening);
        let step = RADIUS + ROUTE_ROOM;
        match opening {
            Opening::First => point(edge.x - step, edge.y),
            Opening::Second => point(edge.x + step, edge.y),
        }
    }

    pub fn nearest_opening(&self, place: Point) -> Opening {
        let first = place.distance_squared(self.opening(Opening::First));
        let second = place.distance_squared(self.opening(Opening::Second));
        if first <= second {
            Opening::First
        } else {
            Opening::Second
        }
    }

    /// Whether a creature here is close enough to cover to hide.
    pub fn beside_cover(&self, place: Point) -> bool {
        let reach = i64::from(RADIUS + COVER_REACH);
        let near_wreck = !self.in_gap_lane_of_wreck(place)
            && place.distance_squared(self.layout.wreck.nearest(place)) <= reach * reach;
        let near_circle = self
            .layout
            .rocks
            .iter()
            .chain(&self.layout.plants)
            .any(|cover| {
                let limit = i64::from(cover.radius) + reach;
                place.distance_squared(cover.center) <= limit * limit
            });
        near_wreck || near_circle
    }

    /// Whether the wreck or a rock is between two creatures.
    pub fn blocks_attack(&self, from: Point, to: Point) -> bool {
        let (from, to) = (self.exposed(from), self.exposed(to));
        self.layout.wreck.blocks(from, to)
            || self.layout.rocks.iter().any(|rock| rock.blocks(from, to))
    }

    /// Whether a creature can swim straight from one place to another, without the small gap.
    pub fn clear_path(&self, from: Point, to: Point) -> bool {
        // One unit less than the body, so sliding along an obstacle counts as clear.
        let body = RADIUS - 1;
        !self.layout.wreck.grown(body).blocks(from, to)
            && !self
                .layout
                .rocks
                .iter()
                .any(|rock| rock.grown(body).blocks(from, to))
    }

    /// The direction to swim to reach `to` around the obstacles.
    pub fn heading(&self, from: Point, to: Point) -> Direction {
        if self.clear_path(from, to) {
            return Direction::toward(from, to);
        }
        let reachable = |place: Point| {
            self.corners
                .iter()
                .enumerate()
                .filter(move |(_, corner)| self.clear_path(place, **corner))
                .map(move |(index, corner)| (index, *corner, place.rough_distance(*corner)))
        };
        let ends: Vec<_> = reachable(to).collect();
        reachable(from)
            // A corner already reached would never be left again.
            .filter(|(_, _, distance)| *distance > ROUTE_ROOM / 2)
            .flat_map(|(start, corner, first)| {
                ends.iter().map(move |(end, _, last)| {
                    (first + self.routes[start][*end] + last, start, corner)
                })
            })
            .min_by_key(|(length, start, _)| (*length, *start))
            .map_or(Direction::toward(from, to), |(_, _, corner)| {
                Direction::toward(from, corner)
            })
    }

    fn gap_middle(&self) -> i32 {
        (self.layout.wreck.min.y + self.layout.wreck.max.y) / 2
    }

    fn touches_wreck(&self, place: Point) -> bool {
        let nearest = self.layout.wreck.nearest(place);
        place.distance_squared(nearest) < i64::from(RADIUS) * i64::from(RADIUS)
    }

    fn in_gap_lane(&self, place: Point) -> bool {
        (place.y - self.gap_middle()).abs() <= GAP_DRIFT
    }

    fn in_gap_lane_of_wreck(&self, place: Point) -> bool {
        self.in_gap_lane(place) && self.touches_wreck(place)
    }

    /// A creature partly inside the gap is attacked, and attacks, at the opening.
    fn exposed(&self, place: Point) -> Point {
        let wreck = self.layout.wreck;
        let within = place.x > wreck.min.x && place.x < wreck.max.x;
        if within && self.in_gap_lane(place) {
            return self.opening(self.nearest_opening(place));
        }
        place
    }

    /// Lines an octopus up with an opening it is pushing against.
    fn guide_into_gap(
        &self,
        species: Species,
        from: Point,
        direction: Direction,
        speed: i32,
    ) -> Option<Point> {
        let offset = self.gap_middle() - from.y;
        let toward_wreck = match self.nearest_opening(from) {
            Opening::First => from.x < self.layout.wreck.min.x && direction.x > 0,
            Opening::Second => from.x > self.layout.wreck.max.x && direction.x < 0,
        };
        let applies = species == Species::Octopus && toward_wreck && offset.abs() <= GAP_GUIDE;
        applies.then(|| point(from.x, from.y + offset.clamp(-speed, speed)))
    }

    /// The shortest distance between every pair of corners.
    fn plan_routes(&self) -> Vec<Vec<i32>> {
        let direct = |from: &Point, to: &Point| {
            if self.clear_path(*from, *to) {
                from.rough_distance(*to)
            } else {
                NO_ROUTE
            }
        };
        let mut routes: Vec<Vec<i32>> = self
            .corners
            .iter()
            .map(|from| self.corners.iter().map(|to| direct(from, to)).collect())
            .collect();
        let count = self.corners.len();
        for middle in 0..count {
            for from in 0..count {
                for to in 0..count {
                    let through = routes[from][middle] + routes[middle][to];
                    routes[from][to] = routes[from][to].min(through);
                }
            }
        }
        routes
    }
}

/// Places just outside the corners of every obstacle that a creature can stand on.
fn route_corners(layout: &Layout) -> Vec<Point> {
    let square = |rock: &Circle| Rectangle {
        min: point(rock.center.x - rock.radius, rock.center.y - rock.radius),
        max: point(rock.center.x + rock.radius, rock.center.y + rock.radius),
    };
    let walls = Rectangle {
        min: point(RADIUS, RADIUS),
        max: point(layout.size.x - RADIUS, layout.size.y - RADIUS),
    };
    std::iter::once(layout.wreck)
        .chain(layout.rocks.iter().map(square))
        .flat_map(|shape| shape.grown(RADIUS + ROUTE_ROOM).corners())
        .filter(|corner| walls.nearest(*corner) == *corner)
        .collect()
}
