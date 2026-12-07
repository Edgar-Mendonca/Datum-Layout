//! Lists: the line list, the equipment list with nozzles, and the material take-off per line,
//! all from the generated parts; each exports to CSV.

use crate::catalogue::Catalogue;
use crate::model::{End, Project, Term, P3};
use crate::route::{build, Part};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Clone, Debug)]
pub struct LineRow { pub id: u32, pub number: String, pub from: String, pub to: String, pub nps: String, pub class: String, pub rating: u32, pub fluid: String, pub insulation: f64, pub length: f64, pub components: usize,
    /// The fall (0.4.0): m per m, positive towards the line's end.
    pub fall: f64,
    /// Empty (dry) weight of the parts that have one (kg), and how many parts have none.
    pub weight: f64, pub unweighed: usize }
#[derive(Serialize, Clone, Debug)]
pub struct NozzleRow { pub tag: String, pub nps: String, pub rating: u32, pub facing: String, pub service: String, pub at: P3, pub dir: P3, pub line: String }
#[derive(Serialize, Clone, Debug)]
pub struct EquipRow { pub id: u32, pub tag: String, pub kind: String, pub at: P3, pub rot: f64, pub sizes: Vec<(String, f64)>, pub data: Vec<(String, String)>, pub nozzles: Vec<NozzleRow> }
#[derive(Serialize, Clone, Debug)]
pub struct MtoRow { pub line: String, pub group: &'static str, pub what: String, pub nps: String, pub qty: f64, pub unit: &'static str,
    /// Weight per unit (kg each, or kg/m for pipe) and in all (kg); `est`: scaled from another wall.
    pub unit_kg: Option<f64>, pub kg: Option<f64>, pub est: bool }
#[derive(Serialize, Clone, Debug)]
pub struct ValveRow { pub line_id: u32, pub item: u32, pub tag: String, pub kind: String, pub nps: String, pub rating: u32, pub line: String, pub at: P3, pub stem: String,
    /// What works it (0.4.11): empty by hand, else the actuator in words.
    pub actuator: String }
#[derive(Serialize, Clone, Debug, Default)]
pub struct Lists { pub lines: Vec<LineRow>, pub equipment: Vec<EquipRow>, pub mto: Vec<MtoRow>, pub valves: Vec<ValveRow>, pub steel: Vec<SteelRow> }

/// The steel take-off (0.3.9): rolled sections by section, from single members, racks and
/// platforms; their number, total length, mass per metre and weight. Grating, plates, stairs,
/// ladders and handrails are not weighed.
#[derive(Serialize, Clone, Debug)]
pub struct SteelRow { pub section: String, pub family: String, pub count: usize, pub length: f64, pub kg_m: Option<f64>, pub kg: Option<f64>, pub from: String }

/// Every rolled member in the plant, with what it belongs to (a tag).
pub fn members(p: &Project, cat: &Catalogue) -> Vec<(crate::model::Member, String)> {
    let mut v: Vec<(crate::model::Member, String)> = p.steel.iter().map(|m| (m.clone(), m.tag.clone())).collect();
    for r in &p.racks { v.extend(crate::rack::members(r, cat).into_iter().map(|m| (m, r.tag.clone()))); }
    for d in &p.decks { v.extend(crate::structure::deck_members(d, cat).into_iter().map(|m| (m, d.tag.clone()))); }
    v
}

/// The steel take-off, one row per section (by family and size).
pub fn steel(p: &Project, cat: &Catalogue) -> Vec<SteelRow> {
    // (Grating, plates, stairs, ladders and handrails are not weighed.)
    let mut rows: BTreeMap<String, SteelRow> = BTreeMap::new();
    for (m, from) in members(p, cat) {
        let s = cat.steel_section(&m.section);
        let len = crate::steel::length(&m);
        let r = rows.entry(m.section.clone()).or_insert_with(|| SteelRow { section: m.section.clone(), family: s.map(|x| x.family.clone()).unwrap_or_default(), count: 0, length: 0.0, kg_m: s.map(|x| x.area * crate::steel::DENSITY), kg: s.map(|_| 0.0), from: String::new() });
        r.count += 1;
        r.length += len;
        if let (Some(k), Some(kg)) = (r.kg_m, r.kg.as_mut()) { *kg += k * len; }
        if !r.from.split(", ").any(|x| x == from) { if !r.from.is_empty() { r.from.push_str(", "); } r.from.push_str(&from); }
    }
    let mut v: Vec<SteelRow> = rows.into_values().collect();
    let fam = |f: &str| ["IPE", "HEA", "HEB"].iter().position(|x| *x == f).unwrap_or(9);
    v.sort_by(|a, b| (fam(&a.family), cat.steel_section(&a.section).map(|s| s.h).unwrap_or(0.0)).partial_cmp(&(fam(&b.family), cat.steel_section(&b.section).map(|s| s.h).unwrap_or(0.0))).unwrap_or(std::cmp::Ordering::Equal));
    v
}


/// Where a valve's stem points, in words.
fn stem_words(d: P3) -> String {
    let (x, y, z) = (d[0], d[1], d[2]);
    if z > 0.7 { "up".into() } else if z < -0.7 { "down".into() } else if x.abs() >= y.abs() { if x > 0.0 { "east".into() } else { "west".into() } } else if y > 0.0 { "north".into() } else { "south".into() }
}

fn end_text(p: &Project, e: &End) -> String {
    match e {
        End::Point { term: Term::Open } => "Open end".into(),
        End::Point { term: Term::Cap } => "Cap".into(),
        End::Point { term: Term::Blind } => "Blind flange".into(),
        End::Nozzle { equip, nozzle } => format!("{} / {nozzle}", p.equip(*equip).map(|e| e.tag.clone()).unwrap_or_default()),
        End::Branch { line, .. } => format!("Branch of {}", p.line(*line).map(|l| l.number.clone()).unwrap_or_default()),
    }
}

/// Steel density (kg/m³) for a class's material.
pub fn density(material: &str) -> f64 {
    if material.to_lowercase().contains("stainless") { 8000.0 } else { 7850.0 }
}

/// A part's empty weight (kg) and whether it is estimated, from the weight tables: pipe from its
/// diameter and wall, fittings by the class's schedule, flanges and valves by rating, outlets from
/// their table. None where no table gives one (gaskets, bolts, caps, crosses, supports).
pub fn part_kg(cat: &Catalogue, q: &Part, sched: &str, material: &str) -> Option<(f64, bool)> {
    let r = q.rating;
    match q.kind {
        "pipe" => Some((cat.pipe_kg_m(&q.nps, sched, density(material))? * q.length, false)),
        "elbow90" => cat.fitting_kg(if q.note == "SR" { "elbow90_sr" } else { "elbow90_lr" }, &q.nps, "", sched),
        "elbow45" => cat.fitting_kg("elbow45_lr", &q.nps, "", sched),
        "tee" if q.nps2 == q.nps || q.nps2.is_empty() => cat.fitting_kg("tee", &q.nps, "", sched),
        "tee" => cat.fitting_kg("reducing_tee", &q.nps, &q.nps2, sched),
        "reducer" => cat.fitting_kg("reducer", &q.nps, &q.nps2, sched),
        "weldolet" | "sockolet" => cat.olet(q.kind, &q.nps2, q.nps2 == q.nps)?.weight_lb.map(|lb| (lb * crate::catalogue::LB, false)),
        "flange" => cat.rated_kg("flange_wn", &q.nps, r).map(|k| (k, false)),
        "blind" => cat.rated_kg("flange_blind", &q.nps, r).map(|k| (k, false)),
        "gate" | "globe" | "check" | "ball" | "butterfly" => cat.rated_kg(q.kind, &q.nps, r).map(|k| (k, false)),
        // (0.4.11) Estimated: about two ball valves.
        "dbb" => cat.rated_kg("ball", &q.nps, r).map(|k| (k * 1.8, true)),
        _ => None,
    }
}

/// A valve's actuator in words, from the code on its part (0.4.11).
fn actuated(code: &str) -> &'static str {
    match code { "SR" => ", with pneumatic spring-return actuator", "DA" => ", with pneumatic double-acting actuator", "EL" => ", with electric motor operator", _ => "" }
}

/// Plain words for a part in the take-off: (group, description).
fn describe(q: &Part, class: &str, sched: &str, material: &str) -> Option<(&'static str, String)> {
    let r = q.rating;
    Some(match q.kind {
        "pipe" => ("Pipe", format!("Pipe, {material}, sch {sched}, bevelled ends")),
        "elbow90" => ("Fittings", format!("Elbow 90° {}, butt weld, sch {sched}", q.note)),
        "elbow45" => ("Fittings", format!("Elbow 45° {}, butt weld, sch {sched}", q.note)),
        "tee" if q.nps2 != q.nps => ("Fittings", format!("Tee, reducing {}\" × {}\", butt weld", q.nps, q.nps2)),
        "tee" => ("Fittings", "Tee, equal, butt weld".to_string()),
        "weldolet" => ("Fittings", format!("Weldolet {}\" on {}\" header, standard weight, butt weld", q.nps2, q.nps)),
        "sockolet" => ("Fittings", format!("Sockolet {}\" on {}\" header, class 3000, socket weld", q.nps2, q.nps)),
        "cross" if q.nps2 != q.nps => ("Fittings", format!("Cross, reducing {}\" × {}\", butt weld", q.nps, q.nps2)),
        "cross" => ("Fittings", "Cross, equal, butt weld".to_string()),
        "reducer" if q.note.starts_with("FLAT") => ("Fittings", format!("Reducer, eccentric {}\" × {}\" (flat {}), butt weld", q.nps, q.nps2, if q.note == "FLAT-TOP" { "on top" } else { "at the bottom" })),
        "reducer" => ("Fittings", format!("Reducer, concentric {}\" × {}\", butt weld", q.nps, q.nps2)),
        "cap" => ("Fittings", "Cap, butt weld".into()),
        "flange" => ("Flanges", format!("Flange, weld neck, class {r}, raised face")),
        "blind" => ("Flanges", format!("Flange, blind, class {r}, raised face")),
        "gasket" => ("Gaskets", format!("Gasket, spiral wound, class {r}")),
        "bolts" => { let (n, d, l) = q.bolts?; ("Bolts", format!("Stud bolt set: {n} × {:.0} mm dia × {:.0} mm with nuts", d * 1000.0, l * 1000.0)) }
        "gate" => ("Valves", format!("Gate valve, class {r}, flanged RF{}", actuated(&q.note))),
        "globe" => ("Valves", format!("Globe valve, class {r}, flanged RF{}", actuated(&q.note))),
        "check" => ("Valves", format!("Check valve, swing, class {r}, flanged RF")),
        "ball" => ("Valves", format!("Ball valve, class {r}, flanged RF{}", actuated(&q.note))),
        "butterfly" => ("Valves", format!("Butterfly valve, triple offset, class {r}, double flanged RF, short pattern{}", actuated(&q.note))),
        "dbb" => ("Valves", format!("Double block-and-bleed valve, two balls and a bleed, class {r}, flanged RF")),
        "strainer" => ("Valves", format!("Strainer, Y-type, class {r}, flanged RF")),
        "support" => ("Supports", match q.note.as_str() { "ANC" => "Pipe support: anchor", "GUI" => "Pipe support: guide", "LST" => "Pipe support: line stop", _ => "Pipe support: rest (shoe)" }.to_string()),
        _ => { let _ = class; return None }
    })
}

pub fn lists(p: &Project, cat: &Catalogue) -> Lists {
    let b = build(p, cat);
    let mut out = Lists { steel: steel(p, cat), ..Default::default() };
    // Butt welds: joints where both parts end in a bevel (pipe, fittings, a weld-neck's neck).
    let mut welds: BTreeMap<(u32, String), f64> = BTreeMap::new();
    for (&(i, j), &(a, c)) in &crate::checks::connections(&b) {
        if (i, j) > (a, c) { continue; }
        let (x, y) = (&b.parts[i], &b.parts[a]);
        // Pipe meets pipe only where a support splits it: no weld there.
        if x.ports[j].end == "BW" && y.ports[c].end == "BW" && !(x.kind == "pipe" && y.kind == "pipe") {
            let line = if x.line != 0 { x.line } else { y.line };
            *welds.entry((line, x.ports[j].nps.clone())).or_default() += 1.0;
        }
    }
    for q in b.parts.iter().filter(|q| matches!(q.kind, "gate" | "globe" | "check" | "ball" | "butterfly" | "strainer" | "dbb") && q.item != 0) {
        let Some(l) = p.line(q.line) else { continue };
        let it = l.items.iter().find(|i| i.id == q.item);
        let at = if q.ports.len() >= 2 { crate::parts::mul(crate::parts::add(q.ports[0].p, q.ports[1].p), 0.5) } else { q.ports.first().map(|x| x.p).unwrap_or_default() };
        out.valves.push(ValveRow { line_id: l.id, item: q.item, tag: it.map(|i| i.tag.clone()).unwrap_or_default(), kind: q.kind.into(), nps: q.nps.clone(), rating: q.rating, line: l.number.clone(), at, stem: if q.kind == "check" || q.kind == "strainer" { String::new() } else { it.map(|i| stem_words(i.dir)).unwrap_or_default() }, actuator: it.filter(|i| i.kind.actuated() && i.actuator != crate::model::Actuator::None).map(|i| i.actuator.name().to_string()).unwrap_or_default() });
    }
    let mut by_line: BTreeMap<u32, Vec<&Part>> = BTreeMap::new();
    for q in b.parts.iter().filter(|q| q.line != 0) { by_line.entry(q.line).or_default().push(q); }
    for l in &p.lines {
        let parts = by_line.get(&l.id).cloned().unwrap_or_default();
        let class = cat.class(&l.class);
        let material = class.map(|c| c.material.to_lowercase()).unwrap_or_else(|| "carbon steel".into());
        let sched_of = |nps: &str| class.map(|c| c.schedule(nps)).unwrap_or_else(|| "STD".into());
        let weighed: Vec<Option<(f64, bool)>> = parts.iter().map(|q| part_kg(cat, q, &sched_of(&q.nps), &material)).collect();
        out.lines.push(LineRow {
            id: l.id, number: l.number.clone(), from: end_text(p, &l.from), to: end_text(p, &l.to), nps: l.nps.clone(), class: l.class.clone(), rating: l.rating, fluid: l.fluid.clone(), insulation: l.insulation,
            length: parts.iter().map(|q| q.length).sum(),
            fall: l.fall,
            components: parts.iter().filter(|q| !matches!(q.kind, "pipe" | "bolts")).count(),
            weight: weighed.iter().flatten().map(|w| w.0).sum::<f64>(),
            unweighed: parts.iter().zip(&weighed).filter(|(q, w)| w.is_none() && !matches!(q.kind, "support")).count(),
        });
        // Take-off: pipe by length per size, everything else counted by description and size.
        let mut rows: BTreeMap<(usize, &'static str, String, usize), (f64, &'static str, Option<f64>, bool)> = BTreeMap::new();
        let group_order = |g: &str| ["Pipe", "Fittings", "Flanges", "Valves", "Gaskets", "Bolts", "Supports", "Welds"].iter().position(|x| *x == g).unwrap_or(9);
        for (q, w) in parts.iter().zip(&weighed) {
            let sched = sched_of(&q.nps);
            let Some((g, what)) = describe(q, &l.class, &sched, &material) else { continue };
            let e = rows.entry((group_order(g), g, what, crate::catalogue::nps_index(&q.nps))).or_insert((0.0, if g == "Pipe" { "m" } else if g == "Bolts" { "set" } else { "ea" }, Some(0.0), false));
            e.0 += if g == "Pipe" { q.length } else { 1.0 };
            e.2 = match (e.2, w) { (Some(a), Some((b, _))) => Some(a + b), _ => None };
            e.3 |= w.is_some_and(|w| w.1);
        }
        for ((line, nps), n) in welds.iter().filter(|((line, _), _)| *line == l.id) {
            let _ = line;
            rows.insert((group_order("Welds"), "Welds", "Butt weld (shop or field)".into(), crate::catalogue::nps_index(nps)), (*n, "ea", None, false));
        }
        for ((_, g, what, k), (qty, unit, kg, est)) in rows {
            let kg = kg.filter(|_| g != "Welds").map(|k| (k * 1000.0).round() / 1000.0);
            out.mto.push(MtoRow { line: l.number.clone(), group: g, what, nps: crate::catalogue::NPS.get(k).map(|s| s.to_string()).unwrap_or_default(), qty: if unit == "m" { (qty * 1000.0).round() / 1000.0 } else { qty }, unit, unit_kg: kg.filter(|_| qty > 0.0).map(|k| (k / qty * 1000.0).round() / 1000.0), kg, est });
        }
    }
    for e in &p.equipment {
        let fields = crate::equipment::fields(e.kind);
        let get = |k: &str| match k { "d" => e.dims.d, "l" => e.dims.l, "h" => e.dims.h, "elev" => e.dims.elev, "d2" => e.dims.d2, "l2" => e.dims.l2, _ => e.dims.w };
        out.equipment.push(EquipRow {
            id: e.id, tag: e.tag.clone(), kind: e.kind.name().into(), at: e.pos, rot: e.rot,
            sizes: fields.iter().map(|(k, label)| (label.to_string(), get(k))).collect(),
            data: e.data.clone(),
            nozzles: e.nozzles.iter().map(|n| {
                let placed = crate::equipment::nozzle(e, n, cat);
                let me = End::Nozzle { equip: e.id, nozzle: n.tag.clone() };
                let line = p.lines.iter().find(|l| l.from == me || l.to == me).map(|l| l.number.clone()).unwrap_or_default();
                NozzleRow { tag: n.tag.clone(), nps: n.nps.clone(), rating: n.rating, facing: n.facing.clone(), service: n.service.clone(), at: placed.port.p, dir: placed.port.d, line }
            }).collect(),
        });
    }
    out
}

/// One CSV cell: quoted when needed, and text that a spreadsheet would run as a formula is
/// prefixed with ' (FAMILY §11).
pub fn cell(s: &str) -> String {
    let plain_number = s.parse::<f64>().is_ok();
    let s = if !plain_number && s.starts_with(['=', '+', '-', '@']) { format!("'{s}") } else { s.to_string() };
    if s.contains([',', '"', '\n', '\r']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
}

fn row(v: &[String]) -> String { v.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",") + "\r\n" }
fn f(v: f64, dp: usize) -> String { format!("{v:.dp$}") }

/// A list as CSV text: "lines", "equipment" or "mto". Lengths in metres, positions in metres.
/// A fall in words: "Level", or "1:200 to end" / "1:200 to start".
pub fn fall_text(f: f64) -> String {
    if f.abs() < 1e-9 { "Level".into() } else { format!("1:{:.0} to {}", 1.0 / f.abs(), if f > 0.0 { "end" } else { "start" }) }
}

pub fn csv(l: &Lists, kind: &str) -> Result<String, String> {
    let mut s = String::new();
    match kind {
        "lines" => {
            s += &row(&["Line number", "From", "To", "Size (in)", "Class", "Rating", "Fluid", "Insulation (mm)", "Length (m)", "Fall", "Components", "Empty weight (kg)", "Parts without a weight"].map(String::from));
            for r in &l.lines { s += &row(&[r.number.clone(), r.from.clone(), r.to.clone(), r.nps.clone(), r.class.clone(), r.rating.to_string(), r.fluid.clone(), f(r.insulation * 1000.0, 0), f(r.length, 3), fall_text(r.fall), r.components.to_string(), f(r.weight, 1), r.unweighed.to_string()]); }
        }
        "steel" => {
            s += &row(&["Section", "Family", "Members", "Length (m)", "kg/m", "Weight (kg)", "In"].map(String::from));
            for r in &l.steel { s += &row(&[r.section.clone(), r.family.clone(), r.count.to_string(), f(r.length, 3), r.kg_m.map(|k| f(k, 1)).unwrap_or_default(), r.kg.map(|k| f(k, 0)).unwrap_or_default(), r.from.clone()]); }
            s += &row(&["Total".to_string(), String::new(), l.steel.iter().map(|r| r.count).sum::<usize>().to_string(), f(l.steel.iter().map(|r| r.length).sum(), 3), String::new(), f(l.steel.iter().filter_map(|r| r.kg).sum(), 0), String::new()]);
        }
        "equipment" => {
            s += &row(&["Tag", "Type", "E (m)", "N (m)", "EL (m)", "Nozzle", "Size (in)", "Rating", "Facing", "Service", "Nozzle E (m)", "Nozzle N (m)", "Nozzle EL (m)", "Line"].map(String::from));
            for e in &l.equipment {
                if e.nozzles.is_empty() { s += &row(&[e.tag.clone(), e.kind.clone(), f(e.at[0], 3), f(e.at[1], 3), f(e.at[2], 3)]); }
                for n in &e.nozzles {
                    s += &row(&[e.tag.clone(), e.kind.clone(), f(e.at[0], 3), f(e.at[1], 3), f(e.at[2], 3), n.tag.clone(), n.nps.clone(), n.rating.to_string(), n.facing.clone(), n.service.clone(), f(n.at[0], 3), f(n.at[1], 3), f(n.at[2], 3), n.line.clone()]);
                }
            }
        }
        "mto" => {
            s += &row(&["Line", "Group", "Description", "Size (in)", "Quantity", "Unit", "Unit weight (kg)", "Weight (kg)", "Weight estimated"].map(String::from));
            for r in &l.mto {
                let kg = |v: Option<f64>| v.map(|v| f(v, 2)).unwrap_or_default();
                s += &row(&[r.line.clone(), r.group.into(), r.what.clone(), r.nps.clone(), if r.unit == "m" { f(r.qty, 3) } else { f(r.qty, 0) }, r.unit.into(), kg(r.unit_kg), kg(r.kg), if r.est { "yes".into() } else { String::new() }]);
            }
        }
        "valves" => {
            s += &row(&["Tag", "Type", "Size (in)", "Rating", "Line", "E (m)", "N (m)", "EL (m)", "Stem"].map(String::from));
            for v in &l.valves { s += &row(&[v.tag.clone(), v.kind.clone(), v.nps.clone(), v.rating.to_string(), v.line.clone(), f(v.at[0], 3), f(v.at[1], 3), f(v.at[2], 3), v.stem.clone()]); }
        }
        _ => return Err(format!("There is no list called {kind}.")),
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_cells_are_safe() {
        assert_eq!(cell("=HYPERLINK(1)"), "'=HYPERLINK(1)");
        assert_eq!(cell("-12.5"), "-12.5");
        assert_eq!(cell("+P-101"), "'+P-101");
        assert_eq!(cell("6\"-P-1"), "\"6\"\"-P-1\"");
        assert_eq!(cell("a,b"), "\"a,b\"");
    }
}
