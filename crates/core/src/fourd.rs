//! 4D (0.4.15): reads Datum Plan's 4D file (`<plan>.d4d.json`, format 1, see
//! `docs/formats/4d-link.md` in Datum Plan), finds its objects in the open plant, and gives each
//! object's state on a date, planned or now, so the window can colour the model and play the build
//! sequence. Read-only: links are made in Datum Plan.
//!
//! Matching: by uid first, then by type, kind and tag (tag without case). An untagged component is
//! named `"<line number>/<kind><n>"`, n counting that kind on that line in item order from 1, with
//! the `.dlayout` kind names (`flange_pair`, not a display name).
//!
//! Planned percent uses working time: a task's calendar when the file gives one (a later format
//! addition), otherwise Monday to Friday, whole days. "Now" percent rises evenly to the task's `pct`
//! at the end of the status date and from there to 100 at its finish.

use crate::route::Issue;
use crate::model::{Project, P3};
use crate::route::Built;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The newest 4D file format this version reads.
pub const FORMAT: u64 = 1;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ModelRef { pub file: String, pub name: String, pub hash: String, pub objects: usize, pub linked: usize }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Task {
    pub uid: u64,
    pub id: String,
    pub name: String,
    pub planned_start: String,
    pub planned_finish: String,
    pub start: String,
    pub finish: String,
    pub pct: f64,
    pub critical: bool,
    pub started: bool,
    pub done: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Link { pub task: u64, pub role: String }

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Object {
    pub uid: String,
    pub tag: String,
    #[serde(rename = "type")]
    pub typ: String,
    pub kind: String,
    pub area: String,
    pub line: String,
    pub links: Vec<Link>,
    pub how: String,
}

/// A 4D file as read.
#[derive(Clone, Debug, Default, Serialize)]
pub struct File {
    pub app: String,
    pub version: String,
    pub plan: String,
    pub status_date: String,
    pub calendar_day_minutes: f64,
    pub model: ModelRef,
    pub tasks: Vec<Task>,
    pub objects: Vec<Object>,
}

/// Reads a 4D file, item by item: a newer format is refused (nothing read); a damaged task or
/// object is left out and listed. Gives the file and what was left out.
pub fn read(text: &str) -> Result<(File, Vec<String>), String> {
    let v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("This is not a 4D file that can be read ({e})."))?;
    let o = v.as_object().ok_or("This is not a 4D file: it holds no plan.")?;
    if !o.contains_key("tasks") && !o.contains_key("objects") { return Err("This is not a 4D file: it has no tasks or objects.".into()); }
    let format = o.get("format").and_then(|f| f.as_u64()).unwrap_or(1);
    if format > FORMAT {
        return Err(format!("This 4D file is newer (format {format}; this version reads up to {FORMAT}). Update Datum Layout to open it; nothing was changed."));
    }
    let s = |k: &str| o.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let mut w = vec![];
    let mut f = File {
        app: s("app"), version: s("version"), plan: s("plan"), status_date: s("status_date"),
        calendar_day_minutes: o.get("calendar_day_minutes").and_then(|x| x.as_f64()).unwrap_or(480.0),
        model: o.get("model").and_then(|m| serde_json::from_value(m.clone()).ok()).unwrap_or_default(),
        ..Default::default()
    };
    for (i, t) in o.get("tasks").and_then(|x| x.as_array()).into_iter().flatten().enumerate() {
        match serde_json::from_value::<Task>(t.clone()) {
            Ok(t) if minute(&t.start).is_some() && minute(&t.finish).is_some() => f.tasks.push(t),
            Ok(t) => w.push(format!("Task {} ({}) has no start or finish it can read; it was left out.", i + 1, t.id)),
            Err(e) => w.push(format!("Task {} could not be read and was left out ({e}).", i + 1)),
        }
    }
    for (i, x) in o.get("objects").and_then(|x| x.as_array()).into_iter().flatten().enumerate() {
        match serde_json::from_value::<Object>(x.clone()) {
            Ok(x) => f.objects.push(x),
            Err(e) => w.push(format!("Object {} could not be read and was left out ({e}).", i + 1)),
        }
    }
    Ok((f, w))
}

/// FNV-1a 64 of a file's bytes with each CR LF read as LF: `"fnv1a64:<16 hex>"`, as Datum Plan
/// writes `model.hash`.
pub fn checksum(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') { i += 1; continue; }
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        i += 1;
    }
    format!("fnv1a64:{h:016x}")
}

// ---------------------------------------------------------------- dates

/// Days from 1970-01-01 to a civil date.
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// A date `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM` as minutes from 1970-01-01 00:00.
pub fn minute(s: &str) -> Option<i64> {
    let s = s.trim();
    let (d, t) = s.split_once('T').unwrap_or((s, "00:00"));
    let p: Vec<i64> = d.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if p.len() != 3 || !(1..=12).contains(&p[1]) || !(1..=31).contains(&p[2]) { return None; }
    let (hh, mm) = t.split_once(':')?;
    let (hh, mm): (i64, i64) = (hh.parse().ok()?, mm.get(..2).unwrap_or(mm).parse().ok()?);
    Some(days(p[0], p[1], p[2]) * 1440 + hh * 60 + mm)
}

/// The end of a day (`YYYY-MM-DD`): the next midnight.
pub fn end_of(date: &str) -> Option<i64> { minute(date.get(..10)?).map(|m| m + 1440) }

/// A day number as `YYYY-MM-DD`.
pub fn date_of(day: i64) -> String {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

/// A working calendar: working minutes for each weekday (Monday first). Datum Plan will add
/// calendars to the file; until then every task uses Monday to Friday.
#[derive(Clone, Debug)]
pub struct Calendar { pub week: [f64; 7] }
impl Default for Calendar {
    fn default() -> Self { Calendar { week: [480.0, 480.0, 480.0, 480.0, 480.0, 0.0, 0.0] } }
}
impl Calendar {
    fn day(&self, day: i64) -> f64 { self.week[(day + 3).rem_euclid(7) as usize] }
    /// Working time between two instants, counted in whole working days: a day counts once the
    /// instant passes its start (a task starting that morning has that day; the end of a day has
    /// all of it).
    fn work(&self, a: i64, b: i64) -> f64 {
        if b <= a { return 0.0; }
        let (d0, d1) = (a.div_euclid(1440), (b - 1).div_euclid(1440));
        (d0..=d1).map(|d| self.day(d)).sum()
    }
}

// ---------------------------------------------------------------- the model's objects

/// What an object of the plant is, in the 4D file's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case", tag = "type", content = "id")]
pub enum Key { Equipment(u32), Line(u32), Component(u32), Member(u32), Rack(u32), Deck(u32), Stair(u32) }

#[derive(Clone, Debug, Serialize)]
pub struct ModelObject { pub key: Key, pub typ: &'static str, pub kind: String, pub tag: String, pub uid: String, pub line: u32 }

fn snake<T: Serialize>(v: &T) -> String { serde_json::to_value(v).ok().and_then(|x| x.as_str().map(String::from)).unwrap_or_default() }

/// Every object of the plant a 4D file may name, in the model's order, each with the tag the 4D
/// file uses (an untagged component's `"<line>/<kind><n>"`).
pub fn objects(p: &Project) -> Vec<ModelObject> {
    let mut v = vec![];
    for e in &p.equipment { v.push(ModelObject { key: Key::Equipment(e.id), typ: "equipment", kind: snake(&e.kind), tag: e.tag.clone(), uid: e.uid.clone(), line: 0 }); }
    for l in &p.lines {
        v.push(ModelObject { key: Key::Line(l.id), typ: "line", kind: "line".into(), tag: l.number.clone(), uid: l.uid.clone(), line: 0 });
        let mut n: HashMap<String, usize> = HashMap::new();
        for it in &l.items {
            let kind = snake(&it.kind);
            let c = n.entry(kind.clone()).or_default();
            *c += 1;
            let tag = if it.tag.trim().is_empty() { format!("{}/{}{}", l.number, kind, c) } else { it.tag.clone() };
            v.push(ModelObject { key: Key::Component(it.id), typ: "component", kind, tag, uid: it.uid.clone(), line: l.id });
        }
    }
    for m in &p.steel { v.push(ModelObject { key: Key::Member(m.id), typ: "member", kind: snake(&m.role), tag: m.tag.clone(), uid: m.uid.clone(), line: 0 }); }
    for r in &p.racks { v.push(ModelObject { key: Key::Rack(r.id), typ: "rack", kind: "rack".into(), tag: r.tag.clone(), uid: r.uid.clone(), line: 0 }); }
    for d in &p.decks { v.push(ModelObject { key: Key::Deck(d.id), typ: "deck", kind: "deck".into(), tag: d.tag.clone(), uid: d.uid.clone(), line: 0 }); }
    for s in &p.stairs { v.push(ModelObject { key: Key::Stair(s.id), typ: "stair", kind: "stair".into(), tag: s.tag.clone(), uid: s.uid.clone(), line: 0 }); }
    v
}

/// How the file's objects meet the plant's.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Matched {
    /// For each object of the file (same order): the plant's object, and "uid" or "tag".
    pub found: Vec<Option<(Key, &'static str)>>,
    /// Objects of the plant in no task.
    pub unlinked: Vec<Key>,
}

/// Finds the file's objects in the plant: by uid first, then by type, kind and tag.
pub fn find(p: &Project, f: &File) -> Matched {
    let model = objects(p);
    let by_uid: HashMap<&str, usize> = model.iter().enumerate().filter(|(_, o)| !o.uid.is_empty()).map(|(i, o)| (o.uid.as_str(), i)).collect();
    let mut by_tag: HashMap<(&str, &str, String), usize> = HashMap::new();
    for (i, o) in model.iter().enumerate() { by_tag.entry((o.typ, o.kind.as_str(), o.tag.to_lowercase())).or_insert(i); }
    let mut taken = vec![false; model.len()];
    let mut found = vec![];
    for x in &f.objects {
        let hit = by_uid.get(x.uid.as_str()).copied().filter(|&i| model[i].typ == x.typ).map(|i| (i, "uid"))
            .or_else(|| by_tag.get(&(x.typ.as_str(), x.kind.as_str(), x.tag.to_lowercase())).map(|&i| (i, "tag")));
        match hit {
            Some((i, how)) if !taken[i] => { taken[i] = true; found.push(Some((model[i].key, how))); }
            _ => found.push(None),
        }
    }
    let unlinked = model.iter().enumerate().filter(|(i, _)| !taken[*i]).map(|(_, o)| o.key).collect();
    Matched { found, unlinked }
}

// ---------------------------------------------------------------- states

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", tag = "state", content = "pct")]
pub enum State { NotStarted, InProgress(f64), Complete, Temporary, Removed }

impl State {
    pub fn word(self) -> &'static str {
        match self { State::NotStarted => "not_started", State::InProgress(_) => "in_progress", State::Complete => "complete", State::Temporary => "temporary", State::Removed => "removed" }
    }
}

/// A task's dates in minutes: (start, finish), planned or now.
fn span(t: &Task, planned: bool) -> Option<(i64, i64)> {
    let (s, f) = if planned && minute(&t.planned_start).is_some() && minute(&t.planned_finish).is_some() { (&t.planned_start, &t.planned_finish) } else { (&t.start, &t.finish) };
    Some((minute(s)?, minute(f)?))
}

/// A task's percent complete at instant `at` (it has started and not finished).
fn pct(f: &File, t: &Task, at: i64, planned: bool) -> f64 {
    let cal = Calendar::default();
    let Some((s, e)) = span(t, planned) else { return 0.0 };
    let share = |a: i64, b: i64, x: i64| { let all = cal.work(a, b); if all <= 0.0 { 1.0 } else { (cal.work(a, x.min(b)) / all).clamp(0.0, 1.0) } };
    if planned { return (100.0 * share(s, e, at)).round(); }
    match end_of(&f.status_date) {
        Some(sd) if at <= sd && sd > s => (t.pct * share(s, sd, at)).round(),
        Some(sd) if at > sd && e > sd => (t.pct + (100.0 - t.pct) * share(sd, e, at)).round(),
        _ => (100.0 * share(s, e, at)).round(),
    }
}

/// One object's state at instant `at` from its links (see the module notes and the format's table).
pub fn state(f: &File, tasks: &HashMap<u64, &Task>, links: &[Link], at: i64, planned: bool) -> Option<State> {
    let first = links.first()?;
    let mut best: Option<(&Link, &Task, i64, i64)> = None;
    for l in links {
        let Some(t) = tasks.get(&l.task) else { continue };
        let Some((s, e)) = span(t, planned) else { continue };
        if s <= at && best.is_none_or(|b| s > b.2) { best = Some((l, t, s, e)); }
    }
    let Some((l, t, _, e)) = best else {
        return Some(if first.role == "remove" { State::Complete } else { State::NotStarted });
    };
    let running = at < e;
    Some(match (l.role.as_str(), running) {
        ("temporary", true) => State::Temporary,
        ("temporary", false) | ("remove", false) => State::Removed,
        (_, true) => State::InProgress(pct(f, t, at, planned)),
        (_, false) => State::Complete,
    })
}

/// A task under way on a date: its uid, id, name, percent, linked objects found, critical.
#[derive(Clone, Debug, Default, Serialize)]
pub struct UnderWay { pub uid: u64, pub id: String, pub name: String, pub pct: f64, pub objects: usize, pub critical: bool, pub keys: Vec<Key> }

/// (0.4.16) A found object on the date: its plant object, state, and its tasks with their roles
/// (for the card of a selected item).
#[derive(Clone, Debug, Serialize)]
pub struct Found { pub key: Key, pub tag: String, pub state: Option<State>, pub links: Vec<(String, String, String)> }

/// The whole picture on a date, for the window.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Picture {
    pub date: String,
    pub planned: bool,
    /// Each part of the built plant (same order as the scene's parts): its object's state, or
    /// None when the object is in no task.
    pub parts: Vec<Option<State>>,
    /// Counts for the legend: not started, in progress, complete, temporary, removed, not in the file.
    pub counts: [usize; 6],
    /// Tasks under way on the date.
    pub under_way: Vec<UnderWay>,
    /// The timeline's steps (every day a linked task starts or finishes, planned or now).
    pub steps: Vec<String>,
    /// Each found object: its state and tasks.
    pub found: Vec<Found>,
}

/// Each object's state on a date (the end of that day), and each built part's.
pub fn picture(b: &Built, f: &File, m: &Matched, date: &str, planned: bool) -> Picture {
    let at = end_of(date).unwrap_or(i64::MAX);
    let tasks: HashMap<u64, &Task> = f.tasks.iter().map(|t| (t.uid, t)).collect();
    let mut of: HashMap<Key, State> = HashMap::new();
    for (x, hit) in f.objects.iter().zip(&m.found) {
        if let (Some((k, _)), Some(s)) = (hit, state(f, &tasks, &x.links, at, planned)) { of.insert(*k, s); }
    }
    let mut counts = [0usize; 6];
    for s in of.values() { counts[match s { State::NotStarted => 0, State::InProgress(_) => 1, State::Complete => 2, State::Temporary => 3, State::Removed => 4 }] += 1; }
    counts[5] = m.unlinked.len();
    // A part takes its component's state, else its line's (a line's pipe, and an unlinked
    // component on a linked line), its equipment's, or its steel's.
    let parts = b.parts.iter().map(|q| {
        let by = |k: Key| of.get(&k).copied();
        match q.kind {
            "steel" => by(Key::Member(q.item)),
            "rack" => by(Key::Rack(q.item)),
            "deck" => by(Key::Deck(q.item)),
            "stair" => by(Key::Stair(q.item)),
            _ if q.line != 0 => (q.item != 0).then(|| by(Key::Component(q.item))).flatten().or_else(|| by(Key::Line(q.line))),
            _ if q.equip != 0 => by(Key::Equipment(q.equip)),
            _ => None,
        }
    }).collect();
    let mut n_obj: HashMap<u64, Vec<Key>> = HashMap::new();
    for (x, hit) in f.objects.iter().zip(&m.found) { if let Some((k, _)) = hit { for l in &x.links { n_obj.entry(l.task).or_default().push(*k); } } }
    let found = f.objects.iter().zip(&m.found).filter_map(|(x, hit)| {
        let (k, _) = (*hit)?;
        let links = x.links.iter().map(|l| { let t = tasks.get(&l.task); (t.map(|t| t.id.clone()).unwrap_or_default(), t.map(|t| t.name.clone()).unwrap_or_default(), l.role.clone()) }).collect();
        Some(Found { key: k, tag: x.tag.clone(), state: of.get(&k).copied(), links })
    }).collect();
    let under_way = f.tasks.iter().filter_map(|t| {
        let (s, e) = span(t, planned)?;
        (s < at && at < e).then(|| UnderWay { uid: t.uid, id: t.id.clone(), name: t.name.clone(), pct: pct(f, t, at, planned), objects: n_obj.get(&t.uid).map_or(0, |v| v.len()), critical: t.critical, keys: n_obj.get(&t.uid).cloned().unwrap_or_default() })
    }).collect();
    Picture { date: date.get(..10).unwrap_or(date).into(), planned, parts, counts, under_way, steps: steps(f), found }
}

/// The timeline's steps: every day on which a linked task starts or finishes, planned or now.
pub fn steps(f: &File) -> Vec<String> {
    let mut d: Vec<i64> = f.tasks.iter().flat_map(|t| [&t.planned_start, &t.planned_finish, &t.start, &t.finish]).filter_map(|s| minute(s)).map(|m| m.div_euclid(1440)).collect();
    d.sort();
    d.dedup();
    d.into_iter().map(date_of).collect()
}

/// What the Checks show for a 4D file against the plant (kind `4d`): objects not found, objects in
/// no task (one line), a model that changed since the plan read it (when `model_bytes` is the
/// plant's saved file), and objects with different roles on tasks that overlap now.
pub fn issues(f: &File, m: &Matched, model_bytes: Option<&[u8]>) -> Vec<Issue> {
    let mut out = vec![];
    let iss = |text: String| Issue { kind: "4d", text, at: P3::default(), ..Default::default() };
    for (x, hit) in f.objects.iter().zip(&m.found) {
        if hit.is_none() { out.push(iss(format!("4D: {} {} ({}) is in the plan but not in this plant.", x.typ, x.tag, x.kind.replace('_', " ")))); }
    }
    if !m.unlinked.is_empty() { out.push(iss(format!("4D: {} object{} of the plant {} in no task of the plan.", m.unlinked.len(), if m.unlinked.len() == 1 { "" } else { "s" }, if m.unlinked.len() == 1 { "is" } else { "are" }))); }
    match model_bytes {
        Some(bytes) if !f.model.hash.is_empty() && checksum(bytes) != f.model.hash => out.push(iss("4D: this 4D file was made for another version of the plant (it has changed since the plan was linked); the links still find their objects by id and tag.".into())),
        None if !f.model.hash.is_empty() => out.push(iss("4D: the plant is not saved, so it cannot be compared with the version the plan was linked to.".into())),
        _ => {}
    }
    let tasks: HashMap<u64, &Task> = f.tasks.iter().map(|t| (t.uid, t)).collect();
    for x in &f.objects {
        let spans: Vec<_> = x.links.iter().filter_map(|l| tasks.get(&l.task).and_then(|t| span(t, false)).map(|s| (l, s))).collect();
        let clash = spans.iter().enumerate().any(|(i, (a, sa))| spans[i + 1..].iter().any(|(b, sb)| a.role != b.role && sa.0 < sb.1 && sb.0 < sa.1));
        if clash { out.push(iss(format!("4D: {} {} has different roles on tasks that overlap.", x.typ, x.tag))); }
    }
    out
}

/// What the window is told when a 4D file is opened.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Opened { pub path: Option<String>, pub plan: String, pub app: String, pub version: String, pub status_date: String, pub tasks: usize, pub objects: usize, pub found: usize, pub warnings: Vec<String>, pub steps: Vec<String> }

pub fn opened(p: &Project, f: &File, warnings: Vec<String>) -> Opened {
    let m = find(p, f);
    Opened { path: None, plan: f.plan.clone(), app: f.app.clone(), version: f.version.clone(), status_date: f.status_date.clone(), tasks: f.tasks.len(), objects: f.objects.len(), found: m.found.iter().filter(|h| h.is_some()).count(), warnings, steps: steps(f) }
}

/// The 4D view on a date (the status date when none is given, else the first step): the picture
/// and the checks. `model_bytes` is the plant's saved file, for the checksum.
#[derive(Clone, Debug, Default, Serialize)]
pub struct View { pub picture: Picture, pub issues: Vec<Issue> }

pub fn view(p: &Project, b: &Built, f: &File, date: Option<&str>, planned: bool, model_bytes: Option<&[u8]>) -> View {
    let m = find(p, f);
    let first = steps(f).into_iter().next().unwrap_or_default();
    let date = date.filter(|d| minute(d).is_some()).map(String::from).or_else(|| (minute(&f.status_date).is_some()).then(|| f.status_date.clone())).unwrap_or(first);
    View { picture: picture(b, f, &m, &date, planned), issues: issues(f, &m, model_bytes) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAN: &str = include_str!("../fixtures/4d/pumps.d4d.json");
    const MODEL: &str = include_str!("../fixtures/4d/pumps.dlayout");

    fn model() -> Project { crate::model::from_json(MODEL).unwrap().0 }

    #[test]
    fn the_worked_example_reads_and_a_newer_format_is_refused() {
        let (f, w) = read(PLAN).unwrap();
        assert!(w.is_empty(), "{w:?}");
        assert_eq!((f.tasks.len(), f.objects.len(), f.status_date.as_str()), (7, 17, "2027-01-08"));
        // (The same whether the checkout gave the file LF or CR LF line ends.)
        let lf = MODEL.replace("\r\n", "\n");
        assert_eq!(checksum(lf.as_bytes()), f.model.hash, "the model is the one the plan was linked to");
        assert_eq!(checksum(lf.replace('\n', "\r\n").as_bytes()), f.model.hash, "CR LF is read as LF");
        let mut v: serde_json::Value = serde_json::from_str(PLAN).unwrap();
        v["format"] = serde_json::json!(2);
        let e = read(&v.to_string()).unwrap_err();
        assert!(e.contains("newer") && e.contains("nothing was changed"), "{e}");
        // A damaged task is left out and listed; the rest is read.
        v["format"] = serde_json::json!(1);
        v["tasks"][0]["finish"] = serde_json::json!("soon");
        let (g, w) = read(&v.to_string()).unwrap();
        assert_eq!(g.tasks.len(), 6);
        assert!(w.iter().any(|x| x.contains("left out")), "{w:?}");
    }

    #[test]
    fn every_object_is_found_by_uid_in_its_model_and_by_tag_in_a_fresh_copy() {
        let (f, _) = read(PLAN).unwrap();
        let m = find(&model(), &f);
        assert!(m.found.iter().all(|h| matches!(h, Some((_, "uid")))), "{:?}", m.found);
        assert!(m.unlinked.is_empty());
        // The example as Layout makes it today: new uids, so every object by type, kind and tag,
        // the nine untagged components by their "<line>/<kind><n>" names.
        let fresh = crate::examples::get("pumps").unwrap();
        let m = find(&fresh, &f);
        assert!(m.found.iter().all(|h| matches!(h, Some((_, "tag")))), "{:?}", m.found);
        let untagged = f.objects.iter().filter(|o| o.typ == "component").count();
        assert_eq!(untagged, 9);
        assert!(issues(&f, &m, None).iter().all(|i| !i.text.contains("not in this plant")));
    }

    #[test]
    fn states_on_the_status_date_and_after_the_last_finish() {
        let (f, _) = read(PLAN).unwrap();
        let p = model();
        let m = find(&p, &f);
        let b = crate::route::build(&p, &crate::catalogue::Catalogue::builtin());
        let tasks: HashMap<u64, &Task> = f.tasks.iter().map(|t| (t.uid, t)).collect();
        let st = |tag: &str, date: &str, planned: bool| { let o = f.objects.iter().find(|o| o.tag == tag).unwrap(); state(&f, &tasks, &o.links, end_of(date).unwrap(), planned).unwrap() };
        // Now, on the status date: 9 not started, 5 in progress, 3 complete.
        let pic = picture(&b, &f, &m, "2027-01-08", false);
        assert_eq!(&pic.counts[..3], &[9, 5, 3], "{:?}", pic.counts);
        assert_eq!(st("8\"-P-1001-CS1", "2027-01-08", false), State::InProgress(25.0));
        assert_eq!(st("8\"-P-1001-CS1/tee1", "2027-01-08", false), State::InProgress(25.0));
        assert_eq!(st("6\"-P-1005-CS1", "2027-01-08", false), State::InProgress(50.0));
        assert_eq!(st("6\"-P-1005-CS1/tee2", "2027-01-08", false), State::InProgress(50.0));
        for t in ["T-101", "P-101A", "P-101B"] { assert_eq!(st(t, "2027-01-08", false), State::Complete, "{t}"); }
        // Planned on that date: the first suction line two of its four working days in.
        assert_eq!(st("8\"-P-1001-CS1", "2027-01-08", true), State::InProgress(50.0));
        // Now rises from the status date's 25 % to 100 at the forecast finish (13 January).
        assert!(matches!(st("8\"-P-1001-CS1", "2027-01-11", false), State::InProgress(x) if x > 25.0 && x < 100.0));
        assert_eq!(st("8\"-P-1001-CS1", "2027-01-13", false), State::Complete);
        // After the last finish (21 January 17:00): all complete.
        let pic = picture(&b, &f, &m, "2027-01-22", false);
        assert_eq!(pic.counts[2], 17);
        // Every part of a linked object has a state; the pumps' parts are complete.
        assert!(pic.parts.iter().all(|s| s.is_some()));
        // Under way on the status date: the two tasks in progress, with their objects.
        let pic = picture(&b, &f, &m, "2027-01-08", false);
        let mut ids: Vec<_> = pic.under_way.iter().map(|t| (t.id.as_str(), t.pct, t.objects)).collect();
        ids.sort_by(|a, b| a.0.cmp(b.0));
        assert_eq!(ids, [("A1110", 25.0, 2), ("A1130", 50.0, 3)]);
        assert!(pic.steps.first().map(|s| s.as_str()) == Some("2027-01-05") && pic.steps.last().map(|s| s.as_str()) == Some("2027-01-21"), "{:?}", pic.steps);
    }

    #[test]
    fn temporary_and_remove_links_follow_the_table() {
        let t = |uid: u64, s: &str, e: &str| Task { uid, id: format!("T{uid}"), start: s.into(), finish: e.into(), planned_start: s.into(), planned_finish: e.into(), ..Default::default() };
        let f = File { status_date: "2027-01-01".into(), tasks: vec![t(1, "2027-02-01T08:00", "2027-02-05T17:00"), t(2, "2027-03-01T08:00", "2027-03-05T17:00"), t(3, "2027-04-05T08:00", "2027-04-09T17:00")], ..Default::default() };
        let tasks: HashMap<u64, &Task> = f.tasks.iter().map(|t| (t.uid, t)).collect();
        let on = |links: &[Link], d: &str| state(&f, &tasks, links, end_of(d).unwrap(), true).unwrap().word();
        let l = |task: u64, role: &str| Link { task, role: role.into() };
        // A scaffold put up by task 1 and taken down with it.
        let scaffold = [l(1, "temporary")];
        assert_eq!([on(&scaffold, "2027-01-15"), on(&scaffold, "2027-02-02"), on(&scaffold, "2027-02-10")], ["not_started", "temporary", "removed"]);
        // A tank built by task 2 and demolished by task 3: not started, in progress, complete, in
        // progress again, removed.
        let tank = [l(2, "build"), l(3, "remove")];
        assert_eq!([on(&tank, "2027-02-15"), on(&tank, "2027-03-02"), on(&tank, "2027-03-20"), on(&tank, "2027-04-06"), on(&tank, "2027-04-20")], ["not_started", "in_progress", "complete", "in_progress", "removed"]);
        // An existing object taken away: it stands before.
        assert_eq!(on(&[l(3, "remove")], "2027-03-20"), "complete");
    }

    #[test]
    fn untagged_components_are_named_by_line_kind_and_count() {
        // A line with two tees, a gate and a flange pair, none tagged.
        let mut p = model();
        let l = p.lines.iter_mut().find(|l| l.number == "6\"-P-1005-CS1").unwrap();
        let mut fp = l.items[0].clone();
        fp.kind = crate::model::ItemKind::FlangePair;
        fp.id = 9001;
        fp.uid = String::new();
        l.items.push(fp);
        let mut g = l.items[0].clone();
        g.kind = crate::model::ItemKind::Gate;
        g.id = 9002;
        l.items.push(g);
        let names: Vec<_> = objects(&p).into_iter().filter(|o| o.line != 0 && o.tag.starts_with("6\"-P-1005")).map(|o| o.tag).collect();
        assert_eq!(names, ["6\"-P-1005-CS1/tee1", "6\"-P-1005-CS1/tee2", "6\"-P-1005-CS1/flange_pair1", "6\"-P-1005-CS1/gate1"]);
    }

    #[test]
    fn the_checks_name_what_is_missing_and_a_changed_model() {
        let (mut f, _) = read(PLAN).unwrap();
        f.objects[0].uid = "gone".into();
        f.objects[0].tag = "T-999".into();
        let p = model();
        let m = find(&p, &f);
        let iss = issues(&f, &m, Some(b"{}"));
        assert!(iss.iter().any(|i| i.kind == "4d" && i.text.contains("T-999") && i.text.contains("not in this plant")), "{iss:?}");
        assert!(iss.iter().any(|i| i.text.contains("1 object of the plant is in no task")), "{iss:?}");
        assert!(iss.iter().any(|i| i.text.contains("another version")), "{iss:?}");
        assert!(!issues(&f, &m, Some(MODEL.as_bytes())).iter().any(|i| i.text.contains("another version")));
    }
}
