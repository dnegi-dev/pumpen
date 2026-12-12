//! Gesture engine. Owned by task #20.
//!
//! Plain Rust, no browser types ([ADR 0010]): time comes in as `now_ms`.
//! Rules follow [ADR 0009]: drag to the end of a direction, hold until the
//! ring fills, lift to confirm; touches near the left or right edge are ignored.
//!
//! [ADR 0009]: ../../../docs/adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md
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

impl Direction {
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    pub fn is_horizontal(self) -> bool {
        matches!(self, Direction::Left | Direction::Right)
    }

    /// Unit vector of the direction.
    fn unit(self) -> (f64, f64) {
        match self {
            Direction::Up => (0.0, -1.0),
            Direction::Down => (0.0, 1.0),
            Direction::Left => (-1.0, 0.0),
            Direction::Right => (1.0, 0.0),
        }
    }
}

/// Tuning of a hold-to-confirm drag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragConfig {
    /// Distance from the start at which the end zone begins.
    pub end_distance_px: f64,
    /// The visual offset never exceeds this.
    pub max_travel_px: f64,
    /// How long the finger must stay in the end zone.
    pub hold_ms: f64,
    /// Touches starting this close to the left or right edge are ignored.
    pub edge_guard_px: f64,
    /// The dominant axis must be at least this many times the other axis.
    pub dominance: f64,
}

impl Default for DragConfig {
    fn default() -> Self {
        Self {
            end_distance_px: 120.0,
            max_travel_px: 140.0,
            hold_ms: 2000.0,
            edge_guard_px: 48.0,
            dominance: 1.5,
        }
    }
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

/// What the UI should draw after a pointer move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragFrame {
    pub offset: (f64, f64),
    pub direction: Option<Direction>,
    pub in_end_zone: bool,
    /// Hold progress, 0..=1.
    pub ring: f64,
}

/// Result of lifting the finger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Confirmed(Direction),
    Cancelled,
}

/// A hold-to-confirm drag in progress.
#[derive(Debug, Clone)]
pub struct DragState {
    start: Point,
    allowed: Vec<Direction>,
    config: DragConfig,
    direction: Option<Direction>,
    in_end_zone: bool,
    ring_start_ms: Option<f64>,
    cancelled: bool,
}

impl DragState {
    /// Start a drag; `None` when the start lies within the edge guard.
    pub fn begin(
        start: Point,
        viewport_width: f64,
        allowed: &[Direction],
        config: DragConfig,
    ) -> Option<DragState> {
        if edge_blocked(start.x, viewport_width, config.edge_guard_px) {
            return None;
        }
        Some(DragState {
            start,
            allowed: allowed.to_vec(),
            config,
            direction: None,
            in_end_zone: false,
            ring_start_ms: None,
            cancelled: false,
        })
    }

    fn ring_at(&self, now_ms: f64) -> f64 {
        match self.ring_start_ms {
            Some(t0) if self.in_end_zone => {
                if self.config.hold_ms <= 0.0 {
                    1.0
                } else {
                    ((now_ms - t0) / self.config.hold_ms).clamp(0.0, 1.0)
                }
            }
            _ => 0.0,
        }
    }

    /// Feed a pointer position.
    pub fn update(&mut self, point: Point, now_ms: f64) -> DragFrame {
        let dx = point.x - self.start.x;
        let dy = point.y - self.start.y;
        let raw = if dx.abs() >= dy.abs() {
            if dx >= 0.0 {
                Direction::Right
            } else {
                Direction::Left
            }
        } else if dy >= 0.0 {
            Direction::Down
        } else {
            Direction::Up
        };
        let dir = if (dx != 0.0 || dy != 0.0) && self.allowed.contains(&raw) {
            Some(raw)
        } else {
            None
        };

        let (distance, offset) = match dir {
            Some(d) => {
                let (ux, uy) = d.unit();
                let dist = (dx * ux + dy * uy).max(0.0);
                let clamped = dist.min(self.config.max_travel_px);
                (dist, (ux * clamped, uy * clamped))
            }
            None => (0.0, (0.0, 0.0)),
        };

        let in_zone = dir.is_some() && distance >= self.config.end_distance_px;
        if !in_zone || dir != self.direction {
            self.ring_start_ms = None;
        }
        if in_zone && self.ring_start_ms.is_none() {
            self.ring_start_ms = Some(now_ms);
        }
        self.direction = dir;
        self.in_end_zone = in_zone;

        DragFrame {
            offset,
            direction: dir,
            in_end_zone: in_zone,
            ring: self.ring_at(now_ms),
        }
    }

    /// The finger lifts.
    pub fn release(&self, now_ms: f64) -> Outcome {
        match self.direction {
            Some(d) if !self.cancelled && self.in_end_zone && self.ring_at(now_ms) >= 1.0 => {
                Outcome::Confirmed(d)
            }
            _ => Outcome::Cancelled,
        }
    }

    /// The browser cancelled the pointer (`pointercancel`).
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.direction = None;
        self.in_end_zone = false;
        self.ring_start_ms = None;
    }
}

/// Tuning of a swipe without hold.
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

    fn drag(allowed: &[Direction]) -> DragState {
        DragState::begin(p(200.0, 300.0), W, allowed, DragConfig::default()).unwrap()
    }

    #[test]
    fn direction_helpers() {
        assert_eq!(Direction::Left.opposite(), Direction::Right);
        assert_eq!(Direction::Up.opposite(), Direction::Down);
        assert!(Direction::Right.is_horizontal());
        assert!(!Direction::Down.is_horizontal());
    }

    #[test]
    fn edge_guard_on_begin() {
        let cfg = DragConfig::default();
        let a = [Direction::Right];
        assert!(DragState::begin(p(47.0, 10.0), W, &a, cfg).is_none());
        assert!(DragState::begin(p(48.0, 10.0), W, &a, cfg).is_some());
        assert!(DragState::begin(p(352.0, 10.0), W, &a, cfg).is_some());
        assert!(DragState::begin(p(353.0, 10.0), W, &a, cfg).is_none());
    }

    #[test]
    fn hold_full_confirms() {
        let mut d = drag(&[Direction::Right]);
        let f = d.update(p(330.0, 300.0), 1000.0);
        assert!(f.in_end_zone);
        assert_eq!(f.ring, 0.0);
        let f = d.update(p(330.0, 300.0), 3000.0);
        assert_eq!(f.ring, 1.0);
        assert_eq!(d.release(3000.0), Outcome::Confirmed(Direction::Right));
    }

    #[test]
    fn short_hold_cancels() {
        let mut d = drag(&[Direction::Right]);
        d.update(p(330.0, 300.0), 1000.0);
        let f = d.update(p(330.0, 300.0), 2000.0);
        assert!((f.ring - 0.5).abs() < 1e-9);
        assert_eq!(d.release(2999.0), Outcome::Cancelled);
    }

    #[test]
    fn full_ring_then_back_to_middle_cancels() {
        let mut d = drag(&[Direction::Right]);
        d.update(p(330.0, 300.0), 0.0);
        assert_eq!(d.update(p(330.0, 300.0), 2500.0).ring, 1.0);
        let f = d.update(p(250.0, 300.0), 2600.0);
        assert!(!f.in_end_zone);
        assert_eq!(f.ring, 0.0);
        assert_eq!(d.release(2600.0), Outcome::Cancelled);
    }

    #[test]
    fn leaving_end_zone_resets_ring() {
        let mut d = drag(&[Direction::Right]);
        d.update(p(330.0, 300.0), 0.0);
        assert!(d.update(p(330.0, 300.0), 1500.0).ring > 0.7);
        d.update(p(250.0, 300.0), 1600.0);
        let f = d.update(p(330.0, 300.0), 1700.0);
        assert_eq!(f.ring, 0.0);
        let f = d.update(p(330.0, 300.0), 2700.0);
        assert!((f.ring - 0.5).abs() < 1e-9);
        assert_eq!(d.release(2700.0), Outcome::Cancelled);
    }

    #[test]
    fn disallowed_direction_has_no_offset_or_ring() {
        let mut d = drag(&[Direction::Right]);
        let f = d.update(p(60.0, 300.0), 0.0);
        assert_eq!(f.offset, (0.0, 0.0));
        assert_eq!(f.direction, None);
        assert!(!f.in_end_zone);
        let f = d.update(p(60.0, 300.0), 5000.0);
        assert_eq!(f.ring, 0.0);
        assert_eq!(d.release(5000.0), Outcome::Cancelled);
    }

    #[test]
    fn offset_follows_allowed_axis_only_and_clamps() {
        let mut d = drag(&[Direction::Right]);
        let f = d.update(p(250.0, 320.0), 0.0);
        assert_eq!(f.offset, (50.0, 0.0));
        assert_eq!(f.direction, Some(Direction::Right));
        let f = d.update(p(390.0, 300.0), 0.0);
        assert_eq!(f.offset, (140.0, 0.0));
        let mut u = drag(&[Direction::Up]);
        let f = u.update(p(200.0, 100.0), 0.0);
        assert_eq!(f.offset, (0.0, -140.0));
    }

    #[test]
    fn cancel_blocks_confirm() {
        let mut d = drag(&[Direction::Right]);
        d.update(p(330.0, 300.0), 0.0);
        d.update(p(330.0, 300.0), 3000.0);
        d.cancel();
        assert_eq!(d.release(3000.0), Outcome::Cancelled);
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
