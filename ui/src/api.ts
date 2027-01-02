// Calls into the Rust shell and the shapes it returns (they mirror crates/core/src/model.rs,
// route.rs, scene.rs and lists.rs).
declare global {
  interface Window { __TAURI__?: { core: { invoke: (cmd: string, args?: object) => Promise<any> }; event: { listen: (e: string, f: (x: { payload: any }) => void) => Promise<() => void> } } }
}

export const invoke = <T = any>(cmd: string, args?: object): Promise<T> =>
  window.__TAURI__ ? window.__TAURI__.core.invoke(cmd, args) : Promise.reject("Datum Layout must run inside its desktop window.");
export const listen = (e: string, f: (p: any) => void) => window.__TAURI__?.event.listen(e, x => f(x.payload));

export type V3 = [number, number, number];
export interface Plot { grid: number; e: [number, number]; n: [number, number]; north: number; ground: number }
export interface Area { id: number; uid: string; name: string; unit: string; min: V3; max: V3 }
export type EquipKind = "vertical_vessel" | "horizontal_drum" | "tank" | "column" | "pump" | "exchanger" | "sphere" | "filter" | "agitated" | "heater" | "inline_pump" | "compressor" | "recip_compressor" | "kettle" | "plate_hx" | "air_cooler" | "package" | "vertical_pump" | "driver" | "gearbox" | "pd_pump" | "train" | "chiller" | "cooling_tower" | "relief_valve";
export interface Nozzle { tag: string; nps: string; rating: number; facing: string; pos: V3; dir: V3; proj: number; service: string }
export interface Dims { d: number; l: number; h: number; elev: number; d2: number; l2: number; w: number }
export interface Equipment { id: number; uid: string; tag: string; kind: EquipKind; pos: V3; rot: number; dims: Dims; nozzles: Nozzle[]; data: [string, string][]; area: number; platforms: Platform[] ; variant?: string }
/** A platform round a vertical item (0.3.7): height of its floor above the item's base, its arc (degrees from the item's x axis, anticlockwise), width, and a caged ladder. */
export interface Platform { el: number; from: number; to: number; width: number; ladder: boolean; ladder_at: number }
/** The kinds that take platforms (a round shell). */
export const PLATFORM_KINDS: EquipKind[] = ["vertical_vessel", "column", "agitated", "tank"];
export type Term = "open" | "cap" | "blind";
export type End = { kind: "point"; term: Term } | { kind: "nozzle"; equip: number; nozzle: string } | { kind: "branch"; line: number; item: number; port?: number };
export type ItemKind = "gate" | "globe" | "check" | "ball" | "butterfly" | "dbb" | "strainer" | "flange_pair" | "tee" | "reducer" | "cross" | "weldolet" | "sockolet" | "support";
export type SupportKind = "rest" | "guide" | "stop" | "anchor";
export const SUPPORTS: [SupportKind, string][] = [["rest", "Rest (shoe)"], ["guide", "Guide"], ["stop", "Line stop"], ["anchor", "Anchor"]];
export type Flat = "none" | "top" | "bottom";
export interface Item { id: number; uid: string; kind: ItemKind; seg: number; at: number; nps2: string; dir: V3; tag: string; support: SupportKind; flat: Flat; actuator?: Actuator }
export type Actuator = "none" | "spring" | "double" | "electric";
export const ACTUATORS: [Actuator, string][] = [["none", "None (by hand)"], ["spring", "Pneumatic, spring return"], ["double", "Pneumatic, double acting"], ["electric", "Electric motor operator"]];
export const ACTUATED = ["gate", "globe", "ball", "butterfly"];
export interface Line { id: number; uid: string; number: string; nps: string; class: string; rating: number; fluid: string; insulation: number; radius: "long" | "short"; from: End; to: End; pts: V3[]; items: Item[]; area: number; fall: number }
export interface Settings { clearance: number; nps: string; class: string; rating: number }
export interface Project { format: number; app: string; name: string; notes: string; plant: string; unit: string; units: "SI" | "US"; plot: Plot; areas: Area[]; equipment: Equipment[]; lines: Line[]; settings: Settings; next: number; views: SavedView[]; line_list: ListedLine[]; import_notes?: string[]; steel: Member[]; racks: Rack[]; decks: Deck[]; stairs: Stair[] }
export type MemberRole = "column" | "beam" | "brace";
export interface Member { id: number; uid: string; tag: string; role: MemberRole; section: string; a: V3; b: V3; roll: number; area: number }
export interface SteelRow { name: string; family: string; h: number; b: number; tw: number; tf: number; r: number; area: number; source: string }
/** A pipe rack (0.3.5): axis a→b at grade, width, bay spacing, tiers (top of steel), sections. */
export interface Rack { id: number; uid: string; tag: string; a: V3; b: V3; width: number; spacing: number; tiers: number[]; column: string; beam: string; strut: string; brace: string; braced: boolean; area: number }
/** A free-standing platform (0.3.8): plan corners a, b at grade, floor (top of grating) at el. */
export interface Deck { id: number; uid: string; tag: string; a: V3; b: V3; el: number; leg: string; beam: string; area: number }
/** A straight stair (0.3.8) from its foot a up to its top b. */
export interface Stair { id: number; uid: string; tag: string; a: V3; b: V3; width: number; area: number }
/** Access parts (0.3.8): key, label, icon. */
export const ACCESS: [string, string, string, string][] = [["steel_deck", "Platform", "sdeck", ""], ["steel_stair", "Stair", "sstair", ""]];
/** Structures picked and shown as one: part kind → the selection kind. */
export const STRUCT = ["steel", "rack", "deck", "stair"];
/** The pipe rack's part: key, label, icon, default column section. */
export const RACK: [string, string, string, string] = ["steel_rack", "Pipe rack", "srack", "HEB 300"];
/** The steel parts (0.3.0): part key ("steel_" + role), label, icon, default section. */
export const STEEL: [string, string, string, string][] = [["steel_column", "Column", "scol", "HEB 200"], ["steel_beam", "Beam", "sbeam", "IPE 300"], ["steel_brace", "Brace", "sbrace", "HEA 100"]];
/** A member's role from its part key. */
export const roleOf = (k: string) => k.replace(/^steel_/, "") as MemberRole;
export interface SavedView { name: string; eye: V3; target: V3; colour_by: string; fourd_planned?: boolean; hidden: number[]; isolated: number[] | null; section: [V3, V3] | null }
export interface ListedLine { number: string; nps: string; class: string; rating: number; fluid: string; insulation: number; from: string; to: string; notes: string; uid: string; components: string[] }
export interface Issue { kind: "routing" | "clash" | "open" | "mismatch" | "class" | "number" | "list" | "rule"; text: string; at: V3; line: number; item: number; equip: number; line2?: number; item2?: number }
export interface Out { p: Project; path: string | null; dirty: boolean; undo: boolean; redo: boolean; created: number[]; warnings: string[]; issues: Issue[]; paths: [number, V3[]][] }

/** (0.4.15–16) Datum Plan's 4D file, as the engine reads it against the plant. */
export type State4D = { state: "not_started" | "complete" | "temporary" | "removed" } | { state: "in_progress"; pct: number };
export type Key4D = { type: "equipment" | "line" | "component" | "member" | "rack" | "deck" | "stair"; id: number };
export interface Opened4D { path?: string | null; plan: string; app: string; version: string; status_date: string; tasks: number; objects: number; found: number; warnings: string[]; steps: string[] }
export interface UnderWay4D { uid: number; id: string; name: string; pct: number; objects: number; critical: boolean; keys: Key4D[] }
export interface Found4D { key: Key4D; tag: string; state: State4D | null; links: [string, string, string][] }
export interface View4D { picture: { date: string; planned: boolean; parts: (State4D | null)[]; counts: number[]; under_way: UnderWay4D[]; steps: string[]; found: Found4D[] }; issues: Issue[] }
export interface PartRef { kind: string; line: number; equip: number; item: number; seg: number; nps: string; t0: number; t1: number; lo: V3; hi: V3 }
export interface PortRef { p: V3; d: V3; nps: string; kind: "nozzle" | "end" | "branch"; equip: number; tag: string; line: number; item: number; used: boolean; branch: number }
export interface Scene { pos: string; nor: string; idx: string; parts: PartRef[]; ins_pos: string; ins_nor: string; ins_idx: string; ports: PortRef[]; triangles: number }

export interface PipeRow { nps: string; dn: number; od: number; schedule: string; wall: number; source: string }
export interface BranchRule { header_min?: string | null; header_max?: string | null; branch?: string | null; branch_min?: string | null; branch_max?: string | null; fitting: string }
export interface PipeClass { branches?: BranchRule[]; name: string; description: string; material: string; ratings: number[]; sizes: string[]; schedules: [string, string][]; elbow: string; components: { kind: string; min: string | null; max: string | null }[]; source: string }
export interface Catalogue { pipes: PipeRow[]; fittings: any[]; flanges: any[]; valves: any[]; tees: { nps: string; nps_branch: string; c: number; m: number; source: string }[]; reducers: { nps: string; nps_small: string; h: number; source: string }[]; olets: { kind: string; same: boolean; nps_branch: string; height: number; base_od: number; top_od: number; weight_lb: number | null; source: string }[]; weights: WeightRow[]; templates: Template[]; steel: SteelRow[]; classes: PipeClass[]; packs: string[]; warnings: string[] }
export interface Template { name: string; equip: Equipment; origin: string }
/** Variants (0.4.6): per kind, its variants as [code, name]; the first is the default. */
export interface CatalogueOut { own?: string[]; base?: string[]; cat: Catalogue; fields: [EquipKind, string, [string, string][]][]; variants?: [EquipKind, [string, string][]][] }

export interface LineRow { id: number; number: string; from: string; to: string; nps: string; class: string; rating: number; fluid: string; insulation: number; length: number; fall: number; components: number; weight: number; unweighed: number }
export interface NozzleRow { tag: string; nps: string; rating: number; facing: string; service: string; at: V3; dir: V3; line: string }
export interface EquipRow { id: number; tag: string; kind: string; at: V3; rot: number; sizes: [string, number][]; data: [string, string][]; nozzles: NozzleRow[] }
export interface MtoRow { line: string; group: string; what: string; nps: string; qty: number; unit: string; unit_kg: number | null; kg: number | null; est: boolean }
export interface WeightRow { kind: string; nps: string; nps_small: string; wall: string; rating: number; kg: number; source: string }
export interface ValveRow { line_id: number; item: number; tag: string; kind: string; nps: string; rating: number; line: string; at: V3; stem: string; actuator: string }
export interface Lists { lines: LineRow[]; equipment: EquipRow[]; mto: MtoRow[]; valves: ValveRow[]; steel: SteelTake[] }
/** The steel take-off (0.3.9): rolled sections by section. */
export interface SteelTake { section: string; family: string; count: number; length: number; kg_m: number | null; kg: number | null; from: string }

export interface Example { id: string; name: string; what: string }
export interface Shown { q: string; label: string; factor: number; offset: number; dim?: number[] }
export interface Typed { sym: string; factor: number; offset: number; dim: number[] }
export interface Options {
  autosave: number; beta: boolean; theme: string; openLast: boolean; units: "SI" | "US"; lod: number; clearance: number; labels: boolean;
  paper: string; landscape: boolean; company: string; packs: string[];
}

/** Flange pressure classes. */
export const RATINGS = [150, 300, 600, 900, 1500, 2500];

/** Nominal sizes in order. */
export const NPS = ["1/2", "3/4", "1", "1-1/4", "1-1/2", "2", "2-1/2", "3", "3-1/2", "4", "5", "6", "8", "10", "12", "14", "16", "18", "20", "22", "24"];
/** ½" instead of 1/2". */
export const inch = (n: string) => n.replace("1/2", "½").replace("3/4", "¾").replace("1/4", "¼").replace("-", " ") + "\"";

export const ITEMS: [ItemKind, string, string][] = [
  ["gate", "Gate valve", "valve"], ["globe", "Globe valve", "globe"], ["check", "Check valve", "chkvalve"], ["ball", "Ball valve", "ball"], ["butterfly", "Butterfly valve", "butterfly"], ["dbb", "Double block and bleed", "dbb"],
  ["strainer", "Strainer", "strainer"], ["flange_pair", "Flange pair", "flange"], ["tee", "Tee (starts a branch)", "tee"], ["reducer", "Reducer", "reducer"], ["cross", "Cross (two branches)", "cross"], ["weldolet", "Weldolet (branch outlet)", "weldolet"], ["sockolet", "Sockolet (small branch)", "sockolet"],
  ["support", "Pipe support", "support"],
];
/** The Parts panel's groups (0.2.12): group, then sub-groups of part kinds (equipment and components). */
export const PART_GROUPS: { g: string; subs: [string, string[]][] }[] = [
  { g: "Equipment", subs: [["Vessels and tanks", ["vertical_vessel", "horizontal_drum", "tank", "sphere", "filter", "agitated"]], ["Columns and heaters", ["column", "heater"]], ["Pumps and compressors", ["pump", "inline_pump", "vertical_pump", "pd_pump", "compressor", "recip_compressor"]], ["Machinery trains, drivers and gearboxes", ["train", "driver", "gearbox"]], ["Heat exchangers", ["exchanger", "kettle", "plate_hx", "air_cooler"]], ["Refrigeration and cooling", ["chiller", "cooling_tower"]], ["Relief valves", ["relief_valve"]], ["Packages", ["package"]]] },
  { g: "Valves", subs: [["Isolation", ["gate", "ball", "butterfly", "dbb"]], ["Regulating", ["globe"]], ["Non-return", ["check"]], ["Strainers", ["strainer"]]] },
  { g: "Fittings", subs: [["In-line", ["flange_pair", "reducer"]], ["Branches", ["tee", "cross", "weldolet", "sockolet"]], ["Supports", ["support"]]] },
  { g: "Steel", subs: [["Members", ["steel_column", "steel_beam", "steel_brace"]], ["Racks", ["steel_rack"]], ["Access", ["steel_deck", "steel_stair"]]] },
];
/** More words each part is found by in the Parts search. */
export const PART_WORDS: Record<string, string> = {
  vertical_vessel: "drum separator knock-out receiver accumulator vessel", horizontal_drum: "vessel separator receiver accumulator", tank: "storage atmospheric api tank",
  column: "tower distillation absorber stripper", pump: "centrifugal rotating machine api 610 overhung oh1 oh2 between bearings bb1 bb2 bb3 bb4 bb5 axially split radially split multistage barrel ring section", exchanger: "heat exchanger cooler heater condenser shell tube",
  sphere: "lpg storage pressure tank ball", filter: "strainer cartridge basket separator", agitated: "reactor mixer agitator stirred tank", heater: "furnace fired heater stack burner",
  inline_pump: "vertical centrifugal rotating machine api 610 in-line oh3 oh4 oh5 oh6 close coupled high speed integral gear", vertical_pump: "api 610 vertically suspended vs1 vs2 vs3 vs4 vs5 vs6 vs7 can turbine wet pit sump line shaft cantilever column", compressor: "centrifugal gas rotating machine blower api 617 barrel horizontally split integrally geared screw api 619", recip_compressor: "piston gas rotating machine api 618 throws balanced opposed pulsation bottle dampener", driver: "electric motor tefc tewac large motor steam turbine gas turbine package driver api 611 api 612 api 616", relief_valve: "relief valve safety valve psv prv pressure relief spring loaded flare overpressure", chiller: "water chiller refrigeration centrifugal screw evaporator condenser chilled water hvac", cooling_tower: "cooling tower induced draught draft cell fan stack basin louvre cooling water", train: "machinery train string compressor train pump train motor gearbox steam turbine gas turbine driven baseplate coupling shaft line", gearbox: "gear box speed increaser reducer parallel shaft epicyclic api 613 api 677", pd_pump: "positive displacement reciprocating plunger screw gear metering dosing diaphragm api 674 api 675 api 676",
  kettle: "reboiler heat exchanger", plate_hx: "gasketed heat exchanger", air_cooler: "fin fan heat exchanger cooler condenser", package: "skid vendor unit dosing injection package lube oil console api 614 seal gas panel api 692 dry gas seal chemical instrument air compressor dryer receiver nitrogen generator psa fuel gas conditioning metering meter run ultrasonic",
  gate: "isolation block on off valve", ball: "isolation quarter turn valve", butterfly: "isolation quarter turn valve", dbb: "isolation double block and bleed dbb two balls bleed monoblock instrument isolation", globe: "regulating throttling control valve", check: "non-return nrv swing valve", strainer: "filter y-strainer",
  steel_column: "steel structure post upright member", steel_beam: "steel structure girder member", steel_brace: "steel structure diagonal bracing member", steel_rack: "pipe rack pipeway bents tiers sleeper steel structure", steel_deck: "platform operating access walkway grating deck", steel_stair: "stair stairs steps access",
  flange_pair: "flange joint spool break", reducer: "concentric eccentric size change", tee: "branch equal reducing", cross: "branch four-way", weldolet: "branch olet outlet", sockolet: "branch olet outlet small bore", support: "rest guide anchor line stop shoe",
};
export const EQUIP: [EquipKind, string, string][] = [
  ["vertical_vessel", "Vertical vessel", "vvessel"], ["horizontal_drum", "Horizontal drum", "drum"], ["tank", "Storage tank", "tank"],
  ["column", "Column", "column"], ["pump", "Centrifugal pump", "pump"], ["exchanger", "Shell-and-tube exchanger", "exchanger"],
  ["sphere", "Spherical tank", "sphere"], ["filter", "Filter vessel", "filterv"], ["agitated", "Agitated vessel", "agitated"], ["heater", "Fired heater", "heater"], ["inline_pump", "Inline pump", "ipump"], ["compressor", "Centrifugal compressor", "compressor"], ["recip_compressor", "Reciprocating compressor", "recip"], ["kettle", "Kettle reboiler", "kettle"], ["plate_hx", "Plate exchanger", "platehx"], ["air_cooler", "Air cooler", "aircooler"], ["package", "Package (skid)", "package"], ["vertical_pump", "Vertical pump", "vpump"], ["driver", "Driver (motor or turbine)", "driver"], ["gearbox", "Gearbox", "gearbox"], ["pd_pump", "Positive-displacement pump", "pdpump"], ["train", "Machinery train", "train"], ["chiller", "Chiller", "chiller"], ["cooling_tower", "Cooling tower", "ctower"], ["relief_valve", "Relief valve (PSV)", "psv"],
];
/** Each equipment type's DEXPI class (as the engine's `EquipKind::class`). */
export const DEXPI: Record<string, string> = { vertical_vessel: "Vessel", horizontal_drum: "Vessel", tank: "Tank", column: "ProcessColumn", pump: "CentrifugalPump", exchanger: "TubularHeatExchanger", sphere: "Vessel", filter: "Filter", agitated: "Vessel", heater: "Furnace", inline_pump: "CentrifugalPump", compressor: "CentrifugalCompressor", recip_compressor: "ReciprocatingCompressor", kettle: "TubularHeatExchanger", plate_hx: "PlateHeatExchanger", air_cooler: "AirCooledHeatExchanger", package: "CustomEquipment", vertical_pump: "CentrifugalPump", driver: "ElectricMotor", gearbox: "Gearbox", pd_pump: "ReciprocatingPump", train: "CustomEquipment", chiller: "CustomEquipment", cooling_tower: "CustomEquipment", relief_valve: "CustomEquipment" };

/** A number typed by a person: "−" and "," are understood; empty or not a number gives null. */
export const parseNum = (s: string): number | null => {
  let t = s.trim().replace(/[−–]/g, "-").replace(/\s/g, "");
  if (!t) return null;
  if (t.includes(",")) t = t.includes(".") || /^-?\d{1,3}(,\d{3})+$/.test(t) ? t.replace(/,/g, "") : t.replace(",", ".");
  const v = Number(t);
  return Number.isFinite(v) ? v : null;
};

/** Numbers for people: up to 4 significant digits, no trailing zeros. */
export const num = (v: number, sig = 4) => {
  if (!isFinite(v)) return v > 0 ? "∞" : v < 0 ? "−∞" : "—";
  if (v === 0) return "0";
  const a = Math.abs(v);
  if (a >= 1e7 || a < 1e-3) return v.toExponential(Math.max(0, sig - 1)).replace(/\.?0+e/, "e").replace("-", "−");
  return String(+v.toPrecision(Math.max(sig, Math.ceil(Math.log10(a + 1))))).replace("-", "−");
};

/** Base64 → typed arrays (the scene's buffers). */
const bytes = (b64: string) => { const s = atob(b64); const u = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) u[i] = s.charCodeAt(i); return u; };
export const f32 = (b64: string) => new Float32Array(bytes(b64).buffer);
export const u32 = (b64: string) => new Uint32Array(bytes(b64).buffer);
