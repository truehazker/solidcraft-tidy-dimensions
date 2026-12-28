//! Where arranged labels go: horizontal sizes in rows and vertical ones in columns outside the
//! shape, the shortest nearest to it. The rules are those ISO 129-1 and ASME Y14.5 share.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "[f64; 2]", into = "[f64; 2]")]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl From<[f64; 2]> for Vec2 {
    fn from([x, y]: [f64; 2]) -> Self {
        Self { x, y }
    }
}

impl From<Vec2> for [f64; 2] {
    fn from(v: Vec2) -> Self {
        [v.x, v.y]
    }
}

/// Labels keep one size on screen, so the spacing is what keeps them apart once the whole sketch
/// fits this many pixels: a small window, less its panels.
const WINDOW: Vec2 = Vec2 { x: 800.0, y: 480.0 };
/// The room `12.00 mm` takes.
const LABEL: Vec2 = Vec2 { x: 60.0, y: 20.0 };
/// From the shape to the first line and from each line to the next, in pixels. Rows leave more than
/// a label needs, because labels keep their size when the user zooms out, and SolidCraft pushes one
/// that touches another past its neighbours.
const ROWS: Gaps = Gaps {
    first: 44.0,
    next: 34.0,
};
const COLUMNS: Gaps = Gaps {
    first: 48.0,
    next: 66.0,
};
/// The least share of the window left to the shape, however many labels there are.
const MIN_SHAPE_SHARE: f64 = 0.25;
/// How far a staggered label moves along its line, in labels: two neighbours end up just over one
/// label apart.
const STAGGER: f64 = 0.55;
/// How far off level or upright a measurement may be and still count as straight, as a slope.
const LEVEL: f64 = 1e-3;
/// Places closer than this share of the shape count as the same place.
const SAME: f64 = 1e-3;
/// How far to each side of a line to look for what it cuts, as a share of the shape.
const NUDGE: f64 = 1e-6;
/// A size in the middle of the shape stays there when its lines would run out through more than
/// this share of the shape.
const LONG_RUN: f64 = 0.25;
/// The room labels need depends on how many lines there are, and the other way round.
const PASSES: usize = 4;

struct Gaps {
    first: f64,
    next: f64,
}

impl Gaps {
    fn of(axis: Axis) -> &'static Self {
        match axis {
            Axis::Horizontal => &ROWS,
            Axis::Vertical => &COLUMNS,
        }
    }

    /// From the shape to line number `line`, counted from one.
    fn out(&self, line: usize) -> f64 {
        self.first + (line - 1) as f64 * self.next
    }
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    min: Vec2,
    max: Vec2,
}

impl Bounds {
    fn around(points: impl IntoIterator<Item = Vec2>) -> Option<Self> {
        points.into_iter().fold(None, |bounds, p| {
            let b = bounds.unwrap_or(Bounds { min: p, max: p });
            Some(Bounds {
                min: Vec2 {
                    x: b.min.x.min(p.x),
                    y: b.min.y.min(p.y),
                },
                max: Vec2 {
                    x: b.max.x.max(p.x),
                    y: b.max.y.max(p.y),
                },
            })
        })
    }

    fn extent(self) -> f64 {
        (self.max.x - self.min.x).max(self.max.y - self.min.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

impl Axis {
    /// The axis a line from `a` to `b` runs along, or `None` when it is slanted.
    pub fn of(a: Vec2, b: Vec2) -> Option<Self> {
        let (dx, dy) = ((b.x - a.x).abs(), (b.y - a.y).abs());
        if dy <= dx * LEVEL {
            Some(Self::Horizontal)
        } else if dx <= dy * LEVEL {
            Some(Self::Vertical)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Below,
    Above,
    Left,
    Right,
}

impl Side {
    const ALL: [Self; 4] = [Self::Below, Self::Above, Self::Left, Self::Right];

    /// The two sides sizes of this axis can go to, the usual one first.
    fn of(axis: Axis) -> [Self; 2] {
        match axis {
            Axis::Horizontal => [Self::Below, Self::Above],
            Axis::Vertical => [Self::Right, Self::Left],
        }
    }

    /// The axis of the sizes that go here.
    fn axis(self) -> Axis {
        match self {
            Self::Below | Self::Above => Axis::Horizontal,
            Self::Left | Self::Right => Axis::Vertical,
        }
    }

    fn sign(self) -> f64 {
        match self {
            Self::Below | Self::Left => -1.0,
            Self::Above | Self::Right => 1.0,
        }
    }

    /// How far `p` is along a size on this side, and how far out towards the side.
    fn view(self, p: Vec2) -> (f64, f64) {
        match self.axis() {
            Axis::Horizontal => (p.x, p.y * self.sign()),
            Axis::Vertical => (p.y, p.x * self.sign()),
        }
    }

    /// The place `view` sees at these distances.
    fn point(self, along: f64, out: f64) -> Vec2 {
        match self.axis() {
            Axis::Horizontal => Vec2 {
                x: along,
                y: out * self.sign(),
            },
            Axis::Vertical => Vec2 {
                x: out * self.sign(),
                y: along,
            },
        }
    }
}

/// What the sizes measure: the box around everything, and the drawn curves as short straight
/// pieces.
pub struct Shape {
    bounds: Bounds,
    walls: Vec<[Vec2; 2]>,
}

impl Shape {
    pub fn new(points: impl IntoIterator<Item = Vec2>, walls: Vec<[Vec2; 2]>) -> Option<Self> {
        let points = points.into_iter().chain(walls.iter().flatten().copied());
        Some(Self {
            bounds: Bounds::around(points)?,
            walls,
        })
    }

    fn same(&self, a: f64, b: f64) -> bool {
        (a - b).abs() <= self.bounds.extent() * SAME
    }

    /// Whether two stretches share more than an end.
    fn overlap(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        a.1.min(b.1) - a.0.max(b.0) > self.bounds.extent() * SAME
    }

    fn edge(&self, side: Side) -> f64 {
        side.view(self.bounds.min)
            .1
            .max(side.view(self.bounds.max).1)
    }

    /// How many walls a straight line from `from` out to this side cuts. One that runs along a
    /// wall does not cut it.
    fn cuts(&self, from: Vec2, side: Side) -> usize {
        let (at, start) = side.view(from);
        let extent = self.bounds.extent();
        let cuts = |at: f64| {
            let cut = |wall: &&[Vec2; 2]| {
                let [a, b] = wall.map(|p| side.view(p));
                let across = (a.0 <= at) != (b.0 <= at);
                across && a.1 + (at - a.0) / (b.0 - a.0) * (b.1 - a.1) > start + extent * SAME
            };
            self.walls.iter().filter(cut).count()
        };
        cuts(at - extent * NUDGE).min(cuts(at + extent * NUDGE))
    }

    /// Whether no wall enters this box. One that touches its edge does not.
    fn clear(&self, area: Bounds) -> bool {
        let inset = self.bounds.extent() * SAME;
        let (min, max) = (area.min, area.max);
        !self.walls.iter().any(|&[a, b]| {
            let (mut from, mut to) = (0.0_f64, 1.0_f64);
            for (a, b, min, max) in [(a.x, b.x, min.x, max.x), (a.y, b.y, min.y, max.y)] {
                let (min, max) = (min + inset, max - inset);
                if a == b {
                    if a <= min || a >= max {
                        return false;
                    }
                } else {
                    let (p, q) = ((min - a) / (b - a), (max - a) / (b - a));
                    from = from.max(p.min(q));
                    to = to.min(p.max(q));
                }
            }
            from < to
        })
    }

    /// Sketch units per pixel once the shape and this many lines on each side fit the window.
    fn scale(&self, lines: [usize; 4]) -> f64 {
        let taken = |axis: Axis, label: f64| -> f64 {
            let out = |side: Side| match lines[side as usize] {
                0 => 0.0,
                n => Gaps::of(axis).out(n) + label / 2.0,
            };
            Side::of(axis).map(out).iter().sum()
        };
        let share = |window: f64, taken: f64| (window - taken).max(window * MIN_SHAPE_SHARE);
        let (min, max) = (self.bounds.min, self.bounds.max);
        let across = (max.x - min.x) / share(WINDOW.x, taken(Axis::Vertical, LABEL.x));
        let up = (max.y - min.y) / share(WINDOW.y, taken(Axis::Horizontal, LABEL.y));
        across.max(up)
    }
}

/// A size and the two points it measures between.
#[derive(Clone, Debug)]
pub struct Size {
    pub id: String,
    pub axis: Axis,
    pub ends: [Vec2; 2],
}

impl Size {
    /// Where it starts and stops along its own axis.
    fn span(&self) -> (f64, f64) {
        let [a, b] = self.ends.map(|p| match self.axis {
            Axis::Horizontal => p.x,
            Axis::Vertical => p.y,
        });
        (a.min(b), a.max(b))
    }

    fn length(&self) -> f64 {
        let (start, stop) = self.span();
        stop - start
    }

    fn middle(&self) -> f64 {
        let (start, stop) = self.span();
        (start + stop) / 2.0
    }

    /// The part of its line it needs: its span, or its label when that is wider.
    fn room(&self, scale: f64) -> (f64, f64) {
        let half = label_along(self.axis) * scale / 2.0;
        let (start, stop) = self.span();
        (
            start.min(self.middle() - half),
            stop.max(self.middle() + half),
        )
    }

    /// Whether it measures something within the shape, which no line reaches without cutting a
    /// wall.
    fn internal(&self, shape: &Shape) -> bool {
        let walled = |end: &Vec2| Side::of(self.axis).iter().all(|&s| shape.cuts(*end, s) > 0);
        self.ends.iter().all(walled)
    }
}

fn label_along(axis: Axis) -> f64 {
    match axis {
        Axis::Horizontal => LABEL.x,
        Axis::Vertical => LABEL.y,
    }
}

fn label_across(axis: Axis) -> f64 {
    match axis {
        Axis::Horizontal => LABEL.y,
        Axis::Vertical => LABEL.x,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrangement {
    /// Each size where its lines cut the shape least and run shortest.
    Tidy,
    /// As `Tidy`, but above and to the right where that cuts no more, and rooms measured inside.
    BuildingPlan,
    /// All rows on one side, and all columns on one side.
    Stack,
    /// As `Stack`, with neighbouring labels moved apart along their lines.
    Stagger,
    /// Every size of one axis on a single line.
    LineUp(Axis),
}

/// Where a size goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    /// Outside the shape, on a line counted from one.
    Line(Side, usize),
    /// Within the shape, with its label here.
    Inside(Vec2),
}

/// Sizes that share one line: a single one, or several that sit end to end.
struct Block {
    sizes: Vec<Size>,
    internal: bool,
}

impl Block {
    fn axis(&self) -> Axis {
        self.sizes[0].axis
    }

    fn span(&self) -> (f64, f64) {
        self.sizes.iter().map(Size::span).fold(
            (f64::INFINITY, f64::NEG_INFINITY),
            |(start, stop), (a, b)| (start.min(a), stop.max(b)),
        )
    }

    fn longest(&self) -> f64 {
        self.sizes.iter().map(Size::length).fold(0.0, f64::max)
    }

    /// Whether the two would be drawn over each other on one line.
    fn collides(&self, other: &Self, shape: &Shape, scale: f64) -> bool {
        self.sizes.iter().any(|a| {
            let clash = |b: &Size| shape.overlap(a.room(scale), b.room(scale));
            other.sizes.iter().any(clash)
        })
    }

    fn shares_an_end(&self, other: &Self, shape: &Shape) -> bool {
        let (a, b) = (self.span(), other.span());
        shape.same(a.0, b.1) || shape.same(a.1, b.0)
    }

    /// Whether they overlap with neither within the other, so on one side their lines must cross.
    fn tangles(&self, other: &Self, shape: &Shape) -> bool {
        let (a, b) = (self.span(), other.span());
        let apart = |p, q| !shape.same(p, q);
        shape.overlap(a, b) && apart(a.0, b.0) && apart(a.1, b.1) && (a.0 < b.0) == (a.1 < b.1)
    }
}

/// Whether two of these sizes, all of one axis, would be drawn over each other on a single line.
pub fn overlap(sizes: &[Size]) -> bool {
    let mut spans: Vec<_> = sizes.iter().map(Size::span).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    spans
        .windows(2)
        .any(|pair| pair[0].1 - pair[1].0 > (pair[0].1 - pair[0].0) * LEVEL)
}

/// How many walls the lines of these sizes cut on the way to a side, and how far they run.
fn way_out(sizes: &[Size], side: Side, shape: &Shape) -> (usize, f64) {
    let ends = || sizes.iter().flat_map(|s| s.ends);
    let run = |end| shape.edge(side) - side.view(end).1;
    (
        ends().map(|end| shape.cuts(end, side)).sum(),
        ends().map(run).sum(),
    )
}

/// The one side that suits all of these sizes best.
fn common_side(sizes: &[Size], axis: Axis, shape: &Shape) -> Side {
    let sizes: Vec<_> = sizes.iter().filter(|s| s.axis == axis).cloned().collect();
    let [usual, other] = Side::of(axis);
    let ((cuts, run), (other_cuts, other_run)) =
        (way_out(&sizes, usual, shape), way_out(&sizes, other, shape));
    let shorter = other_run < run && !shape.same(other_run, run);
    if other_cuts < cuts || (other_cuts == cuts && shorter) {
        other
    } else {
        usual
    }
}

/// Joins sizes that sit end to end, the shortest first, as long as their labels stay apart and
/// one side is as good for all of them as their own sides would be.
fn blocks(sizes: Vec<Size>, shape: &Shape, scale: f64) -> Vec<Block> {
    let mut left: Vec<_> = sizes
        .into_iter()
        .map(|size| Block {
            internal: size.internal(shape),
            sizes: vec![size],
        })
        .collect();
    let mut joined = Vec::new();
    while !left.is_empty() {
        let mut chain = left.remove(0);
        while let Some(next) = left.iter().position(|b| {
            b.axis() == chain.axis()
                && b.internal == chain.internal
                && b.shares_an_end(&chain, shape)
                && !b.collides(&chain, shape, scale)
        }) {
            chain.sizes.extend(left.remove(next).sizes);
        }
        let fewest_cuts = |sizes: &[Size]| {
            Side::of(sizes[0].axis)
                .map(|side| way_out(sizes, side, shape).0)
                .into_iter()
                .min()
        };
        let apart: usize = chain
            .sizes
            .iter()
            .filter_map(|s| fewest_cuts(std::slice::from_ref(s)))
            .sum();
        if fewest_cuts(&chain.sizes) > Some(apart) {
            joined.extend(chain.sizes.into_iter().map(|size| Block {
                sizes: vec![size],
                internal: chain.internal,
            }));
        } else {
            joined.push(chain);
        }
    }
    joined
}

/// Gives each size its place, the shortest nearest to the shape and an overall beyond its parts.
fn nest(sizes: &[Size], shape: &Shape, plan: bool, scale: f64) -> Vec<(Size, Spot)> {
    let mut blocks = blocks(sizes.to_vec(), shape, scale);
    let extent = |b: &Block| b.span().1 - b.span().0;
    blocks.sort_by(|a, b| {
        (a.longest().total_cmp(&b.longest())).then(extent(a).total_cmp(&extent(b)))
    });

    let mut lines: Vec<(Block, Side, usize)> = Vec::new();
    let mut inside: Vec<(Size, Bounds)> = Vec::new();
    let mut spots = Vec::new();
    for block in blocks {
        let [usual, other] = Side::of(block.axis());
        let ways = [usual, other].map(|side| {
            let (cuts, run) = way_out(&block.sizes, side, shape);
            let on_side = lines.iter().filter(|(_, s, _)| *s == side);
            let tangles = on_side.filter(|(b, _, _)| b.tangles(&block, shape)).count();
            let against_plan = plan && side.sign() < 0.0;
            (side, (cuts, against_plan, tangles), run)
        });
        let closer = ways[1].2 < ways[0].2 && !shape.same(ways[1].2, ways[0].2);
        let best = if ways[1].1 < ways[0].1 || (ways[1].1 == ways[0].1 && closer) {
            1
        } else {
            0
        };
        let (side, (cuts, ..), run) = ways[best];

        if block.internal {
            let ends = 2 * block.sizes.len();
            let limit = block.longest().max(shape.bounds.extent() * LONG_RUN);
            if plan || cuts > ends || run / ends as f64 > limit {
                let taken: Vec<_> = inside.iter().map(|(_, area)| *area).collect();
                let places = [side, ways[1 - best].0]
                    .into_iter()
                    .find_map(|side| place_inside(&block, side, shape, scale, &taken));
                if let Some(places) = places {
                    for (size, (at, area)) in block.sizes.into_iter().zip(places) {
                        inside.push((size.clone(), area));
                        spots.push((size, Spot::Inside(at)));
                    }
                    continue;
                }
            }
        }

        let nearest = lines
            .iter()
            .filter(|(b, s, _)| {
                let other_group = b.internal != block.internal && !b.shares_an_end(&block, shape);
                *s == side && (other_group || b.collides(&block, shape, scale))
            })
            .map(|(_, _, line)| line + 1)
            .max();
        lines.push((block, side, nearest.unwrap_or(1)));
    }
    spots.extend(lines.into_iter().flat_map(|(block, side, line)| {
        let on_line = move |size| (size, Spot::Line(side, line));
        block.sizes.into_iter().map(on_line)
    }));
    spots
}

/// The labels of a block on a line just beyond the points it measures, and the room each needs,
/// or `None` when something is in the way.
fn place_inside(
    block: &Block,
    side: Side,
    shape: &Shape,
    scale: f64,
    taken: &[Bounds],
) -> Option<Vec<(Vec2, Bounds)>> {
    let ends = block.sizes.iter().flat_map(|s| s.ends);
    let start = ends
        .map(|p| side.view(p).1)
        .fold(f64::NEG_INFINITY, f64::max);
    let out = start + Gaps::of(block.axis()).first * scale;
    let half = label_across(block.axis()) * scale / 2.0;
    let place = |size: &Size| {
        let (from, to) = size.room(scale);
        let area = Bounds::around([side.point(from, out - half), side.point(to, out + half)])?;
        let free = |other: &Bounds| {
            !shape.overlap((area.min.x, area.max.x), (other.min.x, other.max.x))
                || !shape.overlap((area.min.y, area.max.y), (other.min.y, other.max.y))
        };
        (shape.clear(area) && taken.iter().all(free))
            .then(|| (side.point(size.middle(), out), area))
    };
    block.sizes.iter().map(place).collect()
}

fn lines_used(spots: &[(Size, Spot)]) -> [usize; 4] {
    Side::ALL.map(|side| {
        let on_side = spots.iter().filter_map(|(_, spot)| match spot {
            Spot::Line(s, line) if *s == side => Some(*line),
            _ => None,
        });
        on_side.max().unwrap_or(0)
    })
}

pub fn arrange(
    arrangement: Arrangement,
    mut sizes: Vec<Size>,
    shape: &Shape,
) -> Vec<(String, Vec2)> {
    sizes.sort_by(|a, b| a.length().total_cmp(&b.length()));
    let spots = match arrangement {
        Arrangement::Tidy | Arrangement::BuildingPlan => {
            let plan = arrangement == Arrangement::BuildingPlan;
            let mut lines = [1; 4];
            let mut spots = Vec::new();
            for _ in 0..PASSES {
                spots = nest(&sizes, shape, plan, shape.scale(lines));
                let used = lines_used(&spots);
                if used == lines {
                    break;
                }
                lines = used;
            }
            spots
        }
        Arrangement::Stack | Arrangement::Stagger | Arrangement::LineUp(_) => {
            let common = [Axis::Horizontal, Axis::Vertical]
                .map(|axis| (axis, common_side(&sizes, axis, shape)));
            let mut used = [0; 4];
            let on_common = |size: Size| {
                let side = if size.axis == common[0].0 {
                    common[0].1
                } else {
                    common[1].1
                };
                let line = &mut used[side as usize];
                *line = match arrangement {
                    Arrangement::LineUp(_) => 1,
                    _ => *line + 1,
                };
                (size, Spot::Line(side, *line))
            };
            sizes.into_iter().map(on_common).collect()
        }
    };

    let scale = shape.scale(lines_used(&spots));
    let place = |(size, spot): (Size, Spot)| {
        let at = match spot {
            Spot::Inside(at) => at,
            Spot::Line(side, line) => {
                let shift = match arrangement {
                    Arrangement::Stagger => stagger(line, &size, scale),
                    _ => 0.0,
                };
                let out = shape.edge(side) + Gaps::of(size.axis).out(line) * scale;
                side.point(size.middle() + shift, out)
            }
        };
        (size.id, at)
    };
    spots.into_iter().map(place).collect()
}

/// How far a label moves along its line: back on odd lines and forward on even ones, by enough to
/// clear a neighbour but never near the end of a short size.
fn stagger(line: usize, size: &Size, scale: f64) -> f64 {
    let shift = (label_along(size.axis) * scale * STAGGER).min(size.length() / 4.0);
    if line % 2 == 1 { -shift } else { shift }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(id: &str, axis: Axis, from: [f64; 2], to: [f64; 2]) -> Size {
        Size {
            id: id.into(),
            axis,
            ends: [from.into(), to.into()],
        }
    }

    fn level(id: &str, y: f64, from: f64, to: f64) -> Size {
        size(id, Axis::Horizontal, [from, y], [to, y])
    }

    fn upright(id: &str, x: f64, from: f64, to: f64) -> Size {
        size(id, Axis::Vertical, [x, from], [x, to])
    }

    fn shape(outlines: &[&[[f64; 2]]]) -> Shape {
        let walls = outlines.iter().flat_map(|corners| {
            let next = corners.iter().cycle().skip(1);
            corners
                .iter()
                .zip(next)
                .map(|(a, b)| [(*a).into(), (*b).into()])
        });
        Shape::new([], walls.collect()).unwrap()
    }

    fn plate() -> Shape {
        shape(&[&[[0.0, 0.0], [100.0, 0.0], [100.0, 40.0], [0.0, 40.0]]])
    }

    /// Three sizes from the lower left corner, and one along the top.
    fn baseline() -> Vec<Size> {
        vec![
            level("long", 0.0, 0.0, 90.0),
            level("short", 0.0, 0.0, 30.0),
            level("middle", 0.0, 0.0, 60.0),
            level("top", 40.0, 0.0, 100.0),
        ]
    }

    /// Steps down to the right, or to the left when mirrored, with every edge measured.
    fn staircase(mirrored: bool) -> (Shape, Vec<Size>) {
        let x = |x: f64| if mirrored { 60.0 - x } else { x };
        let corners = [
            [0.0, 0.0],
            [60.0, 0.0],
            [60.0, 12.0],
            [44.0, 12.0],
            [44.0, 24.0],
            [26.0, 24.0],
            [26.0, 36.0],
            [0.0, 36.0],
        ]
        .map(|[px, y]| [x(px), y]);
        let sizes = vec![
            level("whole", 0.0, x(0.0), x(60.0)),
            level("tread 1", 36.0, x(0.0), x(26.0)),
            level("tread 2", 24.0, x(26.0), x(44.0)),
            level("tread 3", 12.0, x(44.0), x(60.0)),
            upright("height", x(0.0), 0.0, 36.0),
            upright("riser 1", x(60.0), 0.0, 12.0),
            upright("riser 2", x(44.0), 12.0, 24.0),
            upright("riser 3", x(26.0), 24.0, 36.0),
        ];
        (shape(&[&corners]), sizes)
    }

    const TREADS: [&str; 3] = ["tread 1", "tread 2", "tread 3"];
    const RISERS: [&str; 3] = ["riser 1", "riser 2", "riser 3"];

    fn at(places: &[(String, Vec2)], id: &str) -> Vec2 {
        places.iter().find(|(i, _)| i == id).unwrap().1
    }

    #[test]
    fn tidy_puts_the_shortest_nearest() {
        let places = arrange(Arrangement::Tidy, baseline(), &plate());
        let y = |id| at(&places, id).y;
        assert!(0.0 > y("short") && y("short") > y("middle") && y("middle") > y("long"));
        assert_eq!(at(&places, "short").x, 15.0);
    }

    #[test]
    fn tidy_keeps_the_steps_of_a_staircase_on_one_line_clear_of_the_shape() {
        for mirrored in [false, true] {
            let (shape, sizes) = staircase(mirrored);
            let places = arrange(Arrangement::Tidy, sizes, &shape);
            let open_side = |x: f64| if mirrored { x < 0.0 } else { x > 60.0 };
            let (row, column) = (at(&places, TREADS[0]).y, at(&places, RISERS[0]).x);
            assert!(row > 36.0 && open_side(column));
            assert!(TREADS.iter().all(|id| at(&places, id).y == row));
            assert!(RISERS.iter().all(|id| at(&places, id).x == column));
            assert!(at(&places, "whole").y < 0.0);
            assert!(!open_side(at(&places, "height").x));
        }
    }

    #[test]
    fn a_building_plan_puts_each_overall_beyond_its_parts_above_and_to_the_right() {
        let (shape, sizes) = staircase(false);
        let places = arrange(Arrangement::BuildingPlan, sizes, &shape);
        assert!(at(&places, "whole").y > at(&places, TREADS[0]).y);
        assert!(
            TREADS
                .iter()
                .all(|id| at(&places, id).y == at(&places, TREADS[0]).y)
        );
        assert!(at(&places, TREADS[0]).y > 36.0);
        assert!(at(&places, "height").x > at(&places, RISERS[0]).x);
        assert!(at(&places, RISERS[0]).x > 60.0);
    }

    #[test]
    fn a_slot_far_from_every_side_is_measured_inside_and_its_place_outside() {
        let shape = shape(&[
            &[[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]],
            &[[46.0, 40.0], [54.0, 40.0], [54.0, 60.0], [46.0, 60.0]],
        ]);
        let sizes = vec![
            level("width", 40.0, 46.0, 54.0),
            level("from the edge", 40.0, 0.0, 46.0),
        ];
        let places = arrange(Arrangement::Tidy, sizes, &shape);
        let width = at(&places, "width");
        assert!(width.x == 50.0 && (0.0..40.0).contains(&width.y));
        assert!(at(&places, "from the edge").y < 0.0);
    }

    #[test]
    fn a_hole_near_a_side_is_measured_outside_on_a_line_of_its_own() {
        let shape = shape(&[
            &[[0.0, 0.0], [100.0, 0.0], [100.0, 40.0], [0.0, 40.0]],
            &[[60.0, 5.0], [90.0, 5.0], [90.0, 15.0], [60.0, 15.0]],
        ]);
        let sizes = vec![
            level("hole", 5.0, 60.0, 90.0),
            level("edge", 0.0, 0.0, 40.0),
        ];
        let places = arrange(Arrangement::Tidy, sizes, &shape);
        let (hole, edge) = (at(&places, "hole").y, at(&places, "edge").y);
        assert!(hole < 0.0 && edge < 0.0 && hole != edge);
    }

    #[test]
    fn sizes_that_would_cross_go_to_opposite_sides() {
        let sizes = vec![
            level("a", 0.0, 0.0, 60.0),
            size("b", Axis::Horizontal, [30.0, 40.0], [100.0, 0.0]),
            level("c", 40.0, 30.0, 100.0),
        ];
        let places = arrange(Arrangement::Tidy, sizes, &plate());
        assert!(at(&places, "a").y < 0.0);
        assert!(at(&places, "c").y > 40.0);
        assert!(at(&places, "b").y > 40.0);
    }

    #[test]
    fn steps_narrower_than_their_labels_do_not_share_a_line() {
        let sizes = (0..3).map(|i| {
            let from = f64::from(i) * 2.0;
            level(&i.to_string(), 0.0, from, from + 2.0)
        });
        let places = arrange(Arrangement::Tidy, sizes.collect(), &plate());
        let mut rows: Vec<_> = places.iter().map(|(_, p)| p.y).collect();
        rows.sort_by(f64::total_cmp);
        rows.dedup();
        assert_eq!(rows.len(), 3);
    }

    #[test]
    fn stack_puts_every_row_on_one_side_with_even_gaps() {
        let places = arrange(Arrangement::Stack, baseline(), &plate());
        let y = ["short", "middle", "long", "top"].map(|id| at(&places, id).y);
        let gap = y[0] - y[1];
        assert!(y[0] < 0.0 && gap > 0.0);
        assert!(y.windows(2).all(|y| (y[0] - y[1] - gap).abs() < 1e-9));
    }

    #[test]
    fn stagger_moves_neighbouring_labels_apart_and_keeps_them_between_their_ends() {
        let mut sizes = baseline();
        sizes.push(level("tiny", 0.0, 0.0, 1.0));
        let (stacked, staggered) = (
            arrange(Arrangement::Stack, sizes.clone(), &plate()),
            arrange(Arrangement::Stagger, sizes, &plate()),
        );
        let shift = |id| at(&staggered, id).x - at(&stacked, id).x;
        assert!(
            shift("tiny") < 0.0
                && shift("short") > 0.0
                && shift("middle") < 0.0
                && shift("long") > 0.0
        );
        assert!((0.0..=1.0).contains(&at(&staggered, "tiny").x));
        assert_eq!(at(&staggered, "long").y, at(&stacked, "long").y);
    }

    #[test]
    fn line_up_shares_one_line_outside_the_shape() {
        let chain = vec![
            upright("a", 100.0, 0.0, 15.0),
            upright("b", 100.0, 15.0, 40.0),
            upright("c", 0.0, 40.0, 60.0),
        ];
        let places = arrange(Arrangement::LineUp(Axis::Vertical), chain, &plate());
        let x = at(&places, "a").x;
        assert!(x > 100.0);
        assert!(places.iter().all(|(_, p)| p.x == x));
        assert_eq!(at(&places, "b").y, 27.5);
    }

    #[test]
    fn sizes_in_a_chain_can_share_a_line_and_nested_ones_cannot() {
        let level = |from: f64, to: f64| level("s", 0.0, from, to);
        assert!(!overlap(&[
            level(30.0, 60.0),
            level(0.0, 30.0),
            level(80.0, 60.0)
        ]));
        assert!(overlap(&[level(0.0, 30.0), level(0.0, 60.0)]));
        assert!(overlap(&[
            level(0.0, 90.0),
            level(10.0, 20.0),
            level(30.0, 40.0)
        ]));
        assert!(!overlap(&[level(0.0, 30.0)]));
    }
}
