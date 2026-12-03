//! Finding a square route around obstacles (0.4.1; 0.4.2 adds nozzle-to-nozzle routing and the
//! racks). Obstacles are the boxes of every shape in the way, grown by the pipe's flange radius,
//! its insulation and the clearance. The route runs on a grid whose lines are the line's two
//! ends, the obstacles' edges and regular steps, never closer together than an elbow's room, so
//! every turn has its elbow; the search (A*) prices length, and each bend as `BEND` metres.

use crate::catalogue::Catalogue;
use crate::model::{Line, Project, P3};
use crate::parts::{add, mul, sub};
use crate::route::{Built, Part};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// What a bend costs, in metres of pipe.
pub const BEND: f64 = 1.5;
/// Grid lines at most this far apart where nothing else puts one.
const STEP: f64 = 1.0;
/// The search gives up after this many nodes.
const MAX_NODES: usize = 600_000;

/// An axis-aligned box.
pub type Box3 = (P3, P3);

/// Where a route starts or ends: a point and, at a nozzle or tee, the way it must leave.
#[derive(Clone, Copy, Debug)]
pub struct End { pub p: P3, pub d: Option<P3> }

/// What the router is asked: the ends, the lead off each attached end, the least distance between
/// two turns, how far round the ends it may go, and levels it prefers (rack tiers, with their
/// plan boxes: running there costs `prefer` of its length).
pub struct Ask { pub a: End, pub z: End, pub lead: f64, pub turn: f64, pub ground: f64, pub levels: Vec<(f64, Box3)>, pub prefer: f64,
    /// Below this height a level run costs `low_cost` times its length (it is in the way of
    /// people at grade); off by default.
    pub low: f64, pub low_cost: f64 }

/// The boxes of every part in the way, grown by `pad`: all but those `skip` names, and bolts.
pub fn obstacles(b: &Built, pad: f64, skip: impl Fn(&Part) -> bool) -> Vec<Box3> {
    let mut v = vec![];
    for q in b.parts.iter().filter(|q| q.kind != "bolts" && !skip(q)) {
        for s in &q.shapes {
            let (lo, hi) = s.aabb();
            v.push((sub(lo, [pad; 3]), add(hi, [pad; 3])));
        }
    }
    v
}

fn inside(o: &Box3, p: P3) -> bool { (0..3).all(|k| p[k] > o.0[k] + 1e-9 && p[k] < o.1[k] - 1e-9) }

/// Whether the straight run from `a` to `b` (along one axis) passes through a box.
fn crosses(o: &Box3, a: P3, b: P3) -> bool {
    (0..3).all(|k| { let (lo, hi) = (a[k].min(b[k]), a[k].max(b[k])); hi > o.0[k] + 1e-9 && lo < o.1[k] - 1e-9 })
}

/// Grid lines along one axis: the musts, obstacle edges, and steps, merged so no two are closer
/// than `gap` (a must wins over an edge, an edge over a step).
fn axis(must: &[f64], edges: &[f64], lo: f64, hi: f64, gap: f64) -> Vec<f64> {
    let mut all: Vec<(f64, u8)> = must.iter().map(|&v| (v, 2)).collect();
    all.extend(edges.iter().filter(|v| **v >= lo && **v <= hi).map(|&v| (v, 1)));
    let mut t = lo;
    while t <= hi { all.push((t, 0)); t += STEP; }
    all.push((hi, 0));
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, u8)> = vec![];
    for (v, m) in all {
        match out.last_mut() {
            Some(last) if v - last.0 < gap => { if m > last.1 { *last = (v, m); } }
            _ => out.push((v, m)),
        }
    }
    out.into_iter().map(|x| x.0).collect()
}

/// A square route from `ask.a` to `ask.z` clear of `obst`, as corner points (ends included), or
/// none when there is no way within reach.
pub fn find(obst: &[Box3], ask: &Ask) -> Option<Vec<P3>> {
    // Near the ends first; wider only when there is no way there (0.4.5).
    [6.0, 15.0, 30.0].iter().find_map(|m| find_within(obst, ask, *m))
}

/// A route searched within `margin` of the box round its two ends.
fn find_within(obst: &[Box3], ask: &Ask, margin: f64) -> Option<Vec<P3>> {
    let lead = |e: &End| e.d.map(|d| add(e.p, mul(d, ask.lead))).unwrap_or(e.p);
    let (s, e) = (lead(&ask.a), lead(&ask.z));
    let lo = [s[0].min(e[0]) - margin, s[1].min(e[1]) - margin, ask.ground + 0.05];
    let hi = [s[0].max(e[0]) + margin, s[1].max(e[1]) + margin, s[2].max(e[2]) + margin];
    let near: Vec<&Box3> = obst.iter().filter(|o| (0..3).all(|k| o.1[k] >= lo[k] && o.0[k] <= hi[k])).collect();
    // The ends' own runs must be clear.
    let mut grids: Vec<Vec<f64>> = vec![];
    for k in 0..3 {
        let edges: Vec<f64> = near.iter().flat_map(|o| [o.0[k] - 0.01, o.1[k] + 0.01]).collect();
        // The ends and the rack tiers' levels are kept exactly.
        let mut must = vec![s[k], e[k]];
        if k == 2 { must.extend(ask.levels.iter().map(|l| l.0)); }
        grids.push(axis(&must, &edges, lo[k].min(s[k]).min(e[k]), hi[k].max(s[k]).max(e[k]), ask.turn));
    }
    let (nx, ny, nz) = (grids[0].len(), grids[1].len(), grids[2].len());
    let at = |i: usize, j: usize, k: usize| [grids[0][i], grids[1][j], grids[2][k]];
    let find_ix = |g: &Vec<f64>, v: f64| g.iter().position(|x| (x - v).abs() < 1e-9);
    let si = [find_ix(&grids[0], s[0])?, find_ix(&grids[1], s[1])?, find_ix(&grids[2], s[2])?];
    let ei = [find_ix(&grids[0], e[0])?, find_ix(&grids[1], e[1])?, find_ix(&grids[2], e[2])?];
    let blocked = |p: P3| near.iter().any(|o| inside(o, p));
    if blocked(s) || blocked(e) { return None; }
    // Directions: ±x, ±y, ±z as 0..6; the ends' required directions.
    const DIRS: [[i64; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
    let dir_of = |d: P3| DIRS.iter().position(|v| (0..3).all(|k| (v[k] as f64 - d[k]).abs() < 1e-6));
    let start_dir = ask.a.d.and_then(dir_of);
    let end_dir = ask.z.d.map(|d| mul(d, -1.0)).and_then(dir_of);
    let cheap = |p: P3, q: P3| ask.levels.iter().any(|(z, (blo, bhi))| (p[2] - z).abs() < 1e-6 && (q[2] - z).abs() < 1e-6 && (0..2).all(|k| p[k].min(q[k]) >= blo[k] - 1e-6 && p[k].max(q[k]) <= bhi[k] + 1e-6));
    let key = |n: [usize; 3], d: usize| ((n[0] * ny + n[1]) * nz + n[2]) * 7 + d;
    let h = |p: P3| (0..3).map(|k| (p[k] - e[k]).abs()).sum::<f64>();
    let mut best: HashMap<usize, f64> = HashMap::new();
    let mut from: HashMap<usize, usize> = HashMap::new();
    let mut heap = BinaryHeap::new();
    let d0 = start_dir.unwrap_or(6);
    best.insert(key(si, d0), 0.0);
    heap.push(Reverse(((h(s) * 1000.0) as u64, key(si, d0))));
    let unkey = |k: usize| { let d = k % 7; let r = k / 7; ([r / (ny * nz), (r / nz) % ny, r % nz], d) };
    let mut done = None;
    let mut count = 0;
    while let Some(Reverse((_, k))) = heap.pop() {
        count += 1;
        if count > MAX_NODES { return None; }
        let (n, d) = unkey(k);
        let g = best[&k];
        // At the end's lead point, going any way but back out along the end's own run.
        if n == ei && end_dir.is_none_or(|ed| d == 6 || (DIRS[d][0] + DIRS[ed][0], DIRS[d][1] + DIRS[ed][1], DIRS[d][2] + DIRS[ed][2]) != (0, 0, 0)) { done = Some(k); break; }
        let p = at(n[0], n[1], n[2]);
        for (nd, v) in DIRS.iter().enumerate() {
            if d < 6 && (DIRS[d][0] + v[0], DIRS[d][1] + v[1], DIRS[d][2] + v[2]) == (0, 0, 0) { continue; }
            let m = [n[0] as i64 + v[0], n[1] as i64 + v[1], n[2] as i64 + v[2]];
            if m.iter().any(|x| *x < 0) || m[0] >= nx as i64 || m[1] >= ny as i64 || m[2] >= nz as i64 { continue; }
            let m = [m[0] as usize, m[1] as usize, m[2] as usize];
            let q = at(m[0], m[1], m[2]);
            if near.iter().any(|o| crosses(o, p, q)) { continue; }
            let len = (0..3).map(|k| (q[k] - p[k]).abs()).sum::<f64>();
            let level = (p[2] - q[2]).abs() < 1e-9;
            let mut c = g + if cheap(p, q) { len * ask.prefer } else if level && p[2] < ask.low { len * ask.low_cost } else { len };
            if d < 6 && d != nd { c += BEND; }
            // Arriving at the end other than along its own run costs the turn into it.
            if m == ei { if let Some(ed) = end_dir { if nd != ed { c += BEND; } } }
            let kk = key(m, nd);
            if best.get(&kk).is_none_or(|b| c < *b - 1e-12) {
                best.insert(kk, c);
                from.insert(kk, k);
                heap.push(Reverse((((c + h(q)) * 1000.0) as u64, kk)));
            }
        }
    }
    let mut k = done?;
    let mut nodes = vec![unkey(k).0];
    while let Some(&f) = from.get(&k) { nodes.push(unkey(f).0); k = f; }
    nodes.reverse();
    let mut pts = vec![ask.a.p];
    for n in nodes { pts.push(at(n[0], n[1], n[2])); }
    pts.push(ask.z.p);
    Some(simplify(pts))
}

/// Drops repeated points and points in the middle of a straight run.
pub fn simplify(pts: Vec<P3>) -> Vec<P3> {
    let mut v: Vec<P3> = vec![];
    for p in pts {
        if v.last().is_some_and(|l: &P3| (0..3).all(|k| (l[k] - p[k]).abs() < 1e-9)) { continue; }
        if v.len() >= 2 {
            let (a, b) = (v[v.len() - 2], v[v.len() - 1]);
            let (u, w) = (sub(b, a), sub(p, b));
            let cr = crate::parts::cross(u, w);
            if crate::parts::norm(cr) < 1e-9 && crate::parts::dot(u, w) > 0.0 { v.pop(); }
        }
        v.push(p);
    }
    v
}

/// A new route for a line around what it clashes with, keeping its ends and the way it leaves
/// them; none when there is no way within reach.
pub fn reroute(p: &Project, cat: &Catalogue, b: &Built, l: &Line, lead: f64) -> Option<Vec<P3>> {
    let (pa, pz) = (crate::route::end_port(p, cat, &l.from), crate::route::end_port(p, cat, &l.to));
    let a = End { p: pa.as_ref().map(|x| x.p).unwrap_or(*l.pts.first()?), d: pa.map(|x| x.d) };
    let z = End { p: pz.as_ref().map(|x| x.p).unwrap_or(*l.pts.last()?), d: pz.map(|x| x.d) };
    let fl = cat.flange(&l.nps, l.rating).map(|f| f.od).unwrap_or(cat.od(&l.nps) * 2.0);
    let pad = fl / 2.0 + l.insulation + p.settings.clearance + 0.01;
    // The line itself, and the tees it hangs on, are not in its way.
    let tees: Vec<(u32, u32)> = [&l.from, &l.to].iter().filter_map(|e| if let crate::model::End::Branch { line, item, .. } = e { Some((*line, *item)) } else { None }).collect();
    let obst = obstacles(b, pad, |q| q.line == l.id || tees.contains(&(q.line, q.item)));
    let elbow = cat.fitting(&l.nps).map(|f| f.elbow_lr).unwrap_or(cat.od(&l.nps) * 1.5);
    let ask = Ask { a, z, lead, turn: (2.0 * elbow + 0.1).max(0.3), ground: p.plot.ground, levels: vec![], prefer: 1.0, low: f64::NEG_INFINITY, low_cost: 1.0 };
    find(&obst, &ask)
}

/// Headroom at grade: below it a level run is in the way (m above grade).
pub const HEADROOM: f64 = 2.2;
/// What a run on a rack tier costs, per metre, against one metre elsewhere.
pub const ON_RACK: f64 = 0.25;

/// A route for a new line of size `nps` between two ends (0.4.2): round everything in the way,
/// on a pipe rack's tier where one is near (its runs there cost a quarter), and not low across
/// the plot where people walk.
pub fn between(p: &Project, cat: &Catalogue, b: &Built, a: End, z: End, nps: &str, lead: f64) -> Option<Vec<P3>> {
    let od = cat.od(nps);
    let fl = cat.flange(nps, p.settings.rating).map(|f| f.od).unwrap_or(od * 2.0);
    let c = p.settings.clearance;
    // Steel is passed by the pipe (flanges sit at joints, clear of the beams); the rest by the flange.
    let steel = |q: &Part| matches!(q.kind, "steel" | "rack" | "deck" | "stair" | "platform");
    let mut obst = obstacles(b, od / 2.0 + c + 0.005, |q| !steel(q));
    obst.extend(obstacles(b, fl / 2.0 + c + 0.01, steel));
    let mut levels = vec![];
    for r in &p.racks {
        let (u, v, len) = crate::rack::axes(r);
        let half = (r.width / 2.0 - 0.35).max(0.1);
        let corners = [add(r.a, mul(v, half)), add(r.a, mul(v, -half)), add(add(r.a, mul(u, len)), mul(v, half)), add(add(r.a, mul(u, len)), mul(v, -half))];
        let lo = [corners.iter().map(|q| q[0]).fold(f64::INFINITY, f64::min), corners.iter().map(|q| q[1]).fold(f64::INFINITY, f64::min), 0.0];
        let hi = [corners.iter().map(|q| q[0]).fold(f64::NEG_INFINITY, f64::max), corners.iter().map(|q| q[1]).fold(f64::NEG_INFINITY, f64::max), 0.0];
        for t in &r.tiers { levels.push((crate::rack::on_tier(*t, od, 0.0), (lo, hi))); }
    }
    let elbow = cat.fitting(nps).map(|f| f.elbow_lr).unwrap_or(od * 1.5);
    let ask = Ask { a, z, lead, turn: (2.0 * elbow + 0.1).max(0.3), ground: p.plot.ground, levels, prefer: ON_RACK, low: p.plot.ground + HEADROOM, low_cost: 1.5 };
    find(&obst, &ask)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_looks_further_when_there_is_no_way_close_by() {
        // A wall 20 m wide between the ends: round it means going 10 m out to the side.
        let obst = vec![([4.0, -10.0, 0.0], [6.0, 10.0, 20.0])];
        let ask = Ask { a: End { p: [0.0, 0.0, 1.0], d: Some([1.0, 0.0, 0.0]) }, z: End { p: [10.0, 0.0, 1.0], d: Some([-1.0, 0.0, 0.0]) }, lead: 0.5, turn: 0.6, ground: 0.0, levels: vec![], prefer: 1.0, low: f64::NEG_INFINITY, low_cost: 1.0 };
        let pts = find(&obst, &ask).expect("found round the end of the wall");
        assert!(pts.iter().any(|p| p[1].abs() >= 10.0), "{pts:?}");
        for w in pts.windows(2) { assert!(!crosses(&obst[0], w[0], w[1]), "{pts:?}"); }
    }

    #[test]
    fn a_route_goes_round_a_box_with_room_for_its_elbows() {
        let obst = vec![([4.0, -1.0, 0.0], [6.0, 1.0, 3.0])];
        let ask = Ask { a: End { p: [0.0, 0.0, 1.0], d: Some([1.0, 0.0, 0.0]) }, z: End { p: [10.0, 0.0, 1.0], d: Some([-1.0, 0.0, 0.0]) }, lead: 0.5, turn: 0.6, ground: 0.0, levels: vec![], prefer: 1.0, low: f64::NEG_INFINITY, low_cost: 1.0 };
        let pts = find(&obst, &ask).unwrap();
        // Square, clear of the box, and leaving and arriving along the ends' directions.
        for w in pts.windows(2) {
            let d = sub(w[1], w[0]);
            assert_eq!(d.iter().filter(|v| v.abs() > 1e-9).count(), 1, "square: {pts:?}");
            assert!(!crosses(&obst[0], w[0], w[1]), "clear: {pts:?}");
        }
        let (first, last) = (sub(pts[1], pts[0]), sub(pts[pts.len() - 1], pts[pts.len() - 2]));
        assert!(first[0] >= 0.5 && first[1] == 0.0 && first[2] == 0.0 && last[0] >= 0.5 && last[1] == 0.0 && last[2] == 0.0, "{pts:?}");
        // Turns at least an elbow's room apart.
        for w in pts.windows(2).skip(1).take(pts.len().saturating_sub(3)) { assert!(crate::parts::dist(w[0], w[1]) >= 0.6 - 1e-9, "{pts:?}"); }
        // Nothing in the way: straight through.
        let pts = find(&[], &ask).unwrap();
        assert_eq!(pts.len(), 2, "{pts:?}");
    }
}
