//! Gesture engine. Owned by task #20.
//!
//! Plain Rust, no browser types ([ADR 0010]): how a swipe is read, and which touches near the
//! left or right edge are ignored.
//!
//! [ADR 0010]: ../../../docs/adr/0010-generic-ui-components-in-pumpen-ui.md

/// A point in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A drag or swipe direction (screen coordinates: y grows downwards).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// Dominant direction from `start` to `current`, if it is far and clear enough.
pub fn classify(start: Point, current: Point, min_px: f64, dominance: f64) -> Option<Direction> {
    let dx = current.x - start.x;
    let dy = current.y - start.y;
    let (ax, ay) = (dx.abs(), dy.abs());
    if ax >= ay {
        if ax >= min_px && ax >= dominance * ay {
            return Some(if dx >= 0.0 {
                Direction::Right
            } else {
                Direction::Left
            });
        }
    } else if ay >= min_px && ay >= dominance * ax {
        return Some(if dy >= 0.0 {
            Direction::Down
        } else {
            Direction::Up
        });
    }
    None
}

/// True when `x` lies within `guard_px` of the left or right edge.
pub fn edge_blocked(x: f64, viewport_width: f64, guard_px: f64) -> bool {
    x < guard_px || x > viewport_width - guard_px
}

/// Tuning of a swipe.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwipeConfig {
    pub min_px: f64,
    pub dominance: f64,
    pub edge_guard_px: f64,
}

impl Default for SwipeConfig {
    fn default() -> Self {
        Self {
            min_px: 40.0,
            dominance: 1.5,
            edge_guard_px: 48.0,
        }
    }
}

/// Classify a finished swipe; `None` if it started in the edge guard,
/// is unclear, too short, or goes a direction that is not allowed.
pub fn classify_swipe(
    start: Point,
    end: Point,
    viewport_width: f64,
    allowed: &[Direction],
    config: SwipeConfig,
) -> Option<Direction> {
    if edge_blocked(start.x, viewport_width, config.edge_guard_px) {
        return None;
    }
    classify(start, end, config.min_px, config.dominance).filter(|d| allowed.contains(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: f64 = 400.0;

    fn p(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    #[test]
    fn classify_axes_and_diagonal() {
        let s = p(100.0, 100.0);
        assert_eq!(
            classify(s, p(200.0, 110.0), 40.0, 1.5),
            Some(Direction::Right)
        );
        assert_eq!(classify(s, p(0.0, 110.0), 40.0, 1.5), Some(Direction::Left));
        assert_eq!(
            classify(s, p(110.0, 200.0), 40.0, 1.5),
            Some(Direction::Down)
        );
        assert_eq!(classify(s, p(90.0, 0.0), 40.0, 1.5), Some(Direction::Up));
        assert_eq!(classify(s, p(180.0, 170.0), 40.0, 1.5), None);
        assert_eq!(classify(s, p(120.0, 100.0), 40.0, 1.5), None);
    }

    #[test]
    fn swipe_edge_guard_and_allowed() {
        let cfg = SwipeConfig::default();
        let a = [Direction::Left, Direction::Right];
        assert_eq!(
            classify_swipe(p(100.0, 100.0), p(250.0, 100.0), W, &a, cfg),
            Some(Direction::Right)
        );
        assert_eq!(
            classify_swipe(p(30.0, 100.0), p(250.0, 100.0), W, &a, cfg),
            None
        );
        assert_eq!(
            classify_swipe(p(380.0, 100.0), p(250.0, 100.0), W, &a, cfg),
            None
        );
        assert_eq!(
            classify_swipe(p(100.0, 100.0), p(100.0, 250.0), W, &a, cfg),
            None
        );
    }
}
