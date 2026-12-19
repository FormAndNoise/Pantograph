
use crate::types::*;

pub struct TraceOptions {
    pub turdsize: f64,
    pub flat: bool,
    pub epsilon: f64,
    pub angle_threshold: f64,
}

impl Default for TraceOptions {
    fn default() -> Self {
        Self {
            turdsize: 2.0,
            flat: false,
            epsilon: 0.5,
            angle_threshold: 0.5,
        }
    }
}

/// Section 4: Full vectorization pipeline using pixel-boundary contour extraction.
pub fn trace(mask: &BinaryImage, opt: &TraceOptions) -> Vec<Vec<PathNode>> {
    let mut paths = Vec::new();
    let loops = extract_boundary_loops(mask);

    for loop_points in loops {
        if loop_points.len() < 4 {
            continue;
        }
        let area = polygon_area(&loop_points);
        if area < opt.turdsize {
            continue; // discard speckle below turdsize threshold
        }
        let simplified = douglas_peucker(&loop_points, opt.epsilon);
        let nodes = curve_fit(&simplified, opt);
        if !nodes.is_empty() {
            paths.push(nodes);
        }
    }
    paths
}

/// Section 4.1: Exact pixel-boundary (crack-following) contour extraction.
///
/// Each filled pixel `(x, y)` occupies the unit square `[x, x + 1] x [y, y + 1]`.
/// Outer contours walk clockwise in screen coordinates (`y` downward); inner holes
/// walk counter-clockwise so SVG `fill-rule="evenodd"` renders them cleanly.
fn extract_boundary_loops(mask: &BinaryImage) -> Vec<Vec<Point>> {
    use std::collections::HashMap;

    let w = mask.width;
    let h = mask.height;
    let is_filled = |x: isize, y: isize| -> bool {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            false
        } else {
            mask.pixels[y as usize * w + x as usize]
        }
    };

    // Directed grid edges: (from_x, from_y) -> list of (to_x, to_y, dir)
    // Directions: 0=E (+1,0), 1=S (0,+1), 2=W (-1,0), 3=N (0,-1)
    let mut edges: HashMap<(usize, usize), Vec<(usize, usize, u8)>> = HashMap::new();
    for y in 0..h {
        for x in 0..w {
            if !mask.pixels[y * w + x] {
                continue;
            }
            let xi = x as isize;
            let yi = y as isize;
            if !is_filled(xi, yi - 1) {
                edges.entry((x, y)).or_default().push((x + 1, y, 0));
            }
            if !is_filled(xi + 1, yi) {
                edges.entry((x + 1, y)).or_default().push((x + 1, y + 1, 1));
            }
            if !is_filled(xi, yi + 1) {
                edges.entry((x + 1, y + 1)).or_default().push((x, y + 1, 2));
            }
            if !is_filled(xi - 1, yi) {
                edges.entry((x, y + 1)).or_default().push((x, y, 3));
            }
        }
    }

    // Deterministic top-to-bottom, left-to-right starting vertices
    let mut keys: Vec<(usize, usize)> = edges.keys().copied().collect();
    keys.sort_by_key(|&(x, y)| (y, x));

    let mut loops = Vec::new();
    for start in keys {
        while let Some(first_edge) = edges.get_mut(&start).and_then(|v| {
            if v.is_empty() { None } else { Some(v.remove(0)) }
        }) {
            let mut pts = Vec::new();
            pts.push(Point { x: start.0 as f64, y: start.1 as f64 });

            let mut curr = (first_edge.0, first_edge.1);
            let mut prev_dir = first_edge.2;
            pts.push(Point { x: curr.0 as f64, y: curr.1 as f64 });

            while curr != start {
                let next_opt = edges.get_mut(&curr).and_then(|cands| {
                    if cands.is_empty() {
                        return None;
                    }
                    // Prefer right-turn (prev_dir+1), then straight (prev_dir), then left-turn (prev_dir+3)
                    let preferred = [(prev_dir + 1) % 4, prev_dir, (prev_dir + 3) % 4, (prev_dir + 2) % 4];
                    let pick_idx = preferred
                        .iter()
                        .find_map(|&d| cands.iter().position(|e| e.2 == d))
                        .unwrap_or(0);
                    Some(cands.remove(pick_idx))
                });
                match next_opt {
                    Some((nx, ny, ndir)) => {
                        curr = (nx, ny);
                        prev_dir = ndir;
                        pts.push(Point { x: curr.0 as f64, y: curr.1 as f64 });
                    }
                    None => break,
                }
            }
            loops.push(pts);
        }
    }
    loops
}

/// Shoelace polygon area
fn polygon_area(pts: &[Point]) -> f64 {
    let n = pts.len();
    if n < 3 {
        return 0.0;
    }
    let mut area = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        area += pts[i].x * pts[j].y - pts[j].x * pts[i].y;
    }
    0.5 * area.abs()
}

/// Section 4.2: Douglas-Peucker simplification
fn douglas_peucker(points: &[Point], epsilon: f64) -> Vec<Point> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let start = points[0];
    let end = points[points.len() - 1];

    // Find point with max perpendicular distance
    let mut max_dist = 0.0;
    let mut max_idx = 0;
    for i in 1..points.len() - 1 {
        let d = perpendicular_distance(points[i], start, end);
        if d > max_dist {
            max_dist = d;
            max_idx = i;
        }
    }

    if max_dist > epsilon {
        // Recursively simplify both halves
        let mut left = douglas_peucker(&points[..=max_idx], epsilon);
        let mut right = douglas_peucker(&points[max_idx..], epsilon);
        // Combine, skipping the duplicate point at the split
        left.pop();
        left.append(&mut right);
        left
    } else {
        vec![start, end]
    }
}

/// Perpendicular distance from point p to line segment a-b
fn perpendicular_distance(p: Point, a: Point, b: Point) -> f64 {
    let num = ((b.y - a.y) * p.x - (b.x - a.x) * p.y + b.x * a.y - b.y * a.x).abs();
    let den = ((b.y - a.y).powi(2) + (b.x - a.x).powi(2)).sqrt();
    if den < 1e-9 {
        // a and b are the same point
        ((p.x - a.x).powi(2) + (p.y - a.y).powi(2)).sqrt()
    } else {
        num / den
    }
}

/// Section 4.3: Corner detection & Bezier fitting
fn curve_fit(points: &[Point], opt: &TraceOptions) -> Vec<PathNode> {
    if points.len() < 2 {
        return vec![];
    }
    let mut nodes = Vec::new();
    nodes.push(PathNode::MoveTo(points[0]));

    if opt.flat {
        for pt in &points[1..] {
            nodes.push(PathNode::LineTo(*pt));
        }
        // close if first == last?
    } else {
        // Process segment by segment, detecting corners
        let mut i = 1;
        while i < points.len() {
            if i < points.len() - 1 {
                let prev = points[i - 1];
                let curr = points[i];
                let next = points[i + 1];

                let v1 = Point {
                    x: curr.x - prev.x,
                    y: curr.y - prev.y,
                };
                let v2 = Point {
                    x: next.x - curr.x,
                    y: next.y - curr.y,
                };
                let mag1 = (v1.x.powi(2) + v1.y.powi(2)).sqrt();
                let mag2 = (v2.x.powi(2) + v2.y.powi(2)).sqrt();
                let cos_theta = if mag1 < 1e-9 || mag2 < 1e-9 {
                    1.0 // treat as straight
                } else {
                    (v1.x * v2.x + v1.y * v2.y) / (mag1 * mag2)
                };
                let theta = cos_theta.clamp(-1.0, 1.0).acos();

                if theta > opt.angle_threshold {
                    // Sharp corner: line to current point
                    nodes.push(PathNode::LineTo(curr));
                    i += 1;
                } else {
                    // Smooth segment: fit cubic Bezier using least-squares method (sec 4.3 formula)
                    // Here we use the simple heuristic: C1 = P_B + V1/3, C2 = P_C - V2/3
                    let c1 = Point {
                        x: curr.x + v1.x / 3.0,
                        y: curr.y + v1.y / 3.0,
                    };
                    let c2 = Point {
                        x: next.x - v2.x / 3.0,
                        y: next.y - v2.y / 3.0,
                    };
                    nodes.push(PathNode::CurveTo {
                        control1: c1,
                        control2: c2,
                        to: next,
                    });
                    i += 2;
                }
            } else {
                // Last point: just line to it
                nodes.push(PathNode::LineTo(points[i]));
                i += 1;
            }
        }
    }
    // If the loop is closed (first point equals last), add Close
    if nodes.len() > 1 {
        let first = match &nodes[0] {
            PathNode::MoveTo(p) => *p,
            _ => unreachable!(),
        };
        let last = match &nodes[nodes.len() - 1] {
            PathNode::LineTo(p) => *p,
            PathNode::CurveTo { to, .. } => *to,
            PathNode::Close => first, // already closed
            _ => unreachable!(),
        };
        if (first.x - last.x).abs() < 1e-6 && (first.y - last.y).abs() < 1e-6 {
            // The last explicit point is the same as the start; replace it with Close
            nodes.pop();
            nodes.push(PathNode::Close);
        }
    }
    nodes
}