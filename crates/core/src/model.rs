//! The plant model: the project, its plot and areas, equipment with nozzles, and lines with their
//! routed path and the components placed on them. Every object has a stable id (and a uid for
//! exchange), after Datum Schema's object model; names follow DEXPI where there is one. The model
//! holds only what the designer decides; parts, ports and checks are derived from it by `route`.
//!
//! Coordinates are metres: X east, Y north, Z up (elevation). `.dlayout` files are this model as
//! JSON with a `format` number; older formats are migrated and damaged files are read item by
//! item (`from_json`), keeping what can be read and listing what could not.

use serde::{Deserialize, Serialize};

pub type P3 = [f64; 3];
pub const FORMAT: u32 = 1;
/// No plant is larger than this (m) in any direction; positions beyond it are clamped on load.
pub const HORIZON: f64 = 100_000.0;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Plot {
    /// Grid spacing (m) for snapping and the drawn grid.
    pub grid: f64,
    /// The plot's extent: east and north from–to (m).
    pub e: [f64; 2],
    pub n: [f64; 2],
    /// Plant north, degrees clockwise from the +Y axis (0: plant north is grid north).
    pub north: f64,
    /// The ground elevation (m).
    pub ground: f64,
}
impl Default for Plot {
    fn default() -> Self { Self { grid: 1.0, e: [0.0, 40.0], n: [0.0, 30.0], north: 0.0, ground: 0.0 } }
}

/// What a steel member is for: it sets its default section and how it is placed.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MemberRole { #[default] Column, Beam, Brace }

/// A structural steel member (0.3.0): a rolled section (by name, from the steel table) between
/// two points; `roll` turns the section about its own axis (degrees).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Member { pub id: u32, pub uid: String, pub tag: String, pub role: MemberRole, pub section: String, pub a: P3, pub b: P3, pub roll: f64, pub area: u32 }
impl Default for Member {
    fn default() -> Self { Self { id: 0, uid: String::new(), tag: String::new(), role: MemberRole::Column, section: "HEB 200".into(), a: [0.0; 3], b: [0.0, 0.0, 4.0], roll: 0.0, area: 0 } }
}

/// A pipe rack (0.3.5): its axis from `a` to `b` at grade, its width (column to column), the bay
/// spacing asked for (evened out over the length), the tiers (elevations of the top of steel), the
/// sections of its columns, tier beams, struts and braces, and whether its end bays are braced.
/// Its members are made from these (`rack::members`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Rack { pub id: u32, pub uid: String, pub tag: String, pub a: P3, pub b: P3, pub width: f64, pub spacing: f64, pub tiers: Vec<f64>, pub column: String, pub beam: String, pub strut: String, pub brace: String, pub braced: bool, pub area: u32 }
impl Default for Rack {
    fn default() -> Self { Self { id: 0, uid: String::new(), tag: String::new(), a: [0.0; 3], b: [18.0, 0.0, 0.0], width: 6.0, spacing: 6.0, tiers: vec![5.0, 6.5], column: "HEB 300".into(), beam: "IPE 300".into(), strut: "IPE 200".into(), brace: "HEA 100".into(), braced: true, area: 0 } }
}

/// A free-standing platform (0.3.8): a rectangle between two plan corners standing at grade
/// (`a`'s height), its floor (top of grating) at `el`, on legs of `leg` with edge beams and joists
/// of `beam`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Deck { pub id: u32, pub uid: String, pub tag: String, pub a: P3, pub b: P3, pub el: f64, pub leg: String, pub beam: String, pub area: u32 }
impl Default for Deck {
    fn default() -> Self { Self { id: 0, uid: String::new(), tag: String::new(), a: [0.0; 3], b: [3.0, 2.0, 0.0], el: 2.0, leg: "HEA 160".into(), beam: "IPE 200".into(), area: 0 } }
}

/// A straight stair (0.3.8) from its foot `a` up to its top `b` (where it lands), `width` wide.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Stair { pub id: u32, pub uid: String, pub tag: String, pub a: P3, pub b: P3, pub width: f64, pub area: u32 }
impl Default for Stair {
    fn default() -> Self { Self { id: 0, uid: String::new(), tag: String::new(), a: [0.0; 3], b: [2.4, 0.0, 2.0], width: 0.9, area: 0 } }
}

/// An area of the plot (a box), the level below the plant in the hierarchy plant › unit › area.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Area { pub id: u32, pub uid: String, pub name: String, pub unit: String, pub min: P3, pub max: P3 }

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EquipKind {
    #[default]
    VerticalVessel,
    HorizontalDrum,
    Tank,
    Column,
    Pump,
    Exchanger,
    Sphere,
    Filter,
    Agitated,
    Heater,
    InlinePump,
    Compressor,
    RecipCompressor,
    Kettle,
    PlateHx,
    AirCooler,
    Package,
    VerticalPump,
    /// A driver (0.4.7): an electric motor, small or large, a steam turbine, a gas turbine package.
    Driver,
    /// A gearbox (0.4.7): parallel shaft or epicyclic.
    Gearbox,
    /// A positive-displacement pump (0.4.7): plunger, screw, gear, metering.
    PdPump,
    /// A machinery train (0.4.8): a driver, a gearbox if it has one, and the driven machine on one
    /// baseplate, lined up on the shaft.
    Train,
    /// A packaged water chiller (0.4.10): evaporator and condenser shells, compressor on top.
    Chiller,
    /// A cooling tower (0.4.10): basin, casing with louvres, a fan stack for each cell.
    CoolingTower,
    /// A pressure relief valve (0.4.11): spring loaded, inlet up from below and outlet to the side.
    ReliefValve,
}

impl EquipKind {
    pub const ALL: [EquipKind; 25] = [EquipKind::VerticalVessel, EquipKind::HorizontalDrum, EquipKind::Tank, EquipKind::Column, EquipKind::Pump, EquipKind::Exchanger, EquipKind::Sphere, EquipKind::Filter, EquipKind::Agitated, EquipKind::Heater, EquipKind::InlinePump, EquipKind::Compressor, EquipKind::RecipCompressor, EquipKind::Kettle, EquipKind::PlateHx, EquipKind::AirCooler, EquipKind::Package, EquipKind::VerticalPump, EquipKind::Driver, EquipKind::Gearbox, EquipKind::PdPump, EquipKind::Train, EquipKind::Chiller, EquipKind::CoolingTower, EquipKind::ReliefValve];
    pub fn name(self) -> &'static str {
        match self {
            EquipKind::VerticalVessel => "Vertical vessel",
            EquipKind::HorizontalDrum => "Horizontal drum",
            EquipKind::Tank => "Storage tank",
            EquipKind::Column => "Column",
            EquipKind::Pump => "Centrifugal pump",
            EquipKind::Exchanger => "Shell-and-tube exchanger",
            EquipKind::Sphere => "Spherical tank",
            EquipKind::Filter => "Filter vessel",
            EquipKind::Agitated => "Agitated vessel",
            EquipKind::Heater => "Fired heater",
            EquipKind::InlinePump => "Inline pump",
            EquipKind::Compressor => "Centrifugal compressor",
            EquipKind::RecipCompressor => "Reciprocating compressor",
            EquipKind::Kettle => "Kettle reboiler",
            EquipKind::PlateHx => "Plate exchanger",
            EquipKind::AirCooler => "Air cooler",
            EquipKind::Package => "Package (skid)",
            EquipKind::VerticalPump => "Vertical pump",
            EquipKind::Driver => "Driver (motor or turbine)",
            EquipKind::Gearbox => "Gearbox",
            EquipKind::PdPump => "Positive-displacement pump",
            EquipKind::Train => "Machinery train",
            EquipKind::Chiller => "Chiller",
            EquipKind::CoolingTower => "Cooling tower",
            EquipKind::ReliefValve => "Relief valve (PSV)",
        }
    }
    /// The DEXPI class name.
    pub fn class(self) -> &'static str {
        match self {
            EquipKind::VerticalVessel => "Vessel",
            EquipKind::HorizontalDrum => "Vessel",
            EquipKind::Tank => "Tank",
            EquipKind::Column => "ProcessColumn",
            EquipKind::Pump => "CentrifugalPump",
            EquipKind::Exchanger => "TubularHeatExchanger",
            EquipKind::Sphere => "Vessel",
            EquipKind::Filter => "Filter",
            EquipKind::Agitated => "Vessel",
            EquipKind::Heater => "Furnace",
            EquipKind::InlinePump => "CentrifugalPump",
            EquipKind::Compressor => "CentrifugalCompressor",
            EquipKind::RecipCompressor => "ReciprocatingCompressor",
            EquipKind::Kettle => "TubularHeatExchanger",
            EquipKind::PlateHx => "PlateHeatExchanger",
            EquipKind::AirCooler => "AirCooledHeatExchanger",
            EquipKind::Package => "CustomEquipment",
            EquipKind::VerticalPump => "CentrifugalPump",
            EquipKind::Driver => "ElectricMotor",
            EquipKind::Gearbox => "Gearbox",
            EquipKind::PdPump => "ReciprocatingPump",
            EquipKind::Train => "CustomEquipment",
            EquipKind::Chiller => "CustomEquipment",
            EquipKind::CoolingTower => "CustomEquipment",
            EquipKind::ReliefValve => "CustomEquipment",
        }
    }
    pub fn prefix(self) -> &'static str {
        match self {
            EquipKind::VerticalVessel | EquipKind::HorizontalDrum => "V",
            EquipKind::Tank => "T",
            EquipKind::Column => "C",
            EquipKind::Pump => "P",
            EquipKind::Exchanger => "E",
            EquipKind::Sphere => "T",
            EquipKind::Filter => "F",
            EquipKind::Agitated => "R",
            EquipKind::Heater => "H",
            EquipKind::InlinePump => "P",
            EquipKind::Compressor => "K",
            EquipKind::RecipCompressor => "K",
            EquipKind::Kettle => "E",
            EquipKind::PlateHx => "E",
            EquipKind::AirCooler => "E",
            EquipKind::Package => "PK",
            EquipKind::VerticalPump => "P",
            EquipKind::Driver => "DR",
            EquipKind::Gearbox => "GB",
            EquipKind::PdPump => "P",
            EquipKind::Train => "K",
            EquipKind::Chiller => "CH",
            EquipKind::CoolingTower => "CT",
            EquipKind::ReliefValve => "PSV",
        }
    }
}

/// An equipment nozzle: its flange face point and outward direction in the equipment's own axes
/// (before its rotation), size, flange rating and facing.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Nozzle {
    pub tag: String,
    pub nps: String,
    pub rating: u32,
    pub facing: String,
    pub pos: P3,
    pub dir: P3,
    /// Neck length from the shell to the flange face (m), for the drawing.
    pub proj: f64,
    pub service: String,
}
impl Default for Nozzle {
    fn default() -> Self { Self { tag: "N1".into(), nps: "4".into(), rating: 150, facing: "RF".into(), pos: [0.0; 3], dir: [1.0, 0.0, 0.0], proj: 0.2, service: String::new() } }
}

/// Main sizes of a parametric equipment item (m); what each means depends on the kind
/// (`equipment::fields`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Dims { pub d: f64, pub l: f64, pub h: f64, pub elev: f64, pub d2: f64, pub l2: f64, pub w: f64 }
impl Default for Dims {
    fn default() -> Self { Self { d: 1.5, l: 4.0, h: 4.0, elev: 1.0, d2: 0.5, l2: 1.0, w: 1.0 } }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Equipment {
    pub id: u32,
    pub uid: String,
    pub tag: String,
    pub kind: EquipKind,
    /// The equipment's origin on the plot (the centre of its footprint at its base).
    pub pos: P3,
    /// Rotation about the vertical, degrees anticlockwise seen from above.
    pub rot: f64,
    pub dims: Dims,
    pub nozzles: Vec<Nozzle>,
    /// Datasheet values: (label, value with unit), as the designer typed them.
    pub data: Vec<(String, String)>,
    pub area: u32,
    /// Platforms round a vertical vessel, column or tank (0.3.7).
    pub platforms: Vec<Platform>,
    /// The kind's variant (0.4.6), by code (a pump's API 610 type: "OH2", "BB5", "VS6"…);
    /// empty is the kind's first.
    pub variant: String,
}

/// A platform round a vertical item (0.3.7): its walking surface's height above the item's base,
/// the arc it covers (degrees in the item's own axes, anticlockwise from its x axis), its width out
/// from the shell, and whether a caged ladder comes up to it (from the platform below, or grade)
/// and where on the arc.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Platform { pub el: f64, pub from: f64, pub to: f64, pub width: f64, pub ladder: bool, pub ladder_at: f64 }
impl Default for Platform {
    fn default() -> Self { Self { el: 3.0, from: 0.0, to: 360.0, width: 1.0, ladder: true, ladder_at: 180.0 } }
}

/// What ends a line at a free point.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Term { #[default] Open, Cap, Blind }

/// Where a line starts or ends.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum End {
    /// A free point (the path's end), open or closed with a cap or a blind flange.
    Point { term: Term },
    /// An equipment nozzle, by equipment id and nozzle tag.
    Nozzle { equip: u32, nozzle: String },
    /// The branch of a tee (or one of a cross's two) placed on another line.
    Branch {
        line: u32,
        item: u32,
        /// A cross's branch: 0 the first (towards its direction), 1 the opposite one.
        #[serde(default)]
        port: u8,
    },
}
impl Default for End {
    fn default() -> Self { End::Point { term: Term::Open } }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    #[default]
    Gate,
    Globe,
    Check,
    Ball,
    Strainer,
    FlangePair,
    Tee,
    Reducer,
    /// A cross: a tee with a second branch opposite the first.
    Cross,
    /// A butt-weld branch outlet on the header (it does not cut the header into a tee).
    Weldolet,
    /// A socket-weld branch outlet (class 3000) for small branches.
    Sockolet,
    /// A pipe support at a point of a run (it takes no length; the pipe is split there so the
    /// stress model has a node).
    Support,
    /// A butterfly valve (double flanged, short pattern): a short body, a disc on a stem, a gearbox.
    Butterfly,
    /// A double block-and-bleed valve (0.4.11): two ball valves and a bleed valve between them
    /// in one flanged body.
    Dbb,
}

/// What works a valve (0.4.11): by hand (handwheel, lever or gearbox), or an actuator: pneumatic
/// spring return (fails safe), pneumatic double acting, or an electric motor operator. Shutdown,
/// blowdown, motor-operated and remote-operated valves are valves with an actuator.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Actuator {
    #[default]
    None,
    Spring,
    Double,
    Electric,
}
impl Actuator {
    pub const ALL: [Actuator; 4] = [Actuator::None, Actuator::Spring, Actuator::Double, Actuator::Electric];
    pub fn name(self) -> &'static str {
        match self { Actuator::None => "None (by hand)", Actuator::Spring => "Pneumatic, spring return", Actuator::Double => "Pneumatic, double acting", Actuator::Electric => "Electric motor operator" }
    }
    /// The short code carried on the part (the take-off and the piping component file).
    pub fn code(self) -> &'static str {
        match self { Actuator::None => "", Actuator::Spring => "SR", Actuator::Double => "DA", Actuator::Electric => "EL" }
    }
}

/// A reducer's flat side: none (concentric), on top or at the bottom (eccentric).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Flat {
    #[default]
    None,
    Top,
    Bottom,
}

/// What a pipe support holds: a rest carries the weight, a guide also stops sideways movement,
/// a line stop stops movement along the pipe, an anchor holds it fixed.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum SupportKind {
    #[default]
    Rest,
    Guide,
    Stop,
    Anchor,
}
impl SupportKind {
    pub const ALL: [SupportKind; 4] = [SupportKind::Rest, SupportKind::Guide, SupportKind::Stop, SupportKind::Anchor];
    pub fn name(self) -> &'static str {
        match self { SupportKind::Rest => "Rest (shoe)", SupportKind::Guide => "Guide", SupportKind::Stop => "Line stop", SupportKind::Anchor => "Anchor" }
    }
    /// The SKEY written to the piping component file (Datum Pipe reads ANC, GUI and LST).
    pub fn skey(self) -> &'static str {
        match self { SupportKind::Rest => "REST", SupportKind::Guide => "GUI", SupportKind::Stop => "LST", SupportKind::Anchor => "ANC" }
    }
}
impl ItemKind {
    pub fn key(self) -> &'static str {
        match self {
            ItemKind::Gate => "gate",
            ItemKind::Globe => "globe",
            ItemKind::Check => "check",
            ItemKind::Ball => "ball",
            ItemKind::Strainer => "strainer",
            ItemKind::FlangePair => "flange",
            ItemKind::Tee => "tee",
            ItemKind::Reducer => "reducer",
            ItemKind::Cross => "cross",
            ItemKind::Weldolet => "weldolet",
            ItemKind::Sockolet => "sockolet",
            ItemKind::Support => "support",
            ItemKind::Butterfly => "butterfly",
            ItemKind::Dbb => "dbb",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            ItemKind::Gate => "Gate valve",
            ItemKind::Globe => "Globe valve",
            ItemKind::Check => "Check valve",
            ItemKind::Ball => "Ball valve",
            ItemKind::Strainer => "Strainer",
            ItemKind::FlangePair => "Flange pair",
            ItemKind::Tee => "Tee",
            ItemKind::Reducer => "Concentric reducer",
            ItemKind::Cross => "Cross",
            ItemKind::Weldolet => "Weldolet",
            ItemKind::Sockolet => "Sockolet",
            ItemKind::Support => "Pipe support",
            ItemKind::Butterfly => "Butterfly valve",
            ItemKind::Dbb => "Double block-and-bleed valve",
        }
    }
    /// How many branches it has: tees and outlets one, a cross two.
    pub fn branches(self) -> u8 {
        match self { ItemKind::Tee | ItemKind::Weldolet | ItemKind::Sockolet => 1, ItemKind::Cross => 2, _ => 0 }
    }
    pub fn olet(self) -> bool { matches!(self, ItemKind::Weldolet | ItemKind::Sockolet) }
    pub fn valve(self) -> bool {
        matches!(self, ItemKind::Gate | ItemKind::Globe | ItemKind::Check | ItemKind::Ball | ItemKind::Butterfly | ItemKind::Strainer | ItemKind::Dbb)
    }
    /// Whether it can take an actuator (0.4.11).
    pub fn actuated(self) -> bool {
        matches!(self, ItemKind::Gate | ItemKind::Globe | ItemKind::Ball | ItemKind::Butterfly)
    }
    pub fn flanged(self) -> bool {
        self.valve() || self == ItemKind::FlangePair
    }
}

/// A component placed on a line: on path segment `seg`, its centre `at` metres from the
/// segment's start.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Item {
    pub id: u32,
    pub uid: String,
    pub kind: ItemKind,
    pub seg: usize,
    pub at: f64,
    /// Reducers: the size after it. Tees: the branch size when no branch line is connected.
    pub nps2: String,
    /// Tees: the branch direction (unit, square to the run). Valves: where the stem points.
    pub dir: P3,
    pub tag: String,
    /// Supports: what it holds.
    pub support: SupportKind,
    /// Reducers: concentric, or eccentric with its flat side on top or at the bottom. An eccentric
    /// reducer is its own short sloped run of the path (its ends are offset by half the change
    /// in outside diameter).
    pub flat: Flat,
    /// Valves: what works it (0.4.11).
    pub actuator: Actuator,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Radius { #[default] Long, Short }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Line {
    pub id: u32,
    pub uid: String,
    /// The line number ("6\"-P-1001-CS1"); empty is reported by the checks.
    pub number: String,
    pub nps: String,
    pub class: String,
    pub rating: u32,
    pub fluid: String,
    /// Insulation thickness (m); 0 for none.
    pub insulation: f64,
    pub radius: Radius,
    pub from: End,
    pub to: End,
    /// The routed path from start to end: the centreline's corner points.
    pub pts: Vec<P3>,
    pub items: Vec<Item>,
    pub area: u32,
    /// The fall (0.4.0), metres per metre of run: positive falls towards the line's end, negative
    /// towards its start, 0 level. The points above stay level as drawn; the path falls.
    pub fall: f64,
}
impl Default for Line {
    fn default() -> Self {
        Self { id: 0, uid: String::new(), number: String::new(), nps: "6".into(), class: "CS1".into(), rating: 150, fluid: "P".into(), insulation: 0.0, radius: Radius::Long, from: End::default(), to: End::default(), pts: vec![], items: vec![], area: 0, fall: 0.0 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// The clash check's clearance (m).
    pub clearance: f64,
    /// Default size, class and rating for new lines.
    pub nps: String,
    pub class: String,
    pub rating: u32,
}
impl Default for Settings {
    fn default() -> Self { Self { clearance: 0.025, nps: "6".into(), class: "CS1".into(), rating: 150 } }
}

/// A saved view: where the camera stood and what the view showed (plant axes, metres).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SavedView {
    pub name: String,
    pub eye: P3,
    pub target: P3,
    /// "kind", "line", "class", "fluid", "size" or "4d" (0.4.17).
    pub colour_by: String,
    /// (0.4.17) With "4d": the planned dates (else now).
    pub fourd_planned: bool,
    pub hidden: Vec<u32>,
    pub isolated: Option<Vec<u32>>,
    /// The section box's low and high corners.
    pub section: Option<[P3; 2]>,
}

/// A line from the process line list: what the line should be, checked against the model.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ListedLine {
    pub number: String,
    /// Nominal size; empty when the list's size could not be read.
    pub nps: String,
    pub class: String,
    /// 0 when the list gives none.
    pub rating: u32,
    pub fluid: String,
    /// Insulation thickness (m).
    pub insulation: f64,
    pub from: String,
    pub to: String,
    pub notes: String,
    /// The P&ID's stable id for the line (from a plant package).
    pub uid: String,
    /// The components on it in flow order, as the P&ID has them (gate, check, strainer…); empty
    /// when the list does not say.
    pub components: Vec<String>,
    /// (0.4.13) Each component's P&ID tag and id, in step with `components` ("" where none):
    /// they go onto the valves made for them, and the comparison looks for them.
    pub tags: Vec<String>,
    pub uids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Project {
    pub format: u32,
    pub app: String,
    pub name: String,
    pub notes: String,
    pub plant: String,
    pub unit: String,
    pub units: String,
    pub plot: Plot,
    pub areas: Vec<Area>,
    pub equipment: Vec<Equipment>,
    pub lines: Vec<Line>,
    pub settings: Settings,
    pub next: u32,
    pub views: Vec<SavedView>,
    pub line_list: Vec<ListedLine>,
    /// What the last P&ID import or routing of listed lines could not do (0.4.12): kept with the
    /// plant and shown under Checks until the next one, so nothing is lost behind a success message.
    pub import_notes: Vec<String>,
    /// The plant's own pipe classes: new ones, or edited copies of the catalogue's (same name: the
    /// plant's wins). They travel with the file.
    pub classes: Vec<crate::catalogue::PipeClass>,
    /// Structural steel: columns, beams and braces.
    pub steel: Vec<Member>,
    /// Pipe racks (0.3.5).
    pub racks: Vec<Rack>,
    /// Free-standing platforms and stairs (0.3.8).
    pub decks: Vec<Deck>,
    pub stairs: Vec<Stair>,
}
impl Default for Project {
    fn default() -> Self {
        Self { format: FORMAT, app: "Datum Layout".into(), name: "Plant1".into(), notes: String::new(), plant: "Plant".into(), unit: "Unit 100".into(), units: "SI".into(), plot: Plot::default(), areas: vec![], equipment: vec![], lines: vec![], settings: Settings::default(), next: 1, views: vec![], line_list: vec![], import_notes: vec![], classes: vec![], steel: vec![], racks: vec![], decks: vec![], stairs: vec![] }
    }
}

/// Whether a uid is one this app made (`new_uid`), not one that came from a P&ID (0.4.13).
pub fn local_uid(s: &str) -> bool {
    s.split_once('-').is_some_and(|(h, n)| h.len() == 16 && h.chars().all(|c| c.is_ascii_hexdigit()) && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// A uid for a new object: the project's id counter mixed with the clock, so copies of a project
/// made at different times never share uids.
pub fn new_uid(id: u32) -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let mut x = t ^ ((id as u64) << 32 | id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    format!("{x:016x}-{id}")
}

impl Project {
    pub fn new() -> Project {
        Project::default()
    }
    pub fn equip(&self, id: u32) -> Option<&Equipment> {
        self.equipment.iter().find(|e| e.id == id)
    }
    pub fn line(&self, id: u32) -> Option<&Line> {
        self.lines.iter().find(|l| l.id == id)
    }
    pub fn max_id(&self) -> u32 {
        let ids = self.equipment.iter().map(|e| e.id).chain(self.steel.iter().map(|m| m.id)).chain(self.racks.iter().map(|r| r.id)).chain(self.decks.iter().map(|d| d.id)).chain(self.stairs.iter().map(|s| s.id)).chain(self.areas.iter().map(|a| a.id)).chain(self.lines.iter().flat_map(|l| std::iter::once(l.id).chain(l.items.iter().map(|i| i.id))));
        ids.max().unwrap_or(0)
    }
    /// A fresh id.
    pub fn id(&mut self) -> u32 {
        self.next = self.next.max(self.max_id() + 1);
        self.next += 1;
        self.next - 1
    }

    /// Makes every value usable (finite, in range, ids unique, references that exist) and returns
    /// what it changed. Loading, every edit and the hardening tests go through this.
    pub fn normalize(&mut self) -> Vec<String> {
        let mut w = vec![];
        let fin = |v: &mut f64, lo: f64, hi: f64, def: f64| { if !v.is_finite() { *v = def } *v = v.clamp(lo, hi); };
        let p3 = |p: &mut P3| for v in p.iter_mut() { if !v.is_finite() { *v = 0.0 } *v = v.clamp(-HORIZON, HORIZON); };
        fin(&mut self.plot.grid, 0.001, 100.0, 1.0);
        for k in 0..2 { fin(&mut self.plot.e[k], -HORIZON, HORIZON, 0.0); fin(&mut self.plot.n[k], -HORIZON, HORIZON, 0.0); }
        if self.plot.e[1] <= self.plot.e[0] { self.plot.e = [self.plot.e[0], self.plot.e[0] + 40.0]; }
        if self.plot.n[1] <= self.plot.n[0] { self.plot.n = [self.plot.n[0], self.plot.n[0] + 30.0]; }
        fin(&mut self.plot.north, -360.0, 360.0, 0.0);
        fin(&mut self.plot.ground, -HORIZON, HORIZON, 0.0);
        fin(&mut self.settings.clearance, 0.0, 10.0, 0.025);
        if !crate::catalogue::NPS.contains(&self.settings.nps.as_str()) { self.settings.nps = "6".into(); }
        if self.units != "SI" && self.units != "US" { self.units = "SI".into(); }
        // Ids: unique and non-zero; anything that repeats an id gets a new one.
        let mut seen = std::collections::HashSet::new();
        let mut next = self.next.max(1);
        let mut fresh = |id: &mut u32, uid: &mut String, seen: &mut std::collections::HashSet<u32>, w: &mut Vec<String>, what: &str| {
            if *id == 0 || !seen.insert(*id) {
                if *id != 0 { w.push(format!("{what} had an id used twice; it was given a new one.")); }
                while seen.contains(&next) || next == 0 { next += 1; }
                *id = next;
                seen.insert(next);
            }
            if uid.is_empty() { *uid = new_uid(*id); }
        };
        self.views.truncate(500);
        for v in &mut self.views { p3(&mut v.eye); p3(&mut v.target); if let Some(s) = &mut v.section { p3(&mut s[0]); p3(&mut s[1]); } }
        self.line_list.truncate(100_000);
        for r in &mut self.line_list {
            if !r.nps.is_empty() && !crate::catalogue::NPS.contains(&r.nps.as_str()) { r.nps.clear(); }
            if r.rating != 0 && !crate::catalogue::RATINGS.contains(&r.rating) { r.rating = 0; }
            fin(&mut r.insulation, 0.0, 1.0, 0.0);
        }
        for a in &mut self.areas {
            fresh(&mut a.id, &mut a.uid, &mut seen, &mut w, "An area");
            p3(&mut a.min); p3(&mut a.max);
            for k in 0..3 { if a.max[k] < a.min[k] { std::mem::swap(&mut a.max[k], &mut a.min[k]); } }
        }
        self.steel.truncate(100_000);
        for m in &mut self.steel {
            fresh(&mut m.id, &mut m.uid, &mut seen, &mut w, &format!("Member {}", m.tag));
            p3(&mut m.a); p3(&mut m.b);
            fin(&mut m.roll, -360.0, 360.0, 0.0);
            if crate::parts::norm(crate::parts::sub(m.b, m.a)) < 0.01 { m.b = [m.a[0], m.a[1], m.a[2] + 1.0]; w.push(format!("Member {} had no length; it was made 1 m tall.", m.tag)); }
            m.section = m.section.trim().chars().take(40).collect();
        }
        self.racks.truncate(10_000);
        for r in &mut self.racks {
            fresh(&mut r.id, &mut r.uid, &mut seen, &mut w, &format!("Pipe rack {}", r.tag));
            p3(&mut r.a); p3(&mut r.b);
            r.b[2] = r.a[2];
            fin(&mut r.width, 0.5, 40.0, 6.0);
            fin(&mut r.spacing, 1.0, 40.0, 6.0);
            if crate::parts::norm(crate::parts::sub(r.b, r.a)) < 0.5 { r.b = [r.a[0] + 6.0, r.a[1], r.a[2]]; w.push(format!("Pipe rack {} had no length; it was made 6 m long.", r.tag)); }
            let z0 = r.a[2];
            let mut t: Vec<f64> = r.tiers.iter().filter(|v| v.is_finite()).map(|v| v.clamp(z0 + 0.5, z0 + 100.0)).collect();
            t.sort_by(|a, b| a.total_cmp(b));
            t.dedup_by(|a, b| (*a - *b).abs() < 0.2);
            t.truncate(10);
            if t.is_empty() { t.push(z0 + 5.0); }
            r.tiers = t;
            for s in [&mut r.column, &mut r.beam, &mut r.strut, &mut r.brace] { *s = s.trim().chars().take(40).collect(); }
        }
        self.decks.truncate(10_000);
        for d in &mut self.decks {
            fresh(&mut d.id, &mut d.uid, &mut seen, &mut w, &format!("Platform {}", d.tag));
            p3(&mut d.a); p3(&mut d.b);
            d.b[2] = d.a[2];
            if (d.b[0] - d.a[0]).abs() < 0.5 || (d.b[1] - d.a[1]).abs() < 0.5 { d.b = [d.a[0] + 3.0, d.a[1] + 2.0, d.a[2]]; w.push(format!("Platform {} was too small; it was made 3 m × 2 m.", d.tag)); }
            fin(&mut d.el, d.a[2] + 0.3, d.a[2] + 100.0, d.a[2] + 2.0);
            for s in [&mut d.leg, &mut d.beam] { *s = s.trim().chars().take(40).collect(); }
        }
        self.stairs.truncate(10_000);
        for s in &mut self.stairs {
            fresh(&mut s.id, &mut s.uid, &mut seen, &mut w, &format!("Stair {}", s.tag));
            p3(&mut s.a); p3(&mut s.b);
            fin(&mut s.width, 0.5, 3.0, 0.9);
            if s.b[2] - s.a[2] < 0.2 || (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]) < 0.2 { s.b = [s.a[0] + 2.4, s.a[1], s.a[2] + 2.0]; w.push(format!("Stair {} had no rise or run; it was made 2 m high.", s.tag)); }
        }
        for e in &mut self.equipment {
            fresh(&mut e.id, &mut e.uid, &mut seen, &mut w, &format!("Equipment {}", e.tag));
            p3(&mut e.pos);
            fin(&mut e.rot, -3600.0, 3600.0, 0.0);
            let d = &mut e.dims;
            for (v, lo, hi, def) in [(&mut d.d, 0.05, 100.0, 1.5), (&mut d.l, 0.05, 200.0, 4.0), (&mut d.h, 0.05, 200.0, 4.0), (&mut d.elev, 0.0, 100.0, 1.0), (&mut d.d2, 0.02, 50.0, 0.5), (&mut d.l2, 0.02, 50.0, 1.0), (&mut d.w, 0.05, 50.0, 1.0)] { fin(v, lo, hi, def); }
            e.nozzles.truncate(200);
            e.platforms.truncate(20);
            for pl in &mut e.platforms {
                fin(&mut pl.el, 0.3, 200.0, 3.0);
                fin(&mut pl.width, 0.6, 3.0, 1.0);
                fin(&mut pl.from, -720.0, 720.0, 0.0);
                fin(&mut pl.to, -720.0, 1080.0, 360.0);
                fin(&mut pl.ladder_at, -720.0, 720.0, 180.0);
                while pl.to <= pl.from { pl.to += 360.0; }
                if pl.to - pl.from > 360.0 { pl.to = pl.from + 360.0; }
            }
            e.platforms.sort_by(|a, b| a.el.total_cmp(&b.el));
            let mut tags = std::collections::HashSet::new();
            for (i, n) in e.nozzles.iter_mut().enumerate() {
                p3(&mut n.pos);
                for v in n.dir.iter_mut() { if !v.is_finite() { *v = 0.0 } }
                let l = (n.dir[0] * n.dir[0] + n.dir[1] * n.dir[1] + n.dir[2] * n.dir[2]).sqrt();
                n.dir = if l > 1e-9 { [n.dir[0] / l, n.dir[1] / l, n.dir[2] / l] } else { [1.0, 0.0, 0.0] };
                fin(&mut n.proj, 0.0, 20.0, 0.2);
                if !crate::catalogue::NPS.contains(&n.nps.as_str()) { w.push(format!("Nozzle {} of {} had an unknown size; it is now 2\".", n.tag, e.tag)); n.nps = "2".into(); }
                if !crate::catalogue::RATINGS.contains(&n.rating) { n.rating = 150; }
                if n.tag.trim().is_empty() || !tags.insert(n.tag.clone()) { n.tag = format!("N{}", i + 1); while !tags.insert(n.tag.clone()) { n.tag.push('\''); } }
            }
            e.data.truncate(200);
        }
        for l in &mut self.lines {
            fresh(&mut l.id, &mut l.uid, &mut seen, &mut w, &format!("Line {}", l.number));
            if !crate::catalogue::NPS.contains(&l.nps.as_str()) { w.push(format!("Line {} had an unknown size; it is now 6\".", l.number)); l.nps = "6".into(); }
            if !crate::catalogue::RATINGS.contains(&l.rating) { l.rating = 150; }
            fin(&mut l.insulation, 0.0, 1.0, 0.0);
            fin(&mut l.fall, -0.2, 0.2, 0.0);
            l.pts.truncate(10_000);
            l.pts.iter_mut().for_each(p3);
            l.items.truncate(10_000);
            for it in &mut l.items {
                fresh(&mut it.id, &mut it.uid, &mut seen, &mut w, "A line component");
                fin(&mut it.at, 0.0, 2.0 * HORIZON, 0.0);
                for v in it.dir.iter_mut() { if !v.is_finite() { *v = 0.0 } }
                if !it.nps2.is_empty() && !crate::catalogue::NPS.contains(&it.nps2.as_str()) { it.nps2.clear(); }
            }
        }
        // Lines need two points; items must sit on a segment that exists.
        for l in &mut self.lines {
            if l.pts.len() < 2 {
                w.push(format!("Line {} had no route; it was given a short one to edit.", if l.number.is_empty() { "without a number" } else { &l.number }));
                let p = l.pts.first().copied().unwrap_or([0.0, 0.0, 1.0]);
                l.pts = vec![p, [p[0] + 1.0, p[1], p[2]]];
            }
            let n = l.pts.len() - 1;
            let before = l.items.len();
            l.items.retain(|it| it.seg < n);
            if l.items.len() < before { w.push(format!("Line {}: {} component(s) were on a part of the route that no longer exists and were removed.", l.number, before - l.items.len())); }
        }
        // References: ends at nozzles, tees and lines that exist.
        let nozzles: std::collections::HashSet<(u32, String)> = self.equipment.iter().flat_map(|e| e.nozzles.iter().map(move |n| (e.id, n.tag.clone()))).collect();
        let tees: std::collections::HashSet<(u32, u32, u8)> = self.lines.iter().flat_map(|l| l.items.iter().filter(|i| i.kind.branches() > 0).flat_map(move |i| (0..i.kind.branches()).map(move |k| (l.id, i.id, k)))).collect();
        let mut used_branch = std::collections::HashSet::new();
        for l in &mut self.lines {
            for end in [&mut l.from, &mut l.to] {
                let ok = match end {
                    End::Point { .. } => true,
                    End::Nozzle { equip, nozzle } => nozzles.contains(&(*equip, nozzle.clone())),
                    End::Branch { line, item, port } => *line != l.id && tees.contains(&(*line, *item, *port)) && used_branch.insert((*line, *item, *port)),
                };
                if !ok {
                    w.push(format!("Line {}: an end pointed to something that does not exist (or is already used); it is now a free end.", l.number));
                    *end = End::Point { term: Term::Open };
                }
            }
        }
        for a in &mut self.areas { if a.name.trim().is_empty() { a.name = format!("Area {}", a.id); } }
        self.next = next.max(self.max_id() + 1);
        self.format = FORMAT;
        self.app = "Datum Layout".into();
        w
    }
}

/// The largest `.dlayout` file read (a 2,000-line plant is a few megabytes).
pub const MAX_FILE: u64 = 200 * 1024 * 1024;

pub fn to_json(p: &Project) -> String {
    serde_json::to_string_pretty(p).unwrap_or_default()
}

/// Reads a `.dlayout` file: whole if it can, otherwise item by item (a damaged equipment item or
/// line is left out and listed). Gives the project and what was changed or left out.
pub fn from_json(text: &str) -> Result<(Project, Vec<String>), String> {
    let v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("This is not a Datum Layout file that can be read ({e})."))?;
    let obj = v.as_object().ok_or("This is not a Datum Layout file: it holds no project.")?;
    if obj.get("app").and_then(|a| a.as_str()).is_some_and(|a| a != "Datum Layout") && !obj.contains_key("lines") {
        return Err("This file was written by another program, not Datum Layout.".into());
    }
    let format = obj.get("format").and_then(|f| f.as_u64()).unwrap_or(1);
    let mut w = vec![];
    // (0.4.12) A newer file is not opened: reading it would leave out what this version does not
    // know, and saving would lose it.
    if format > FORMAT as u64 {
        return Err(format!("This file was written by a newer Datum Layout (file format {format}; this version reads up to {FORMAT}). Update Datum Layout to open it; the file was not changed."));
    }
    let mut p: Project = match serde_json::from_value(v.clone()) {
        Ok(p) => p,
        Err(_) => {
            // Item by item.
            let mut p = Project::default();
            macro_rules! field { ($k:literal, $f:ident) => { if let Some(x) = obj.get($k) { match serde_json::from_value(x.clone()) { Ok(v) => p.$f = v, Err(_) => w.push(format!("The file's {} could not be read; the default was used.", $k)) } } }; }
            field!("name", name); field!("notes", notes); field!("plant", plant); field!("unit", unit); field!("units", units); field!("plot", plot); field!("settings", settings); field!("next", next);
            macro_rules! list { ($k:literal, $f:ident, $what:literal) => {
                if let Some(arr) = obj.get($k).and_then(|a| a.as_array()) {
                    for (i, x) in arr.iter().enumerate() {
                        match serde_json::from_value(x.clone()) { Ok(v) => p.$f.push(v), Err(e) => w.push(format!("{} {} could not be read and was left out ({e}).", $what, i + 1)) }
                    }
                }
            }; }
            list!("areas", areas, "Area"); list!("equipment", equipment, "Equipment item"); list!("lines", lines, "Line");
            // (0.4.12) Every other list too: nothing readable is dropped with a damaged neighbour.
            list!("views", views, "Saved view"); list!("line_list", line_list, "Line list row"); list!("classes", classes, "Pipe class");
            list!("steel", steel, "Steel member"); list!("racks", racks, "Pipe rack"); list!("decks", decks, "Deck"); list!("stairs", stairs, "Stair");
            if let Some(x) = obj.get("import_notes") { if let Ok(v) = serde_json::from_value(x.clone()) { p.import_notes = v; } }
            p
        }
    };
    w.extend(p.normalize());
    Ok((p, w))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_round_trips_and_damaged_parts_are_left_out() {
        let mut p = Project::new();
        let id = p.id();
        p.equipment.push(Equipment { id, tag: "V-101".into(), nozzles: vec![Nozzle::default()], ..Default::default() });
        let lid = p.id();
        p.lines.push(Line { id: lid, number: "6\"-P-1".into(), pts: vec![[0.0, 0.0, 1.0], [5.0, 0.0, 1.0]], from: End::Nozzle { equip: id, nozzle: "N1".into() }, ..Default::default() });
        assert!(p.normalize().is_empty());
        let (q, w) = from_json(&to_json(&p)).unwrap();
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(p, q);
        // A broken line is left out; the rest opens.
        let mut v: serde_json::Value = serde_json::from_str(&to_json(&p)).unwrap();
        v["lines"].as_array_mut().unwrap().push(serde_json::json!({ "pts": "garbage" }));
        let (q, w) = from_json(&v.to_string()).unwrap();
        assert_eq!(q.lines.len(), 1);
        assert!(w.iter().any(|x| x.contains("Line 2")), "{w:?}");
        // A dangling reference becomes a free end.
        let mut r = p.clone();
        r.equipment.clear();
        let w = r.normalize();
        assert!(matches!(r.lines[0].from, End::Point { .. }) && !w.is_empty());
        assert!(from_json("[1,2]").is_err() && from_json("").is_err() && from_json("{\"app\":\"Other\"}").is_err());
    }

    #[test]
    fn a_newer_file_is_refused_and_a_damaged_one_keeps_every_readable_list() {
        let mut p = Project::new();
        let id = p.id();
        p.equipment.push(Equipment { id, tag: "V-101".into(), ..Default::default() });
        p.line_list.push(ListedLine { number: "6\"-P-1".into(), ..Default::default() });
        p.views.push(SavedView { name: "North".into(), ..Default::default() });
        let rid = p.id();
        p.racks.push(Rack { id: rid, tag: "PR-1".into(), a: [0.0, 0.0, 0.0], b: [12.0, 0.0, 0.0], ..Default::default() });
        p.import_notes.push("V-102 (Widget): no 3D shape for this class yet; place it by hand.".into());
        p.normalize();
        // Newer: refused with a reason; nothing is read (so nothing can be saved over it).
        let mut v: serde_json::Value = serde_json::from_str(&to_json(&p)).unwrap();
        v["format"] = serde_json::json!(FORMAT + 1);
        let e = from_json(&v.to_string()).unwrap_err();
        assert!(e.contains("newer") && e.contains("not changed"), "{e}");
        // Damaged: one bad line, and every other list still comes through.
        let mut v: serde_json::Value = serde_json::from_str(&to_json(&p)).unwrap();
        v["lines"] = serde_json::json!([{ "pts": "garbage" }]);
        let (q, w) = from_json(&v.to_string()).unwrap();
        assert!(w.iter().any(|x| x.contains("Line 1")), "{w:?}");
        assert_eq!((q.equipment.len(), q.line_list.len(), q.views.len(), q.racks.len(), q.import_notes.len()), (1, 1, 1, 1, 1), "{w:?}");
    }
}
