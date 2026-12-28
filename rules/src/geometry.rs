//! Whole-number geometry. Lengths are compared as squares, so nothing is rounded.

/// A place on the tank floor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// A direction and strength. A full-strength direction is 1,000 long.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Direction {
    pub x: i32,
    pub y: i32,
}

pub const FULL: i32 = 1_000;

pub const fn point(x: i32, y: i32) -> Point {
    Point { x, y }
}

impl Point {
    pub fn distance_squared(self, other: Point) -> i64 {
        let x = i64::from(other.x - self.x);
        let y = i64::from(other.y - self.y);
        x * x + y * y
    }

    /// The distance rounded down. Use it to plan routes, never to judge a limit.
    pub fn rough_distance(self, other: Point) -> i32 {
        self.distance_squared(other).isqrt() as i32
    }

    pub fn moved(self, direction: Direction, speed: i32) -> Point {
        point(
            self.x + direction.x * speed / FULL,
            self.y + direction.y * speed / FULL,
        )
    }
}

impl Direction {
    pub const NONE: Direction = Direction { x: 0, y: 0 };
    pub const RIGHT: Direction = Direction { x: FULL, y: 0 };
    pub const LEFT: Direction = Direction { x: -FULL, y: 0 };
    /// Toward the top of the screen.
    pub const UP: Direction = Direction { x: 0, y: -FULL };
    /// Toward the bottom of the screen.
    pub const DOWN: Direction = Direction { x: 0, y: FULL };

    pub fn is_none(self) -> bool {
        self == Self::NONE
    }

    /// Full strength from one point toward another, or none if they are the same.
    pub fn toward(from: Point, to: Point) -> Direction {
        Direction {
            x: to.x - from.x,
            y: to.y - from.y,
        }
        .full()
    }

    /// The same direction at full strength.
    pub fn full(self) -> Direction {
        let (x, y) = (i64::from(self.x), i64::from(self.y));
        let length = (x * x + y * y).isqrt();
        if length == 0 {
            return Self::NONE;
        }
        Direction {
            x: (x * i64::from(FULL) / length) as i32,
            y: (y * i64::from(FULL) / length) as i32,
        }
    }

    /// The same direction, no stronger than full strength.
    pub fn limited(self) -> Direction {
        let (x, y) = (i64::from(self.x), i64::from(self.y));
        if x * x + y * y > i64::from(FULL) * i64::from(FULL) {
            return self.full();
        }
        self
    }

    pub fn reversed(self) -> Direction {
        Direction {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Circle {
    pub center: Point,
    pub radius: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rectangle {
    pub min: Point,
    pub max: Point,
}

impl Circle {
    /// Whether the middle of the line passes inside this circle. Touching does not count.
    pub fn blocks(self, from: Point, to: Point) -> bool {
        let radius_squared = i64::from(self.radius) * i64::from(self.radius);
        line_distance_below(self.center, from, to, radius_squared)
    }

    pub fn grown(self, by: i32) -> Circle {
        Circle {
            radius: self.radius + by,
            ..self
        }
    }

    pub fn contains(self, place: Point) -> bool {
        let radius = i64::from(self.radius);
        self.center.distance_squared(place) < radius * radius
    }
}

impl Rectangle {
    pub fn grown(self, by: i32) -> Rectangle {
        Rectangle {
            min: point(self.min.x - by, self.min.y - by),
            max: point(self.max.x + by, self.max.y + by),
        }
    }

    pub fn nearest(self, place: Point) -> Point {
        point(
            place.x.clamp(self.min.x, self.max.x),
            place.y.clamp(self.min.y, self.max.y),
        )
    }

    pub fn corners(self) -> [Point; 4] {
        [
            self.min,
            point(self.max.x, self.min.y),
            self.max,
            point(self.min.x, self.max.y),
        ]
    }

    /// Whether the line passes inside this rectangle. Touching an edge does not count.
    pub fn blocks(self, from: Point, to: Point) -> bool {
        let apart = from.x.max(to.x) <= self.min.x
            || from.x.min(to.x) >= self.max.x
            || from.y.max(to.y) <= self.min.y
            || from.y.min(to.y) >= self.max.y;
        if apart {
            return false;
        }
        let sides = self.corners().map(|corner| cross(from, to, corner));
        let all_left = sides.iter().all(|side| *side >= 0);
        let all_right = sides.iter().all(|side| *side <= 0);
        let is_a_point = from == to;
        is_a_point || !(all_left || all_right)
    }
}

/// Whether a ray from `from` passes through or touches the circle.
pub fn ray_crosses(from: Point, direction: Direction, circle: Circle) -> bool {
    let radius_squared = i64::from(circle.radius) * i64::from(circle.radius);
    if from.distance_squared(circle.center) <= radius_squared {
        return true;
    }
    let to_center_x = i64::from(circle.center.x - from.x);
    let to_center_y = i64::from(circle.center.y - from.y);
    let (x, y) = (i64::from(direction.x), i64::from(direction.y));
    let ahead = to_center_x * x + to_center_y * y;
    let aside = to_center_x * y - to_center_y * x;
    ahead > 0 && aside * aside <= radius_squared * (x * x + y * y)
}

fn cross(from: Point, to: Point, other: Point) -> i64 {
    i64::from(to.x - from.x) * i64::from(other.y - from.y)
        - i64::from(to.y - from.y) * i64::from(other.x - from.x)
}

fn line_distance_below(center: Point, from: Point, to: Point, limit_squared: i64) -> bool {
    let length_squared = from.distance_squared(to);
    let along = i64::from(center.x - from.x) * i64::from(to.x - from.x)
        + i64::from(center.y - from.y) * i64::from(to.y - from.y);
    if along <= 0 {
        return from.distance_squared(center) < limit_squared;
    }
    if along >= length_squared {
        return to.distance_squared(center) < limit_squared;
    }
    let side = cross(from, to, center);
    side * side < limit_squared * length_squared
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Rectangle = Rectangle {
        min: point(0, 0),
        max: point(10, 10),
    };

    #[test]
    fn rectangle_blocks_only_lines_through_its_inside() {
        assert!(BOX.blocks(point(-5, 5), point(15, 5)));
        assert!(BOX.blocks(point(-1, 3), point(5, -5)) == BOX.blocks(point(5, -5), point(-1, 3)));
        assert!(!BOX.blocks(point(-5, 0), point(15, 0)), "along an edge");
        assert!(!BOX.blocks(point(-5, 5), point(0, 5)), "up to an edge");
        assert!(!BOX.blocks(point(-5, 5), point(5, -5)), "past a corner");
        assert!(BOX.blocks(point(5, 5), point(5, 5)), "a point inside");
    }

    #[test]
    fn circle_blocks_only_lines_through_its_inside() {
        let circle = Circle {
            center: point(0, 0),
            radius: 5,
        };
        assert!(circle.blocks(point(-10, 4), point(10, 4)));
        assert!(!circle.blocks(point(-10, 5), point(10, 5)), "touching");
        assert!(!circle.blocks(point(-10, 0), point(-6, 0)), "stops short");
    }

    #[test]
    fn directions_keep_their_strength_limits() {
        assert_eq!(Direction::toward(point(0, 0), point(0, 0)), Direction::NONE);
        assert_eq!(
            Direction::toward(point(0, 0), point(7, 0)),
            Direction::RIGHT
        );
        assert_eq!(Direction { x: 3_000, y: 0 }.limited(), Direction::RIGHT);
        assert_eq!(Direction { x: 300, y: 0 }.limited().x, 300);
    }
}
