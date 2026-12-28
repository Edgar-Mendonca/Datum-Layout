//! The checks: clashes (pipe–pipe, pipe–equipment, pipe–ground, with a clearance), open ends,
//! size, rating and end-type mismatches where parts meet, components the line's class does not
//! allow, and lines without a number. Parts meet where their ports coincide (to 0.01 mm).
//! Clashes use parry3d: each shape becomes a convex hull, pairs are found by sweeping bounding
//! boxes and measured with exact convex distance.

use crate::catalogue::Catalogue;
use crate::model::{End, EquipKind, ItemKind, Project, P3};
use crate::parts::{add, dist, dot, mul, rotate, unit, Shape};
use crate::route::{Built, Issue, Part};
use parry3d_f64::math::{Pose, Vector};
use parry3d_f64::shape::{ConvexPolyhedron, Cuboid};
use std::collections::{HashMap, HashSet};

/// Ports that meet: (part, port) → (part, port), both ways.
pub fn connections(b: &Built) -> HashMap<(usize, usize), (usize, usize)> {
    const Q: f64 = 1e-5;
    let key = |p: P3| [(p[0] / Q).round() as i64, (p[1] / Q).round() as i64, (p[2] / Q).round() as i64];
    let mut grid: HashMap<[i64; 3], Vec<(usize, usize)>> = HashMap::new();
    for (i, q) in b.parts.iter().enumerate() {
        for (j, pt) in q.ports.iter().enumerate() { grid.entry(key(pt.p)).or_default().push((i, j)); }
    }
    let mut out = HashMap::new();
    for (i, q) in b.parts.iter().enumerate() {
        for (j, pt) in q.ports.iter().enumerate() {
            if out.contains_key(&(i, j)) { continue; }
            let k = key(pt.p);
            'find: for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
                if let Some(v) = grid.get(&[k[0] + dx, k[1] + dy, k[2] + dz]) {
                    for &(a, c) in v {
                        if a == i || out.contains_key(&(a, c)) { continue; }
                        if dist(b.parts[a].ports[c].p, pt.p) <= Q {
                            out.insert((i, j), (a, c));
                            out.insert((a, c), (i, j));
                            break 'find;
                        }
                    }
                }
            } } }
        }
    }
    out
}

fn kind_name(kind: &str) -> &str {
    match kind {
        "elbow90" => "90° elbow", "elbow45" => "45° elbow", "flange" => "flange", "gasket" => "gasket", "pipe" => "pipe", "tee" => "tee", "reducer" => "reducer",
        "cap" => "cap", "blind" => "blind flange", "gate" => "gate valve", "globe" => "globe valve", "check" => "check valve", "ball" => "ball valve", "butterfly" => "butterfly valve", "dbb" => "double block-and-bleed valve", "strainer" => "strainer",
        "nozzle" => "nozzle", "equipment" => "", k => k,
    }
}

fn label(p: &Project, q: &Part) -> String {
    let what = kind_name(q.kind);
    if q.line != 0 {
        let n = p.line(q.line).map(|l| if l.number.is_empty() { "(no number)".to_string() } else { l.number.clone() }).unwrap_or_default();
        format!("{n} {what}")
    } else {
        let t = p.equip(q.equip).map(|e| e.tag.clone()).unwrap_or_default();
        match q.kind {
            "nozzle" => format!("{t} nozzle {}", q.note),
            "platform" => format!("{t} platform"),
            "steel" => p.steel.iter().find(|m| m.id == q.item).map(|m| format!("member {} ({})", m.tag, m.section)).unwrap_or_else(|| "member".into()),
            "rack" => format!("pipe rack {}", q.note),
            "deck" => format!("platform {}", q.note),
            "stair" => format!("stair {}", q.note),
            _ => t,
        }
    }
}

fn mm(v: f64) -> String { format!("{:.0} mm", v * 1000.0) }
fn at(p: P3) -> String { format!("E {:.3} N {:.3} EL {:.3}", p[0], p[1], p[2]) }

/// Every check's findings (the routing issues first).
pub fn run(p: &Project, cat: &Catalogue, b: &Built) -> Vec<Issue> {
    let mut out = b.issues.clone();
    out.extend(connection_issues(p, cat, b));
    out.extend(clashes(p, b));
    out.extend(access(p, cat, b));
    out
}

pub fn connection_issues(p: &Project, cat: &Catalogue, b: &Built) -> Vec<Issue> {
    let conn = connections(b);
    let mut out = vec![];
    let iss = |kind, text: String, at: P3, q: &Part| Issue { kind, text, at, line: q.line, item: q.item, equip: q.equip, ..Default::default() };
    for (i, q) in b.parts.iter().enumerate() {
        for (j, pt) in q.ports.iter().enumerate() {
            match conn.get(&(i, j)) {
                None if q.line != 0 => out.push(iss("open", format!("{}: open end at {}. Connect it, or close it with a cap or a blind flange.", label(p, q), at(pt.p)), pt.p, q)),
                Some(&(a, c)) if (a, c) > (i, j) => {
                    let (r, rp) = (&b.parts[a], &b.parts[a].ports[c]);
                    if pt.nps != rp.nps {
                        out.push(iss("mismatch", format!("Size mismatch: {} ({}\") meets {} ({}\") at {}.", label(p, q), pt.nps, label(p, r), rp.nps, at(pt.p)), pt.p, if q.line != 0 { q } else { r }));
                    } else if pt.end != rp.end {
                        out.push(iss("mismatch", format!("End mismatch: a weld end meets a flange face where {} meets {}.", label(p, q), label(p, r)), pt.p, if q.line != 0 { q } else { r }));
                    } else if pt.end == "FL" && pt.rating != rp.rating {
                        out.push(iss("mismatch", format!("Rating mismatch: class {} meets class {} where {} meets {}.", pt.rating, rp.rating, label(p, q), label(p, r)), pt.p, if q.line != 0 { q } else { r }));
                    } else if q.line != 0 && r.line != 0 && q.line != r.line {
                        let (lc, rc) = (p.line(q.line).map(|l| l.class.clone()), p.line(r.line).map(|l| l.class.clone()));
                        if lc != rc { out.push(iss("mismatch", format!("Class mismatch: {} ({}) meets {} ({}).", label(p, q), lc.unwrap_or_default(), label(p, r), rc.unwrap_or_default()), pt.p, q)); }
                    }
                    let _ = dot(pt.d, rp.d);
                }
                _ => {}
            }
        }
    }
    // Class rules: each component allowed in its size; the line's rating in the class.
    let mut said = HashSet::new();
    for q in b.parts.iter().filter(|q| q.line != 0) {
        let Some(l) = p.line(q.line) else { continue };
        let Some(class) = cat.class(&l.class) else { continue };
        if !class.ratings.contains(&l.rating) && said.insert((l.id, 0, "rating".to_string())) {
            out.push(Issue { kind: "class", text: format!("Line {}: class {} has no class {} flanges.", l.number, l.class, l.rating), at: l.pts[0], line: l.id, item: 0, equip: 0, ..Default::default() });
        }
        let allowed = match q.kind { "support" => true, "dbb" => class.allows("ball", &q.nps), "cross" => class.allows("tee", &q.nps), "weldolet" | "sockolet" => class.allows(q.kind, &q.nps) || class.allows("tee", &q.nps), k => class.allows(k, &q.nps) };
        if !allowed && said.insert((l.id, q.item, format!("{}{}", q.kind, q.nps))) {
            let pt = q.ports.first().map(|x| x.p).unwrap_or_default();
            out.push(Issue { kind: "class", text: format!("{}: a {}\" {} is not allowed by class {}.", if l.number.is_empty() { "Line without a number" } else { &l.number }, q.nps, kind_name(q.kind), l.class), at: pt, line: l.id, item: q.item, equip: 0, ..Default::default() });
        }
    }
    // The class's branch table: each branch made with the fitting the class gives for its sizes.
    for l in &p.lines {
        let Some(class) = cat.class(&l.class) else { continue };
        if class.branches.is_empty() { continue; }
        for it in l.items.iter().filter(|i| i.kind.branches() > 0) {
            let run = crate::route::size_at(l, it.seg, it.at);
            for k in 0..it.kind.branches() {
                let connected = p.lines.iter().any(|b| [&b.from, &b.to].iter().any(|e| matches!(e, End::Branch { line, item, port } if *line == l.id && *item == it.id && *port == k)));
                if !connected { continue; }
                let br = crate::route::branch_size(p, l, it, k);
                let Some(want) = class.branch_fitting(&run, &br) else { continue };
                let have = match it.kind { ItemKind::Weldolet => "weldolet", ItemKind::Sockolet => "sockolet", _ => if br == run { "tee" } else { "reducing_tee" } };
                let same = want == have || (want == "tee" && have == "reducing_tee") || (want == "reducing_tee" && have == "tee");
                if !same && it.kind != ItemKind::Cross {
                    let words = |f: &str| match f { "reducing_tee" => "a reducing tee", "tee" => "a tee", "weldolet" => "a weldolet", "sockolet" => "a sockolet", x => x }.to_string();
                    out.push(Issue { kind: "class", text: format!("{}: class {} makes a {}\" × {}\" branch with {}, not {}.", if l.number.is_empty() { "Line without a number" } else { &l.number }, l.class, run, br, words(want), words(have)), at: l.pts.first().copied().unwrap_or_default(), line: l.id, item: it.id, equip: 0, ..Default::default() });
                }
            }
        }
    }
    for l in p.lines.iter().filter(|l| l.number.trim().is_empty()) {
        out.push(Issue { kind: "number", text: format!("A {}\" line has no line number.", l.nps), at: l.pts.first().copied().unwrap_or_default(), line: l.id, item: 0, equip: 0, ..Default::default() });
    }
    out.extend(line_list_issues(p));
    out.extend(design_rules(p, cat, b));
    out
}

/// Good-practice rules a layout designer checks by eye: a valve stem pointing down (hard to reach
/// and it collects dirt in the bonnet); a swing check valve in a run flowing down (it cannot
/// close: the flow runs from a line's start to its end, or away from a pump's discharge); a pipe piece between fittings too short
/// to weld well (6 to 50 mm; under 6 mm the fittings are welded straight together).
pub fn design_rules(p: &Project, cat: &Catalogue, b: &Built) -> Vec<Issue> {
    let mut out = vec![];
    let tops = crate::rack::tops(p, cat);
    // Lines on a rack tier closer than their flanges and insulation allow (0.4.4).
    for (rid, k, a, b, d, need) in crate::rack::too_close(p, cat) {
        let tag = p.racks.iter().find(|r| r.id == rid).map(|r| r.tag.clone()).unwrap_or_default();
        let nm = |r: &crate::rack::TierRun| if r.number.is_empty() { "(no number)".to_string() } else { r.number.clone() };
        out.push(Issue { kind: "rule", text: format!("Lines {} and {} on {} tier {} are {:.0} mm apart; they need {:.0} mm (flange beside pipe and insulation, and a {:.0} mm gap). Space the tier's lines from the rack's card, or move one.", nm(&a), nm(&b), tag, k + 1, d * 1000.0, need * 1000.0, crate::rack::GAP * 1000.0), at: p.racks.iter().find(|r| r.id == rid).map(|r| r.a).unwrap_or_default(), line: b.line, item: 0, equip: 0, line2: a.line, ..Default::default() });
    }
    let name = |id: u32| p.line(id).map(|l| if l.number.is_empty() { "(no number)".to_string() } else { l.number.clone() }).unwrap_or_default();
    for q in &b.parts {
        let mid = if q.ports.len() >= 2 { crate::parts::mul(crate::parts::add(q.ports[0].p, q.ports[1].p), 0.5) } else { q.ports.first().map(|x| x.p).unwrap_or_default() };
        let iss = |text: String| Issue { kind: "rule", text, at: mid, line: q.line, item: q.item, equip: 0, ..Default::default() };
        match q.kind {
            "gate" | "globe" | "ball" | "butterfly" if q.item != 0 => {
                let it = p.line(q.line).and_then(|l| l.items.iter().find(|i| i.id == q.item));
                if it.is_some_and(|i| i.dir[2] < -0.5) {
                    out.push(iss(format!("Line {}: the {} valve's stem points down; turn it up or sideways, where it can be reached and its bonnet stays clean.", name(q.line), q.kind)));
                }
            }
            "check" if q.ports.len() >= 2 => {
                // The flow's direction: from the line's start to its end, unless a pump says
                // otherwise (flow leaves its discharge D and enters its suction S).
                let u = crate::parts::unit(crate::parts::sub(q.ports[1].p, q.ports[0].p));
                let pump = |e: &End, tag: &str| matches!(e, End::Nozzle { equip, nozzle } if nozzle == tag && p.equip(*equip).is_some_and(|x| x.kind == EquipKind::Pump));
                let back = p.line(q.line).is_some_and(|l| pump(&l.to, "D") || pump(&l.from, "S"));
                if (if back { -u[2] } else { u[2] }) < -0.9 {
                    out.push(iss(format!("Line {}: a swing check valve in a run flowing down cannot close; put it in a level run or one flowing up (or reverse the line if it is drawn against the flow).", name(q.line))));
                }
            }
            // A support on a level run needs steel under it (0.3.6).
            "support" => {
                // A riser clamp bears on beams beside the pipe, just below it (0.4.5).
                if crate::rack::support_base(q, cat).is_none() {
                    if let Some(c) = q.corner {
                        let rp = cat.od(&q.nps) / 2.0;
                        if crate::rack::steel_beside(&tops, c, rp + 0.3, 0.6).is_none() {
                            out.push(Issue { kind: "rule", text: format!("Line {}: the riser clamp at E {:.2}, N {:.2}, EL {:.2} has no beam beside it to bear on (within 0.3 m of the pipe, up to 0.6 m below the clamp). Put a beam there, or move the clamp to one.", name(q.line), c[0], c[1], c[2]), at: c, line: q.line, item: q.item, equip: 0, ..Default::default() });
                        }
                    }
                }
                if let Some((base, _)) = crate::rack::support_base(q, cat) {
                    if crate::rack::steel_under(&tops, base, crate::rack::REACH).is_none() {
                        let what = p.line(q.line).and_then(|l| l.items.iter().find(|i| i.id == q.item)).map(|i| i.support.name().to_lowercase()).unwrap_or_else(|| "support".into());
                        out.push(Issue { kind: "rule", text: format!("Line {}: the {what} at E {:.2}, N {:.2} has nothing under it: no beam within {:.1} m below its base. Put a beam or a rack tier under it, or move it onto one.", name(q.line), base[0], base[1], crate::rack::REACH), at: base, line: q.line, item: q.item, equip: 0, ..Default::default() });
                    }
                }
            }
            "pipe" if q.length >= 0.006 && q.length < 0.05 => {
                out.push(iss(format!("Line {}: a pipe piece only {:.0} mm long between fittings is too short to weld well (weld fittings straight together, or keep at least 50 mm of pipe); move the fitting or the corner.", name(q.line), q.length * 1000.0)));
            }
            _ => {}
        }
    }
    out
}

/// The access check (0.3.8): every valve's handwheel or lever within reach of a floor under it
/// (grade, a platform, a platform on equipment), and every stair between 30° and 45°.
pub fn access(p: &Project, cat: &Catalogue, b: &Built) -> Vec<Issue> {
    let mut out = vec![];
    let name = |id: u32| p.line(id).map(|l| if l.number.is_empty() { "(no number)".to_string() } else { l.number.clone() }).unwrap_or_default();
    for q in &b.parts {
        match q.kind {
            // (0.4.11) An actuated valve is worked remotely: its reach is not checked.
            "gate" | "globe" | "ball" | "butterfly" if q.item != 0 && q.note.is_empty() => {
                let mid = crate::parts::mul(crate::parts::add(q.ports[0].p, q.ports[1].p), 0.5);
                let it = p.line(q.line).and_then(|l| l.items.iter().find(|i| i.id == q.item));
                if q.ports.len() >= 2 {
                    let u = crate::parts::unit(crate::parts::sub(q.ports[1].p, q.ports[0].p));
                    let want = it.map(|i| i.dir).filter(|d| crate::parts::norm(*d) > 0.0).unwrap_or([0.0, 0.0, 1.0]);
                    let stem = crate::route::branch_dir(u, want);
                    let r = cat.od(&q.nps) / 2.0;
                    let ext = match q.kind { "gate" | "globe" => (r * 4.6).max(0.18) * 1.08, "ball" => r * 1.8, _ => (r * 2.2).max(0.12) + r * 0.35 };
                    let op = crate::parts::add(mid, crate::parts::mul(stem, ext));
                    let h = crate::structure::above_floor(p, op);
                    if h > crate::structure::REACH_UP + 1e-9 && h.is_finite() {
                        let what = if q.kind == "ball" { "lever" } else { "handwheel" };
                        out.push(Issue { kind: "rule", text: format!("Line {}: the {} valve's {what} is {:.1} m above the floor under it, out of reach (up to {:.1} m). Put a platform beside it, turn its stem towards one, or move it lower.", name(q.line), q.kind, h, crate::structure::REACH_UP), at: op, line: q.line, item: q.item, equip: 0, ..Default::default() });
                    }
                }
            }
            "stair" => {
                if let Some(s) = p.stairs.iter().find(|s| s.id == q.item) {
                    let (_, _, _, deg) = crate::structure::stair_geom(s);
                    if !(30.0 - 1e-9..=45.0 + 1e-9).contains(&deg) {
                        out.push(Issue { kind: "rule", text: format!("Stair {} rises at {deg:.0}°: keep a stair between 30° and 45° (move its foot nearer or further).", s.tag), at: s.a, line: 0, item: s.id, equip: 0, ..Default::default() });
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Two line numbers for the same line, one perhaps with an older size in front (6"-P-1001 and
/// 8"-P-1001): the model renames a line when its size changes.
pub fn same_line(a: &str, b: &str) -> bool {
    let rest = |s: &str| s.split_once("\"-").map(|x| x.1.to_string());
    a == b || matches!((rest(a), rest(b)), (Some(x), Some(y)) if x == y && !x.is_empty())
}

/// The model against the line list (when the plant has one): lines on the list but not in the
/// model, lines in the model but not on the list, and lines whose size, class, rating, fluid or
/// insulation differ.
pub fn line_list_issues(p: &Project) -> Vec<Issue> {
    // (0.4.12) What the last P&ID import could not do, until the next one.
    let mut out: Vec<Issue> = p.import_notes.iter().map(|t| Issue { kind: "import", text: t.clone(), ..Default::default() }).collect();
    if p.line_list.is_empty() { return out; }
    let centre = [(p.plot.e[0] + p.plot.e[1]) / 2.0, (p.plot.n[0] + p.plot.n[1]) / 2.0, p.plot.ground];
    for r in &p.line_list {
        // (0.4.13) By the P&ID's id first, then by number.
        let by_uid = (!r.uid.is_empty()).then(|| p.lines.iter().find(|l| l.uid == r.uid)).flatten();
        let Some(l) = by_uid.or_else(|| p.lines.iter().find(|l| l.number == r.number)).or_else(|| p.lines.iter().find(|l| same_line(&l.number, &r.number))) else {
            out.push(Issue { kind: "list", text: format!("Line {} is on the line list but not in the model yet.", r.number), at: centre, line: 0, item: 0, equip: 0, ..Default::default() });
            continue;
        };
        let mut d = vec![];
        if l.number != r.number { d.push(format!("number {} (the model has {})", r.number, l.number)); }
        if !r.nps.is_empty() && r.nps != l.nps { d.push(format!("size {}\" (the model has {}\")", r.nps, l.nps)); }
        if !r.class.is_empty() && r.class != l.class { d.push(format!("class {} (the model has {})", r.class, l.class)); }
        if r.rating != 0 && r.rating != l.rating { d.push(format!("rating {} (the model has {})", r.rating, l.rating)); }
        if !r.fluid.is_empty() && r.fluid != l.fluid { d.push(format!("fluid {} (the model has {})", r.fluid, l.fluid)); }
        if !r.components.is_empty() {
            let model = crate::package::order(l);
            if model != r.components {
                let words = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.iter().map(|s| s.replace('_', " ")).collect::<Vec<_>>().join(", ") };
                d.push(format!("components {} (the model has {})", words(&r.components), words(&model)));
            }
        }
        // (0.4.13) Where it starts and ends: the list's nozzle ends must be the model line's (either
        // way round, as a line may be drawn against the flow).
        let end_word = |e: &End| match e {
            End::Nozzle { equip, nozzle } => p.equip(*equip).map(|q| format!("{} / {}", q.tag, nozzle)).unwrap_or_default(),
            End::Branch { line, .. } => p.line(*line).map(|x| format!("Branch of {}", x.number)).unwrap_or_default(),
            End::Point { .. } => "Open end".into(),
        };
        let (mf, mt) = (end_word(&l.from), end_word(&l.to));
        for (want, side) in [(&r.from, "from"), (&r.to, "to")] {
            if want.contains(" / ") && *want != mf && *want != mt {
                d.push(format!("{side} {want} (the model line runs {mf} to {mt})"));
            }
        }
        // (0.4.13) Each tagged valve on the list is on the model line, with its tag and kind.
        for (k, tag) in r.tags.iter().enumerate().filter(|(_, t)| !t.is_empty()) {
            let kind = r.components.get(k).map(|s| s.replace('_', " ")).unwrap_or_default();
            match l.items.iter().find(|i| &i.tag == tag || (r.uids.get(k).is_some_and(|u| !u.is_empty() && &i.uid == u))) {
                None => d.push(format!("{kind} {tag} (not on the model line)")),
                Some(i) if crate::package::kind_word(i.kind) != r.components.get(k).map(|s| s.as_str()).unwrap_or("") => d.push(format!("{tag} a {kind} (the model has a {})", i.kind.name().to_lowercase())),
                Some(i) if &i.tag != tag => d.push(format!("{kind} tagged {tag} (the model tags it {})", if i.tag.is_empty() { "nothing".to_string() } else { i.tag.clone() })),
                _ => {}
            }
        }
        if (r.insulation - l.insulation).abs() > 0.0005 { d.push(format!("insulation {:.0} mm (the model has {:.0} mm)", r.insulation * 1000.0, l.insulation * 1000.0)); }
        if !d.is_empty() { out.push(Issue { kind: "list", text: format!("Line {}: the line list says {}.", r.number, d.join(", ")), at: l.pts.first().copied().unwrap_or_default(), line: l.id, item: 0, equip: 0, ..Default::default() }); }
    }
    for l in p.lines.iter().filter(|l| !l.number.trim().is_empty() && !p.line_list.iter().any(|r| (!r.uid.is_empty() && r.uid == l.uid) || r.number == l.number || (same_line(&l.number, &r.number) && !p.lines.iter().any(|x| x.number == r.number)))) {
        out.push(Issue { kind: "list", text: format!("Line {} is not on the line list.", l.number), at: l.pts.first().copied().unwrap_or_default(), line: l.id, item: 0, equip: 0, ..Default::default() });
    }
    out
}

/// Convex pieces of a shape (a torus is cut into chunks of at most 15°).
fn hulls(s: &Shape) -> Vec<Vec<Vector>> {
    let v = |p: P3| Vector::new(p[0], p[1], p[2]);
    let ring = |c: P3, d: P3, r: f64| -> Vec<Vector> {
        let (a, b) = crate::parts::frame(d);
        (0..16).map(|i| { let t = std::f64::consts::TAU * i as f64 / 16.0; v(add(c, add(mul(a, r * t.cos()), mul(b, r * t.sin())))) }).collect()
    };
    match s {
        Shape::Frustum { a, b, r1, r2 } => { let d = unit(crate::parts::sub(*b, *a)); let mut h = ring(*a, d, *r1); h.extend(ring(*b, d, *r2)); vec![h] }
        Shape::Torus { centre, axis, start, angle, r } => {
            let k = unit(*axis);
            let n = ((angle.abs() / 15f64.to_radians()).ceil() as usize).max(1);
            (0..n).map(|i| {
                let mut h = vec![];
                for t in [angle * i as f64 / n as f64, angle * (i + 1) as f64 / n as f64] {
                    let rad = rotate(*start, k, t);
                    h.extend(ring(add(*centre, rad), unit(crate::parts::cross(k, rad)), *r));
                }
                h
            }).collect()
        }
        Shape::Head { base, dir, r, depth } => {
            let d = unit(*dir);
            let mut h = ring(*base, d, *r);
            for t in 1..=4 { let a = std::f64::consts::FRAC_PI_2 * t as f64 / 4.0; h.extend(ring(add(*base, mul(d, depth * a.sin())), d, (r * a.cos()).max(1e-4))); }
            vec![h]
        }
        Shape::Cuboid { .. } => vec![],
    }
}

enum Solid { Hull(ConvexPolyhedron), Box(Cuboid, Pose) }

fn solids(s: &Shape) -> Vec<Solid> {
    match s {
        Shape::Cuboid { centre, axes, half } => {
            let m = parry3d_f64::math::Matrix::from_cols(Vector::new(axes[0][0], axes[0][1], axes[0][2]), Vector::new(axes[1][0], axes[1][1], axes[1][2]), Vector::new(axes[2][0], axes[2][1], axes[2][2]));
            let rot = parry3d_f64::math::Rotation::from_mat3(&m);
            let pose = Pose::from_parts(Vector::new(centre[0], centre[1], centre[2]), rot);
            vec![Solid::Box(Cuboid::new(Vector::new(half[0], half[1], half[2])), pose)]
        }
        _ => hulls(s).into_iter().filter_map(|h| ConvexPolyhedron::from_convex_hull(&h).map(Solid::Hull)).collect(),
    }
}

/// The gap between two boxes (0 where they touch or overlap).
fn box_gap(a: (P3, P3), b: (P3, P3)) -> f64 {
    let d: Vec<f64> = (0..3).map(|k| (b.0[k] - a.1[k]).max(a.0[k] - b.1[k]).max(0.0)).collect();
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

fn gap(a: &Solid, b: &Solid) -> Option<f64> {
    let id = Pose::IDENTITY;
    let (pa, sa): (&Pose, &dyn parry3d_f64::shape::Shape) = match a { Solid::Hull(h) => (&id, h), Solid::Box(c, p) => (p, c) };
    let (pb, sb): (&Pose, &dyn parry3d_f64::shape::Shape) = match b { Solid::Hull(h) => (&id, h), Solid::Box(c, p) => (p, c) };
    parry3d_f64::query::distance(pa, sa, pb, sb).ok().map(|d| d.distance).filter(|d| d.is_finite())
}

/// Parts that may touch: the same part, parts joined port to port or through one part between
/// them (around a tight elbow), a nozzle and its own equipment, and the first parts of a line
/// and the equipment whose nozzle it starts at.
fn near_in_graph(b: &Built) -> Vec<HashSet<usize>> {
    let conn = connections(b);
    let n = b.parts.len();
    let mut adj = vec![HashSet::new(); n];
    for (&(i, _), &(a, _)) in &conn { adj[i].insert(a); }
    // Parts of one component (a valve with its flanges) count as joined.
    let mut by_item: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (i, q) in b.parts.iter().enumerate() { if q.item != 0 { by_item.entry((q.line, q.item)).or_default().push(i); } }
    for v in by_item.values() { for &i in v { for &j in v { if i != j { adj[i].insert(j); } } } }
    let mut near = vec![HashSet::new(); n];
    for i in 0..n {
        near[i].insert(i);
        for &a in &adj[i] { near[i].insert(a); for &c in &adj[a] { near[i].insert(c); for &d in &adj[c] { if b.parts[i].kind == "nozzle" || b.parts[d].kind == "nozzle" { near[i].insert(d); } } } }
    }
    // A nozzle's neighbours may touch its equipment.
    let body: HashMap<u32, usize> = b.parts.iter().enumerate().filter(|(_, q)| q.kind == "equipment").map(|(i, q)| (q.equip, i)).collect();
    for i in 0..n {
        if b.parts[i].kind == "nozzle" {
            if let Some(&e) = body.get(&b.parts[i].equip) {
                let around: Vec<usize> = near[i].iter().copied().collect();
                for a in around { near[a].insert(e); near[e].insert(a); }
            }
        }
    }
    near
}

/// Clashes between pipe-like parts, and with equipment and the ground, closer than the clearance.
pub fn clashes(p: &Project, b: &Built) -> Vec<Issue> {
    let c = p.settings.clearance;
    let ground = p.plot.ground;
    let near = near_in_graph(b);
    let boxes: Vec<(P3, P3)> = b.parts.iter().map(|q| {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for s in &q.shapes { let (a, z) = s.aabb(); for k in 0..3 { lo[k] = lo[k].min(a[k]); hi[k] = hi[k].max(z[k]); } }
        (lo, hi)
    }).collect();
    let mut out = vec![];
    // The ground: line parts below ground level plus the clearance.
    let mut seen_ground = HashSet::new();
    for (i, q) in b.parts.iter().enumerate() {
        if q.line == 0 || q.shapes.is_empty() { continue; }
        if boxes[i].0[2] < ground + c - 1e-9 && seen_ground.insert((q.line, q.item, q.seg)) {
            let mut pt = [(boxes[i].0[0] + boxes[i].1[0]) / 2.0, (boxes[i].0[1] + boxes[i].1[1]) / 2.0, ground];
            pt[2] = ground;
            out.push(Issue { kind: "clash", text: format!("Pipe–ground: {} is {} from the ground (clearance {}).", label(p, q), if boxes[i].0[2] < ground { format!("{} below", mm(ground - boxes[i].0[2])) } else { mm(boxes[i].0[2] - ground) }, mm(c)), at: pt, line: q.line, item: q.item, equip: 0, ..Default::default() });
        }
    }
    // Pairs whose boxes come within the clearance: sweep along east.
    // Steel and access structures take part (0.3.9): against pipes and equipment, not each other.
    let structure = |q: &Part| matches!(q.kind, "steel" | "rack" | "platform" | "deck" | "stair");
    let mut order: Vec<usize> = (0..b.parts.len()).filter(|&i| !b.parts[i].shapes.is_empty() && b.parts[i].kind != "bolts").collect();
    order.sort_by(|&x, &y| boxes[x].0[0].total_cmp(&boxes[y].0[0]));
    let mut solid_cache: HashMap<usize, Vec<(P3, P3, Solid)>> = HashMap::new();
    let mut best: HashMap<(u32, u32, i64, u32, u32, i64), (f64, usize, usize)> = HashMap::new();
    for (oi, &i) in order.iter().enumerate() {
        for &j in &order[oi + 1..] {
            if boxes[j].0[0] > boxes[i].1[0] + c { break; }
            let (qi, qj) = (&b.parts[i], &b.parts[j]);
            let (si, sj) = (structure(qi), structure(qj));
            if si && sj { continue; }
            // (0.4.12) Equipment against other equipment too; never an item against its own parts.
            if qi.line == 0 && qj.line == 0 && !(si || sj) && (qi.equip == 0 || qi.equip == qj.equip) { continue; }
            // An item's own platform against the item and its nozzles.
            if (si || sj) && qi.line == 0 && qj.line == 0 && qi.equip != 0 && qi.equip == qj.equip { continue; }
            // A support bears on the steel under it.
            if (si && qj.kind == "support") || (sj && qi.kind == "support") { continue; }
            if near[i].contains(&j) { continue; }
            // A support sits on its own line's pipe.
            if (matches!(qi.kind, "support" | "weldolet" | "sockolet") || matches!(qj.kind, "support" | "weldolet" | "sockolet")) && qi.line == qj.line { continue; }
            if (0..3).any(|k| boxes[j].0[k] > boxes[i].1[k] + c || boxes[i].0[k] > boxes[j].1[k] + c) { continue; }
            for k in [i, j] {
                solid_cache.entry(k).or_insert_with(|| b.parts[k].shapes.iter().flat_map(|s| { let (lo, hi) = s.aabb(); solids(s).into_iter().map(move |x| (lo, hi, x)) }).collect());
            }
            let mut d = f64::INFINITY;
            for (alo, ahi, a) in &solid_cache[&i] {
                for (blo, bhi, s) in &solid_cache[&j] {
                    if (0..3).any(|k| blo[k] > ahi[k] + c || alo[k] > bhi[k] + c) { continue; }
                    // (0.4.12) Where the exact query fails, the shapes' boxes stand in: a check
                    // that cannot be made never passes silently.
                    d = d.min(gap(a, s).unwrap_or_else(|| box_gap((*alo, *ahi), (*blo, *bhi))));
                }
            }
            // (0.4.12) Touching or overlapping is a hard clash whatever the clearance.
            if d < c - 1e-9 || d <= 1e-6 {
                // One finding per pair of runs or components.
                let key = |q: &Part| (q.line, q.equip, if q.item != 0 { -(q.item as i64) } else { q.seg as i64 });
                let (ka, kb) = (key(qi), key(qj));
                let k = if ka <= kb { (ka.0, ka.1, ka.2, kb.0, kb.1, kb.2) } else { (kb.0, kb.1, kb.2, ka.0, ka.1, ka.2) };
                let e = best.entry(k).or_insert((d, i, j));
                if d < e.0 { *e = (d, i, j); }
            }
        }
    }
    let mut found: Vec<_> = best.into_values().collect();
    found.sort_by_key(|a| (a.1, a.2));
    for (d, i, j) in found {
        let (qi, qj) = (&b.parts[i], &b.parts[j]);
        // The pipe (or the equipment) first, the structure second.
        let (qi, qj) = if qi.line == 0 && (qj.line != 0 || structure(qi)) { (qj, qi) } else { (qi, qj) };
        let kind = match (qi.line != 0, structure(qj), qj.line != 0) { (true, true, _) => "Pipe–steel", (false, true, _) => "Equipment–steel", (true, false, false) => "Pipe–equipment", (false, false, false) => "Equipment–equipment", _ => "Pipe–pipe" };
        let (bi, bj) = (boxes[i], boxes[j]);
        let mid = |k: usize| (bi.0[k].max(bj.0[k]) + bi.1[k].min(bj.1[k])) / 2.0;
        let pt = [mid(0), mid(1), mid(2)];
        // A hard clash (they touch or overlap) is told apart from a clearance one.
        let text = if d <= 1e-6 { format!("{kind}: {} and {} overlap (a hard clash).", label(p, qi), label(p, qj)) } else { format!("{kind}: {} and {} are {} apart (clearance {}).", label(p, qi), label(p, qj), mm(d), mm(c)) };
        out.push(Issue { kind: "clash", text, at: pt, line: qi.line, item: qi.item, equip: qj.equip, line2: qj.line, item2: qj.item });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn convex_distance_is_exact_for_two_tubes() {
        let a = solids(&Shape::tube([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], 0.1));
        let b = solids(&Shape::tube([1.0, -1.0, 0.35], [1.0, 1.0, 0.35], 0.1));
        // Centre lines 0.35 apart, radii 0.1: gap 0.15 (polygonal hulls are a little inside).
        let d = gap(&a[0], &b[0]).unwrap();
        assert!((d - 0.15).abs() < 0.002, "{d}");
        let c = solids(&Shape::Cuboid { centre: [1.0, 0.0, 1.0], axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], half: [0.5, 0.5, 0.5] });
        assert!((gap(&a[0], &c[0]).unwrap() - 0.4).abs() < 0.002);
    }
}
