//! Routing: turns the model into parts. Each line's path (its corner points) becomes straight
//! pipes and spec elbows at every turn (long or short radius, with exact cut-backs from the
//! elbow table), reducers where sizes change, flanges, gaskets and bolt sets where the line meets
//! a flanged nozzle, and the components placed on it (valves, strainers, flange pairs, tees,
//! reducers), each taking the line's size and class. Turns that are not 90° or 45°, turns too
//! tight for their elbows and components that do not fit are reported and not drawn.
//!
//! It also finds the point on a line nearest a dropped component (`snap`) and builds an
//! orthogonal path between two ports (`orthogonal`).

use crate::catalogue::{nps_index, Catalogue, NPS};
use crate::equipment;
use crate::model::{Actuator, End, Item, ItemKind, Line, Project, Radius, Term, P3};
use crate::parts::{add, cross, dist, dot, frame, mul, norm, rotate, sub, unit, Port, Shape};
use serde::Serialize;
use std::collections::HashMap;

/// A generated part with its ports.
#[derive(Clone, Debug, Serialize)]
pub struct Part {
    /// pipe, elbow90, elbow45, tee, reducer, cap, flange, blind, gasket, bolts, gate, globe,
    /// check, ball, strainer; equipment and nozzle for equipment.
    pub kind: &'static str,
    pub line: u32,
    pub equip: u32,
    pub item: u32,
    /// The path segment it lies on (-1: not on a segment); for elbows, the segment before it.
    pub seg: i32,
    pub nps: String,
    pub nps2: String,
    pub rating: u32,
    pub ports: Vec<Port>,
    pub shapes: Vec<Shape>,
    /// Centreline length (m).
    pub length: f64,
    /// Elbows: the corner point; tees: the centre point.
    pub corner: Option<P3>,
    /// Bolt sets: number of studs, stud diameter and length (m).
    pub bolts: Option<(u32, f64, f64)>,
    /// Elbows: "LR" or "SR"; nozzles: the nozzle tag.
    pub note: String,
    pub insulation: f64,
}

impl Part {
    fn new(kind: &'static str, line: &Line) -> Part {
        Part { kind, line: line.id, equip: 0, item: 0, seg: -1, nps: line.nps.clone(), nps2: String::new(), rating: 0, ports: vec![], shapes: vec![], length: 0.0, corner: None, bolts: None, note: String::new(), insulation: line.insulation }
    }
    pub fn is_pipe_like(&self) -> bool {
        !matches!(self.kind, "equipment" | "nozzle" | "bolts" | "platform")
    }
}

/// Something the checks or the routing found.
#[derive(Clone, Debug, Serialize, PartialEq, Default)]
pub struct Issue {
    /// routing, clash, open, mismatch, class, number.
    pub kind: &'static str,
    pub text: String,
    pub at: P3,
    pub line: u32,
    pub item: u32,
    pub equip: u32,
    /// A pipe–pipe clash: the other part's line and item (0 when there is none).
    pub line2: u32,
    pub item2: u32,
}

#[derive(Clone, Debug, Serialize, Default)]
pub struct Built {
    pub parts: Vec<Part>,
    /// Routing problems (turns, fits, unknown sizes); the checks add theirs.
    pub issues: Vec<Issue>,
}

/// Where a size's dimensions are missing from the catalogue, these stand in (and are reported).
struct Dimens { od: f64, elbow: f64, tee: f64, red: f64, cap: f64, fl_od: f64, fl_t: f64, fl_y: f64, gasket: f64, bolts: (u32, f64), blind_t: f64, fl_rf: f64 }

fn dimens(cat: &Catalogue, nps: &str, class: &str, rating: u32, radius: Radius) -> Dimens {
    let od = cat.pipe(nps, class).map(|p| p.od).unwrap_or_else(|| cat.od(nps));
    let f = cat.fitting(nps);
    let lr = f.map(|f| f.elbow_lr).unwrap_or(od * 1.5);
    let elbow = match radius { Radius::Long => lr, Radius::Short => f.and_then(|f| f.elbow_sr).unwrap_or(lr) };
    let fl = cat.flange(nps, rating);
    Dimens {
        od,
        elbow,
        tee: f.map(|f| f.tee_c).unwrap_or(od),
        red: f.map(|f| f.reducer_h).unwrap_or(od),
        cap: f.map(|f| f.cap_e).unwrap_or(od * 0.6),
        fl_od: fl.map(|f| f.od).unwrap_or(od * 1.8),
        fl_t: fl.map(|f| f.thick).unwrap_or(od * 0.15),
        blind_t: fl.map(|f| f.blind_thick.unwrap_or(f.thick)).unwrap_or(od * 0.15),
        fl_y: fl.map(|f| f.wn_length).unwrap_or(od * 0.5),
        gasket: fl.map(|f| f.gasket).unwrap_or(0.003),
        bolts: fl.map(|f| (f.bolts, f.bolt)).unwrap_or((4, 0.016)),
        fl_rf: fl.map(|f| f.raised_face).unwrap_or(od * 1.3),
    }
}

/// The face-to-face length of an in-line valve or strainer.
fn f2f(cat: &Catalogue, kind: ItemKind, nps: &str, rating: u32, od: f64) -> f64 {
    // (0.4.11) A double block and bleed: about 1.6 ball valves long (a rule, not a table).
    if kind == ItemKind::Dbb { return cat.valve_length("ball", nps, rating).map(|x| x * 1.6).unwrap_or(od * 4.0); }
    let key = match kind { ItemKind::Strainer => "globe", k => k.key() };
    cat.valve_length(key, nps, rating).unwrap_or(od * 2.5)
}

/// The size after a reducer: its own `nps2`, or the next size down.
pub fn reducer_to(it: &Item, nps: &str) -> String {
    if !it.nps2.is_empty() && it.nps2 != nps { return it.nps2.clone(); }
    let i = nps_index(nps);
    NPS[i.saturating_sub(1).min(NPS.len() - 1)].to_string()
}

/// The length an item takes along its line.
pub fn item_len(cat: &Catalogue, l: &Line, it: &Item, nps: &str) -> f64 {
    let d = dimens(cat, nps, &l.class, l.rating, l.radius);
    match it.kind {
        ItemKind::Tee | ItemKind::Cross => 2.0 * d.tee,
        ItemKind::Reducer => red_len(cat, l, nps, &reducer_to(it, nps)),
        ItemKind::FlangePair => 2.0 * d.fl_y + d.gasket,
        ItemKind::Support | ItemKind::Weldolet | ItemKind::Sockolet => 0.0,
        k => f2f(cat, k, nps, l.rating, d.od) + 2.0 * (d.fl_y + d.gasket),
    }
}

/// A reducer's length between two sizes: from the table of size pairs, else the larger size's row.
pub fn red_len(cat: &Catalogue, l: &Line, a: &str, b: &str) -> f64 {
    cat.reducer_h(a, b).unwrap_or_else(|| dimens(cat, &larger(a, b), &l.class, l.rating, l.radius).red)
}
/// How far a branch outlet's end is from the header's centreline: half the header's outside
/// diameter plus the outlet's height (A); without a row, the branch's own diameter.
pub fn olet_reach(cat: &Catalogue, kind: ItemKind, run: &str, branch: &str) -> f64 {
    cat.od(run) / 2.0 + cat.olet(kind.key(), branch, run == branch).map(|o| o.height).unwrap_or(cat.od(branch))
}
/// A tee's (or cross's) branch centre-to-end: M from the reducing-tee table when the branch is
/// smaller than the run, else C.
pub fn branch_len(cat: &Catalogue, run: &str, branch: &str, c: f64) -> f64 {
    if run == branch { c } else { cat.tee_m(run, branch).unwrap_or(c) }
}

fn larger(a: &str, b: &str) -> String {
    if nps_index(a) >= nps_index(b) { a.into() } else { b.into() }
}

/// The resolved path of a line (ends moved to the nozzle or tee they connect to), falling as the
/// line's fall asks.
pub fn path(p: &Project, cat: &Catalogue, l: &Line) -> Vec<P3> {
    fallen(l, level_path(p, cat, l)).0
}

/// The path as drawn, before any fall.
fn level_path(p: &Project, cat: &Catalogue, l: &Line) -> Vec<P3> {
    let pts = follow(l.pts.clone(), end_port(p, cat, &l.from).map(|e| e.p), end_port(p, cat, &l.to).map(|e| e.p));
    let mut pts = pts;
    pts.dedup_by(|a, b| dist(*a, *b) < 1e-6);
    pts
}

/// Moves a path's ends onto their ports. Where a port has moved only up or down (a tee on a
/// header that falls), the level it starts carries on with it, to the first vertical leg.
fn follow(mut pts: Vec<P3>, start: Option<P3>, end: Option<P3>) -> Vec<P3> {
    let carry = |pts: &mut Vec<P3>, e: P3| {
        let Some(&f) = pts.first() else { return };
        let d = sub(e, f);
        if d[0].hypot(d[1]) < 2e-3 && d[2].abs() > 1e-9 {
            let mut k = 0;
            loop {
                let next = pts.get(k + 1).copied();
                pts[k] = add(pts[k], d);
                match next { Some(q) if (q[0] - pts[k][0]).hypot(q[1] - pts[k][1]) >= 1e-6 => k += 1, _ => break }
            }
        }
        pts[0] = e;
    };
    if let Some(e) = start { carry(&mut pts, e); }
    if let Some(e) = end { pts.reverse(); carry(&mut pts, e); pts.reverse(); }
    pts
}

/// A line's path with its fall applied, and the fall it could not take (m).
fn fallen(l: &Line, pts: Vec<P3>) -> (Vec<P3>, f64) {
    let fixed = |e: &End| !matches!(e, End::Point { .. });
    fall(&pts, l.fall, fixed(&l.from), fixed(&l.to))
}

/// Applies a fall `s` (m per m of run, positive towards the end) to a path (0.4.0). Vertical legs
/// take up the fall; every other run falls by `s` times its length in plan, so the line falls all
/// the way. A run that starts or ends at a fixed end (a nozzle or tee) stays square to it; a level
/// ending at a fixed end is held there and rises from it instead. Returns the path and the fall
/// that had nowhere to go (a level between two fixed ends, or a leg too short to take it).
pub fn fall(pts: &[P3], s: f64, start_fixed: bool, end_fixed: bool) -> (Vec<P3>, f64) {
    if s.abs() < 1e-9 || pts.len() < 2 { return (pts.to_vec(), 0.0); }
    if s < 0.0 {
        let r: Vec<P3> = pts.iter().rev().copied().collect();
        let (mut q, u) = fall(&r, -s, end_fixed, start_fixed);
        q.reverse();
        return (q, u);
    }
    let n = pts.len() - 1;
    let plan = |i: usize| { let d = sub(pts[i + 1], pts[i]); d[0].hypot(d[1]) };
    let vertical = |i: usize| plan(i) < 1e-6;
    let mut out = pts.to_vec();
    let mut untaken = 0.0;
    let mut i = 0;
    while i < n {
        if vertical(i) { i += 1; continue; }
        let mut j = i;
        while j < n && !vertical(j) { j += 1; }
        // The level runs from point i to point j; it falls between points a and b.
        let a = if i == 0 && start_fixed { 1 } else { i };
        let b = if j == n && end_fixed { n - 1 } else { j };
        // Between two fixed ends with nothing but their own square runs: it cannot fall at all.
        if b <= a && i == 0 && j == n && start_fixed && end_fixed { untaken += s * (i..j).map(plan).sum::<f64>(); }
        if b > a {
            let len: f64 = (a..b).map(plan).sum();
            let down_free = (b == j && j < n) || (b == n && !end_fixed);
            let up_free = (a == i && i > 0) || (a == 0 && !start_fixed);
            if down_free {
                let mut h = 0.0;
                for k in a..b { h += plan(k); out[k + 1][2] -= s * h; }
            } else if up_free {
                let mut h = 0.0;
                for k in (a..b).rev() { h += plan(k); out[k][2] += s * h; }
            } else {
                untaken += s * len;
            }
        }
        i = j;
    }
    // A leg the fall shortens to nothing (or turns over) cannot take it.
    for k in 0..n {
        if vertical(k) {
            let (d0, d1) = (pts[k + 1][2] - pts[k][2], out[k + 1][2] - out[k][2]);
            if d0 * d1 <= 0.0 || d1.abs() < 0.05 { untaken += (d0 - d1).abs(); }
        }
    }
    (out, untaken)
}

/// The fall a line could not take (m): reported by the build.
pub fn fall_left(p: &Project, cat: &Catalogue, l: &Line) -> f64 {
    fallen(l, level_path(p, cat, l)).1
}

/// The port a line end connects to: a nozzle's face or a tee's branch end.
pub fn end_port(p: &Project, cat: &Catalogue, e: &End) -> Option<Port> {
    match e {
        End::Point { .. } => None,
        End::Nozzle { equip, nozzle } => {
            let eq = p.equip(*equip)?;
            let n = eq.nozzles.iter().find(|n| n.tag == *nozzle)?;
            Some(equipment::nozzle(eq, n, cat).port)
        }
        End::Branch { line, item, port } => {
            let l = p.line(*line)?;
            let it = l.items.iter().find(|i| i.id == *item)?;
            if *port > 0 && it.kind != ItemKind::Cross { return None; }
            let pts = path_plain(p, cat, l);
            let (a, b) = (*pts.get(it.seg)?, *pts.get(it.seg + 1)?);
            let u = unit(sub(b, a));
            let nps = size_at(l, it.seg, it.at);
            let c = add(a, mul(u, it.at));
            let bd = branch_dir(u, it.dir);
            let bd = if *port == 1 { mul(bd, -1.0) } else { bd };
            let d = dimens(cat, &nps, &l.class, l.rating, l.radius);
            let bn = branch_size(p, l, it, *port);
            let reach = if it.kind.olet() { olet_reach(cat, it.kind, &nps, &bn) } else { branch_len(cat, &nps, &bn, d.tee) };
            Some(Port { p: add(c, mul(bd, reach)), d: bd, nps: bn, rating: 0, end: "BW" })
        }
    }
}

/// A line's path with nozzle ends resolved (no tee ends, so branches of branches never loop).
fn path_plain(p: &Project, cat: &Catalogue, l: &Line) -> Vec<P3> {
    let port = |e: &End| if let End::Nozzle { .. } = e { end_port(p, cat, e).map(|x| x.p) } else { None };
    let mut pts = follow(l.pts.clone(), port(&l.from), port(&l.to));
    pts.dedup_by(|a, b| dist(*a, *b) < 1e-6);
    fallen(l, pts).0
}

/// The branch size of a tee: the connected branch line's size, else its own `nps2`, else the run's.
pub fn branch_size(p: &Project, l: &Line, it: &Item, k: u8) -> String {
    let conn = p.lines.iter().find(|b| matches!(b.from, End::Branch { line, item, port } if line == l.id && item == it.id && port == k) || matches!(b.to, End::Branch { line, item, port } if line == l.id && item == it.id && port == k));
    let run = size_at(l, it.seg, it.at);
    let s = conn.map(|b| b.nps.clone()).unwrap_or_else(|| if it.nps2.is_empty() { run.clone() } else { it.nps2.clone() });
    // A tee's branch is never larger than its run.
    if nps_index(&s) > nps_index(&run) { run } else { s }
}

/// A tee's branch direction: its own, made square to the run; by default up (or east on a riser).
pub fn branch_dir(u: P3, want: P3) -> P3 {
    let w = sub(want, mul(u, dot(want, u)));
    if norm(w) > 1e-6 { return unit(w); }
    if u[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }
}

/// The line's size at a place along its path (after any reducers before it).
pub fn size_at(l: &Line, seg: usize, at: f64) -> String {
    let mut items: Vec<&Item> = l.items.iter().collect();
    items.sort_by(|a, b| (a.seg, a.at).partial_cmp(&(b.seg, b.at)).unwrap_or(std::cmp::Ordering::Equal));
    let mut cur = l.nps.clone();
    for it in items {
        if (it.seg, it.at) >= (seg, at) { break; }
        if matches!(it.kind, ItemKind::Reducer) { cur = reducer_to(it, &cur); }
    }
    cur
}

fn issue(kind: &'static str, text: String, at: P3, line: u32, item: u32) -> Issue {
    Issue { kind, text, at, line, item, equip: 0, ..Default::default() }
}

fn name(l: &Line) -> String {
    if l.number.trim().is_empty() { format!("(line without a number, {}\")", l.nps) } else { l.number.clone() }
}

/// Builds every part of the project.
pub fn build(p: &Project, cat: &Catalogue) -> Built {
    let mut b = Built::default();
    for m in &p.steel {
        b.parts.push(Part { kind: "steel", line: 0, equip: 0, item: m.id, seg: -1, nps: String::new(), nps2: String::new(), rating: 0, ports: vec![], shapes: crate::steel::shapes(m, &p.steel, cat), length: crate::steel::length(m), corner: None, bolts: None, note: m.section.clone(), insulation: 0.0 });
    }
    // A pipe rack is one part (its members made from it), so it is picked and shown as one.
    for r in &p.racks {
        let ms = crate::rack::members(r, cat);
        let shapes = ms.iter().flat_map(|m| crate::steel::shapes(m, &ms, cat)).collect();
        b.parts.push(Part { kind: "rack", line: 0, equip: 0, item: r.id, seg: -1, nps: String::new(), nps2: String::new(), rating: 0, ports: vec![], shapes, length: ms.iter().map(crate::steel::length).sum(), corner: None, bolts: None, note: r.tag.clone(), insulation: 0.0 });
    }
    // Free-standing platforms and stairs, one part each.
    for d in &p.decks {
        b.parts.push(Part { kind: "deck", line: 0, equip: 0, item: d.id, seg: -1, nps: String::new(), nps2: String::new(), rating: 0, ports: vec![], shapes: crate::structure::deck_shapes(d, cat), length: 0.0, corner: None, bolts: None, note: d.tag.clone(), insulation: 0.0 });
    }
    for s in &p.stairs {
        b.parts.push(Part { kind: "stair", line: 0, equip: 0, item: s.id, seg: -1, nps: String::new(), nps2: String::new(), rating: 0, ports: vec![], shapes: crate::structure::stair_shapes(s), length: 0.0, corner: None, bolts: None, note: s.tag.clone(), insulation: 0.0 });
    }
    for e in &p.equipment {
        let (body, noz) = equipment::shapes(e, cat);
        b.parts.push(Part { kind: "equipment", line: 0, equip: e.id, item: 0, seg: -1, nps: String::new(), nps2: String::new(), rating: 0, ports: vec![], shapes: body, length: 0.0, corner: None, bolts: None, note: e.tag.clone(), insulation: 0.0 });
        let pf = equipment::platforms(e);
        if !pf.is_empty() {
            b.parts.push(Part { kind: "platform", line: 0, equip: e.id, item: 0, seg: -1, nps: String::new(), nps2: String::new(), rating: 0, ports: vec![], shapes: pf, length: 0.0, corner: None, bolts: None, note: e.tag.clone(), insulation: 0.0 });
        }
        for n in noz {
            b.parts.push(Part { kind: "nozzle", line: 0, equip: e.id, item: 0, seg: -1, nps: n.port.nps.clone(), nps2: String::new(), rating: n.port.rating, ports: vec![n.port], shapes: n.shapes, length: 0.0, corner: None, bolts: None, note: n.tag, insulation: 0.0 });
        }
    }
    for l in &p.lines {
        line(p, cat, l, &mut b);
    }
    // Supports stand on steel (0.3.6): a shoe above a beam (within 1.5 m) gets a stool down to it.
    let tops = crate::rack::tops(p, cat);
    if !tops.is_empty() {
        for q in b.parts.iter_mut().filter(|q| q.kind == "support") {
            let Some((base, u)) = crate::rack::support_base(q, cat) else { continue };
            let Some(tos) = crate::rack::steel_under(&tops, base, crate::rack::REACH) else { continue };
            let gap = base[2] - tos;
            if gap < 0.005 { continue; }
            let z: P3 = [0.0, 0.0, 1.0];
            let side = unit(cross(z, u));
            let bw = (cat.od(&q.nps) * 0.6).max(0.1);
            let at = |h: f64| [base[0], base[1], tos + h];
            q.shapes.push(Shape::Cuboid { centre: at(gap / 2.0), axes: [u, side, z], half: [0.06, bw * 0.3, gap / 2.0] });
            if gap > 0.03 { q.shapes.push(Shape::Cuboid { centre: at(0.006), axes: [u, side, z], half: [0.12, bw / 2.0, 0.006] }); }
        }
    }
    for q in b.parts.iter_mut().filter(|q| matches!(q.kind, "elbow90" | "elbow45" | "tee" | "cross" | "reducer" | "cap" | "flange" | "weldolet")) {
        let beads: Vec<Shape> = q.ports.iter().filter(|pt| pt.end == "BW").map(|pt| bead(pt.p, pt.d, cat.od(&pt.nps))).collect();
        q.shapes.extend(beads);
    }
    b
}

/// A weld bead: a thin ring round a pipe's end (drawing only).
fn bead(p: P3, d: P3, od: f64) -> Shape {
    let (u, _) = frame(d);
    Shape::Torus { centre: p, axis: d, start: mul(u, od / 2.0), angle: std::f64::consts::TAU, r: (od * 0.02).clamp(0.0015, 0.006) }
}

/// One flanged joint's parts going along +u from s0: [flange?] gasket [flange?]. Used by the
/// builder through `Run`.
struct Run<'a> {
    l: &'a Line,
    a: P3,
    u: P3,
    seg: i32,
    out: &'a mut Vec<Part>,
}

impl Run<'_> {
    fn at(&self, s: f64) -> P3 { add(self.a, mul(self.u, s)) }
    fn port(&self, s: f64, back: bool, nps: &str, rating: u32, end: &'static str) -> Port {
        Port { p: self.at(s), d: if back { mul(self.u, -1.0) } else { self.u }, nps: nps.into(), rating, end }
    }
    fn push(&mut self, mut part: Part, item: u32) {
        part.seg = self.seg;
        part.item = item;
        self.out.push(part);
    }
    fn pipe(&mut self, s0: f64, s1: f64, d: &Dimens, nps: &str) {
        if s1 - s0 < 1e-6 { return; }
        let mut q = Part::new("pipe", self.l);
        q.nps = nps.into();
        q.shapes = vec![Shape::tube(self.at(s0), self.at(s1), d.od / 2.0)];
        q.ports = vec![self.port(s0, true, nps, 0, "BW"), self.port(s1, false, nps, 0, "BW")];
        q.length = s1 - s0;
        self.push(q, 0);
    }
    /// A weld-neck flange from s0 to s0 + Y, its face at the `face_back` end.
    fn flange(&mut self, s0: f64, d: &Dimens, nps: &str, face_at_start: bool, item: u32) {
        let (s1, r) = (s0 + d.fl_y, d.od / 2.0);
        let mut q = Part::new("flange", self.l);
        q.nps = nps.into();
        q.rating = self.l.rating;
        let (face, weld) = if face_at_start { (s0, s1) } else { (s1, s0) };
        let toward = if face_at_start { 1.0 } else { -1.0 };
        let hub_end = face + toward * d.fl_t;
        // Raised face (2 mm, drawn), plate, and the hub tapering to the pipe (drawing proportions).
        let rf = (d.fl_t * 0.15).min(0.002);
        q.shapes = vec![
            Shape::tube(self.at(face), self.at(face + toward * rf), (d.fl_rf / 2.0).min(d.fl_od / 2.0 * 0.95)),
            Shape::tube(self.at(face + toward * rf), self.at(hub_end), d.fl_od / 2.0),
            Shape::Frustum { a: self.at(hub_end), b: self.at(weld), r1: (r * 1.35).min(d.fl_od / 2.0), r2: r * 1.02 },
        ];
        q.ports = vec![self.port(face, face_at_start, nps, self.l.rating, "FL"), self.port(weld, !face_at_start, nps, 0, "BW")];
        q.length = d.fl_y;
        self.push(q, item);
    }
    /// Studs and nuts round a joint whose gasket's middle is at `mid` (for the picture: the bolt
    /// circle half way between the raised face and the rim).
    fn bolt_shapes(&self, mid: f64, d: &Dimens, len: f64) -> Vec<Shape> {
        let (n, bd) = (d.bolts.0.clamp(2, 64), d.bolts.1);
        let pcd = (d.fl_rf / 2.0 + d.fl_od / 2.0) / 2.0;
        let (u, v) = frame(self.u);
        let back = d.gasket / 2.0 + d.fl_t;
        let mut out = Vec::with_capacity(n as usize * 3);
        for k in 0..n {
            let t = std::f64::consts::TAU * (k as f64 + 0.5) / n as f64;
            let off = add(mul(u, pcd * t.cos()), mul(v, pcd * t.sin()));
            let at = |s: f64| add(self.at(mid + s), off);
            out.push(Shape::tube(at(-len / 2.0), at(len / 2.0), bd / 2.0));
            for sg in [-1.0, 1.0] { out.push(Shape::tube(at(sg * back), at(sg * (back + bd * 0.9)), bd * 0.85)); }
        }
        out
    }
    /// A gasket from s0 to s0 + g, and the joint's bolt set.
    fn gasket(&mut self, s0: f64, d: &Dimens, nps: &str, item: u32) {
        let mut q = Part::new("gasket", self.l);
        q.nps = nps.into();
        q.rating = self.l.rating;
        q.shapes = vec![Shape::tube(self.at(s0), self.at(s0 + d.gasket), (d.fl_od / 2.0) * 0.72)];
        q.ports = vec![self.port(s0, true, nps, self.l.rating, "FL"), self.port(s0 + d.gasket, false, nps, self.l.rating, "FL")];
        q.length = d.gasket;
        self.push(q, item);
        let mut bt = Part::new("bolts", self.l);
        bt.nps = nps.into();
        bt.rating = self.l.rating;
        // Stud length: two flanges, the gasket and two nuts (about one diameter each) and threads.
        let len = 2.0 * d.fl_t + d.gasket + 2.0 * d.bolts.1 + 0.012;
        let len = (len / 0.005).ceil() * 0.005;
        bt.bolts = Some((d.bolts.0, d.bolts.1, len));
        bt.shapes = self.bolt_shapes(s0 + d.gasket / 2.0, d, len);
        self.push(bt, item);
    }
}

fn line(p: &Project, cat: &Catalogue, l: &Line, b: &mut Built) {
    let pts = path(p, cat, l);
    if p.class_missing(cat, &l.class) {
        b.issues.push(issue("class", format!("Line {}: the pipe class \"{}\" is not in the catalogue; dimensions are approximate.", name(l), l.class), pts.first().copied().unwrap_or_default(), l.id, 0));
    }
    let n = pts.len().saturating_sub(1);
    if n == 0 {
        b.issues.push(issue("routing", format!("Line {}: its two ends are at the same point.", name(l)), pts.first().copied().unwrap_or_default(), l.id, 0));
        return;
    }
    // A fall the line cannot take (0.4.0).
    let left = fall_left(p, cat, l);
    if left > 0.01 {
        b.issues.push(issue("routing", format!("Line {}: it should fall 1:{:.0} but {:.0} mm of fall has nowhere to go: a level between two nozzles or tees, or a vertical leg too short, cannot take it up. Add a vertical leg (Piping › Add Jog) or end it at a free point.", name(l), 1.0 / l.fall.abs(), left * 1000.0), pts[0], l.id, 0));
    }
    let lens: Vec<f64> = (0..n).map(|i| dist(pts[i], pts[i + 1])).collect();
    let dirs: Vec<P3> = (0..n).map(|i| unit(sub(pts[i + 1], pts[i]))).collect();
    // Eccentric reducers: a short sloped run between two runs going the same way.
    let ecc: Vec<Option<&Item>> = (0..n).map(|i| {
        if i == 0 || i + 1 >= n || dot(dirs[i - 1], dirs[i + 1]) < 1.0 - 1e-6 || dot(dirs[i - 1], dirs[i]) < 0.9 || dot(dirs[i - 1], dirs[i]) > 1.0 - 1e-9 { return None; }
        l.items.iter().find(|it| it.seg == i && it.kind == ItemKind::Reducer && it.flat != crate::model::Flat::None)
    }).collect();
    // The route must leave each nozzle or tee square to it (it may not after the equipment moved).
    for (e, at, d) in [(&l.from, pts[0], dirs[0]), (&l.to, pts[n], mul(dirs[n - 1], -1.0))] {
        if let Some(port) = end_port(p, cat, e) {
            if dot(port.d, d) < 1.0 - 1e-6 {
                b.issues.push(issue("routing", format!("Line {}: the route no longer leaves its {} square; route it again (or move the next corner).", name(l), if matches!(e, End::Nozzle { .. }) { "nozzle" } else { "tee" }), at, l.id, 0));
            }
        }
    }
    // Sizes: what each item sees, and the size at each vertex and at the end.
    let mut items: Vec<&Item> = l.items.iter().filter(|i| i.seg < n).collect();
    items.sort_by(|a, b| (a.seg, a.at).partial_cmp(&(b.seg, b.at)).unwrap_or(std::cmp::Ordering::Equal));
    let mut cur = l.nps.clone();
    let mut item_nps: HashMap<u32, (String, String)> = HashMap::new();
    let mut vert_nps = vec![l.nps.clone(); n + 1];
    let mut k = 0;
    for v in 0..=n {
        while k < items.len() && items[k].seg < v {
            let it = items[k];
            let after = if matches!(it.kind, ItemKind::Reducer) { reducer_to(it, &cur) } else { cur.clone() };
            item_nps.insert(it.id, (cur.clone(), after.clone()));
            cur = after;
            k += 1;
        }
        vert_nps[v] = cur.clone();
    }
    let dim = |nps: &str| dimens(cat, nps, &l.class, l.rating, l.radius);

    // End allowances.
    let end_len = |e: &End, nps: &str| -> f64 {
        let d = dim(nps);
        match e {
            End::Point { term: Term::Open } | End::Branch { .. } => 0.0,
            End::Point { term: Term::Cap } => d.cap,
            End::Point { term: Term::Blind } => d.blind_t + d.gasket + d.fl_y,
            End::Nozzle { .. } => match end_port(p, cat, e) {
                Some(np) => { let dn = dim(&np.nps); dn.gasket + dn.fl_y + if np.nps != nps { red_len(cat, l, &np.nps, nps) } else { 0.0 } }
                None => 0.0,
            },
        }
    };
    let mut s0 = vec![0.0; n];
    let mut s1 = vec![0.0; n];
    s0[0] = end_len(&l.from, &vert_nps[0]);
    s1[n - 1] = end_len(&l.to, &vert_nps[n]);
    if n == 1 && s0[0] + s1[0] > lens[0] + 1e-9 {
        b.issues.push(issue("routing", format!("Line {}: too short for the fittings at its ends.", name(l)), pts[0], l.id, 0));
    }
    // Elbows.
    let mut elbows: Vec<Option<(f64, f64, &'static str)>> = vec![None; n + 1];
    for v in 1..n {
        if ecc[v - 1].is_some() || ecc[v].is_some() { continue; }
        let (ui, uo) = (dirs[v - 1], dirs[v]);
        let th = dot(ui, uo).clamp(-1.0, 1.0).acos();
        let deg = th.to_degrees();
        if deg < 0.5 { continue; }
        // (Within 3°: a sloped line's elbows are fitted a little off square.)
        let kind = if (deg - 90.0).abs() <= 3.0 { "elbow90" } else if (deg - 45.0).abs() <= 3.0 { "elbow45" } else {
            b.issues.push(issue("routing", format!("Line {}: a turn of {:.1}° at point {}; the class has 90° and 45° elbows only, so no elbow is drawn there.", name(l), deg, v + 1), pts[v], l.id, 0));
            continue;
        };
        let d = dim(&vert_nps[v]);
        let a = d.elbow * (th / 2.0).tan();
        // Room on both sides: what the segment before has left after its start, and what the
        // segment after has before its end fittings (the next turn checks its own room).
        let room_before = lens[v - 1] - s0[v - 1];
        let room_after = lens[v] - s1[v];
        if a > room_before + 1e-9 || a > room_after + 1e-9 {
            b.issues.push(issue("routing", format!("Line {}: the turn at point {} is too tight for a {} {} elbow (needs {:.0} mm each side); it is not drawn.", name(l), v + 1, if kind == "elbow90" { "90°" } else { "45°" }, if l.radius == Radius::Short { "short-radius" } else { "long-radius" }, a * 1000.0), pts[v], l.id, 0));
            continue;
        }
        s1[v - 1] = a;
        s0[v] = a;
        elbows[v] = Some((a, th, kind));
    }

    // Each segment: end pieces, items, pipes between.
    for i in 0..n {
        if let Some(it) = ecc[i] {
            let (nin, nout) = item_nps[&it.id].clone();
            let mut q = Part::new("reducer", l);
            q.nps = larger(&nin, &nout);
            q.nps2 = if q.nps == nin { nout.clone() } else { nin.clone() };
            let u = dirs[i - 1];
            let (a, e) = (pts[i], pts[i + 1]);
            let h = dot(sub(e, a), u);
            let flat = h * 0.2;
            let (ra, rb) = (cat.od(&nin) / 2.0, cat.od(&nout) / 2.0);
            q.shapes = vec![Shape::tube(a, add(a, mul(u, flat)), ra), Shape::Frustum { a: add(a, mul(u, flat)), b: sub(e, mul(u, flat)), r1: ra, r2: rb }, Shape::tube(sub(e, mul(u, flat)), e, rb)];
            q.ports = vec![Port { p: a, d: mul(u, -1.0), nps: nin.clone(), rating: 0, end: "BW" }, Port { p: e, d: u, nps: nout.clone(), rating: 0, end: "BW" }];
            q.length = h;
            q.note = if it.flat == crate::model::Flat::Top { "FLAT-TOP".into() } else { "FLAT-BOTTOM".into() };
            q.seg = i as i32;
            q.item = it.id;
            b.parts.push(q);
            continue;
        }
        let mut run = Run { l, a: pts[i], u: dirs[i], seg: i as i32, out: &mut b.parts };
        let mut cursor = 0.0;
        let nps_here = vert_nps[i].clone();
        // The start of the line.
        if i == 0 {
            cursor = start_end(p, cat, &mut run, &l.from, &nps_here, false);
        } else {
            cursor = s0[i].max(cursor);
        }
        let end_room = lens[i] - s1[i];
        let mut size = nps_here.clone();
        for it in items.iter().filter(|it| it.seg == i) {
            let (nin, nout) = item_nps[&it.id].clone();
            let len = item_len(cat, l, it, &nin);
            let (x0, x1) = (it.at - len / 2.0, it.at + len / 2.0);
            if x0 < cursor - 1e-9 || x1 > end_room + 1e-9 {
                b.issues.push(issue("routing", format!("Line {}: the {} does not fit where it is ({:.0} mm long; move it or lengthen the run); it is not drawn.", name(l), it.kind.name().to_lowercase(), len * 1000.0), run.at(it.at), l.id, it.id));
                size = nout;
                continue;
            }
            run.pipe(cursor, x0, &dim(&size), &size);
            place_item(p, cat, &mut run, it, x0, &nin, &nout);
            cursor = x1;
            size = nout;
        }
        let end_size = size.clone();
        if i == n - 1 {
            // Pipe up to the end fittings, then the end fittings.
            let e0 = lens[i] - s1[i];
            run.pipe(cursor, e0, &dim(&end_size), &end_size);
            let mut back = Run { l, a: pts[n], u: mul(dirs[i], -1.0), seg: i as i32, out: run.out };
            start_end(p, cat, &mut back, &l.to, &end_size, true);
        } else {
            run.pipe(cursor, end_room, &dim(&end_size), &end_size);
        }
        // The elbow at the end of this segment.
        if i + 1 < n {
            if let Some((a, th, kind)) = elbows[i + 1] {
                let v = i + 1;
                let d = dim(&vert_nps[v]);
                let (ui, uo) = (dirs[i], dirs[v]);
                let s = sub(pts[v], mul(ui, a));
                let e = add(pts[v], mul(uo, a));
                let inward = unit(sub(uo, mul(ui, dot(uo, ui))));
                let c = add(s, mul(inward, d.elbow));
                let ax = unit(cross(ui, uo));
                let mut q = Part::new(kind, l);
                q.nps = vert_nps[v].clone();
                q.shapes = vec![Shape::Torus { centre: c, axis: ax, start: sub(s, c), angle: th, r: d.od / 2.0 }];
                q.ports = vec![Port { p: s, d: mul(ui, -1.0), nps: q.nps.clone(), rating: 0, end: "BW" }, Port { p: e, d: uo, nps: q.nps.clone(), rating: 0, end: "BW" }];
                q.length = d.elbow * th;
                q.corner = Some(pts[v]);
                q.note = if l.radius == Radius::Short && cat.fitting(&q.nps).and_then(|f| f.elbow_sr).is_some() { "SR".into() } else { "LR".into() };
                q.seg = i as i32;
                b.parts.push(q);
            }
        }
    }
}

/// The fittings at a line end, going inward along the run's +u from its start. Returns where the
/// pipe starts.
fn start_end(p: &Project, cat: &Catalogue, run: &mut Run, e: &End, nps: &str, _back: bool) -> f64 {
    let l = run.l;
    let d = dimens(cat, nps, &l.class, l.rating, l.radius);
    match e {
        End::Point { term: Term::Open } | End::Branch { .. } => 0.0,
        End::Point { term: Term::Cap } => {
            let mut q = Part::new("cap", l);
            q.nps = nps.into();
            q.shapes = vec![Shape::tube(run.at(d.cap * 0.35), run.at(d.cap), d.od / 2.0), Shape::Head { base: run.at(d.cap * 0.35), dir: mul(run.u, -1.0), r: d.od / 2.0, depth: d.cap * 0.35 }];
            q.ports = vec![run.port(d.cap, false, nps, 0, "BW")];
            q.length = d.cap;
            run.push(q, 0);
            d.cap
        }
        End::Point { term: Term::Blind } => {
            let mut q = Part::new("blind", l);
            q.nps = nps.into();
            q.rating = l.rating;
            q.shapes = vec![Shape::tube(run.at(0.0), run.at(d.blind_t), d.fl_od / 2.0)];
            q.ports = vec![run.port(d.blind_t, false, nps, l.rating, "FL")];
            q.length = d.blind_t;
            run.push(q, 0);
            run.gasket(d.blind_t, &d, nps, 0);
            run.flange(d.blind_t + d.gasket, &d, nps, true, 0);
            d.blind_t + d.gasket + d.fl_y
        }
        End::Nozzle { .. } => {
            let Some(np) = end_port(p, cat, e) else { return 0.0 };
            let dn = dimens(cat, &np.nps, &l.class, l.rating, l.radius);
            run.gasket(0.0, &dn, &np.nps, 0);
            run.flange(dn.gasket, &dn, &np.nps, true, 0);
            let mut s = dn.gasket + dn.fl_y;
            if np.nps != nps {
                let h = red_len(cat, l, &np.nps, nps);
                reducer(cat, run, s, h, &np.nps, nps, 0);
                s += h;
            }
            s
        }
    }
}

fn reducer(cat: &Catalogue, run: &mut Run, s0: f64, h: f64, a: &str, b: &str, item: u32) {
    let (oa, ob) = (cat.od(a), cat.od(b));
    let mut q = Part::new("reducer", run.l);
    q.nps = larger(a, b);
    q.nps2 = if q.nps == a { b.into() } else { a.into() };
    let flat = h * 0.2;
    q.shapes = vec![Shape::tube(run.at(s0), run.at(s0 + flat), oa / 2.0), Shape::Frustum { a: run.at(s0 + flat), b: run.at(s0 + h - flat), r1: oa / 2.0, r2: ob / 2.0 }, Shape::tube(run.at(s0 + h - flat), run.at(s0 + h), ob / 2.0)];
    q.ports = vec![run.port(s0, true, a, 0, "BW"), run.port(s0 + h, false, b, 0, "BW")];
    q.length = h;
    run.push(q, item);
}

fn place_item(p: &Project, cat: &Catalogue, run: &mut Run, it: &Item, x0: f64, nin: &str, nout: &str) {
    let l = run.l;
    let d = dimens(cat, nin, &l.class, l.rating, l.radius);
    match it.kind {
        ItemKind::Reducer => {
            let h = item_len(cat, l, it, nin);
            reducer(cat, run, x0, h, nin, nout, it.id);
        }
        ItemKind::Weldolet | ItemKind::Sockolet => {
            let bd = branch_dir(run.u, it.dir);
            let bn = branch_size(p, l, it, 0);
            let row = cat.olet(it.kind.key(), &bn, bn == nin);
            let (h, base, top) = row.map(|o| (o.height, o.base_od, o.top_od)).unwrap_or((cat.od(&bn), cat.od(&bn) * 1.4, cat.od(&bn)));
            let cp = run.at(x0);
            let r = d.od / 2.0;
            let mut q = Part::new(it.kind.key(), l);
            q.nps = nin.into();
            q.nps2 = bn.clone();
            // From just inside the header's wall (so it sits on it) to the outlet's end.
            q.shapes = vec![Shape::Frustum { a: add(cp, mul(bd, r * 0.6)), b: add(cp, mul(bd, r + h * 0.35)), r1: base / 2.0, r2: base / 2.0 * 0.9 }, Shape::Frustum { a: add(cp, mul(bd, r + h * 0.35)), b: add(cp, mul(bd, r + h)), r1: base / 2.0 * 0.9, r2: top / 2.0 }];
            q.ports = vec![Port { p: add(cp, mul(bd, r + h)), d: bd, nps: bn, rating: 0, end: "BW" }];
            q.length = h;
            q.corner = Some(cp);
            run.push(q, it.id);
        }
        ItemKind::Cross => {
            let c = x0 + d.tee;
            let bd = branch_dir(run.u, it.dir);
            let (b1, b2) = (branch_size(p, l, it, 0), branch_size(p, l, it, 1));
            let mut q = Part::new("cross", l);
            q.nps = nin.into();
            q.nps2 = if nps_index(&b1) <= nps_index(&b2) { b2.clone() } else { b1.clone() };
            let cp = run.at(c);
            let (m1, m2) = (branch_len(cat, nin, &b1, d.tee), branch_len(cat, nin, &b2, d.tee));
            q.shapes = vec![Shape::tube(run.at(x0), run.at(x0 + 2.0 * d.tee), d.od / 2.0), Shape::tube(cp, add(cp, mul(bd, m1)), cat.od(&b1) / 2.0), Shape::tube(cp, sub(cp, mul(bd, m2)), cat.od(&b2) / 2.0)];
            q.ports = vec![run.port(x0, true, nin, 0, "BW"), run.port(x0 + 2.0 * d.tee, false, nin, 0, "BW"),
                Port { p: add(cp, mul(bd, m1)), d: bd, nps: b1, rating: 0, end: "BW" }, Port { p: sub(cp, mul(bd, m2)), d: mul(bd, -1.0), nps: b2, rating: 0, end: "BW" }];
            q.length = 2.0 * d.tee;
            q.corner = Some(cp);
            run.push(q, it.id);
        }
        ItemKind::Tee => {
            let c = x0 + d.tee;
            let bd = branch_dir(run.u, it.dir);
            let bn = branch_size(p, l, it, 0);
            let ob = cat.od(&bn);
            let mut q = Part::new("tee", l);
            q.nps = nin.into();
            q.nps2 = bn.clone();
            let cp = run.at(c);
            let m = branch_len(cat, nin, &bn, d.tee);
            q.shapes = vec![
                Shape::tube(run.at(x0), run.at(x0 + 2.0 * d.tee), d.od / 2.0),
                Shape::tube(cp, add(cp, mul(bd, m)), ob / 2.0),
                // The forged shoulder round the branch's root.
                Shape::Frustum { a: add(cp, mul(bd, d.od * 0.3)), b: add(cp, mul(bd, (d.od / 2.0 + ob * 0.35).min(m * 0.8))), r1: (ob / 2.0 * 1.3).min(d.od / 2.0), r2: ob / 2.0 },
            ];
            q.ports = vec![run.port(x0, true, nin, 0, "BW"), run.port(x0 + 2.0 * d.tee, false, nin, 0, "BW"), Port { p: add(cp, mul(bd, m)), d: bd, nps: bn, rating: 0, end: "BW" }];
            q.length = 2.0 * d.tee;
            q.corner = Some(cp);
            run.push(q, it.id);
        }
        ItemKind::Support => {
            let mut q = Part::new("support", l);
            q.nps = nin.into();
            q.shapes = support_shapes(run.at(x0), run.u, d.od / 2.0, d.od / 2.0 + l.insulation, it.support);
            q.corner = Some(run.at(x0));
            q.note = it.support.skey().into();
            run.push(q, it.id);
        }
        ItemKind::FlangePair => {
            run.flange(x0, &d, nin, false, it.id);
            run.gasket(x0 + d.fl_y, &d, nin, it.id);
            run.flange(x0 + d.fl_y + d.gasket, &d, nin, true, it.id);
        }
        k => {
            let body = f2f(cat, k, nin, l.rating, d.od);
            run.flange(x0, &d, nin, false, it.id);
            run.gasket(x0 + d.fl_y, &d, nin, it.id);
            let v0 = x0 + d.fl_y + d.gasket;
            let mut q = Part::new(k.key(), l);
            q.nps = nin.into();
            q.rating = l.rating;
            q.shapes = valve_shapes(run, k, v0, body, &d, it.dir, if k.actuated() { it.actuator } else { Actuator::None });
            if k.actuated() { q.note = it.actuator.code().into(); }
            q.ports = vec![run.port(v0, true, nin, l.rating, "FL"), run.port(v0 + body, false, nin, l.rating, "FL")];
            q.length = body;
            run.push(q, it.id);
            run.gasket(v0 + body, &d, nin, it.id);
            run.flange(v0 + body + d.gasket, &d, nin, true, it.id);
        }
    }
}

/// A pipe support at point `c` of a run along `u`, for a pipe of radius `rp` insulated to `ri`
/// (drawn as built, after Datum Pipe 0.7.5). On a level run a welded shoe: a cradle under the pipe,
/// a web (two on large pipes) and a base plate, deep enough to clear the insulation. A guide adds
/// a guide angle each side of the base plate, a line stop a stop plate before and after it, an
/// anchor stiffeners across the web and stop plates. On an upright run, a riser clamp: a band,
/// paired lugs each side with their bolts, and gussets under the lugs for an anchor.
pub fn support_shapes(c: P3, u: P3, rp: f64, ri: f64, k: crate::model::SupportKind) -> Vec<Shape> {
    use crate::model::SupportKind as S;
    let box_ = |centre: P3, axes: [P3; 3], half: P3| Shape::Cuboid { centre, axes, half };
    let z: P3 = [0.0, 0.0, 1.0];
    if u[2].abs() > 0.7 {
        let (a, b) = frame(u);
        let mut v = vec![Shape::tube(sub(c, mul(u, 0.04)), add(c, mul(u, 0.04)), rp + 0.012)];
        let lug = 0.14;
        for s in [-1.0, 1.0] {
            let lc = add(c, mul(a, s * (rp + lug / 2.0)));
            for g in [-1.0, 1.0] { v.push(box_(add(lc, mul(b, g * 0.015)), [a, b, u], [lug / 2.0, 0.005, 0.04])); }
            for t in [0.035, lug - 0.03] {
                let bc = add(c, mul(a, s * (rp + t)));
                v.push(Shape::tube(sub(bc, mul(b, 0.035)), add(bc, mul(b, 0.035)), 0.008));
            }
            if k == S::Anchor {
                let dn = if u[2] > 0.0 { mul(u, -1.0) } else { u };
                v.push(box_(add(lc, mul(dn, 0.1)), [a, b, u], [lug / 2.0, 0.005, 0.06]));
            }
        }
        return v;
    }
    // On a sloped run the shoe stays level, along the run in plan.
    let u = unit([u[0], u[1], 0.0]);
    let side = unit(cross(z, u));
    let len = 0.3;
    let hs = crate::rack::shoe_depth(rp, ri);
    let (tb, tw) = (0.012, 0.01);
    let zb = -(rp + hs);
    let bw = (rp * 1.2).max(0.1);
    let at = |s: f64, y: f64, h: f64| add(c, add(mul(u, s), add(mul(side, y), mul(z, h))));
    let ax = [u, side, z];
    // Cradle: three plates round the bottom of the pipe.
    let mut v = vec![];
    for deg in [-125.0f64, -90.0, -55.0] {
        let t = deg.to_radians();
        let n = add(mul(side, t.cos()), mul(z, t.sin()));
        let tang = cross(u, n);
        v.push(box_(add(c, mul(n, rp + 0.004)), [u, n, tang], [len / 2.0, 0.004, rp * 0.33]));
    }
    // Web(s) from the pipe down to the base plate, and the base plate.
    let webs: Vec<f64> = if rp > 0.15 { vec![-rp * 0.35, rp * 0.35] } else { vec![0.0] };
    let mut web_mid = 0.0;
    for y in &webs {
        let top = -(rp * rp - y * y).sqrt() * 0.98;
        let (z0, z1) = (zb + tb, top);
        web_mid = (z0 + z1) / 2.0;
        v.push(box_(at(0.0, *y, web_mid), ax, [len / 2.0, tw / 2.0, ((z1 - z0) / 2.0).max(0.005)]));
    }
    v.push(box_(at(0.0, 0.0, zb + tb / 2.0), ax, [len / 2.0, bw / 2.0, tb / 2.0]));
    let web_h = (-(rp * 0.98) - (zb + tb)).max(0.01) / 2.0;
    if k == S::Guide {
        for s in [-1.0, 1.0] {
            v.push(box_(at(0.0, s * (bw / 2.0 + 0.014), zb + 0.04), ax, [0.05, 0.004, 0.04]));
            v.push(box_(at(0.0, s * (bw / 2.0 + 0.04), zb + 0.004), ax, [0.05, 0.03, 0.004]));
        }
    }
    if matches!(k, S::Stop | S::Anchor) {
        for s in [-1.0, 1.0] { v.push(box_(at(s * (len / 2.0 + 0.016), 0.0, zb + 0.04), ax, [0.006, bw / 2.0, 0.04])); }
    }
    if k == S::Anchor {
        for s in [-len * 0.3, 0.0, len * 0.3] { v.push(box_(at(s, 0.0, web_mid), ax, [0.005, bw / 2.0 * 0.9, web_h * 0.9])); }
    }
    v
}

/// A valve or strainer as a simplified body: flanged ends, a body, and a handwheel, lever or cover.
fn valve_shapes(run: &Run, k: ItemKind, v0: f64, len: f64, d: &Dimens, want: P3, act: Actuator) -> Vec<Shape> {
    let r = d.od / 2.0;
    let (fr, ft) = (d.fl_od / 2.0, d.fl_t.min(len * 0.25));
    let mid = v0 + len / 2.0;
    let stem = branch_dir(run.u, if norm(want) > 0.0 { want } else { [0.0, 0.0, 1.0] });
    let side = unit(cross(stem, run.u));
    let c = run.at(mid);
    let at = |h: f64| add(c, mul(stem, h));
    let ax = [run.u, stem, side];
    // End flanges and the necks into the body.
    let mut s = vec![
        Shape::tube(run.at(v0), run.at(v0 + ft), fr),
        Shape::tube(run.at(v0 + len - ft), run.at(v0 + len), fr),
        Shape::Frustum { a: run.at(v0 + ft), b: run.at(mid - len * 0.18), r1: r * 1.05, r2: r * 1.25 },
        Shape::Frustum { a: run.at(mid + len * 0.18), b: run.at(v0 + len - ft), r1: r * 1.25, r2: r * 1.05 },
    ];
    // A handwheel: rim, two spokes and a hub, square to the stem at height `h`.
    let wheel = |s: &mut Vec<Shape>, h: f64, rad: f64| {
        let (u1, _) = frame(stem);
        let t = (rad * 0.07).max(0.005);
        s.push(Shape::Torus { centre: at(h), axis: stem, start: mul(u1, rad), angle: std::f64::consts::TAU, r: t });
        s.push(Shape::Cuboid { centre: at(h), axes: [u1, stem, cross(stem, u1)], half: [rad, t * 0.7, t * 0.7] });
        s.push(Shape::Cuboid { centre: at(h), axes: [cross(stem, u1), stem, u1], half: [rad, t * 0.7, t * 0.7] });
        s.push(Shape::tube(at(h - t * 1.5), at(h + t * 1.5), t * 2.2));
    };
    match k {
        ItemKind::Gate | ItemKind::Globe => {
            let h = (r * 4.6).max(0.18);
            if k == ItemKind::Gate {
                // The body: a cylinder across the run, round at the bottom.
                s.push(Shape::tube(at(-r * 1.0), at(r * 1.25), r * 1.3));
                s.push(Shape::Head { base: at(-r * 1.0), dir: mul(stem, -1.0), r: r * 1.3, depth: r * 0.5 });
            } else {
                // The globe body.
                s.push(Shape::Head { base: c, dir: stem, r: r * 1.55, depth: r * 1.2 });
                s.push(Shape::Head { base: c, dir: mul(stem, -1.0), r: r * 1.55, depth: r * 1.2 });
            }
            let b0 = if k == ItemKind::Gate { r * 1.25 } else { r * 1.1 };
            // Bonnet flange and bonnet, the yoke's two posts and crosshead, the stem and the wheel.
            s.push(Shape::tube(at(b0), at(b0 + r * 0.22), r * 1.45));
            s.push(Shape::Frustum { a: at(b0 + r * 0.22), b: at(h * 0.55), r1: r * 1.0, r2: r * 0.55 });
            let (y0, y1) = (h * 0.55, h * 0.95);
            for sg in [-1.0, 1.0] {
                s.push(Shape::Cuboid { centre: add(at((y0 + y1) / 2.0), mul(side, sg * r * 0.5)), axes: ax, half: [r * 0.12, (y1 - y0) / 2.0, r * 0.1] });
            }
            s.push(Shape::Cuboid { centre: at(y1), axes: ax, half: [r * 0.25, r * 0.12, r * 0.65] });
            if act == Actuator::None {
                s.push(Shape::tube(at(h * 0.5), at(h * 1.18), (r * 0.08).max(0.004)));
                wheel(&mut s, h * 1.08, (r * 1.25).max(0.07));
            } else {
                actuator(&mut s, act, true, at(y1 + r * 0.12), stem, side, run.u, r);
            }
        }
        ItemKind::Ball => {
            // A round body, the stem and its lever.
            s.push(Shape::Head { base: c, dir: stem, r: r * 1.45, depth: r * 1.45 });
            s.push(Shape::Head { base: c, dir: mul(stem, -1.0), r: r * 1.45, depth: r * 1.45 });
            s.push(Shape::tube(at(r * 1.3), at(r * 1.75), (r * 0.18).max(0.006)));
            if act == Actuator::None {
                let lever = rotate(run.u, stem, 0.0);
                s.push(Shape::Cuboid { centre: add(at(r * 1.8), mul(lever, r * 1.7)), axes: [lever, stem, cross(lever, stem)], half: [r * 1.9, (r * 0.07).max(0.004), (r * 0.17).max(0.007)] });
            } else {
                s.push(Shape::Cuboid { centre: at(r * 1.85), axes: ax, half: [r * 0.5, r * 0.1, r * 0.5] });
                actuator(&mut s, act, false, at(r * 1.95), stem, side, run.u, r);
            }
        }
        ItemKind::Dbb => {
            // Two balls in one body, the bleed valve between them, a lever on each ball.
            for f in [-0.22, 0.22] {
                let cb = run.at(mid + len * f);
                s.push(Shape::Head { base: cb, dir: stem, r: r * 1.35, depth: r * 1.35 });
                s.push(Shape::Head { base: cb, dir: mul(stem, -1.0), r: r * 1.35, depth: r * 1.35 });
                let st = add(cb, mul(stem, r * 1.2));
                s.push(Shape::tube(st, add(st, mul(stem, r * 0.45)), (r * 0.16).max(0.006)));
                let lever = run.u;
                s.push(Shape::Cuboid { centre: add(add(st, mul(stem, r * 0.5)), mul(lever, f.signum() * r * 1.4)), axes: [lever, stem, side], half: [r * 1.5, (r * 0.07).max(0.004), (r * 0.15).max(0.007)] });
            }
            s.push(Shape::Cuboid { centre: c, axes: ax, half: [len * 0.12, r * 1.15, r * 1.15] });
            let bl = add(c, mul(side, r * 1.15));
            s.push(Shape::tube(bl, add(bl, mul(side, r * 0.6)), (r * 0.18).max(0.008)));
            s.push(Shape::Cuboid { centre: add(bl, mul(side, r * 0.75)), axes: [side, stem, run.u], half: [r * 0.15, (r * 0.25).max(0.012), (r * 0.25).max(0.012)] });
        }
        ItemKind::Check => {
            // A swing check: the body, and its bolted cover on top.
            s.push(Shape::tube(at(-r * 0.9), at(r * 1.1), r * 1.35));
            s.push(Shape::Head { base: at(-r * 0.9), dir: mul(stem, -1.0), r: r * 1.35, depth: r * 0.4 });
            s.push(Shape::tube(at(r * 1.1), at(r * 1.35), r * 1.55));
            s.push(Shape::Head { base: at(r * 1.35), dir: stem, r: r * 1.2, depth: r * 0.35 });
        }
        ItemKind::Butterfly if act != Actuator::None => {
            // The disc's stem, a mounting bracket and the actuator.
            let h = (r * 2.0).max(0.11);
            s.push(Shape::tube(add(c, mul(stem, r * 1.5)), add(c, mul(stem, h)), (r * 0.12).max(0.008)));
            s.push(Shape::Cuboid { centre: add(c, mul(stem, h + r * 0.05)), axes: ax, half: [r * 0.4, r * 0.05, r * 0.4] });
            actuator(&mut s, act, false, add(c, mul(stem, h + r * 0.1)), stem, side, run.u, r);
        }
        ItemKind::Butterfly => {
            // The disc's stem, a gearbox and its handwheel.
            let h = (r * 2.2).max(0.12);
            s.push(Shape::tube(add(c, mul(stem, r * 1.5)), add(c, mul(stem, h)), (r * 0.12).max(0.008)));
            s.push(Shape::Cuboid { centre: add(c, mul(stem, h + r * 0.35)), axes: [run.u, stem, side], half: [r * 0.45, r * 0.35, r * 0.5] });
            let wc = add(add(c, mul(stem, h + r * 0.35)), mul(side, r * 0.75));
            let (u1, _) = frame(side);
            s.push(Shape::Torus { centre: wc, axis: side, start: mul(u1, (r * 0.7).max(0.05)), angle: std::f64::consts::TAU, r: (r * 0.06).max(0.005) });
        }
        ItemKind::Strainer => {
            // The Y leg with its screen cap and drain plug.
            let leg = unit(add(mul(stem, -1.0), mul(run.u, 0.8)));
            let e = add(c, mul(leg, r * 3.0));
            s.push(Shape::Frustum { a: c, b: e, r1: r * 0.95, r2: r * 0.85 });
            s.push(Shape::tube(e, add(e, mul(leg, r * 0.3)), r * 1.15));
            s.push(Shape::tube(add(e, mul(leg, r * 0.3)), add(e, mul(leg, r * 0.55)), r * 0.3));
        }
        _ => {}
    }
    s
}

/// An actuator standing on a valve at `base`, along `stem` (0.4.11). Linear (a gate or globe): a
/// diaphragm or piston cylinder on the yoke, with a spring can on top for spring return; an
/// electric operator is a gear housing with its motor to the side and a handwheel. Quarter turn
/// (a ball or butterfly): a scotch-yoke housing across the stem with the cylinder to one side and,
/// for spring return, the spring can to the other; or the electric operator. Sized from the pipe.
#[allow(clippy::too_many_arguments)]
fn actuator(s: &mut Vec<Shape>, act: Actuator, linear: bool, base: P3, stem: P3, side: P3, along: P3, r: f64) {
    let ra = (r * 1.8).max(0.1);
    let at = |h: f64, w: f64| add(add(base, mul(stem, h)), mul(side, w));
    let ax = [along, stem, side];
    if act == Actuator::Electric {
        // Gear housing, the motor to one side, the handwheel to the other, the control box.
        s.push(Shape::Cuboid { centre: at(ra * 0.45, 0.0), axes: ax, half: [ra * 0.5, ra * 0.45, ra * 0.5] });
        s.push(Shape::tube(at(ra * 0.45, ra * 0.5), at(ra * 0.45, ra * 1.5), ra * 0.32));
        let (u1, _) = frame(side);
        s.push(Shape::Torus { centre: at(ra * 0.45, -ra * 0.75), axis: side, start: mul(u1, ra * 0.55), angle: std::f64::consts::TAU, r: (ra * 0.04).max(0.004) });
        s.push(Shape::tube(at(ra * 0.45, -ra * 0.5), at(ra * 0.45, -ra * 0.75), ra * 0.06));
        s.push(Shape::Cuboid { centre: at(ra * 1.05, 0.0), axes: ax, half: [ra * 0.3, ra * 0.15, ra * 0.3] });
        return;
    }
    if linear {
        // The stem column, the diaphragm case (two domes) or piston cylinder, and the spring can.
        s.push(Shape::tube(base, at(ra * 0.5, 0.0), (r * 0.1).max(0.006)));
        let c0 = ra * 0.5;
        s.push(Shape::Head { base: at(c0 + ra * 0.3, 0.0), dir: mul(stem, -1.0), r: ra, depth: ra * 0.3 });
        s.push(Shape::tube(at(c0 + ra * 0.3, 0.0), at(c0 + ra * 0.38, 0.0), ra * 1.04));
        s.push(Shape::Head { base: at(c0 + ra * 0.38, 0.0), dir: stem, r: ra, depth: ra * 0.3 });
        if act == Actuator::Spring { s.push(Shape::tube(at(c0 + ra * 0.6, 0.0), at(c0 + ra * 1.3, 0.0), ra * 0.4)); }
        s.push(Shape::Cuboid { centre: at(c0 + ra * 0.3, ra * 1.15), axes: ax, half: [ra * 0.12, ra * 0.12, ra * 0.1] });
    } else {
        // The housing, the cylinder to one side, the spring can (or an end cap) to the other.
        s.push(Shape::Cuboid { centre: at(ra * 0.4, 0.0), axes: ax, half: [ra * 0.4, ra * 0.4, ra * 0.45] });
        s.push(Shape::tube(at(ra * 0.4, ra * 0.45), at(ra * 0.4, ra * 1.6), ra * 0.32));
        s.push(Shape::tube(at(ra * 0.4, ra * 1.6), at(ra * 0.4, ra * 1.68), ra * 0.36));
        if act == Actuator::Spring {
            s.push(Shape::tube(at(ra * 0.4, -ra * 0.45), at(ra * 0.4, -ra * 1.7), ra * 0.38));
            s.push(Shape::tube(at(ra * 0.4, -ra * 1.7), at(ra * 0.4, -ra * 1.78), ra * 0.42));
        } else {
            s.push(Shape::tube(at(ra * 0.4, -ra * 0.45), at(ra * 0.4, -ra * 0.6), ra * 0.36));
        }
        s.push(Shape::Cuboid { centre: at(ra * 0.95, 0.0), axes: ax, half: [ra * 0.15, ra * 0.12, ra * 0.12] });
    }
}

impl Project {
    fn class_missing(&self, cat: &Catalogue, class: &str) -> bool {
        cat.class(class).is_none()
    }
}

impl Catalogue {
    /// The built-in catalogue, made once (for places that only need standard outside diameters).
    pub fn builtin_cached() -> &'static Catalogue {
        static C: std::sync::OnceLock<Catalogue> = std::sync::OnceLock::new();
        C.get_or_init(Catalogue::builtin)
    }
}

// ---------------------------------------------------------------- snapping and routing helpers

/// The nearest place on a line's path to a point: (segment, distance from its start, the point).
pub fn nearest(p: &Project, cat: &Catalogue, l: &Line, q: P3) -> Option<(usize, f64, P3)> {
    let pts = path(p, cat, l);
    let mut best: Option<(f64, usize, f64, P3)> = None;
    for i in 0..pts.len().saturating_sub(1) {
        let (a, b) = (pts[i], pts[i + 1]);
        let ab = sub(b, a);
        let len = norm(ab);
        if len < 1e-9 { continue; }
        let t = (dot(sub(q, a), ab) / (len * len)).clamp(0.0, 1.0);
        let x = add(a, mul(ab, t));
        let dd = dist(x, q);
        if best.is_none_or(|bb| dd < bb.0) { best = Some((dd, i, t * len, x)); }
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// The parts of one line.
pub fn build_line(p: &Project, cat: &Catalogue, l: &Line) -> Vec<Part> {
    let mut b = Built::default();
    line(p, cat, l, &mut b);
    b.parts
}

/// Where a component of length `len` can sit on segment `seg` near `at`: the nearest free place
/// between the segment's elbows, end fittings and other components (snapped to `step` metres),
/// or None when no gap is long enough. `skip` is a component being moved (its own place is free).
pub fn free_place(p: &Project, cat: &Catalogue, l: &Line, seg: usize, at: f64, len: f64, step: f64, skip: u32) -> Option<f64> {
    let pts = path(p, cat, l);
    let (a, e) = (*pts.get(seg)?, *pts.get(seg + 1)?);
    let u = unit(sub(e, a));
    let seg_len = dist(a, e);
    let on_axis = |q: P3| { let s = dot(sub(q, a), u); (dist(q, add(a, mul(u, s))) < 1e-6 && (-1e-6..=seg_len + 1e-6).contains(&s)).then_some(s) };
    let mut iv: Vec<(f64, f64)> = vec![];
    for q in build_line(p, cat, l).iter().filter(|q| !matches!(q.kind, "pipe" | "bolts") && (q.item == 0 || q.item != skip)) {
        let elbow = q.kind.starts_with("elbow");
        if !(q.seg == seg as i32 || (elbow && q.seg + 1 == seg as i32)) { continue; }
        let ss: Vec<f64> = q.ports.iter().filter_map(|pt| on_axis(pt.p)).collect();
        if ss.is_empty() { continue; }
        let lo = ss.iter().cloned().fold(f64::INFINITY, f64::min);
        let hi = ss.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        iv.push(if elbow { if q.seg == seg as i32 { (lo, seg_len) } else { (0.0, hi) } } else if ss.len() == 1 { if lo < seg_len / 2.0 { (0.0, hi) } else { (lo, seg_len) } } else { (lo, hi) });
    }
    iv.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut gaps = vec![];
    let mut c = 0.0;
    for (lo, hi) in iv { if lo > c { gaps.push((c, lo)); } c = c.max(hi); }
    if seg_len > c { gaps.push((c, seg_len)); }
    let snap = |x: f64| if step > 0.0 { (x / step).round() * step } else { x };
    let mut best: Option<f64> = None;
    for (g0, g1) in gaps {
        if g1 - g0 + 1e-9 < len { continue; }
        let (lo, hi) = (g0 + len / 2.0, g1 - len / 2.0);
        let mut x = snap(at.clamp(lo, hi));
        if x < lo - 1e-9 || x > hi + 1e-9 { x = at.clamp(lo, hi); }
        if best.is_none_or(|b| (x - at).abs() < (b - at).abs()) { best = Some(x); }
    }
    best
}

/// An orthogonal path from a start port (or point) through `via` points to an end: leaves the
/// start along its direction by `lead`, runs east–west, north–south and up–down legs, and arrives
/// at the end along its direction. Leg orders that would double back are avoided. Corner points
/// only; no zero-length legs.
pub fn orthogonal(start: (P3, Option<P3>), via: &[P3], end: (P3, Option<P3>), lead: f64) -> Vec<P3> {
    let mut pts = vec![start.0];
    if let Some(d) = start.1 { pts.push(add(start.0, mul(d, lead))); }
    let end_lead = end.1.map(|d| add(end.0, mul(d, lead)));
    let mut targets: Vec<(P3, bool)> = via.iter().map(|v| (*v, false)).collect();
    if let Some(t) = end_lead { targets.push((t, true)); }
    targets.push((end.0, false));
    const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
    let reverses = |a: P3, b: P3| dot(unit(a), unit(b)) < -0.5;
    for (t, last_lead) in targets {
        let c = *pts.last().unwrap_or(&t);
        let last_dir = if pts.len() >= 2 { sub(c, pts[pts.len() - 2]) } else { [0.0; 3] };
        // The leg after this target: into the end along the end's direction.
        let next_dir = if last_lead { end.1.map(|d| mul(d, -1.0)) } else { None };
        let axis = |d: P3| (0..3).max_by(|&i, &j| d[i].abs().total_cmp(&d[j].abs())).unwrap_or(0);
        let score = |o: &[usize; 3]| -> (bool, i32) {
            let mut q = c;
            let mut prev = last_dir;
            let mut ok = true;
            let mut legs = vec![];
            for &k in o { if (t[k] - q[k]).abs() > 1e-9 { let mut n = q; n[k] = t[k]; legs.push(sub(n, q)); q = n; } }
            if let Some(nd) = next_dir { legs.push(nd); }
            for l in &legs { if norm(prev) > 0.0 && reverses(prev, *l) { ok = false; } prev = *l; }
            // Prefer carrying on along the current direction, then the end's axis first.
            let pref = (if norm(last_dir) > 0.0 && o[0] == axis(last_dir) { 2 } else { 0 }) + (if next_dir.is_some_and(|d| o[0] == axis(d)) { 1 } else { 0 });
            (ok, pref)
        };
        let best = ORDERS.iter().max_by_key(|o| { let (ok, pref) = score(o); (ok, pref) }).copied().unwrap_or([0, 1, 2]);
        let mut q = c;
        for k in best { if (t[k] - q[k]).abs() > 1e-9 { q[k] = t[k]; pts.push(q); } }
    }
    pts.dedup_by(|a, b| dist(*a, *b) < 1e-9);
    let mut out: Vec<P3> = vec![];
    for p in pts {
        if out.len() >= 2 {
            let (a, b) = (out[out.len() - 2], out[out.len() - 1]);
            if norm(cross(sub(b, a), sub(p, b))) < 1e-9 && dot(sub(b, a), sub(p, b)) > 0.0 { out.pop(); }
        }
        out.push(p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fall_drops_the_levels_and_the_legs_take_it_up() {
        // Free start, a level of 10 m, then down a leg: the level falls 100 mm at 1:100.
        let (q, left) = fall(&[[0.0, 0.0, 3.0], [10.0, 0.0, 3.0], [10.0, 0.0, 0.5]], 0.01, false, false);
        assert!((q[1][2] - 2.9).abs() < 1e-12 && (q[2][2] - 0.5).abs() < 1e-12 && left == 0.0, "{q:?}");
        // Towards the start: the start falls instead (it is free).
        let (q, _) = fall(&[[0.0, 0.0, 3.0], [10.0, 0.0, 3.0], [10.0, 0.0, 0.5]], -0.01, false, false);
        assert!((q[0][2] - 2.9).abs() < 1e-12 && (q[1][2] - 3.0).abs() < 1e-12, "{q:?}");
        // From a nozzle (fixed): its own run stays square, the rest falls from there; ending at a
        // nozzle after a leg, the level is held at the leg's foot and rises back from it.
        let pts = [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 0.0, 5.0], [21.0, 0.0, 5.0], [21.0, 0.0, 1.0], [22.0, 0.0, 1.0]];
        let (q, left) = fall(&pts, 0.005, true, true);
        assert!(left == 0.0 && q[0] == pts[0] && q[1] == pts[1] && q[5] == pts[5] && q[4] == pts[4], "{q:?}");
        assert!((q[2][2] - 5.0).abs() < 1e-12 && (q[3][2] - 4.9).abs() < 1e-12, "{q:?}");
        // Nozzle to nozzle on one level: nowhere for the fall to go.
        let (_, left) = fall(&[[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [9.0, 0.0, 1.0], [10.0, 0.0, 1.0]], 0.01, true, true);
        assert!((left - 0.08).abs() < 1e-12, "{left}");
        let (_, left) = fall(&[[0.0, 0.0, 1.0], [10.0, 0.0, 1.0]], 0.01, true, true);
        assert!((left - 0.1).abs() < 1e-12, "{left}");
    }

    #[test]
    fn orthogonal_routes_never_double_back() {
        // Side nozzle to a top nozzle higher up: out, up, across, down.
        let p = orthogonal(([3.0, 10.0, 1.9], Some([1.0, 0.0, 0.0])), &[], ([8.25, 10.0, 1.9], Some([0.0, 0.0, 1.0])), 0.55);
        assert_eq!(p, vec![[3.0, 10.0, 1.9], [3.55, 10.0, 1.9], [3.55, 10.0, 2.45], [8.25, 10.0, 2.45], [8.25, 10.0, 1.9]]);
        // Facing nozzles offset sideways.
        let p = orthogonal(([0.0, 0.0, 1.0], Some([1.0, 0.0, 0.0])), &[], ([5.0, 2.0, 1.0], Some([-1.0, 0.0, 0.0])), 0.5);
        for w in p.windows(3) { assert!(dot(sub(w[1], w[0]), sub(w[2], w[1])) >= 0.0, "{p:?}"); }
        for w in p.windows(2) { assert_eq!((0..3).filter(|&k| (w[1][k] - w[0][k]).abs() > 1e-12).count(), 1, "{p:?}"); }
    }
}
