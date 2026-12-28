//! The open sketch, as `sketch.inspect` reports it.

use std::f64::consts::TAU;

use serde::Deserialize;

use crate::layout::{Axis, Shape, Size, Vec2};

#[derive(Deserialize)]
pub struct Sketch {
    pub id: u64,
    points: Vec<Point>,
    curves: Vec<Curve>,
    pub constraints: Vec<Constraint>,
}

#[derive(Deserialize)]
struct Point {
    id: String,
    at: Vec2,
}

/// An arc runs anticlockwise from its start. A spline has `points_at` instead of ends.
#[derive(Deserialize)]
struct Curve {
    #[serde(default)]
    construction: bool,
    start_at: Option<Vec2>,
    end_at: Option<Vec2>,
    center_at: Option<Vec2>,
    radius: Option<f64>,
    points_at: Option<Vec<Vec2>>,
}

/// The straight pieces a full circle is taken as.
const CIRCLE_PIECES: f64 = 48.0;

impl Curve {
    /// The curve as a run of points, close enough to tell what crosses it.
    fn trace(&self) -> Vec<Vec2> {
        if let Some(points) = &self.points_at {
            return points.clone();
        }
        let ends = self.start_at.zip(self.end_at);
        let Some((centre, radius)) = self.center_at.zip(self.radius) else {
            return ends.map_or_else(Vec::new, |(start, end)| vec![start, end]);
        };
        let angle = |p: Vec2| (p.y - centre.y).atan2(p.x - centre.x);
        let (from, sweep) = ends.map_or((0.0, TAU), |(start, end)| {
            (angle(start), (angle(end) - angle(start)).rem_euclid(TAU))
        });
        let pieces = (sweep / TAU * CIRCLE_PIECES).ceil().max(1.0);
        let point = |i: usize| {
            let (sin, cos) = (from + sweep * i as f64 / pieces).sin_cos();
            Vec2 {
                x: centre.x + radius * cos,
                y: centre.y + radius * sin,
            }
        };
        (0..=pieces as usize).map(point).collect()
    }
}

/// `p` and `q` are places in the sketch's points, `l` in its curves.
#[derive(Deserialize)]
pub struct Constraint {
    pub id: String,
    #[serde(rename = "type")]
    kind: String,
    p: Option<usize>,
    q: Option<usize>,
    l: Option<usize>,
}

impl Sketch {
    /// Everything drawn. Construction curves take up room but are no walls.
    pub fn shape(&self) -> Option<Shape> {
        let points = self
            .points
            .iter()
            .filter(|p| p.id != "origin")
            .map(|p| p.at);
        let walls = self
            .curves
            .iter()
            .filter(|c| !c.construction)
            .flat_map(|c| {
                let trace = c.trace();
                let pieces: Vec<_> = trace.windows(2).map(|pair| [pair[0], pair[1]]).collect();
                pieces
            });
        Shape::new(points, walls.collect())
    }

    /// What a level or upright size measures; `None` for a slanted size and any other constraint.
    pub fn straight_size(&self, constraint: &Constraint) -> Option<Size> {
        let point = |i: Option<usize>| Some(self.points.get(i?)?.at);
        let line = || {
            let curve = self.curves.get(constraint.l?)?;
            Some([curve.start_at?, curve.end_at?])
        };
        let (axis, ends) = match constraint.kind.as_str() {
            "distance_x" => (
                Axis::Horizontal,
                [point(constraint.p)?, point(constraint.q)?],
            ),
            "distance_y" => (Axis::Vertical, [point(constraint.p)?, point(constraint.q)?]),
            "distance" => {
                let ends = [point(constraint.p)?, point(constraint.q)?];
                (Axis::of(ends[0], ends[1])?, ends)
            }
            "length" => {
                let ends = line()?;
                (Axis::of(ends[0], ends[1])?, ends)
            }
            "point_line_distance" => {
                let (from, [a, b]) = (point(constraint.p)?, line()?);
                match Axis::of(a, b)? {
                    Axis::Horizontal => (Axis::Vertical, [from, Vec2 { x: from.x, y: a.y }]),
                    Axis::Vertical => (Axis::Horizontal, [from, Vec2 { x: a.x, y: from.y }]),
                }
            }
            _ => return None,
        };
        Some(Size {
            id: constraint.id.clone(),
            axis,
            ends,
        })
    }
}
