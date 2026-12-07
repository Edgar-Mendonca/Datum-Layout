//! The parametric equipment types (six to 0.2.12, seventeen from 0.2.13): their shapes from datasheet sizes, and their nozzles.
//! Each type's sizes are a few named values (`fields`); nozzles are listed by the designer (new
//! equipment gets typical ones) and drawn as a neck with a weld-neck flange at their face.

use crate::catalogue::Catalogue;
use crate::model::{Dims, EquipKind, Equipment, Nozzle, P3};
use crate::parts::{add, mul, rot_z, sub, Port, Shape};
use serde::Serialize;
use std::f64::consts::TAU;

/// What each size means for a kind: (field key, label). The window shows only these.
pub fn fields(k: EquipKind) -> Vec<(&'static str, &'static str)> {
    match k {
        EquipKind::VerticalVessel => vec![("d", "Diameter"), ("h", "Height, tangent to tangent"), ("elev", "Bottom tangent above base (skirt)")],
        EquipKind::Column => vec![("d", "Diameter"), ("h", "Height, tangent to tangent"), ("elev", "Bottom tangent above base (skirt)")],
        EquipKind::HorizontalDrum => vec![("d", "Diameter"), ("l", "Length, tangent to tangent"), ("elev", "Centreline elevation above base")],
        EquipKind::Tank => vec![("d", "Diameter"), ("h", "Shell height")],
        EquipKind::Pump => vec![("d", "Casing diameter"), ("h", "Shaft centreline above base"), ("l", "Baseplate length"), ("w", "Baseplate width"), ("d2", "Motor diameter"), ("l2", "Motor length")],
        EquipKind::Exchanger => vec![("d", "Shell diameter"), ("l", "Shell length"), ("l2", "Channel length"), ("elev", "Centreline elevation above base")],
        EquipKind::Sphere => vec![("d", "Diameter"), ("elev", "Centre above base")],
        EquipKind::Filter => vec![("d", "Diameter"), ("h", "Height, tangent to tangent"), ("elev", "Bottom tangent above base (legs)")],
        EquipKind::Agitated => vec![("d", "Diameter"), ("h", "Height, tangent to tangent"), ("elev", "Bottom tangent above base"), ("d2", "Drive diameter"), ("l2", "Drive height")],
        EquipKind::Heater => vec![("l", "Radiant box length"), ("w", "Radiant box width"), ("h", "Radiant box height"), ("d", "Stack diameter"), ("l2", "Stack height")],
        EquipKind::InlinePump => vec![("d", "Casing diameter"), ("h", "Pipe centreline above base"), ("d2", "Motor diameter"), ("l2", "Motor length")],
        EquipKind::Compressor => vec![("d", "Casing diameter"), ("h", "Shaft centreline above base"), ("l", "Baseplate length"), ("w", "Baseplate width"), ("d2", "Driver diameter"), ("l2", "Driver length")],
        EquipKind::RecipCompressor => vec![("l", "Frame length"), ("w", "Frame width"), ("h", "Frame height"), ("d", "Cylinder diameter"), ("d2", "Motor diameter"), ("l2", "Motor length")],
        EquipKind::Kettle => vec![("d", "Bundle (channel) diameter"), ("d2", "Kettle diameter"), ("l", "Kettle length"), ("l2", "Channel length"), ("elev", "Channel centreline above base")],
        EquipKind::PlateHx => vec![("l", "Frame length"), ("w", "Frame width"), ("h", "Frame height")],
        EquipKind::AirCooler => vec![("l", "Tube length"), ("w", "Bay width"), ("h", "Bundle above base"), ("d", "Fan diameter")],
        EquipKind::Package => vec![("l", "Skid length"), ("w", "Skid width"), ("h", "Height")],
        EquipKind::Driver => vec![("d", "Body diameter (a gas turbine: exhaust stack)"), ("l", "Length"), ("h", "Shaft centreline above base"), ("w", "Base width")],
        EquipKind::Gearbox => vec![("l", "Length"), ("w", "Width"), ("h", "Input shaft centreline above base"), ("d", "Output shaft offset above input")],
        EquipKind::PdPump => vec![("l", "Baseplate length"), ("w", "Baseplate width"), ("h", "Shaft centreline above base"), ("d", "Pump end size"), ("d2", "Motor diameter"), ("l2", "Motor length")],
        EquipKind::ReliefValve => vec![("elev", "Inlet face above base"), ("h", "Inlet face to outlet centreline"), ("l", "Outlet face from the valve's centreline"), ("d", "Body diameter")],
        EquipKind::Chiller => vec![("l", "Shell length"), ("w", "Width"), ("h", "Height"), ("d", "Shell diameter")],
        EquipKind::CoolingTower => vec![("l", "Cell length"), ("w", "Cell width"), ("h", "Fan deck height"), ("d", "Fan stack diameter")],
        EquipKind::Train => vec![("d", "Driven casing diameter"), ("l", "Driven casing length"), ("w", "Baseplate width")],
        EquipKind::VerticalPump => vec![("d", "Bowl diameter"), ("h", "Discharge centreline above base"), ("elev", "Setting depth below base"), ("w", "Discharge head width"), ("d2", "Motor diameter"), ("l2", "Motor length")],
    }
}

/// A kind's variants (0.4.6): code and name; the first is the kind's default. A pump's are its
/// API 610 types.
pub fn variants(k: EquipKind) -> Vec<(&'static str, &'static str)> {
    match k {
        EquipKind::Pump => vec![
            ("OH2", "OH2 · overhung, centreline mounted"), ("OH1", "OH1 · overhung, foot mounted"),
            ("BB1", "BB1 · between bearings, axially split, 1–2 stage"), ("BB2", "BB2 · between bearings, radially split, 1–2 stage"),
            ("BB3", "BB3 · between bearings, axially split, multistage"), ("BB4", "BB4 · between bearings, ring section multistage"),
            ("BB5", "BB5 · between bearings, barrel (double casing)"),
        ],
        EquipKind::InlinePump => vec![
            ("OH3", "OH3 · vertical in-line, bearing frame"), ("OH4", "OH4 · vertical in-line, rigidly coupled"),
            ("OH5", "OH5 · vertical in-line, close coupled"), ("OH6", "OH6 · high speed, integral gear"),
        ],
        EquipKind::Compressor => vec![
            ("split", "Centrifugal, horizontally split (API 617)"), ("barrel", "Centrifugal, barrel (radially split)"),
            ("geared", "Integrally geared, four stages"), ("screw", "Screw (API 619)"),
        ],
        EquipKind::RecipCompressor => vec![("2", "Two throws, balanced opposed (API 618)"), ("4", "Four throws, with pulsation bottles"), ("6", "Six throws, with pulsation bottles")],
        EquipKind::Driver => vec![
            ("motor", "Electric motor, small (totally enclosed, fan cooled)"), ("motor_large", "Electric motor, large (air-water cooler on top)"),
            ("steam_turbine", "Steam turbine"), ("gas_turbine", "Gas turbine package"),
        ],
        EquipKind::Gearbox => vec![("parallel", "Parallel shaft (API 613)"), ("epicyclic", "Epicyclic (coaxial shafts)")],
        EquipKind::PdPump => vec![
            ("plunger", "Plunger, reciprocating (API 674)"), ("screw", "Screw, twin rotor (API 676)"),
            ("gear", "Gear (API 676)"), ("metering", "Metering, diaphragm (API 675)"),
        ],
        EquipKind::HorizontalDrum => vec![("drum", "Process drum"), ("receiver", "Refrigerant receiver")],
        EquipKind::Exchanger => vec![("shell_tube", "Shell and tube"), ("hairpin", "Hairpin, multitube"), ("double_pipe", "Double pipe")],
        EquipKind::PlateHx => vec![("gasketed", "Gasketed plate and frame"), ("plate_fin", "Plate-fin, brazed aluminium")],
        EquipKind::ReliefValve => vec![
            ("1x2", "1\" inlet × 2\" outlet"), ("1-1/2x2-1/2", "1½\" × 2½\""), ("2x3", "2\" × 3\""), ("3x4", "3\" × 4\""),
            ("4x6", "4\" × 6\""), ("6x8", "6\" × 8\""), ("8x10", "8\" × 10\""),
        ],
        EquipKind::Chiller => vec![("centrifugal", "Centrifugal chiller"), ("screw", "Screw chiller")],
        EquipKind::CoolingTower => vec![("1", "One cell, induced draught"), ("2", "Two cells, induced draught"), ("3", "Three cells, induced draught"), ("4", "Four cells, induced draught")],
        EquipKind::Package => vec![
            ("general", "General package, enclosed"), ("lube_oil", "Lube oil console (API 614)"), ("seal_gas", "Seal gas panel (API 692)"),
            ("dosing", "Chemical dosing skid"), ("inst_air", "Instrument air package"), ("nitrogen", "Nitrogen generator (PSA)"),
            ("fuel_gas", "Fuel gas conditioning skid"), ("metering", "Metering skid"),
        ],
        EquipKind::Train => vec![
            ("motor_comp", "Motor and centrifugal compressor"), ("motor_gb_comp", "Motor, gearbox and centrifugal compressor"),
            ("st_comp", "Steam turbine and centrifugal compressor"), ("gt_gb_comp", "Gas turbine, gearbox and centrifugal compressor"),
            ("motor_gb_pump", "Motor, gearbox and barrel pump (BB5)"), ("st_pump", "Steam turbine and barrel pump (BB5)"),
        ],
        EquipKind::VerticalPump => vec![
            ("VS1", "VS1 · wet pit, diffuser bowls"), ("VS2", "VS2 · wet pit, volute"), ("VS3", "VS3 · wet pit, axial flow"),
            ("VS4", "VS4 · sump pump, line shaft"), ("VS5", "VS5 · sump pump, cantilever"),
            ("VS6", "VS6 · double casing (can), diffuser"), ("VS7", "VS7 · double casing (can), volute"),
        ],
        _ => vec![],
    }
}

/// An item's variant code: its own, or its kind's first.
pub fn variant(e: &Equipment) -> &str {
    if !e.variant.is_empty() { return &e.variant; }
    variants(e.kind).first().map(|v| v.0).unwrap_or("")
}

/// A new item of a kind and variant: typical sizes, nozzles and datasheet lines.
pub fn new_variant(kind: EquipKind, variant: &str, tag: &str) -> Equipment {
    let mut e = new_plain(kind, tag);
    if variants(kind).iter().any(|v| v.0 == variant) { e.variant = variant.into(); }
    // An unknown or empty variant is the kind's first.
    let variant = if variants(kind).iter().any(|v| v.0 == variant) { variant } else { variants(kind).first().map(|v| v.0).unwrap_or("") };
    let n = |tag: &str, nps: &str, pos: P3, dir: P3, service: &str| Nozzle { tag: tag.into(), nps: nps.into(), rating: 300, facing: "RF".into(), pos, dir, proj: 0.2, service: service.into() };
    let data = |v: &[(&str, &str)]| -> Vec<(String, String)> { v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
    match (kind, variant) {
        (EquipKind::Pump, "BB1" | "BB2" | "BB3" | "BB4" | "BB5") => {
            let multi = matches!(variant, "BB3" | "BB4" | "BB5");
            let d = Dims { d: if multi { 0.6 } else { 0.75 }, h: 0.85, l: if multi { 4.2 } else { 3.6 }, w: 1.2, d2: 0.8, l2: 1.5, elev: 0.0 };
            let (xc, lc) = bb_casing(&d, variant);
            let r = d.d / 2.0;
            e.nozzles = match variant {
                // Side suction and side discharge, from opposite sides.
                "BB1" | "BB3" => vec![n("S", "8", [xc - lc * 0.3, -(r + 0.25), d.h - r * 0.3], [0.0, -1.0, 0.0], "Suction"), n("D", "6", [xc + lc * 0.3, r + 0.25, d.h - r * 0.3], [0.0, 1.0, 0.0], "Discharge")],
                // Top suction and top discharge.
                _ => { let top = d.h + r * if variant == "BB5" { 1.15 } else { 1.0 } + 0.25; vec![n("S", "8", [xc - lc * 0.3, 0.0, top], [0.0, 0.0, 1.0], "Suction"), n("D", "6", [xc + lc * 0.3, 0.0, top], [0.0, 0.0, 1.0], "Discharge")] }
            };
            e.data = vec![("API 610 type".into(), variant.into()), ("Flow".into(), "250 m³/h".into()), ("Differential head".into(), if multi { "900 m" } else { "120 m" }.into()), ("Driver".into(), if multi { "1.5 MW motor" } else { "250 kW motor" }.into())];
            e.dims = d;
        }
        (EquipKind::Pump, v) => { e.data.insert(0, ("API 610 type".into(), if v.is_empty() { "OH2" } else { v }.into())); }
        (EquipKind::InlinePump, v) => { e.data.insert(0, ("API 610 type".into(), if v.is_empty() { "OH3" } else { v }.into())); }
        (EquipKind::Compressor, "barrel") => {
            let d = &e.dims;
            let xc = -d.l / 2.0 + d.d * 0.9;
            let top = d.h + d.d / 2.0 * 1.08 + 0.2;
            e.nozzles = vec![n("S", "12", [xc - d.d * 0.25, 0.0, top], [0.0, 0.0, 1.0], "Suction"), n("D", "10", [xc + d.d * 0.25, 0.0, top], [0.0, 0.0, 1.0], "Discharge")];
            e.data = data(&[("Type", "Barrel, radially split"), ("Flow", "40 000 m³/h at suction"), ("Discharge pressure", "150 bar"), ("Driver", "8 MW motor")]);
        }
        (EquipKind::Compressor, "geared") => {
            let d = &e.dims;
            let xc = -d.l / 2.0 + d.d * 0.9;
            let (vx, vy, vz, vr) = (d.d * 0.45 + 0.15, d.d * 0.3, d.h + d.d * 0.55, d.d * 0.3);
            e.nozzles = vec![n("S", "12", [xc - vx, -vy, vz + vr + 0.25], [0.0, 0.0, 1.0], "Suction (stage 1)"), n("D", "6", [xc + vx, vy, vz + vr + 0.25], [0.0, 0.0, 1.0], "Discharge (stage 4)")];
            e.data = data(&[("Type", "Integrally geared, four stages"), ("Flow", "20 000 Nm³/h"), ("Pressure ratio", "9"), ("Driver", "3 MW motor")]);
        }
        (EquipKind::Compressor, "screw") => {
            let d = &e.dims;
            let xc = -d.l / 2.0 + d.d * 0.9;
            let r = d.d / 2.0;
            e.nozzles = vec![n("S", "10", [xc - d.d * 0.3, 0.0, d.h + r * 0.6 + r * 0.45 + 0.2], [0.0, 0.0, 1.0], "Suction"), n("D", "8", [xc + d.d * 0.3, -(r * 1.05 + 0.25), d.h - r * 0.2], [0.0, -1.0, 0.0], "Discharge")];
            e.data = data(&[("Type", "Screw, oil free"), ("Flow", "6 000 Nm³/h"), ("Discharge pressure", "10 bar"), ("Driver", "800 kW motor")]);
        }
        (EquipKind::RecipCompressor, "4" | "6") => {
            let throws = if variant == "4" { 2 } else { 3 };
            let xmax = (throws as f64 - 1.0) / 2.0 * 0.95;
            e.dims.l = (xmax + 0.5) * 4.0;
            let d = &e.dims;
            let zc = d.h * 0.75;
            let (yb, rb) = (d.w / 2.0 + 0.7, d.d * 0.4);
            let zs = zc + d.d / 2.0 + 0.45;
            let zd = zc - d.d / 2.0 - 0.4;
            e.nozzles = vec![n("S", "8", [0.0, yb, zs + rb + 0.25], [0.0, 0.0, 1.0], "Suction"), n("D", "6", [0.0, -(yb + rb + 0.25), zd], [0.0, -1.0, 0.0], "Discharge")];
            e.data = data(&[("Throws", variant), ("Flow", "4 000 Nm³/h"), ("Stages", "2"), ("Driver", "1.2 MW motor")]);
        }
        (EquipKind::Driver, v) => {
            let (d, noz, dat): (Dims, Vec<Nozzle>, Vec<(String, String)>) = match v {
                "motor_large" => {
                    let d = Dims { d: 1.4, l: 2.6, h: 1.2, w: 1.8, ..Dims::default() };
                    let (yc, zc) = (d.d * 0.45 + 0.2, d.h + d.d / 2.0 + d.d * 0.3);
                    (d.clone(), vec![n("CWS", "3", [-d.l * 0.2, yc, zc], [0.0, 1.0, 0.0], "Cooling water in"), n("CWR", "3", [d.l * 0.2, yc, zc], [0.0, 1.0, 0.0], "Cooling water out")],
                     data(&[("Type", "Electric motor, air-water cooled"), ("Power", "8 MW"), ("Voltage", "11 kV"), ("Speed", "1490 rpm")]))
                }
                "steam_turbine" => {
                    let d = Dims { d: 1.2, l: 3.0, h: 1.2, w: 1.6, ..Dims::default() };
                    (d.clone(), vec![n("SI", "6", [-d.l / 2.0 + 0.8, -0.1, d.h + d.d * 0.35 + 0.5 + 0.2], [0.0, 0.0, 1.0], "Steam in"), n("SE", "16", [d.l / 2.0 - 0.6, 0.0, d.h + d.d / 2.0 + 0.2], [0.0, 0.0, 1.0], "Exhaust")],
                     data(&[("Type", "Steam turbine, back pressure"), ("Power", "2.5 MW"), ("Inlet steam", "40 bar, 400 °C"), ("Exhaust", "4 bar")]))
                }
                "gas_turbine" => {
                    let d = Dims { d: 1.8, l: 12.0, h: 2.0, w: 3.2, ..Dims::default() };
                    (d.clone(), vec![n("FG", "3", [0.0, -(d.w * 0.45 + 0.2), 1.0], [0.0, -1.0, 0.0], "Fuel gas")],
                     data(&[("Type", "Gas turbine package"), ("Power", "25 MW (ISO)"), ("Fuel", "Natural gas")]))
                }
                _ => {
                    let d = Dims { d: 0.5, l: 0.9, h: 0.5, w: 0.6, ..Dims::default() };
                    (d, vec![], data(&[("Type", "Electric motor, TEFC"), ("Power", "75 kW"), ("Voltage", "400 V"), ("Speed", "2970 rpm")]))
                }
            };
            e.dims = d;
            e.nozzles = noz;
            e.data = dat;
        }
        (EquipKind::Gearbox, v) => {
            let d = Dims { l: 1.2, w: 1.0, h: 1.0, d: if v == "epicyclic" { 0.0 } else { 0.45 }, ..Dims::default() };
            e.nozzles = gear_nozzles(&d, v);
            e.data = data(&[("Type", if v == "epicyclic" { "Epicyclic" } else { "Parallel shaft" }), ("Ratio", "3.2"), ("Rated power", "2 MW")]);
            e.dims = d;
        }
        (EquipKind::PdPump, v) => {
            let d = match v {
                "screw" => Dims { l: 2.4, w: 0.8, h: 0.6, d: 0.4, d2: 0.45, l2: 0.8, elev: 0.0 },
                "gear" => Dims { l: 1.2, w: 0.5, h: 0.45, d: 0.25, d2: 0.3, l2: 0.5, elev: 0.0 },
                "metering" => Dims { l: 1.0, w: 0.6, h: 0.6, d: 0.25, d2: 0.25, l2: 0.4, elev: 0.0 },
                _ => Dims { l: 2.6, w: 1.0, h: 0.6, d: 0.35, d2: 0.45, l2: 0.8, elev: 0.0 },
            };
            let x0 = pd_pump_end(&d, v);
            let (s, dn) = match v { "screw" => ("6", "4"), "gear" => ("2", "1-1/2"), "metering" => ("1/2", "1/2"), _ => ("3", "2") };
            e.nozzles = match v {
                "metering" => { let yh = d.w * 0.4 + 0.1; vec![n("S", s, [x0 - d.d / 2.0 - 0.25, -yh, d.h], [-1.0, 0.0, 0.0], "Suction"), n("D", dn, [x0, -yh, d.h + d.d / 2.0 + 0.25], [0.0, 0.0, 1.0], "Discharge")] }
                "gear" => vec![n("S", s, [x0, -(d.d * 0.6 + 0.2), d.h], [0.0, -1.0, 0.0], "Suction"), n("D", dn, [x0, d.d * 0.6 + 0.2, d.h], [0.0, 1.0, 0.0], "Discharge")],
                _ => vec![n("S", s, [x0, -(d.d * 0.6 + 0.25), d.h - d.d * 0.2], [0.0, -1.0, 0.0], "Suction"), n("D", dn, [x0, 0.0, d.h + d.d * 0.6 + 0.25], [0.0, 0.0, 1.0], "Discharge")],
            };
            e.data = data(&[("Type", variants(EquipKind::PdPump).iter().find(|x| x.0 == v).map(|x| x.1).unwrap_or("")), ("Flow", match v { "metering" => "50 l/h", "gear" => "5 m³/h", "screw" => "60 m³/h", _ => "12 m³/h" }), ("Discharge pressure", match v { "plunger" => "250 bar", "metering" => "40 bar", _ => "16 bar" })]);
            e.dims = d;
        }
        (EquipKind::Train, v) => {
            let pump = v.ends_with("pump");
            e.dims = Dims { d: if pump { 0.7 } else { 1.4 }, l: if pump { 1.8 } else { 2.0 }, ..Dims::default() };
            let t = train(&e.dims, v, e.dims.w);
            e.dims.w = t.w;
            let r = e.dims.d / 2.0;
            let top = t.hs + r * if pump { 1.08 } else { 1.0 } + 0.3;
            let (s, dn) = if pump { ("8", "6") } else { ("16", "12") };
            e.nozzles = vec![n("S", s, [t.xc - t.lc * 0.25, 0.0, top], [0.0, 0.0, 1.0], "Suction"), n("D", dn, [t.xc + t.lc * 0.25, 0.0, top], [0.0, 0.0, 1.0], "Discharge")];
            // The driver's connections, and the gearbox's (turned end for end).
            for m in &t.drv.nozzles { let mut m = m.clone(); m.pos = add(m.pos, [t.xd, 0.0, t.zd]); e.nozzles.push(m); }
            if let Some((g, xg, zg)) = &t.gb {
                for m in &g.nozzles { let mut m = m.clone(); m.pos = add(rot_z(m.pos, 180.0), [*xg, 0.0, *zg]); m.dir = rot_z(m.dir, 180.0); e.nozzles.push(m); }
            }
            let name = variants(EquipKind::Train).iter().find(|x| x.0 == v).map(|x| x.1).unwrap_or("");
            let drv = t.drv.data.iter().find(|x| x.0 == "Type").map(|x| x.1.clone()).unwrap_or_default();
            e.data = vec![("Type".into(), name.into()), ("Driver".into(), drv), ("Gearbox".into(), if t.gb.is_some() { "Parallel shaft, speed increaser" } else { "None, direct coupled" }.into()),
                ("Driven".into(), if pump { "Barrel pump, multistage (BB5)" } else { "Centrifugal compressor" }.into()),
                ("Power".into(), match v { "gt_gb_comp" => "25 MW", "motor_comp" | "motor_gb_comp" => "8 MW", "st_comp" => "2.5 MW", _ => "2 MW" }.into())];
        }
        (EquipKind::HorizontalDrum, "receiver") => {
            let d = Dims { d: 1.0, l: 3.5, elev: 1.2, ..Dims::default() };
            let (top, bot) = (d.elev + d.d / 2.0 + 0.2, d.elev - d.d / 2.0 - 0.2);
            e.nozzles = vec![n("N1", "3", [-d.l / 2.0 + 0.5, 0.0, top], [0.0, 0.0, 1.0], "Liquid in"), n("N2", "2", [d.l / 2.0 - 0.5, 0.0, bot], [0.0, 0.0, -1.0], "Liquid out"),
                n("N3", "1", [-0.4, 0.0, top], [0.0, 0.0, 1.0], "Equaliser"), n("PSV", "1", [0.4, 0.0, top], [0.0, 0.0, 1.0], "Relief valves")];
            e.data = data(&[("Type", "Refrigerant receiver"), ("Refrigerant", "Ammonia (R-717)"), ("Volume", "2.5 m³"), ("Design pressure", "21 bar")]);
            e.dims = d;
        }
        (EquipKind::Exchanger, "hairpin" | "double_pipe") => {
            let dp = variant == "double_pipe";
            let d = if dp { Dims { d: 0.17, l: 6.0, l2: 0.3, elev: 0.7, ..Dims::default() } } else { Dims { d: 0.4, l: 6.0, l2: 0.6, elev: 0.9, ..Dims::default() } };
            let (z1, z2) = hairpin_legs(&d);
            let r = d.d / 2.0;
            let x0 = -d.l / 2.0;
            let (s, t) = if dp { ("2", "1-1/2") } else { ("6", "4") };
            e.nozzles = vec![n("N1", s, [x0 + 0.4, 0.0, z2 + r + 0.2], [0.0, 0.0, 1.0], "Shell in"), n("N2", s, [x0 + 0.4, 0.0, z1 - r - 0.2], [0.0, 0.0, -1.0], "Shell out"),
                n("N3", t, [x0 - 0.45, 0.0, z2], [-1.0, 0.0, 0.0], "Tube in"), n("N4", t, [x0 - 0.45, 0.0, z1], [-1.0, 0.0, 0.0], "Tube out")];
            e.data = data(&[("Type", if dp { "Double pipe" } else { "Hairpin, multitube" }), ("Duty", if dp { "60 kW" } else { "400 kW" }), ("Area", if dp { "3 m²" } else { "25 m²" }), ("Shell side design", "40 bar, 250 °C")]);
            e.dims = d;
        }
        (EquipKind::PlateHx, "plate_fin") => {
            let d = Dims { l: 1.2, w: 1.1, h: 4.5, ..Dims::default() };
            let (xh, zb, zt, yn) = plate_fin_headers(&d);
            e.nozzles = vec![n("N1", "6", [-xh, yn, zt], [0.0, 1.0, 0.0], "Hot in"), n("N2", "6", [-xh, -yn, zb], [0.0, -1.0, 0.0], "Hot out"),
                n("N3", "6", [xh, -yn, zb], [0.0, -1.0, 0.0], "Cold in"), n("N4", "6", [xh, yn, zt], [0.0, 1.0, 0.0], "Cold out")];
            e.data = data(&[("Type", "Plate-fin, brazed aluminium"), ("Streams", "2"), ("Duty", "5 MW"), ("Design", "60 bar, 65 °C to -195 °C")]);
            e.dims = d;
        }
        (EquipKind::ReliefValve, v) => {
            let (a, b) = v.split_once('x').unwrap_or(("1", "2"));
            let d = psv_dims(a, b);
            e.nozzles = vec![n("IN", a, [0.0, 0.0, d.elev], [0.0, 0.0, -1.0], "Inlet"), n("OUT", b, [d.l, 0.0, d.elev + d.h], [1.0, 0.0, 0.0], "Outlet")];
            for m in &mut e.nozzles { m.proj = 0.08; }
            e.data = vec![("Type".into(), "Spring loaded, conventional".into()), ("Size".into(), format!("{a}\" × {b}\"")), ("Set pressure".into(), "10 barg".into()), ("Discharge to".into(), "Flare header".into())];
            e.dims = d;
        }
        (EquipKind::Chiller, v) => {
            let d = Dims { l: 4.5, w: 1.8, h: 2.4, d: 0.7, ..Dims::default() };
            let r = d.d / 2.0;
            let (xw, zc) = (-(d.l * 0.45 + 0.12 + 0.25), 0.3 + r);
            e.nozzles = vec![n("CHR", "6", [xw, -d.w * 0.22, zc + r * 0.45], [-1.0, 0.0, 0.0], "Chilled water return"), n("CHS", "6", [xw, -d.w * 0.22, zc - r * 0.35], [-1.0, 0.0, 0.0], "Chilled water supply"),
                n("CWS", "8", [xw, d.w * 0.22, zc - r * 0.35], [-1.0, 0.0, 0.0], "Cooling water in"), n("CWR", "8", [xw, d.w * 0.22, zc + r * 0.45], [-1.0, 0.0, 0.0], "Cooling water out")];
            e.data = data(&[("Type", if v == "screw" { "Screw chiller" } else { "Centrifugal chiller" }), ("Capacity", if v == "screw" { "800 kW" } else { "2 000 kW" }), ("Chilled water", "12 °C in, 7 °C out"), ("Refrigerant", "R-1234ze")]);
            e.dims = d;
        }
        (EquipKind::CoolingTower, v) => {
            let cells: f64 = v.parse().unwrap_or(1.0);
            let d = Dims { l: 6.0, w: 6.0, h: 6.0, d: 4.5, ..Dims::default() };
            let xe = cells * d.l / 2.0;
            e.nozzles = vec![n("HW", "20", [-(xe + 0.6), 0.0, 1.0], [0.0, 0.0, -1.0], "Hot water in"), n("CW", "24", [xe + 0.2 + 0.25, 0.0, 0.5], [1.0, 0.0, 0.0], "Cold water out"),
                n("MU", "3", [xe * 0.5, -(d.w / 2.0 + 0.2 + 0.25), 0.7], [0.0, -1.0, 0.0], "Make-up water"), n("BD", "2", [-xe * 0.5, -(d.w / 2.0 + 0.2 + 0.25), 0.5], [0.0, -1.0, 0.0], "Blowdown")];
            let name = variants(EquipKind::CoolingTower).iter().find(|x| x.0 == v).map(|x| x.1).unwrap_or("");
            e.data = vec![("Type".into(), name.into()), ("Duty".into(), format!("{} MW", 12.0 * cells)), ("Water".into(), "38 °C in, 28 °C out".into()), ("Fans".into(), format!("{} × 110 kW", cells))];
            e.dims = d;
        }
        (EquipKind::Package, v) if v != "general" => {
            let zt = 0.22;
            let (d, noz, dat): (Dims, Vec<Nozzle>, Vec<(&str, &str)>) = match v {
                "lube_oil" => {
                    let d = Dims { l: 5.0, w: 2.4, h: 2.2, ..Dims::default() };
                    let yw = -(d.w / 2.0 + 0.2);
                    (d.clone(), vec![n("LOS", "3", [d.l / 2.0 + 0.2, 0.0, zt + 0.5], [1.0, 0.0, 0.0], "Lube oil supply"), n("LOR", "4", [-(d.l / 2.0 + 0.2), 0.0, zt + 1.0], [-1.0, 0.0, 0.0], "Lube oil return"),
                        n("CWS", "2", [d.l * 0.08, yw, zt + 0.9], [0.0, -1.0, 0.0], "Cooling water in"), n("CWR", "2", [d.l * 0.26, yw, zt + 0.9], [0.0, -1.0, 0.0], "Cooling water out")],
                     vec![("Flow", "600 l/min"), ("Reservoir", "6 m³"), ("Pumps", "Main and standby, motor driven"), ("Coolers and filters", "Twin, with transfer valves")])
                }
                "seal_gas" => {
                    let d = Dims { l: 2.0, w: 1.0, h: 2.2, ..Dims::default() };
                    (d.clone(), vec![n("SGS", "1", [-(d.l / 2.0 + 0.2), -0.25, zt + 0.5], [-1.0, 0.0, 0.0], "Seal gas supply"), n("SGO", "1", [d.l / 2.0 + 0.2, -0.25, zt + 1.5], [1.0, 0.0, 0.0], "To the seals"),
                        n("V", "1", [0.0, 0.0, d.h + 0.25], [0.0, 0.0, 1.0], "Vent to flare")],
                     vec![("Seals", "Tandem dry gas seals"), ("Filters", "Twin, 3 µm"), ("Supply", "Process gas, with booster")])
                }
                "dosing" => {
                    let d = Dims { l: 3.0, w: 2.0, h: 2.2, ..Dims::default() };
                    let (xt, rt) = (-d.l * 0.25, (d.w * 0.35).min(0.7));
                    (d.clone(), vec![n("F", "2", [xt + rt * 0.5, 0.0, d.h - 0.4 + rt * 0.25 + 0.2], [0.0, 0.0, 1.0], "Chemical fill"), n("D", "1/2", [d.l / 2.0 + 0.2, 0.0, zt + 0.4], [1.0, 0.0, 0.0], "Injection")],
                     vec![("Chemical", "Corrosion inhibitor"), ("Tank", "1.5 m³"), ("Pumps", "Two metering, 25 l/h")])
                }
                "inst_air" => {
                    let d = Dims { l: 6.0, w: 2.5, h: 2.5, ..Dims::default() };
                    (d.clone(), vec![n("IA", "2", [d.l * 0.32 + 0.75, 0.0, zt + 1.0], [1.0, 0.0, 0.0], "Instrument air"), n("CD", "1", [d.l * 0.32, -(0.75), zt + 0.4], [0.0, -1.0, 0.0], "Condensate drain")],
                     vec![("Flow", "600 Nm³/h"), ("Pressure", "8 bar"), ("Dew point", "-40 °C"), ("Compressor", "Oil-free screw, two off")])
                }
                "nitrogen" => {
                    let d = Dims { l: 5.0, w: 2.4, h: 3.0, ..Dims::default() };
                    (d.clone(), vec![n("AIR", "2", [-(d.l / 2.0 + 0.2), 0.0, zt + 0.6], [-1.0, 0.0, 0.0], "Air in"), n("N2", "2", [d.l * 0.25 + 0.8, 0.0, zt + 1.2], [1.0, 0.0, 0.0], "Nitrogen out"),
                        n("V", "3", [-d.l * 0.25, 0.0, d.h + 0.2], [0.0, 0.0, 1.0], "Vent")],
                     vec![("Flow", "200 Nm³/h"), ("Purity", "99.5 %"), ("Process", "Pressure swing adsorption, two towers")])
                }
                "fuel_gas" => {
                    let d = Dims { l: 6.0, w: 2.5, h: 3.0, ..Dims::default() };
                    let zh = zt + 0.8;
                    (d.clone(), vec![n("FGI", "6", [-d.l * 0.3 - 0.75, 0.0, zt + 1.5], [-1.0, 0.0, 0.0], "Fuel gas in"), n("FGO", "6", [d.l / 2.0 + 0.2, 0.0, zh], [1.0, 0.0, 0.0], "Fuel gas out"),
                        n("CD", "2", [-d.l * 0.3, -0.75, zt + 0.4], [0.0, -1.0, 0.0], "Liquid drain"), n("HMS", "3", [d.l * 0.2, 0.0, zh + 0.55], [0.0, 0.0, 1.0], "Heating medium in"), n("HMR", "3", [d.l * 0.38, 0.0, zh + 0.55], [0.0, 0.0, 1.0], "Heating medium out")],
                     vec![("Flow", "20 000 Sm³/h"), ("Steps", "Knock-out drum, filter-coalescers, superheater"), ("Outlet", "25 bar, 20 °C above dew point")])
                }
                _ => {
                    let d = Dims { l: 8.0, w: 2.5, h: 2.0, ..Dims::default() };
                    let (xh, zh) = (d.l / 2.0 - 0.6, zt + 0.8);
                    (d.clone(), vec![n("IN", "8", [-xh, -(d.w * 0.4 + 0.25), zh], [0.0, -1.0, 0.0], "Inlet"), n("OUT", "8", [xh, d.w * 0.4 + 0.25, zh], [0.0, 1.0, 0.0], "Outlet")],
                     vec![("Meter runs", "Two, duty and standby"), ("Meters", "Ultrasonic"), ("Flow", "300 000 Sm³/h")])
                }
            };
            e.dims = d;
            e.nozzles = noz;
            let name = variants(EquipKind::Package).iter().find(|x| x.0 == v).map(|x| x.1).unwrap_or("");
            e.data = std::iter::once(("Type".to_string(), name.to_string())).chain(dat.iter().map(|(a, b)| (a.to_string(), b.to_string()))).collect();
        }
        (EquipKind::VerticalPump, v) => {
            let can = matches!(v, "VS6" | "VS7");
            let d = Dims { d: 0.5, h: 1.0, elev: if can { 4.0 } else { 6.0 }, w: 0.9, d2: 0.7, l2: 1.3, l: 0.0 };
            let hx = d.w * 0.4;
            e.nozzles = vec![n("D", "8", [hx + 0.25, 0.0, d.h], [1.0, 0.0, 0.0], "Discharge")];
            if can { e.nozzles.push(n("S", "10", [-(hx + 0.25), 0.0, d.h * 0.55], [-1.0, 0.0, 0.0], "Suction")); }
            e.data = vec![("API 610 type".into(), if v.is_empty() { "VS1" } else { v }.into()), ("Flow".into(), "400 m³/h".into()), ("Differential head".into(), "60 m".into()), ("Motor".into(), "110 kW".into())];
            e.dims = d;
        }
        _ => {}
    }
    e
}

/// A relief valve's sizes from its inlet and outlet (0.4.11): proportions grown with the size,
/// for the picture (a rule of thumb, not a table); the inlet face 3 m above its base.
fn psv_dims(a: &str, b: &str) -> Dims {
    let ia = crate::catalogue::nps_inches(a).unwrap_or(1.0);
    let ib = crate::catalogue::nps_inches(b).unwrap_or(2.0);
    Dims { elev: 3.0, h: 0.07 + 0.028 * ia, l: 0.06 + 0.027 * ib, d: 0.05 + 0.04 * ia, ..Dims::default() }
}

/// A hairpin's two legs: the lower and upper centrelines.
fn hairpin_legs(d: &Dims) -> (f64, f64) { (d.elev, d.elev + d.d * 1.8 + 0.1) }

/// A plate-fin core's headers: across its width on each end face, near the top and the bottom;
/// their x, their heights, and where their nozzles face out.
fn plate_fin_headers(d: &Dims) -> (f64, f64, f64, f64) {
    let zb = 0.6;
    (d.l / 2.0 + 0.1, zb + 0.35, zb + d.h - 0.35, d.w * 0.4 + 0.2)
}

/// A gearbox's lube oil connections: in on top of one side, the drain low on the other.
fn gear_nozzles(d: &Dims, v: &str) -> Vec<Nozzle> {
    let side = if v == "epicyclic" { d.w * 0.45 } else { d.w / 2.0 };
    let n = |tag: &str, nps: &str, pos: P3, dir: P3, service: &str| Nozzle { tag: tag.into(), nps: nps.into(), rating: 300, facing: "RF".into(), pos, dir, proj: 0.2, service: service.into() };
    vec![n("LO", "1", [0.0, side + 0.2, d.h + d.d * 0.5 + 0.1], [0.0, 1.0, 0.0], "Lube oil in"), n("LD", "2", [d.l * 0.25, -(side + 0.2), 0.45], [0.0, -1.0, 0.0], "Lube oil drain")]
}

/// A machinery train laid out (0.4.8), in its own axes: the driven machine at -X, then the
/// gearbox (turned end for end, its high output shaft towards the driven machine) and the driver,
/// all on one base frame; shafts lined up, the driver and gearbox raised on pedestals when the
/// driven shaft is higher.
pub struct Train {
    /// Base frame top, baseplate width, overall length.
    pub zb: f64,
    pub w: f64,
    pub len: f64,
    /// The driven shaft's height, its casing's centre and length.
    pub hs: f64,
    pub xc: f64,
    pub lc: f64,
    /// The driver (an item of its own kind), where it stands and how high its base is.
    pub drv: Equipment,
    pub xd: f64,
    pub zd: f64,
    /// The gearbox, if any: the item, its centre and base height.
    pub gb: Option<(Equipment, f64, f64)>,
    /// Couplings: from, to, at height.
    pub couplings: Vec<(f64, f64, f64)>,
}

/// What a train type is made of: driver type, a gearbox or not, a pump (or a compressor).
fn train_parts(v: &str) -> (&'static str, bool, bool) {
    match v {
        "motor_gb_comp" => ("motor_large", true, false),
        "st_comp" => ("steam_turbine", false, false),
        "gt_gb_comp" => ("gas_turbine", true, false),
        "motor_gb_pump" => ("motor_large", true, true),
        "st_pump" => ("steam_turbine", false, true),
        _ => ("motor_large", false, false),
    }
}

/// Lays a train out from its sizes and type; `w` is its baseplate width (0: wide enough).
pub fn train(d: &Dims, v: &str, w: f64) -> Train {
    let (dv, has_gb, _) = train_parts(v);
    let zb = 0.3;
    let r = d.d / 2.0;
    let drv = new_variant(EquipKind::Driver, dv, "");
    let gb = has_gb.then(|| {
        let mut g = new_variant(EquipKind::Gearbox, "parallel", "");
        g.dims = if dv == "gas_turbine" { Dims { l: 2.0, w: 1.8, d: 0.6, ..Dims::default() } } else { Dims { l: 1.4, w: 1.2, d: 0.5, ..Dims::default() } };
        g.dims.h = drv.dims.h;
        g.nozzles = gear_nozzles(&g.dims, "parallel");
        g
    });
    let h_in = zb + drv.dims.h;
    let h_out = h_in + gb.as_ref().map(|g| g.dims.d).unwrap_or(0.0);
    let hs = h_out.max(zb + r * 1.25 + 0.25);
    let lift = hs - h_out;
    // Along the shaft from the driven machine's free end.
    let lc = d.l;
    let xc = 0.3 + lc / 2.0;
    let mut x = lc + 0.6;
    let mut couplings = vec![(x, x + 0.6, hs)];
    x += 0.6;
    let gb = gb.map(|g| {
        let xg = x + 0.2 + g.dims.l / 2.0;
        x = xg + g.dims.l / 2.0 + 0.2;
        couplings.push((x, x + 0.6, h_in + lift));
        x += 0.6;
        (g, xg, zb + lift)
    });
    let xd = x + 0.25 + drv.dims.l / 2.0;
    let len = xd + drv.dims.l / 2.0 + 0.3;
    let s = -len / 2.0;
    let wmin = drv.dims.w.max(gb.as_ref().map(|g| g.0.dims.w + 0.5).unwrap_or(0.0)).max(d.d * 1.4) + 0.3;
    Train {
        zb, w: if w > 0.0 { w.max(1.0) } else { wmin }, len, hs, xc: xc + s, lc,
        xd: xd + s, zd: zb + lift, drv,
        gb: gb.map(|(g, xg, zg)| (g, xg + s, zg)),
        couplings: couplings.into_iter().map(|(a, b, z)| (a + s, b + s, z)).collect(),
    }
}

/// Where a positive-displacement pump's pump end sits along its baseplate.
fn pd_pump_end(d: &Dims, v: &str) -> f64 {
    match v { "metering" => -d.l / 2.0 + 0.3, "gear" => -d.l / 2.0 + 0.25, "screw" => -d.l / 2.0 + 0.5, _ => -d.l / 2.0 + 0.3 }
}

/// A between-bearings pump's casing: its centre along the baseplate and its length.
fn bb_casing(d: &Dims, variant: &str) -> (f64, f64) {
    let lc = if matches!(variant, "BB3" | "BB4" | "BB5") { 2.6 * d.d } else { 1.4 * d.d };
    (-d.l / 2.0 + 0.45 + lc / 2.0, lc)
}

/// A new item of a kind: typical sizes, nozzles and datasheet lines.
pub fn new(kind: EquipKind, tag: &str) -> Equipment {
    new_variant(kind, "", tag)
}

/// A new item of a kind with its typical sizes, before any variant.
fn new_plain(kind: EquipKind, tag: &str) -> Equipment {
    let n = |tag: &str, nps: &str, pos: P3, dir: P3, service: &str| Nozzle { tag: tag.into(), nps: nps.into(), rating: 150, facing: "RF".into(), pos, dir, proj: 0.2, service: service.into() };
    let (dims, nozzles, data): (Dims, Vec<Nozzle>, Vec<(&str, &str)>) = match kind {
        EquipKind::VerticalVessel => {
            let d = Dims { d: 1.6, h: 4.0, elev: 1.5, ..Dims::default() };
            let top = d.elev + d.h + d.d / 4.0;
            (d.clone(), vec![n("N1", "6", [0.0, 0.0, top + 0.2], [0.0, 0.0, 1.0], "Inlet"), n("N2", "6", [d.d / 2.0 + 0.2, 0.0, d.elev + 0.4], [1.0, 0.0, 0.0], "Outlet"), n("N3", "2", [-(d.d / 2.0 + 0.2), 0.0, d.elev + d.h - 0.5], [-1.0, 0.0, 0.0], "Vent")],
             vec![("Design pressure", "10 bar"), ("Design temperature", "120 °C"), ("Material", "Carbon steel"), ("Volume", "9 m³")])
        }
        EquipKind::Column => {
            let d = Dims { d: 1.2, h: 16.0, elev: 2.5, ..Dims::default() };
            let top = d.elev + d.h + d.d / 4.0;
            (d.clone(), vec![n("N1", "8", [0.0, 0.0, top + 0.2], [0.0, 0.0, 1.0], "Overhead vapour"), n("N2", "4", [d.d / 2.0 + 0.2, 0.0, d.elev + d.h / 2.0], [1.0, 0.0, 0.0], "Feed"), n("N3", "3", [d.d / 2.0 + 0.2, 0.0, d.elev + d.h - 1.0], [1.0, 0.0, 0.0], "Reflux"), n("N4", "6", [-(d.d / 2.0 + 0.2), 0.0, d.elev + 0.5], [-1.0, 0.0, 0.0], "Bottoms")],
             vec![("Design pressure", "6 bar"), ("Design temperature", "180 °C"), ("Trays", "24"), ("Material", "Carbon steel")])
        }
        EquipKind::HorizontalDrum => {
            let d = Dims { d: 1.8, l: 6.0, elev: 2.0, ..Dims::default() };
            (d.clone(), vec![n("N1", "6", [-d.l / 2.0 + 0.6, 0.0, d.elev + d.d / 2.0 + 0.2], [0.0, 0.0, 1.0], "Inlet"), n("N2", "6", [d.l / 2.0 - 0.6, 0.0, d.elev - d.d / 2.0 - 0.2], [0.0, 0.0, -1.0], "Outlet"), n("N3", "3", [d.l / 2.0 - 0.6, 0.0, d.elev + d.d / 2.0 + 0.2], [0.0, 0.0, 1.0], "Vapour out")],
             vec![("Design pressure", "8 bar"), ("Design temperature", "90 °C"), ("Material", "Carbon steel"), ("Volume", "17 m³")])
        }
        EquipKind::Tank => {
            let d = Dims { d: 6.0, h: 6.0, ..Dims::default() };
            (d.clone(), vec![n("N1", "8", [d.d / 2.0 + 0.25, 0.0, 0.6], [1.0, 0.0, 0.0], "Outlet"), n("N2", "6", [-(d.d / 2.0 + 0.25), 0.0, d.h - 0.6], [-1.0, 0.0, 0.0], "Inlet"), n("N3", "4", [0.0, 1.0, d.h + d.d * 0.08 + 0.3], [0.0, 0.0, 1.0], "Vent")],
             vec![("Design pressure", "Atmospheric"), ("Design temperature", "60 °C"), ("Capacity", "170 m³"), ("Material", "Carbon steel")])
        }
        EquipKind::Pump => {
            let d = Dims { d: 0.5, h: 0.6, l: 1.8, w: 0.7, d2: 0.45, l2: 0.8, elev: 0.0 };
            let x0 = -d.l / 2.0 + d.d * 0.6;
            (d.clone(), vec![n("S", "6", [x0 - d.d * 0.25 - 0.2, 0.0, d.h], [-1.0, 0.0, 0.0], "Suction"), n("D", "4", [x0, 0.0, d.h + d.d / 2.0 + 0.2], [0.0, 0.0, 1.0], "Discharge")],
             vec![("Flow", "50 m³/h"), ("Differential head", "45 m"), ("Motor", "11 kW"), ("Speed", "2950 rpm")])
        }
        EquipKind::Exchanger => {
            let d = Dims { d: 0.6, l: 4.5, l2: 0.8, elev: 1.4, ..Dims::default() };
            let top = d.elev + d.d / 2.0 + 0.2;
            let bot = d.elev - d.d / 2.0 - 0.2;
            let xc = d.l / 2.0 + d.l2 / 2.0;
            (d.clone(), vec![n("N1", "6", [-d.l / 2.0 + 0.5, 0.0, top], [0.0, 0.0, 1.0], "Shell in"), n("N2", "6", [d.l / 2.0 - 0.5, 0.0, bot], [0.0, 0.0, -1.0], "Shell out"), n("N3", "4", [xc, 0.0, top], [0.0, 0.0, 1.0], "Tube in"), n("N4", "4", [xc, 0.0, bot], [0.0, 0.0, -1.0], "Tube out")],
             vec![("Duty", "850 kW"), ("Shell side design", "10 bar, 150 °C"), ("Tube side design", "6 bar, 60 °C"), ("Area", "48 m²")])
        }
        EquipKind::Sphere => {
            let d = Dims { d: 10.0, elev: 7.0, ..Dims::default() };
            let r = d.d / 2.0;
            (d.clone(), vec![n("N1", "6", [0.0, 0.0, d.elev + r + 0.2], [0.0, 0.0, 1.0], "Inlet"), n("N2", "8", [0.0, 0.0, d.elev - r - 0.2], [0.0, 0.0, -1.0], "Outlet"), n("N3", "4", [r * 0.3, 0.0, d.elev + r + 0.25], [0.0, 0.0, 1.0], "Relief")],
             vec![("Design pressure", "17 bar"), ("Design temperature", "50 °C"), ("Capacity", "520 m³"), ("Material", "Carbon steel")])
        }
        EquipKind::Filter => {
            let d = Dims { d: 0.6, h: 1.2, elev: 0.8, ..Dims::default() };
            let r = d.d / 2.0;
            (d.clone(), vec![n("N1", "4", [r + 0.2, 0.0, d.elev + d.h - 0.3], [1.0, 0.0, 0.0], "Inlet"), n("N2", "4", [-(r + 0.2), 0.0, d.elev + 0.3], [-1.0, 0.0, 0.0], "Outlet"), n("N3", "1", [0.0, 0.0, d.elev - d.d / 4.0 - 0.2], [0.0, 0.0, -1.0], "Drain")],
             vec![("Design pressure", "16 bar"), ("Design temperature", "80 °C"), ("Element", "Cartridge, 10 µm"), ("Material", "Carbon steel")])
        }
        EquipKind::Agitated => {
            let d = Dims { d: 2.0, h: 2.5, elev: 1.0, d2: 0.4, l2: 0.8, ..Dims::default() };
            let r = d.d / 2.0;
            let top = d.elev + d.h + d.d / 4.0;
            (d.clone(), vec![n("N1", "4", [r * 0.6, 0.0, top + 0.2], [0.0, 0.0, 1.0], "Feed"), n("N2", "3", [-r * 0.6, 0.0, top + 0.2], [0.0, 0.0, 1.0], "Vent"), n("N3", "4", [r + 0.2, 0.0, d.elev + 0.3], [1.0, 0.0, 0.0], "Outlet")],
             vec![("Design pressure", "4 bar"), ("Design temperature", "150 °C"), ("Volume", "9 m³"), ("Agitator", "15 kW, 90 rpm")])
        }
        EquipKind::Heater => {
            let d = Dims { l: 8.0, w: 5.0, h: 8.0, d: 1.2, l2: 10.0, ..Dims::default() };
            (d.clone(), vec![n("N1", "6", [0.0, d.w * 0.3 + 0.2, d.h + 1.0], [0.0, 1.0, 0.0], "Process in"), n("N2", "6", [d.l / 2.0 + 0.2, 0.0, 1.0], [1.0, 0.0, 0.0], "Process out")],
             vec![("Duty", "12 MW"), ("Fuel", "Fuel gas"), ("Coil design", "40 bar, 400 °C")])
        }
        EquipKind::InlinePump => {
            let d = Dims { d: 0.35, h: 0.6, d2: 0.35, l2: 0.6, ..Dims::default() };
            (d.clone(), vec![n("S", "4", [-(d.d + 0.2), 0.0, d.h], [-1.0, 0.0, 0.0], "Suction"), n("D", "4", [d.d + 0.2, 0.0, d.h], [1.0, 0.0, 0.0], "Discharge")],
             vec![("Flow", "30 m³/h"), ("Differential head", "35 m"), ("Motor", "5.5 kW")])
        }
        EquipKind::Compressor => {
            let d = Dims { d: 1.4, h: 1.4, l: 6.0, w: 2.2, d2: 1.1, l2: 1.8, elev: 0.0 };
            let xc = -d.l / 2.0 + d.d * 0.9;
            (d.clone(), vec![n("S", "12", [xc - d.d * 0.25, 0.0, d.h + d.d / 2.0 + 0.3], [0.0, 0.0, 1.0], "Suction"), n("D", "10", [xc + d.d * 0.25, 0.0, d.h + d.d / 2.0 + 0.3], [0.0, 0.0, 1.0], "Discharge")],
             vec![("Flow", "12 000 Nm³/h"), ("Pressure ratio", "3.2"), ("Driver", "1.2 MW motor")])
        }
        EquipKind::RecipCompressor => {
            let d = Dims { l: 2.5, w: 1.6, h: 1.4, d: 0.5, d2: 0.9, l2: 1.4, elev: 0.0 };
            let (yc, zc) = (d.w / 2.0 + 1.0, d.h * 0.75);
            (d.clone(), vec![n("S", "6", [0.0, yc - 0.4, zc + d.d / 2.0 + 0.25], [0.0, 0.0, 1.0], "Suction"), n("D", "4", [0.0, -(yc + 0.2), zc], [0.0, -1.0, 0.0], "Discharge")],
             vec![("Flow", "1 500 Nm³/h"), ("Stages", "1, double acting"), ("Driver", "250 kW motor")])
        }
        EquipKind::Kettle => {
            let d = Dims { d: 0.6, d2: 1.4, l: 5.0, l2: 0.8, elev: 1.6, ..Dims::default() };
            let ck = d.elev + (d.d2 - d.d) / 2.0;
            let xc = d.l / 2.0 + d.l2 / 2.0;
            (d.clone(), vec![n("N1", "6", [xc, 0.0, d.elev + d.d / 2.0 + 0.2], [0.0, 0.0, 1.0], "Heating medium in"), n("N2", "4", [xc, 0.0, d.elev - d.d / 2.0 - 0.2], [0.0, 0.0, -1.0], "Condensate out"),
                n("N3", "10", [0.0, 0.0, ck + d.d2 / 2.0 + 0.2], [0.0, 0.0, 1.0], "Vapour out"), n("N4", "6", [-d.l / 2.0 + 0.6, 0.0, d.elev - d.d / 2.0 - 0.2], [0.0, 0.0, -1.0], "Liquid in"), n("N5", "4", [-d.l / 2.0 - d.d2 / 4.0 - 0.2, 0.0, ck], [-1.0, 0.0, 0.0], "Bottoms out")],
             vec![("Duty", "2.4 MW"), ("Shell side design", "10 bar, 200 °C"), ("Tube side design", "12 bar, 220 °C")])
        }
        EquipKind::PlateHx => {
            let d = Dims { l: 2.2, w: 0.7, h: 1.6, ..Dims::default() };
            let x = -d.l / 2.0 - 0.2;
            (d.clone(), vec![n("N1", "4", [x, d.w * 0.28, d.h * 0.8], [-1.0, 0.0, 0.0], "Hot in"), n("N2", "4", [x, d.w * 0.28, d.h * 0.3], [-1.0, 0.0, 0.0], "Hot out"), n("N3", "4", [x, -d.w * 0.28, d.h * 0.3], [-1.0, 0.0, 0.0], "Cold in"), n("N4", "4", [x, -d.w * 0.28, d.h * 0.8], [-1.0, 0.0, 0.0], "Cold out")],
             vec![("Duty", "600 kW"), ("Plates", "80"), ("Design", "16 bar, 120 °C")])
        }
        EquipKind::AirCooler => {
            let d = Dims { l: 9.0, w: 3.0, h: 4.0, d: 3.0, ..Dims::default() };
            let xh = d.l / 2.0 + 0.15;
            (d.clone(), vec![n("N1", "8", [-xh, 0.0, d.h + 0.45 + 0.2], [0.0, 0.0, 1.0], "Inlet"), n("N2", "6", [xh, 0.0, d.h - 0.15 - 0.2], [0.0, 0.0, -1.0], "Outlet")],
             vec![("Duty", "3 MW"), ("Fans", "2, 22 kW each"), ("Design", "20 bar, 180 °C")])
        }
        EquipKind::VerticalPump | EquipKind::Driver | EquipKind::Gearbox | EquipKind::PdPump | EquipKind::Train | EquipKind::Chiller | EquipKind::CoolingTower | EquipKind::ReliefValve => {
            // Filled in by `new_variant` (its first variant).
            (Dims::default(), vec![], vec![])
        }
        EquipKind::Package => {
            let d = Dims { l: 4.0, w: 2.5, h: 2.5, ..Dims::default() };
            (d.clone(), vec![n("N1", "3", [-(d.l / 2.0 + 0.2), 0.0, d.h * 0.5], [-1.0, 0.0, 0.0], "Inlet"), n("N2", "3", [d.l / 2.0 + 0.2, 0.0, d.h * 0.5], [1.0, 0.0, 0.0], "Outlet")],
             vec![("Package", "Chemical injection"), ("Supplier", "")])
        }
    };
    Equipment { kind, tag: tag.into(), dims, nozzles, data: data.into_iter().map(|(a, b)| (a.into(), b.into())).collect(), ..Default::default() }
}

/// Axes turned `a` radians about Z: along the radius, across it, up.
fn turned(a: f64) -> [P3; 3] { [[a.cos(), a.sin(), 0.0], [-a.sin(), a.cos(), 0.0], [0.0, 0.0, 1.0]] }

/// A skirt to the bottom tangent line, standing on its base ring with anchor-bolt chairs.
fn skirt(v: &mut Vec<Shape>, r: f64, top: f64) {
    v.push(Shape::tube([0.0; 3], [0.0, 0.0, 0.03], r + 0.12));
    v.push(Shape::tube([0.0, 0.0, 0.03], [0.0, 0.0, top], r));
    let n = if r > 1.0 { 12 } else { 8 };
    for k in 0..n {
        let ax = turned((k as f64 + 0.5) * TAU / n as f64);
        v.push(Shape::Cuboid { centre: add(mul(ax[0], r + 0.05), [0.0, 0.0, 0.15]), axes: ax, half: [0.05, 0.06, 0.12] });
        v.push(Shape::Cuboid { centre: add(mul(ax[0], r + 0.05), [0.0, 0.0, 0.28]), axes: ax, half: [0.06, 0.08, 0.012] });
    }
}

/// A manway: a short neck from `at` along `dir` and its bolted cover.
fn manway(v: &mut Vec<Shape>, at: P3, dir: P3, rm: f64) {
    let e = add(at, mul(dir, 0.25));
    v.push(Shape::tube(at, e, rm));
    v.push(Shape::tube(e, add(e, mul(dir, 0.06)), rm * 1.3));
    v.push(Shape::tube(add(e, mul(dir, 0.06)), add(e, mul(dir, 0.1)), rm * 1.3));
}

/// A saddle at `xs` under a horizontal shell of radius `r` on centreline `cz`: base plate, web
/// to the shell, and ribs.
fn saddle(v: &mut Vec<Shape>, xs: f64, cz: f64, r: f64) {
    let ax = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let top = cz - r * 0.6;
    v.push(Shape::Cuboid { centre: [xs, 0.0, 0.015], axes: ax, half: [0.14, r * 0.9, 0.015] });
    v.push(Shape::Cuboid { centre: [xs, 0.0, (0.03 + top) / 2.0], axes: ax, half: [0.008, r * 0.8, ((top - 0.03) / 2.0).max(0.01)] });
    for y in [-0.75, -0.3, 0.3, 0.75] {
        let t = cz - r * (1.0f64 - y * y).sqrt();
        v.push(Shape::Cuboid { centre: [xs, y * r, (0.03 + t) / 2.0], axes: ax, half: [0.13, 0.008, ((t - 0.03) / 2.0).max(0.01)] });
    }
}

/// An electric motor along +X from `x0`, shaft at `z`: end bell, finned frame, terminal box, fan
/// cowl, and feet down to `base`.
fn motor(v: &mut Vec<Shape>, x0: f64, len: f64, z: f64, r: f64, base: f64) {
    let ax = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let (b0, b1) = (x0 + len * 0.06, x0 + len * 0.8);
    v.push(Shape::tube([x0, 0.0, z], [b0, 0.0, z], r * 0.9));
    v.push(Shape::tube([b0, 0.0, z], [b1, 0.0, z], r));
    for k in 0..12 {
        let a = (k as f64 + 0.5) * TAU / 12.0;
        let (c, sn) = (a.cos(), a.sin());
        v.push(Shape::Cuboid { centre: [(b0 + b1) / 2.0, r * c, z + r * sn], axes: [[1.0, 0.0, 0.0], [0.0, c, sn], [0.0, -sn, c]], half: [(b1 - b0) / 2.0, r * 0.08, r * 0.025] });
    }
    v.push(Shape::Cuboid { centre: [x0 + len * 0.35, 0.0, z + r * 1.12], axes: ax, half: [r * 0.35, r * 0.3, r * 0.2] });
    v.push(Shape::tube([b1, 0.0, z], [x0 + len * 0.97, 0.0, z], r * 0.96));
    v.push(Shape::Head { base: [x0 + len * 0.97, 0.0, z], dir: [1.0, 0.0, 0.0], r: r * 0.96, depth: len * 0.03 });
    let fz = z - r * 0.75;
    if fz > base + 0.01 {
        v.push(Shape::Cuboid { centre: [(b0 + b1) / 2.0, 0.0, (base + fz) / 2.0], axes: ax, half: [(b1 - b0) * 0.4, r * 0.8, (fz - base) / 2.0] });
    }
}

/// A coupling guard over the shaft from `xa` to `xb` at `z`: a box with a rounded top.
fn guard(v: &mut Vec<Shape>, xa: f64, xb: f64, z: f64, rg: f64) {
    let ax = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    v.push(Shape::tube([xa, 0.0, z], [xb, 0.0, z], rg));
    v.push(Shape::Cuboid { centre: [(xa + xb) / 2.0, 0.0, z - rg / 2.0], axes: ax, half: [(xb - xa) / 2.0, rg, rg / 2.0] });
}

/// A vertical vessel on the skid deck: shell from `z0` to `z1`, heads both ends.
fn upright(v: &mut Vec<Shape>, x: f64, y: f64, z0: f64, z1: f64, r: f64) {
    v.push(Shape::tube([x, y, z0 + r * 0.25], [x, y, z1], r));
    v.push(Shape::Head { base: [x, y, z1], dir: [0.0, 0.0, 1.0], r, depth: r * 0.5 });
    v.push(Shape::Head { base: [x, y, z0 + r * 0.25], dir: [0.0, 0.0, -1.0], r, depth: r * 0.25 });
}

/// What a package's skid carries (0.4.9), on its deck at 0.22 m, by type.
fn skid(v: &mut Vec<Shape>, d: &Dims, vr: &str) {
    let ax = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let bx = |c: P3, h: P3| Shape::Cuboid { centre: c, axes: ax, half: h };
    let tx = |x0: f64, x1: f64, y: f64, z: f64, r: f64| Shape::tube([x0, y, z], [x1, y, z], r);
    let tz = |x: f64, y: f64, z0: f64, z1: f64, r: f64| Shape::tube([x, y, z0], [x, y, z1], r);
    let zt = 0.22;
    let (l, w, h) = (d.l, d.w, d.h);
    match vr {
        "lube_oil" => {
            // The reservoir with its two pumps on top, twin coolers and twin filters, the headers
            // and the control panel.
            let (xr, top) = (-l * 0.2, zt + 1.2);
            v.push(bx([xr, 0.0, (zt + top) / 2.0], [l * 0.28, w * 0.42, (top - zt) / 2.0]));
            for x in [-l * 0.33, -l * 0.12] {
                v.push(tz(x, 0.0, top, top + 0.1, 0.22));
                v.push(tz(x, 0.0, top + 0.1, top + 0.75, 0.18));
                v.push(Shape::Head { base: [x, 0.0, top + 0.75], dir: [0.0, 0.0, 1.0], r: 0.18, depth: 0.04 });
            }
            for sy in [-1.0, 1.0] {
                v.push(tx(l * 0.02, l * 0.32, sy * w * 0.22, zt + 0.9, 0.2));
                for x in [l * 0.06, l * 0.28] { v.push(bx([x, sy * w * 0.22, (zt + zt + 0.75) / 2.0], [0.06, 0.15, 0.375])); }
                upright(v, l * 0.42, sy * w * 0.22, zt, zt + 1.0, 0.15);
            }
            v.push(tx(l * 0.35, l / 2.0, 0.0, zt + 0.5, 0.05));
            v.push(tx(-l / 2.0, xr - l * 0.28, 0.0, zt + 1.0, 0.06));
            v.push(bx([-l * 0.44, w * 0.32, zt + 0.95], [0.08, w * 0.15, 0.75]));
        }
        "seal_gas" => {
            // A panel on two legs: the back plate with its gauges and controllers, twin filters in
            // front, and the tubing.
            for sx in [-1.0, 1.0] { v.push(bx([sx * l * 0.45, 0.05, (zt + h) / 2.0], [0.04, 0.04, (h - zt) / 2.0])); }
            v.push(bx([0.0, 0.1, zt + 0.25 + (h - zt - 0.25) / 2.0], [l * 0.47, 0.015, (h - zt - 0.25) / 2.0]));
            for k in 0..4 { v.push(bx([-l * 0.3 + k as f64 * l * 0.2, 0.05, h - 0.4], [0.07, 0.04, 0.07])); }
            for sx in [-1.0, 1.0] { upright(v, sx * l * 0.25, -0.25, zt + 0.55, zt + 1.3, 0.1); }
            v.push(tx(-l / 2.0, l * 0.25, -0.25, zt + 0.5, 0.025));
            v.push(Shape::tube([-l * 0.25, -0.25, zt + 0.5], [-l * 0.25, -0.25, zt + 0.6], 0.025));
            v.push(tx(-l * 0.25, l / 2.0, -0.25, zt + 1.5, 0.025));
            v.push(tz(0.0, 0.0, h - 0.1, h + 0.05, 0.03));
            v.push(bx([0.0, 0.05, h - 0.05], [0.08, 0.06, 0.05]));
        }
        "dosing" => {
            // A bunded tray, the tank with its mixer, two metering pumps and the injection header.
            let (xt, rt) = (-l * 0.25, (w * 0.35).min(0.7));
            for sy in [-1.0, 1.0] { v.push(bx([0.0, sy * (w / 2.0 - 0.02), zt + 0.08], [l / 2.0, 0.02, 0.08])); }
            for sx in [-1.0, 1.0] { v.push(bx([sx * (l / 2.0 - 0.02), 0.0, zt + 0.08], [0.02, w / 2.0, 0.08])); }
            upright(v, xt, 0.0, zt, h - 0.4, rt);
            v.push(tz(xt, 0.0, h - 0.4 + rt * 0.5, h - 0.4 + rt * 0.5 + 0.35, 0.1));
            for sy in [-1.0, 1.0] {
                let y = sy * w * 0.22;
                v.push(bx([l * 0.2, y, zt + 0.3], [0.2, 0.12, 0.15]));
                v.push(Shape::tube([l * 0.2 - 0.2, y, zt + 0.35], [l * 0.2 - 0.3, y, zt + 0.35], 0.08));
                v.push(Shape::tube([l * 0.2 + 0.2, y, zt + 0.3], [l * 0.2 + 0.45, y, zt + 0.3], 0.09));
                v.push(Shape::tube([l * 0.3, y, zt + 0.4], [l * 0.3, 0.0, zt + 0.4], 0.02));
            }
            v.push(tx(xt + rt, l * 0.2 - 0.3, 0.0, zt + 0.35, 0.03));
            v.push(tx(l * 0.3, l / 2.0, 0.0, zt + 0.4, 0.02));
        }
        "inst_air" => {
            // The compressor in its enclosure, the aftercooler, two dryer towers and the receiver.
            v.push(bx([-l * 0.25, 0.0, zt + (h - zt) * 0.425], [l * 0.2, w * 0.4, (h - zt) * 0.425]));
            v.push(bx([-l * 0.25, w * 0.4 + 0.02, zt + (h - zt) * 0.5], [l * 0.12, 0.02, (h - zt) * 0.25]));
            v.push(tx(-l * 0.02, l * 0.04, 0.0, zt + 0.8, 0.12));
            for sy in [-1.0, 1.0] { upright(v, l * 0.1, sy * 0.4, zt, h - 0.3, 0.25); }
            v.push(tx(-l * 0.05, l * 0.1, 0.0, zt + 0.8, 0.05));
            v.push(Shape::tube([l * 0.1, -0.4, h - 0.1], [l * 0.1, 0.4, h - 0.1], 0.04));
            v.push(tx(l * 0.1, l * 0.32, 0.0, h - 0.1, 0.04));
            upright(v, l * 0.32, 0.0, zt, h, 0.5);
            v.push(tx(l * 0.32 + 0.45, l * 0.32 + 0.55, 0.0, zt + 1.0, 0.06));
            v.push(Shape::tube([l * 0.32, -0.45, zt + 0.4], [l * 0.32, -0.55, zt + 0.4], 0.04));
        }
        "nitrogen" => {
            // Air filters, two adsorber towers, the buffer vessel and the analyser panel.
            for k in 0..2 { upright(v, -l * 0.42 + k as f64 * 0.35, w * 0.3, zt, zt + 1.0, 0.12); }
            v.push(tx(-l / 2.0, -l * 0.25, 0.0, zt + 0.6, 0.05));
            for sy in [-1.0, 1.0] { upright(v, -l * 0.25, sy * 0.45, zt, h - 0.3, 0.35); }
            v.push(Shape::tube([-l * 0.25, -0.45, h - 0.2], [-l * 0.25, 0.45, h - 0.2], 0.05));
            v.push(tz(-l * 0.25, 0.0, h - 0.2, h, 0.06));
            v.push(tx(-l * 0.25, l * 0.25, 0.0, zt + 1.2, 0.04));
            upright(v, l * 0.25, 0.0, zt, h - 0.5, 0.55);
            v.push(tx(l * 0.25 + 0.5, l * 0.25 + 0.6, 0.0, zt + 1.2, 0.06));
            v.push(bx([l * 0.05, -w * 0.32, zt + 0.9], [0.3, 0.12, 0.7]));
        }
        "fuel_gas" => {
            // The knock-out drum, twin filter-coalescers and the superheater, piped in series.
            let zh = zt + 0.8;
            upright(v, -l * 0.3, 0.0, zt, h - 0.3, 0.5);
            v.push(tx(-l * 0.3 - 0.55, -l * 0.3 - 0.45, 0.0, zt + 1.5, 0.09));
            v.push(Shape::tube([-l * 0.3, -0.45, zt + 0.4], [-l * 0.3, -0.55, zt + 0.4], 0.04));
            for sy in [-1.0, 1.0] { upright(v, -l * 0.05, sy * 0.45, zt + 0.3, h - 0.8, 0.25); }
            for sy in [-1.0, 1.0] { v.push(bx([-l * 0.05, sy * 0.45, zt + 0.15], [0.12, 0.12, 0.15])); }
            v.push(tx(-l * 0.3, -l * 0.05, 0.0, h - 0.6, 0.07));
            v.push(Shape::tube([-l * 0.05, -0.45, h - 0.6], [-l * 0.05, 0.45, h - 0.6], 0.07));
            v.push(Shape::tube([-l * 0.05, 0.0, zh], [l * 0.1, 0.0, zh], 0.07));
            v.push(tx(l * 0.1, l * 0.45, 0.0, zh, 0.3));
            v.push(Shape::Head { base: [l * 0.45, 0.0, zh], dir: [1.0, 0.0, 0.0], r: 0.3, depth: 0.12 });
            for x in [l * 0.15, l * 0.4] { v.push(bx([x, 0.0, (zt + zh - 0.2) / 2.0], [0.06, 0.25, ((zh - 0.2 - zt) / 2.0).max(0.02)])); }
            for x in [l * 0.2, l * 0.38] { v.push(tz(x, 0.0, zh + 0.25, zh + 0.4, 0.05)); }
            v.push(tx(l * 0.45, l / 2.0, 0.0, zh, 0.09));
        }
        "metering" => {
            // Inlet and outlet headers across the skid, two meter runs between them, each with its
            // valves, flow conditioner and meter; the analyser cabinet.
            let (xh, zh) = (l / 2.0 - 0.6, zt + 0.8);
            for sx in [-1.0, 1.0] {
                v.push(Shape::tube([sx * xh, -w * 0.4 - 0.05, zh], [sx * xh, w * 0.4 + 0.05, zh], 0.2));
                v.push(bx([sx * xh, 0.0, (zt + zh - 0.2) / 2.0], [0.1, 0.1, ((zh - 0.2 - zt) / 2.0).max(0.02)]));
            }
            v.push(Shape::tube([-xh, -w * 0.4 - 0.05, zh], [-xh, -w * 0.4 - 0.12, zh], 0.1));
            v.push(Shape::tube([xh, w * 0.4 + 0.05, zh], [xh, w * 0.4 + 0.12, zh], 0.1));
            for sy in [-1.0, 1.0] {
                let y = sy * w * 0.22;
                v.push(tx(-xh, xh, y, zh, 0.11));
                for x in [-xh + 0.5, xh - 0.5] { v.push(bx([x, y, zh + 0.1], [0.12, 0.16, 0.2])); v.push(tz(x, y, zh + 0.3, zh + 0.6, 0.03)); }
                v.push(tx(-l * 0.18, -l * 0.12, y, zh, 0.15));
                v.push(tx(l * 0.02, l * 0.12, y, zh, 0.17));
                v.push(bx([l * 0.07, y, zh + 0.25], [0.08, 0.08, 0.08]));
                for x in [-l * 0.25, l * 0.25] { v.push(bx([x, y, (zt + zh - 0.11) / 2.0], [0.05, 0.08, ((zh - 0.11 - zt) / 2.0).max(0.02)])); }
            }
            v.push(bx([-l * 0.3, -w * 0.42, zt + 0.8], [0.4, 0.12, 0.8]));
        }
        _ => {
            // A general package: the equipment enclosure and a control panel.
            v.push(bx([-l * 0.08, 0.0, zt + (h - zt) / 2.0], [l * 0.34, w * 0.42, (h - zt) / 2.0]));
            v.push(bx([l * 0.38, 0.0, zt + (h * 0.75 - zt) / 2.0], [0.1, w * 0.25, (h * 0.75 - zt) / 2.0]));
        }
    }
}

/// The body of an item (in its own axes): shapes, without nozzles. Drawn as built (0.3.3): skirts
/// with base rings, saddles with ribs, manways, a pump's casing, bearing frame, coupling guard
/// and finned motor; the proportions are for the picture only.
fn body(e: &Equipment) -> Vec<Shape> {
    let d = &e.dims;
    let r = d.d / 2.0;
    let x: P3 = [1.0, 0.0, 0.0];
    let z: P3 = [0.0, 0.0, 1.0];
    let ax = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let bx = |c: P3, h: P3| Shape::Cuboid { centre: c, axes: ax, half: h };
    let tx = |x0: f64, x1: f64, zz: f64, rr: f64| Shape::tube([x0, 0.0, zz], [x1, 0.0, zz], rr);
    let tz = |z0: f64, z1: f64, rr: f64| Shape::tube([0.0, 0.0, z0], [0.0, 0.0, z1], rr);
    let rm = (r * 0.4).clamp(0.15, 0.3);
    let mut v = vec![];
    match e.kind {
        EquipKind::VerticalVessel | EquipKind::Column => {
            skirt(&mut v, r, d.elev);
            v.push(tz(d.elev, d.elev + d.h, r));
            v.push(Shape::Head { base: [0.0, 0.0, d.elev + d.h], dir: z, r, depth: d.d / 4.0 });
            v.push(Shape::Head { base: [0.0, 0.0, d.elev], dir: [0.0, 0.0, -1.0], r: r * 0.999, depth: (d.d / 4.0).min(d.elev * 0.9) });
            let at: Vec<f64> = if e.kind == EquipKind::Column { vec![d.elev + 1.0, d.elev + d.h / 2.0 - 1.0, d.elev + d.h - 1.5] } else { vec![d.elev + d.h * 0.5] };
            for zm in at { manway(&mut v, [0.0, -r * 0.9, zm], [0.0, -1.0, 0.0], rm); }
            // A lifting lug each side of the top head.
            for sx in [-1.0, 1.0] { v.push(bx([0.0, sx * r * 0.55, d.elev + d.h + d.d * 0.2], [0.03, 0.06, 0.1])); }
        }
        EquipKind::HorizontalDrum if variant(e) == "receiver" => {
            // A receiver: the drum, its saddles, and the level gauge on its side.
            v.push(tx(-d.l / 2.0, d.l / 2.0, d.elev, r));
            for sx in [-1.0, 1.0] { v.push(Shape::Head { base: [sx * d.l / 2.0, 0.0, d.elev], dir: [sx, 0.0, 0.0], r, depth: d.d / 4.0 }); }
            saddle(&mut v, -d.l * 0.3, d.elev, r);
            saddle(&mut v, d.l * 0.3, d.elev, r);
            let yg = r + 0.15;
            v.push(Shape::tube([d.l * 0.1, yg, d.elev - r * 0.6], [d.l * 0.1, yg, d.elev + r * 0.6], 0.035));
            for zz in [d.elev - r * 0.5, d.elev + r * 0.5] { v.push(Shape::tube([d.l * 0.1, r * 0.8, zz], [d.l * 0.1, yg, zz], 0.02)); }
        }
        EquipKind::HorizontalDrum => {
            v.push(tx(-d.l / 2.0, d.l / 2.0, d.elev, r));
            v.push(Shape::Head { base: [d.l / 2.0, 0.0, d.elev], dir: x, r, depth: d.d / 4.0 });
            v.push(Shape::Head { base: [-d.l / 2.0, 0.0, d.elev], dir: [-1.0, 0.0, 0.0], r, depth: d.d / 4.0 });
            saddle(&mut v, -d.l * 0.3, d.elev, r);
            saddle(&mut v, d.l * 0.3, d.elev, r);
            manway(&mut v, [0.0, 0.0, d.elev + r * 0.9], z, rm);
        }
        EquipKind::Tank => {
            v.push(tz(0.0, 0.02, r + 0.06));
            v.push(tz(0.02, d.h, r));
            // Shell courses (about 2 m), the top curb angle, and the cone roof.
            let n = (d.h / 2.0).floor() as i32;
            for k in 1..n.max(1) { let zc = d.h * k as f64 / n as f64; if zc < d.h - 0.3 { v.push(tz(zc - 0.006, zc + 0.006, r + 0.006)); } }
            v.push(tz(d.h - 0.08, d.h, r + 0.05));
            v.push(Shape::Frustum { a: [0.0, 0.0, d.h], b: [0.0, 0.0, d.h + d.d * 0.08], r1: r + 0.05, r2: r * 0.05 });
            manway(&mut v, [0.0, -(r - 0.05), 0.75], [0.0, -1.0, 0.0], 0.3);
            manway(&mut v, [-r * 0.5, -r * 0.3, d.h], z, 0.3);
        }
        EquipKind::Pump if variant(e).starts_with("BB") => {
            // Between bearings: the casing between two bearing housings, the coupling guard and
            // the motor, on a baseplate; centreline feet.
            let bt = 0.15;
            v.push(bx([0.0, 0.0, 0.06], [d.l / 2.0, d.w / 2.0, 0.06]));
            v.push(bx([0.0, 0.0, 0.135], [d.l / 2.0 - 0.03, d.w / 2.0 - 0.03, 0.015]));
            let vr = variant(e);
            let (xc, lc) = bb_casing(d, vr);
            let (c0, c1) = (xc - lc / 2.0, xc + lc / 2.0);
            match vr {
                "BB1" | "BB3" => {
                    // Axially split: the casing with its split flange along the shaft.
                    v.push(tx(c0, c1, d.h, r));
                    v.push(bx([xc, 0.0, d.h], [lc / 2.0, r * 1.14, 0.03]));
                    if vr == "BB1" { v.push(tx(xc - lc * 0.22, xc + lc * 0.22, d.h, r * 1.12)); }
                    else { for k in 0..5 { let x = c0 + lc * (k as f64 + 0.5) / 5.0; v.push(tx(x - lc * 0.06, x + lc * 0.06, d.h, r * 1.06)); } }
                }
                "BB2" => {
                    v.push(tx(c0 + 0.06, c1 - 0.06, d.h, r));
                    for x in [c0, c1 - 0.06] { v.push(tx(x, x + 0.06, d.h, r * 1.12)); }
                }
                "BB4" => {
                    // Ring sections held by tie bolts between the end covers.
                    let n = 6;
                    for k in 0..n { let x = c0 + 0.08 + (lc - 0.16) * k as f64 / n as f64; v.push(tx(x, x + (lc - 0.16) / n as f64 - 0.01, d.h, r)); v.push(tx(x - 0.01, x + 0.01, d.h, r * 1.05)); }
                    for x in [c0, c1 - 0.08] { v.push(tx(x, x + 0.08, d.h, r * 1.18)); }
                    for (sy, sz) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] { v.push(Shape::tube([c0, sy * r * 0.88, d.h + sz * r * 0.88], [c1, sy * r * 0.88, d.h + sz * r * 0.88], 0.025)); }
                }
                _ => {
                    // The barrel, with its discharge cover bolted on at the far end.
                    v.push(tx(c0, c1 - 0.14, d.h, r * 1.15));
                    v.push(tx(c1 - 0.14, c1, d.h, r * 1.32));
                    v.push(Shape::Head { base: [c1, 0.0, d.h], dir: x, r: r * 0.9, depth: r * 0.25 });
                }
            }
            // Centreline feet at both ends of the casing.
            for xf in [c0 + lc * 0.12, c1 - lc * 0.12] { for sy in [-1.0, 1.0] { v.push(bx([xf, sy * r * 1.1, (d.h + bt) / 2.0], [0.08, 0.08, ((d.h - bt) / 2.0).max(0.01)])); } }
            // Bearing housings at both ends, each on a pedestal.
            for (xa, xb) in [(c0 - 0.3, c0), (c1, c1 + 0.3)] {
                v.push(tx(xa, xb, d.h, r * 0.38));
                v.push(bx([(xa + xb) / 2.0, 0.0, (d.h - r * 0.38 + bt) / 2.0], [0.1, r * 0.35, ((d.h - r * 0.38 - bt) / 2.0).max(0.01)]));
            }
            let xm = d.l / 2.0 - d.l2 - 0.05;
            guard(&mut v, c1 + 0.3, xm, d.h, (r * 0.45).max(0.12));
            motor(&mut v, xm, d.l2, d.h, d.d2 / 2.0, bt);
        }
        EquipKind::Pump => {
            // End-suction pump: casing, cover, bearing frame, coupling guard, motor, on a baseplate.
            let bt = 0.15;
            v.push(bx([0.0, 0.0, 0.06], [d.l / 2.0, d.w / 2.0, 0.06]));
            v.push(bx([0.0, 0.0, 0.135], [d.l / 2.0 - 0.03, d.w / 2.0 - 0.03, 0.015]));
            let x0 = -d.l / 2.0 + d.d * 0.6;
            let xm = d.l / 2.0 - d.l2 - 0.05;
            let (c0, c1) = (x0 - d.d * 0.25, x0 + d.d * 0.2);
            v.push(tx(c0, c1, d.h, r));
            v.push(tx(c1, c1 + 0.03, d.h, r * 1.06));
            v.push(Shape::Frustum { a: [c1 + 0.03, 0.0, d.h], b: [c1 + 0.08, 0.0, d.h], r1: r * 0.8, r2: r * 0.5 });
            if variant(e) == "OH1" {
                // Foot mounted: two feet under the casing.
                for sy in [-1.0, 1.0] { v.push(bx([x0, sy * r * 0.5, (d.h - r * 0.85 + bt) / 2.0], [d.d * 0.14, d.d * 0.08, ((d.h - r * 0.85 - bt) / 2.0).max(0.01)])); }
            } else {
                // Centreline mounted: supports reaching up to the casing's sides.
                v.push(bx([x0, 0.0, (d.h - r * 0.6 + bt) / 2.0], [d.d * 0.16, d.d * 0.32, ((d.h - r * 0.6 - bt) / 2.0).max(0.01)]));
                for sy in [-1.0, 1.0] { v.push(bx([x0, sy * r * 1.02, d.h - r * 0.1], [d.d * 0.1, r * 0.1, r * 0.12])); }
            }
            let xa = c1 + 0.08;
            let xb = xa + (xm - xa) * 0.6;
            v.push(Shape::Frustum { a: [xa, 0.0, d.h], b: [xb, 0.0, d.h], r1: r * 0.5, r2: r * 0.4 });
            v.push(bx([xb - 0.06, 0.0, (d.h - r * 0.4 + bt) / 2.0], [0.04, r * 0.55, ((d.h - r * 0.4 - bt) / 2.0).max(0.01)]));
            guard(&mut v, xb, xm, d.h, d.d * 0.2);
            motor(&mut v, xm, d.l2, d.h, d.d2 / 2.0, bt);
        }
        EquipKind::Exchanger if matches!(variant(e), "hairpin" | "double_pipe") => {
            // Two legs, one above the other, joined at the far end: a hairpin by its return
            // bonnet, a double pipe by the inner pipe's U-bend. Closures and tube ends at the near
            // end, and two support frames.
            let dp = variant(e) == "double_pipe";
            let (z1, z2) = hairpin_legs(d);
            let x0 = -d.l / 2.0;
            for zz in [z1, z2] {
                v.push(tx(x0, d.l / 2.0, zz, r));
                v.push(tx(x0 - 0.08, x0, zz, r * 1.3));
                v.push(tx(x0 - 0.25, x0 - 0.08, zz, r * 0.55));
            }
            if dp {
                for zz in [z1, z2] { v.push(tx(d.l / 2.0, d.l / 2.0 + 0.04, zz, r * 1.3)); }
                let rb = (z2 - z1) / 2.0;
                v.push(Shape::Torus { centre: [d.l / 2.0 + 0.04, 0.0, (z1 + z2) / 2.0], axis: [0.0, -1.0, 0.0], start: [0.0, 0.0, -rb], angle: std::f64::consts::PI, r: r * 0.5 });
            } else {
                v.push(bx([d.l / 2.0 + d.l2 / 2.0, 0.0, (z1 + z2) / 2.0], [d.l2 / 2.0, r * 1.1, (z2 - z1) / 2.0 + r * 1.1]));
                v.push(bx([d.l / 2.0 + 0.03, 0.0, (z1 + z2) / 2.0], [0.03, r * 1.3, (z2 - z1) / 2.0 + r * 1.3]));
            }
            for xs in [-d.l * 0.3, d.l * 0.3] {
                v.push(bx([xs, 0.0, (z2 + r) / 2.0], [0.05, r * 1.2 + 0.05, (z2 + r) / 2.0]));
                v.push(bx([xs, 0.0, 0.01], [0.12, r * 1.2 + 0.1, 0.01]));
            }
        }
        EquipKind::Exchanger => {
            v.push(tx(-d.l / 2.0, d.l / 2.0, d.elev, r));
            v.push(tx(-d.l / 2.0 - 0.06, -d.l / 2.0, d.elev, r * 1.18));
            v.push(Shape::Head { base: [-d.l / 2.0 - 0.06, 0.0, d.elev], dir: [-1.0, 0.0, 0.0], r, depth: d.d / 4.0 });
            v.push(tx(d.l / 2.0, d.l / 2.0 + 0.06, d.elev, r * 1.18));
            v.push(tx(d.l / 2.0 + 0.06, d.l / 2.0 + d.l2, d.elev, r));
            v.push(tx(d.l / 2.0 + d.l2, d.l / 2.0 + d.l2 + 0.06, d.elev, r * 1.18));
            v.push(tx(d.l / 2.0 + d.l2 + 0.06, d.l / 2.0 + d.l2 + 0.1, d.elev, r * 1.18));
            saddle(&mut v, -d.l * 0.3, d.elev, r);
            saddle(&mut v, d.l * 0.3, d.elev, r);
        }
        EquipKind::Sphere => {
            let c = [0.0, 0.0, d.elev];
            v.push(Shape::Head { base: c, dir: z, r, depth: r });
            v.push(Shape::Head { base: c, dir: [0.0, 0.0, -1.0], r, depth: r });
            // Legs to the equator, with base plates and crossed tie rods between them.
            let n = 6;
            let leg = |k: i32| { let a = k as f64 * TAU / n as f64; [r * a.cos(), r * a.sin()] };
            for k in 0..n {
                let [x0, y0] = leg(k);
                v.push(Shape::tube([x0, y0, 0.0], [x0, y0, d.elev], d.d * 0.025));
                v.push(bx([x0, y0, 0.02], [d.d * 0.05, d.d * 0.05, 0.02]));
                let [x1, y1] = leg(k + 1);
                let (z0, z1) = (0.4, d.elev * 0.62);
                v.push(Shape::tube([x0, y0, z0], [x1, y1, z1], 0.02));
                v.push(Shape::tube([x0, y0, z1], [x1, y1, z0], 0.02));
            }
            v.push(Shape::tube([0.0, 0.0, d.elev - 0.06], [0.0, 0.0, d.elev + 0.06], r + 0.02));
        }
        EquipKind::Filter => {
            v.push(tz(d.elev, d.elev + d.h, r));
            v.push(tz(d.elev + d.h, d.elev + d.h + 0.04, r * 1.25));
            v.push(tz(d.elev + d.h + 0.04, d.elev + d.h + 0.08, r * 1.25));
            v.push(Shape::Head { base: [0.0, 0.0, d.elev + d.h + 0.08], dir: z, r, depth: d.d / 4.0 });
            v.push(Shape::Head { base: [0.0, 0.0, d.elev], dir: [0.0, 0.0, -1.0], r, depth: d.d / 4.0 });
            // The closure's davit: a post and arm to lift the cover.
            v.push(Shape::tube([-r * 1.35, -r * 0.2, d.elev + d.h - 0.4], [-r * 1.35, -r * 0.2, d.elev + d.h + 0.4], 0.025));
            v.push(Shape::tube([-r * 1.35, -r * 0.2, d.elev + d.h + 0.4], [0.0, -r * 0.2, d.elev + d.h + 0.4], 0.02));
            for k in 0..3 {
                let a = (k as f64 + 0.25) * TAU / 3.0;
                let (x0, y0) = (r * 0.85 * a.cos(), r * 0.85 * a.sin());
                v.push(Shape::tube([x0, y0, 0.02], [x0, y0, d.elev + 0.1], 0.03));
                v.push(bx([x0, y0, 0.01], [0.07, 0.07, 0.01]));
            }
        }
        EquipKind::Agitated => {
            let top = d.elev + d.h + d.d / 4.0;
            skirt(&mut v, r, d.elev);
            v.push(tz(d.elev, d.elev + d.h, r));
            v.push(Shape::Head { base: [0.0, 0.0, d.elev + d.h], dir: z, r, depth: d.d / 4.0 });
            v.push(Shape::Head { base: [0.0, 0.0, d.elev], dir: [0.0, 0.0, -1.0], r: r * 0.999, depth: (d.d / 4.0).min(d.elev * 0.9) });
            // Mounting flange, gearbox, motor stool and motor.
            v.push(tz(top - 0.1, top + 0.04, d.d2 * 0.9));
            v.push(bx([0.0, 0.0, top + 0.17], [d.d2 * 0.7, d.d2 * 0.6, 0.13]));
            v.push(Shape::Frustum { a: [0.0, 0.0, top + 0.3], b: [0.0, 0.0, top + 0.38], r1: d.d2 * 0.45, r2: d.d2 * 0.55 });
            v.push(tz(top + 0.38, top + 0.38 + d.l2 * 0.85, d.d2 / 2.0));
            v.push(tz(top + 0.38 + d.l2 * 0.85, top + 0.38 + d.l2, d.d2 / 2.0 * 0.95));
            v.push(bx([d.d2 * 0.55, 0.0, top + 0.38 + d.l2 * 0.3], [0.06, 0.07, 0.06]));
            manway(&mut v, [0.0, -r * 0.5, d.elev + d.h + d.d / 4.0 * 0.8], z, rm.min(0.25));
        }
        EquipKind::Heater => {
            // Radiant box with corner columns, convection section, breeching, stack and cap ring.
            v.push(bx([0.0, 0.0, d.h / 2.0], [d.l / 2.0, d.w / 2.0, d.h / 2.0]));
            for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] { v.push(bx([sx * (d.l / 2.0 + 0.1), sy * (d.w / 2.0 + 0.1), d.h / 2.0], [0.1, 0.1, d.h / 2.0])); }
            for k in 1..4 { let xk = -d.l / 2.0 + d.l * k as f64 / 4.0; for sy in [-1.0, 1.0] { v.push(bx([xk, sy * (d.w / 2.0 + 0.06), d.h / 2.0], [0.08, 0.06, d.h / 2.0])); } }
            v.push(bx([0.0, 0.0, d.h + 1.0], [d.l * 0.35, d.w * 0.3, 1.0]));
            v.push(Shape::Frustum { a: [0.0, 0.0, d.h + 2.0], b: [0.0, 0.0, d.h + 2.6], r1: d.w * 0.3, r2: d.d / 2.0 });
            v.push(tz(d.h + 2.6, d.h + 2.6 + d.l2, d.d / 2.0));
            v.push(tz(d.h + 2.6 + d.l2 * 0.7, d.h + 2.6 + d.l2 * 0.7 + 0.08, d.d / 2.0 + 0.08));
            v.push(tz(d.h + 2.6 + d.l2 - 0.1, d.h + 2.6 + d.l2, d.d / 2.0 + 0.05));
        }
        EquipKind::InlinePump => {
            v.push(bx([0.0, 0.0, (d.h - r) / 2.0], [d.d * 0.6, d.d * 0.5, ((d.h - r) / 2.0).max(0.02)]));
            v.push(tx(-d.d, d.d, d.h, r * 0.55));
            v.push(tz(d.h - r, d.h + r, r));
            v.push(tz(d.h + r, d.h + r + 0.03, r * 1.08));
            // What stands between casing and motor depends on the type: a bearing frame and an
            // open lantern (OH3), a rigid coupling in a lantern (OH4), nothing (OH5), a gearbox (OH6).
            let base = d.h + r + 0.03;
            let m0 = match variant(e) {
                "OH5" => base,
                "OH6" => {
                    v.push(bx([0.0, 0.0, base + 0.22], [d.d * 0.7, d.d * 0.55, 0.22]));
                    v.push(tz(base + 0.44, base + 0.5, d.d2 * 0.45));
                    base + 0.5
                }
                "OH4" => { v.push(Shape::Frustum { a: [0.0, 0.0, base], b: [0.0, 0.0, base + 0.2], r1: r * 0.6, r2: d.d2 * 0.45 }); base + 0.2 }
                _ => {
                    v.push(tz(base, base + 0.18, r * 0.42));
                    v.push(Shape::Frustum { a: [0.0, 0.0, base + 0.18], b: [0.0, 0.0, base + 0.4], r1: r * 0.6, r2: d.d2 * 0.45 });
                    base + 0.4
                }
            };
            v.push(tz(m0, m0 + d.l2 * 0.8, d.d2 / 2.0));
            v.push(tz(m0 + d.l2 * 0.8, m0 + d.l2, d.d2 / 2.0 * 0.95));
            v.push(Shape::Head { base: [0.0, 0.0, m0 + d.l2], dir: z, r: d.d2 / 2.0 * 0.95, depth: 0.03 });
            v.push(bx([d.d2 * 0.58, 0.0, m0 + d.l2 * 0.35], [0.06, 0.07, 0.06]));
        }
        EquipKind::Compressor => {
            // The casing (as the type has it), bearing housings, coupling guard and driver.
            let bt = 0.3;
            v.push(bx([0.0, 0.0, 0.15], [d.l / 2.0, d.w / 2.0, 0.15]));
            let xc = -d.l / 2.0 + d.d * 0.9;
            let xm = d.l / 2.0 - d.l2 - 0.1;
            let mut out = xc + d.d * 0.6;
            match variant(e) {
                "barrel" => {
                    v.push(tx(xc - d.d * 0.6, xc + d.d * 0.6, d.h, r * 1.08));
                    for xa in [xc - d.d * 0.6 - 0.12, xc + d.d * 0.6] { v.push(tx(xa, xa + 0.12, d.h, r * 1.25)); }
                    v.push(bx([xc, 0.0, (d.h + bt) / 2.0], [d.d * 0.5, d.d * 0.4, ((d.h - bt) / 2.0).max(0.02)]));
                    v.push(tx(xc - d.d * 0.6 - 0.37, xc - d.d * 0.6 - 0.12, d.h, r * 0.35));
                    out += 0.12;
                }
                "geared" => {
                    // The bull gear casing, and a stage's volute at each end of its two pinions.
                    v.push(bx([xc, 0.0, d.h], [d.d * 0.45, d.d * 0.5, d.d * 0.45]));
                    v.push(bx([xc, 0.0, (d.h - d.d * 0.45 + bt) / 2.0], [d.d * 0.4, d.d * 0.45, ((d.h - d.d * 0.45 - bt) / 2.0).max(0.02)]));
                    let (vx, vy, vz, vr) = (d.d * 0.45 + 0.15, d.d * 0.3, d.h + d.d * 0.55, d.d * 0.3);
                    for sx in [-1.0, 1.0] {
                        for sy in [-1.0, 1.0] {
                            let c = [xc + sx * vx, sy * vy, vz];
                            v.push(Shape::tube([c[0] - 0.15, c[1], c[2]], [c[0] + 0.15, c[1], c[2]], vr));
                            v.push(Shape::Frustum { a: [c[0] + sx * 0.15, c[1], c[2]], b: [c[0] + sx * 0.35, c[1], c[2]], r1: vr * 0.6, r2: vr * 0.35 });
                        }
                    }
                    out = xc + d.d * 0.45;
                }
                "screw" => {
                    // Two rotor bores side by side, between the end housings.
                    for sy in [-1.0, 1.0] { v.push(Shape::tube([xc - d.d * 0.6, sy * r * 0.45, d.h], [xc + d.d * 0.6, sy * r * 0.45, d.h], r * 0.6)); }
                    for xa in [xc - d.d * 0.6, xc + d.d * 0.6] { v.push(bx([xa, 0.0, d.h], [0.1, r * 1.0, r * 0.62])); }
                    v.push(bx([xc, 0.0, (d.h - r * 0.6 + bt) / 2.0], [d.d * 0.45, d.d * 0.35, ((d.h - r * 0.6 - bt) / 2.0).max(0.02)]));
                    out += 0.1;
                }
                _ => {
                    v.push(tx(xc - d.d * 0.6, xc + d.d * 0.6, d.h, r));
                    v.push(bx([xc, 0.0, d.h], [d.d * 0.62, r * 1.1, 0.03]));
                    v.push(bx([xc, 0.0, (d.h + bt) / 2.0], [d.d * 0.5, d.d * 0.4, ((d.h - bt) / 2.0).max(0.02)]));
                    v.push(tx(xc - d.d * 0.6 - 0.25, xc - d.d * 0.6, d.h, r * 0.35));
                }
            }
            v.push(tx(out, out + 0.25, d.h, r * 0.35));
            guard(&mut v, out + 0.25, xm, d.h, d.d * 0.15);
            motor(&mut v, xm, d.l2, d.h, d.d2 / 2.0, bt);
        }
        EquipKind::RecipCompressor => {
            let zc = d.h * 0.75;
            // Throws each side: one (the two-throw type), two or three.
            let throws = match variant(e) { "4" => 2, "6" => 3, _ => 1 };
            let xs: Vec<f64> = (0..throws).map(|k| (k as f64 - (throws as f64 - 1.0) / 2.0) * 0.95).collect();
            let fh = (d.l * 0.25).max(xs.last().copied().unwrap_or(0.0) + 0.45);
            v.push(bx([0.0, 0.0, d.h / 2.0], [fh, d.w / 2.0, d.h / 2.0]));
            v.push(bx([0.0, 0.0, d.h + 0.03], [fh * 0.8, d.w * 0.4, 0.03]));
            for &x0 in &xs {
                for sy in [-1.0, 1.0] {
                    // Distance piece, the cylinder with its flanged heads.
                    let y = |t: f64| [x0, sy * (d.w / 2.0 + t), zc];
                    v.push(Shape::tube(y(0.0), y(0.4), d.d * 0.3));
                    v.push(Shape::tube(y(0.4), y(0.45), d.d / 2.0 * 1.12));
                    v.push(Shape::tube(y(0.45), y(0.95), d.d / 2.0));
                    v.push(Shape::tube(y(0.95), y(1.0), d.d / 2.0 * 1.12));
                }
            }
            if throws > 1 {
                // Suction pulsation bottles above the cylinders, discharge bottles below, each side.
                let (yb, rb) = (d.w / 2.0 + 0.7, d.d * 0.4);
                let (zs, zd) = (zc + d.d / 2.0 + 0.45, zc - d.d / 2.0 - 0.4);
                let xe = xs.last().copied().unwrap_or(0.0) + 0.45;
                for sy in [-1.0, 1.0] {
                    for zb in [zs, zd] {
                        v.push(Shape::tube([-xe, sy * yb, zb], [xe, sy * yb, zb], rb));
                        for sx in [-1.0, 1.0] { v.push(Shape::Head { base: [sx * xe, sy * yb, zb], dir: [sx, 0.0, 0.0], r: rb, depth: rb * 0.5 }); }
                        for &x0 in &xs { v.push(Shape::tube([x0, sy * yb, zc + (zb - zc).signum() * d.d * 0.45], [x0, sy * yb, zb - (zb - zc).signum() * rb * 0.9], d.d * 0.14)); }
                    }
                }
            }
            // The flywheel, then the motor.
            let zm = d.h * 0.45;
            v.push(tx(d.l * 0.25, d.l * 0.25 + 0.1, zm, (d.d2 * 0.7).min(zm - 0.05)));
            motor(&mut v, d.l * 0.25 + 0.12, d.l2, zm, d.d2 / 2.0, 0.0);
        }
        EquipKind::Kettle => {
            let ck = d.elev + (d.d2 - d.d) / 2.0;
            let rk = d.d2 / 2.0;
            v.push(tx(-d.l / 2.0, d.l / 2.0 - 0.9, ck, rk));
            v.push(Shape::Head { base: [-d.l / 2.0, 0.0, ck], dir: [-1.0, 0.0, 0.0], r: rk, depth: d.d2 / 4.0 });
            v.push(Shape::Frustum { a: [d.l / 2.0 - 0.9, 0.0, ck], b: [d.l / 2.0 - 0.4, 0.0, d.elev], r1: rk, r2: r });
            v.push(tx(d.l / 2.0 - 0.4, d.l / 2.0, d.elev, r));
            v.push(tx(d.l / 2.0, d.l / 2.0 + 0.06, d.elev, r * 1.18));
            v.push(tx(d.l / 2.0 + 0.06, d.l / 2.0 + d.l2, d.elev, r));
            v.push(tx(d.l / 2.0 + d.l2, d.l / 2.0 + d.l2 + 0.06, d.elev, r * 1.18));
            v.push(tx(d.l / 2.0 + d.l2 + 0.06, d.l / 2.0 + d.l2 + 0.1, d.elev, r * 1.18));
            saddle(&mut v, -d.l * 0.3, ck, rk);
            saddle(&mut v, d.l * 0.25, d.elev, r);
        }
        EquipKind::PlateHx if variant(e) == "plate_fin" => {
            // The brazed core standing on its frame, a header across each end face near the top
            // and the bottom, and the side bars.
            let zb = 0.6;
            v.push(bx([0.0, 0.0, zb + d.h / 2.0], [d.l / 2.0, d.w / 2.0, d.h / 2.0]));
            for sx in [-1.0, 1.0] { for sy in [-1.0, 1.0] { v.push(bx([sx * (d.l / 2.0 - 0.08), sy * (d.w / 2.0 - 0.08), zb / 2.0], [0.08, 0.08, zb / 2.0])); } }
            v.push(bx([0.0, 0.0, zb - 0.05], [d.l / 2.0 + 0.05, d.w / 2.0 + 0.05, 0.05]));
            let (xh, zl, zu, _) = plate_fin_headers(d);
            for sx in [-1.0, 1.0] {
                for zz in [zl, zu] { v.push(Shape::tube([sx * xh, -d.w * 0.4, zz], [sx * xh, d.w * 0.4, zz], 0.15)); }
                for sy in [-1.0, 1.0] { v.push(bx([sx * (d.l / 2.0 + 0.01), sy * (d.w / 2.0 - 0.03), zb + d.h / 2.0], [0.01, 0.03, d.h / 2.0])); }
            }
        }
        EquipKind::PlateHx => {
            // Fixed frame plate, the plate pack, pressure plate, guide bars, tie bolts and end post.
            v.push(bx([-d.l / 2.0 + 0.075, 0.0, d.h / 2.0], [0.075, d.w / 2.0, d.h / 2.0]));
            v.push(bx([-d.l / 2.0 + 0.15 + d.l * 0.25, 0.0, d.h / 2.0 + 0.05], [d.l * 0.25, d.w * 0.4, d.h * 0.42]));
            v.push(bx([-d.l / 2.0 + 0.15 + d.l * 0.5 + 0.06, 0.0, d.h / 2.0], [0.06, d.w / 2.0, d.h / 2.0]));
            v.push(tx(-d.l / 2.0, d.l / 2.0, d.h - 0.05, 0.04));
            v.push(tx(-d.l / 2.0, d.l / 2.0, 0.1, 0.04));
            v.push(bx([d.l / 2.0 - 0.06, 0.0, d.h / 2.0], [0.06, 0.12, d.h / 2.0]));
            let xe = -d.l / 2.0 + 0.15 + d.l * 0.5 + 0.2;
            for zb in [0.3, 0.7] { for sy in [-1.0, 1.0] { v.push(Shape::tube([-d.l / 2.0 - 0.04, sy * (d.w / 2.0 + 0.03), d.h * zb], [xe, sy * (d.w / 2.0 + 0.03), d.h * zb], 0.018)); } }
        }
        EquipKind::AirCooler => {
            v.push(bx([0.0, 0.0, d.h + 0.15], [d.l / 2.0, d.w / 2.0, 0.15]));
            v.push(bx([-(d.l / 2.0 + 0.15), 0.0, d.h + 0.15], [0.15, d.w / 2.0, 0.3]));
            v.push(bx([d.l / 2.0 + 0.15, 0.0, d.h + 0.15], [0.15, d.w / 2.0, 0.3]));
            // Legs (H sections drawn as boxes) braced along the length.
            for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] { v.push(bx([sx * d.l * 0.45, sy * d.w * 0.45, d.h / 2.0], [0.08, 0.08, d.h / 2.0])); }
            for sy in [-1.0, 1.0] { v.push(bx([0.0, sy * d.w * 0.45, d.h - 1.1], [d.l * 0.45, 0.05, 0.08])); }
            for sx in [-1.0, 1.0] {
                // Plenum, fan ring, fan hub and the drive motor below.
                let x0 = sx * d.l / 4.0;
                v.push(Shape::Frustum { a: [x0, 0.0, d.h - 0.9], b: [x0, 0.0, d.h], r1: d.d / 2.0 * 0.85, r2: (d.w / 2.0).min(d.d / 2.0) });
                v.push(Shape::tube([x0, 0.0, d.h - 1.05], [x0, 0.0, d.h - 0.9], d.d / 2.0 * 0.85));
                v.push(Shape::tube([x0, 0.0, d.h - 1.15], [x0, 0.0, d.h - 1.05], 0.15));
                v.push(Shape::tube([x0, 0.0, d.h - 1.75], [x0, 0.0, d.h - 1.2], 0.18));
            }
        }
        EquipKind::Driver => match variant(e) {
            "motor_large" => {
                // A large motor: stator, end shields, pedestal bearings, the air-water cooler on
                // top and the terminal box, on a base frame.
                v.push(bx([0.0, 0.0, 0.1], [d.l / 2.0 + 0.2, d.w / 2.0, 0.1]));
                v.push(tx(-d.l / 2.0 + 0.3, d.l / 2.0 - 0.3, d.h, r));
                for sx in [-1.0, 1.0] {
                    v.push(Shape::Frustum { a: [sx * (d.l / 2.0 - 0.3), 0.0, d.h], b: [sx * (d.l / 2.0 - 0.1), 0.0, d.h], r1: r, r2: r * 0.4 });
                    v.push(bx([sx * (d.l / 2.0 - 0.05), 0.0, (d.h + 0.2) / 2.0], [0.1, r * 0.4, ((d.h - 0.2) / 2.0).max(0.02)]));
                }
                v.push(bx([0.0, 0.0, (d.h + 0.2) / 2.0], [d.l * 0.35, r * 0.85, ((d.h - 0.2) / 2.0).max(0.02)]));
                v.push(bx([0.0, 0.0, d.h + r + d.d * 0.3], [d.l * 0.35, d.d * 0.45, d.d * 0.3]));
                v.push(bx([d.l * 0.15, -(r + 0.15), d.h], [0.3, 0.15, 0.3]));
                v.push(tx(-d.l / 2.0 - 0.25, -d.l / 2.0 - 0.1, d.h, r * 0.12));
            }
            "steam_turbine" => {
                // Casing from the HP end to the exhaust end with its joint flange, the steam chest and
                // trip valve on top, the governor end and the exhaust end bearings, on a base frame.
                v.push(bx([0.0, 0.0, 0.1], [d.l / 2.0, d.w / 2.0, 0.1]));
                let (x0, x1) = (-d.l / 2.0 + 0.4, d.l / 2.0 - 0.3);
                v.push(Shape::Frustum { a: [x0, 0.0, d.h], b: [x1, 0.0, d.h], r1: d.d * 0.35, r2: r });
                v.push(bx([(x0 + x1) / 2.0, 0.0, d.h], [(x1 - x0) / 2.0, r * 1.08, 0.035]));
                v.push(bx([x0 + 0.4, 0.0, d.h + d.d * 0.35 + 0.25], [0.3, 0.25, 0.25]));
                // The trip valve beside the inlet.
                v.push(Shape::tube([x0 + 0.15, 0.15, d.h + d.d * 0.35 + 0.5], [x0 + 0.15, 0.15, d.h + d.d * 0.35 + 0.75], 0.08));
                v.push(bx([-d.l / 2.0 + 0.2, 0.0, (d.h + 0.2) / 2.0 + 0.15], [0.2, r * 0.6, ((d.h - 0.2) / 2.0 + 0.15).max(0.02)]));
                v.push(bx([x1 + 0.1, 0.0, (d.h + 0.2) / 2.0], [0.12, r * 0.5, ((d.h - 0.2) / 2.0).max(0.02)]));
                v.push(bx([0.0, 0.0, (d.h - r + 0.2) / 2.0], [d.l * 0.3, r * 0.7, ((d.h - r - 0.2) / 2.0).max(0.02)]));
            }
            "gas_turbine" => {
                // A package: skid, enclosure, the air inlet filter house above one end, the exhaust
                // stack at the other.
                let top = 2.0 * d.h + 0.5;
                v.push(bx([0.0, 0.0, 0.15], [d.l / 2.0, d.w / 2.0, 0.15]));
                v.push(bx([0.0, 0.0, 0.3 + (top - 0.3) / 2.0], [d.l * 0.42, d.w * 0.45, (top - 0.3) / 2.0]));
                v.push(bx([-d.l * 0.3, 0.0, top + 1.4], [1.3, d.w * 0.6, 1.2]));
                v.push(bx([-d.l * 0.3, 0.0, top + 0.1], [0.6, d.w * 0.3, 0.1]));
                v.push(tz(top, top + 6.0, r));
                v.push(tz(top + 5.8, top + 6.0, r * 1.1));
            }
            _ => {
                // A small motor on its base: end bell, finned frame, terminal box, fan cowl, feet.
                v.push(bx([0.0, 0.0, 0.06], [d.l / 2.0 + 0.1, d.w / 2.0, 0.06]));
                motor(&mut v, -d.l / 2.0, d.l, d.h, r, 0.12);
                v.push(tx(-d.l / 2.0 - 0.15, -d.l / 2.0, d.h, r * 0.15));
            }
        },
        EquipKind::Gearbox => {
            if variant(e) == "epicyclic" {
                // Coaxial shafts through a round casing with flanges at both ends, on feet.
                let rr = d.w * 0.45;
                v.push(tx(-d.l / 2.0 + 0.08, d.l / 2.0 - 0.08, d.h, rr));
                for sx in [-1.0, 1.0] { v.push(tx(sx * (d.l / 2.0) - (sx + 1.0) * 0.04, sx * (d.l / 2.0) - (sx - 1.0) * 0.04, d.h, rr * 1.1)); }
                for sx in [-1.0, 1.0] { v.push(bx([sx * d.l * 0.3, 0.0, (d.h - rr * 0.8) / 2.0], [0.1, rr * 0.9, ((d.h - rr * 0.8) / 2.0).max(0.02)])); }
                for sx in [-1.0, 1.0] { v.push(tx(sx * d.l / 2.0, sx * (d.l / 2.0 + 0.2), d.h, rr * 0.18)); }
            } else {
                // A split casing round the two shafts, the input low and the output above it.
                let top = d.h + d.d + 0.22;
                v.push(bx([0.0, 0.0, 0.08], [d.l / 2.0 + 0.1, d.w / 2.0 + 0.05, 0.08]));
                v.push(bx([0.0, 0.0, 0.16 + (top - 0.16) / 2.0], [d.l / 2.0, d.w / 2.0, (top - 0.16) / 2.0]));
                v.push(bx([0.0, 0.0, d.h + d.d / 2.0], [d.l / 2.0 + 0.03, d.w / 2.0 + 0.03, 0.03]));
                v.push(bx([0.0, 0.0, top + 0.02], [d.l * 0.25, d.w * 0.3, 0.02]));
                v.push(tx(-d.l / 2.0 - 0.2, -d.l / 2.0, d.h, 0.06));
                v.push(tx(d.l / 2.0, d.l / 2.0 + 0.2, d.h + d.d, 0.05));
            }
        }
        EquipKind::PdPump => {
            let vr = variant(e);
            let x0 = pd_pump_end(d, vr);
            v.push(bx([0.0, 0.0, 0.05], [d.l / 2.0, d.w / 2.0, 0.05]));
            let bt = 0.1;
            match vr {
                "metering" => {
                    // The worm gear housing with a diaphragm head each side, and the motor.
                    v.push(bx([x0, 0.0, (d.h + bt) / 2.0 + 0.05], [0.18, d.w * 0.35, ((d.h - bt) / 2.0 + 0.15).max(0.02)]));
                    let yh = d.w * 0.4 + 0.1;
                    for sy in [-1.0, 1.0] {
                        v.push(Shape::tube([x0, sy * d.w * 0.35, d.h], [x0, sy * yh, d.h], d.d * 0.25));
                        v.push(Shape::tube([x0, sy * yh, d.h], [x0, sy * (yh + 0.1), d.h], d.d / 2.0));
                    }
                    motor(&mut v, x0 + 0.2, d.l2, d.h, d.d2 / 2.0, bt);
                }
                "gear" => {
                    // A gear pump close to its motor.
                    v.push(tx(x0 - d.d * 0.4, x0 + d.d * 0.4, d.h, d.d * 0.6));
                    v.push(bx([x0, 0.0, (d.h + bt) / 2.0], [d.d * 0.3, d.d * 0.5, ((d.h - bt) / 2.0).max(0.02)]));
                    v.push(tx(x0 + d.d * 0.4, x0 + d.d * 0.4 + 0.12, d.h, d.d * 0.3));
                    motor(&mut v, x0 + d.d * 0.4 + 0.12, d.l2, d.h, d.d2 / 2.0, bt);
                }
                "screw" => {
                    // A twin-screw casing, its bearing end, the coupling guard and the motor.
                    v.push(tx(x0 - 0.45, x0 + 0.45, d.h, d.d * 0.6));
                    for xa in [x0 - 0.45, x0 + 0.4] { v.push(tx(xa, xa + 0.05, d.h, d.d * 0.7)); }
                    v.push(bx([x0, 0.0, (d.h - d.d * 0.6 + bt) / 2.0], [0.3, d.d * 0.5, ((d.h - d.d * 0.6 - bt) / 2.0).max(0.02)]));
                    let xm = d.l / 2.0 - d.l2 - 0.05;
                    guard(&mut v, x0 + 0.45, xm, d.h, 0.1);
                    motor(&mut v, xm, d.l2, d.h, d.d2 / 2.0, bt);
                }
                _ => {
                    // The fluid end with its valve covers, the stays and plungers, the crankcase,
                    // the gear reducer and the motor.
                    v.push(bx([x0, 0.0, d.h], [0.2, d.w * 0.4, d.d * 0.5]));
                    for k in 0..3 { let y = (k as f64 - 1.0) * d.w * 0.25; v.push(Shape::tube([x0, y, d.h + d.d * 0.5], [x0, y, d.h + d.d * 0.5 + 0.06], 0.06)); v.push(Shape::tube([x0 + 0.2, y, d.h], [x0 + 0.6, y, d.h], 0.035)); }
                    let xc = x0 + 0.95;
                    v.push(bx([xc, 0.0, (d.h + 0.15 + bt) / 2.0], [0.35, d.w * 0.42, ((d.h + 0.15 - bt) / 2.0).max(0.02)]));
                    v.push(bx([xc + 0.6, 0.0, (d.h + bt) / 2.0], [0.2, d.w * 0.3, ((d.h - bt) / 2.0).max(0.02)]));
                    motor(&mut v, xc + 0.85, d.l2, d.h, d.d2 / 2.0, bt);
                }
            }
        }
        EquipKind::VerticalPump => {
            // At grade: the sole plate, the discharge head, the motor stand and the motor. Below:
            // the column down to the bowls (or casing) and the bell mouth; a can pump's can.
            let vr = variant(e);
            let hw = d.w / 2.0;
            v.push(bx([0.0, 0.0, 0.025], [hw, hw, 0.025]));
            v.push(tz(0.05, d.h + 0.3, hw * 0.8));
            v.push(Shape::Frustum { a: [0.0, 0.0, d.h + 0.3], b: [0.0, 0.0, d.h + 0.75], r1: hw * 0.8, r2: d.d2 * 0.42 });
            let m0 = d.h + 0.75;
            v.push(tz(m0, m0 + d.l2 * 0.85, d.d2 / 2.0));
            v.push(tz(m0 + d.l2 * 0.85, m0 + d.l2, d.d2 / 2.0 * 0.95));
            v.push(Shape::Head { base: [0.0, 0.0, m0 + d.l2], dir: z, r: d.d2 / 2.0 * 0.95, depth: 0.04 });
            v.push(bx([d.d2 * 0.58, 0.0, m0 + d.l2 * 0.35], [0.07, 0.08, 0.07]));
            let deep = -d.elev;
            let can = matches!(vr, "VS6" | "VS7");
            if can {
                v.push(Shape::tube([0.0, 0.0, -0.06], [0.0, 0.0, 0.0], r * 1.75));
                v.push(Shape::tube([0.0, 0.0, deep], [0.0, 0.0, -0.06], r * 1.45));
                v.push(Shape::Head { base: [0.0, 0.0, deep], dir: [0.0, 0.0, -1.0], r: r * 1.45, depth: r * 0.4 });
            } else {
                let bowl = match vr { "VS4" | "VS5" => r * 1.6, _ => 1.4 };
                v.push(Shape::tube([0.0, 0.0, deep + bowl], [0.0, 0.0, 0.0], r * 0.45));
                match vr {
                    "VS2" | "VS4" | "VS5" => {
                        // A volute casing at the foot (a sump pump's under its cover plate).
                        v.push(Shape::tube([-r, 0.0, deep + bowl * 0.5], [r, 0.0, deep + bowl * 0.5], bowl * 0.45));
                        if vr != "VS2" { v.push(bx([0.0, 0.0, -0.03], [hw * 1.3, hw * 1.3, 0.03])); v.push(Shape::tube([r * 1.4, 0.0, deep + bowl * 0.5], [r * 1.4, 0.0, -0.06], r * 0.3)); }
                    }
                    "VS3" => { v.push(Shape::Frustum { a: [0.0, 0.0, deep + bowl], b: [0.0, 0.0, deep + 0.3], r1: r * 0.6, r2: r }); }
                    _ => { for k in 0..3 { let z0 = deep + 0.3 + k as f64 * 0.37; v.push(Shape::tube([0.0, 0.0, z0], [0.0, 0.0, z0 + 0.33], r)); v.push(Shape::tube([0.0, 0.0, z0 + 0.33], [0.0, 0.0, z0 + 0.37], r * 1.06)); } }
                }
                if !matches!(vr, "VS4" | "VS5") { v.push(Shape::Frustum { a: [0.0, 0.0, deep + 0.3], b: [0.0, 0.0, deep], r1: r, r2: r * 1.4 }); }
            }
        }
        EquipKind::ReliefValve => {
            // The inlet flange and body up to the outlet's centreline, the outlet branch to the side,
            // the bonnet and spring housing above, the cap and the lifting lever.
            let (z0, zo) = (d.elev, d.elev + d.h);
            let rb = r;
            v.push(Shape::Frustum { a: [0.0, 0.0, z0 + 0.05], b: [0.0, 0.0, zo - rb * 0.6], r1: rb * 0.8, r2: rb });
            v.push(tz(zo - rb * 0.6, zo + rb * 0.7, rb * 1.1));
            v.push(tx(rb * 0.9, d.l - 0.05, zo, rb * 0.95));
            v.push(tz(zo + rb * 0.7, zo + rb * 0.85, rb * 1.3));
            let top = zo + rb * 0.85 + rb * 4.0;
            v.push(Shape::Frustum { a: [0.0, 0.0, zo + rb * 0.85], b: [0.0, 0.0, top], r1: rb * 0.85, r2: rb * 0.5 });
            v.push(tz(top, top + rb * 0.6, rb * 0.35));
            v.push(Shape::Head { base: [0.0, 0.0, top + rb * 0.6], dir: z, r: rb * 0.35, depth: rb * 0.15 });
            v.push(bx([-rb * 0.6, 0.0, top + rb * 0.4], [rb * 0.7, rb * 0.08, rb * 0.08]));
        }
        EquipKind::Chiller => {
            // Base frame, evaporator and condenser side by side with their water boxes, the
            // compressor and its motor on top, the control panel at the far end.
            let zc = 0.3 + r;
            let (x0, x1) = (-d.l * 0.45, d.l * 0.45);
            v.push(bx([0.0, 0.0, 0.1], [d.l / 2.0, d.w / 2.0, 0.1]));
            for sy in [-1.0, 1.0] {
                let y = sy * d.w * 0.22;
                v.push(Shape::tube([x0, y, zc], [x1, y, zc], r));
                v.push(Shape::tube([x0 - 0.12, y, zc], [x0, y, zc], r * 1.05));
                v.push(Shape::Head { base: [x1, y, zc], dir: x, r, depth: r * 0.3 });
                for xs in [x0 + 0.3, x1 - 0.3] { v.push(bx([xs, y, (0.2 + zc) / 2.0], [0.06, r * 0.8, ((zc - 0.2) / 2.0).max(0.02)])); }
            }
            let zk = zc + r + 0.35;
            if variant(e) == "screw" {
                v.push(bx([-d.l * 0.1, 0.0, zk], [d.l * 0.18, 0.3, 0.3]));
                v.push(Shape::tube([d.l * 0.08, 0.0, zk], [d.l * 0.3, 0.0, zk], 0.28));
                v.push(bx([-d.l * 0.1, 0.0, zk - 0.3 - 0.05], [0.1, 0.2, 0.05]));
            } else {
                v.push(Shape::tube([-d.l * 0.2, 0.0, zk], [0.0, 0.0, zk], 0.38));
                v.push(Shape::tube([0.0, 0.0, zk], [d.l * 0.25, 0.0, zk], 0.32));
                v.push(Shape::Head { base: [d.l * 0.25, 0.0, zk], dir: x, r: 0.32, depth: 0.08 });
                v.push(Shape::tube([-d.l * 0.1, 0.0, zk - 0.38], [-d.l * 0.1, 0.0, zc + r * 0.5], 0.15));
            }
            v.push(bx([x1 + 0.05, 0.0, (0.2 + d.h) / 2.0], [0.1, d.w * 0.3, ((d.h - 0.2) / 2.0).max(0.02)]));
        }
        EquipKind::CoolingTower => {
            // The basin, the casing with its louvres, the fan deck and a fan stack each cell, the
            // hot water riser into the distribution header.
            let cells: usize = variant(e).parse().unwrap_or(1);
            let xe = cells as f64 * d.l / 2.0;
            v.push(bx([0.0, 0.0, 0.5], [xe + 0.2, d.w / 2.0 + 0.2, 0.5]));
            v.push(bx([0.0, 0.0, 1.0 + (d.h - 1.0) / 2.0], [xe, d.w / 2.0, (d.h - 1.0) / 2.0]));
            for sy in [-1.0, 1.0] {
                for k in 0..4 { v.push(bx([0.0, sy * (d.w / 2.0 + 0.04), 1.2 + k as f64 * 0.45], [xe - 0.1, 0.04, 0.12])); }
            }
            v.push(bx([0.0, 0.0, d.h + 0.05], [xe + 0.05, d.w / 2.0 + 0.05, 0.05]));
            for k in 0..cells {
                let xk = -xe + d.l * (k as f64 + 0.5);
                v.push(Shape::Frustum { a: [xk, 0.0, d.h + 0.1], b: [xk, 0.0, d.h + 2.2], r1: d.d / 2.0 * 1.08, r2: d.d / 2.0 });
                v.push(Shape::tube([xk, 0.0, d.h + 2.2], [xk, 0.0, d.h + 2.3], d.d / 2.0 * 1.04));
            }
            v.push(Shape::tube([-(xe + 0.6), 0.0, 1.2], [-(xe + 0.6), 0.0, d.h - 0.4], 0.25));
            v.push(Shape::tube([-(xe + 0.6), 0.0, d.h - 0.4], [-xe, 0.0, d.h - 0.4], 0.25));
            for k in 0..cells { let xk = -xe + d.l * (k as f64 + 0.5); v.push(bx([xk, 0.0, 0.9], [0.4, 0.3, 0.12])); }
        }
        EquipKind::Train => {
            // The base frame; the driven casing on its pedestal with bearing housings each end;
            // the coupling guards; the gearbox and the driver, raised on pedestals if need be.
            let t = train(d, variant(e), d.w);
            let pump = variant(e).ends_with("pump");
            v.push(bx([0.0, 0.0, t.zb / 2.0], [t.len / 2.0, t.w / 2.0, t.zb / 2.0]));
            let (xa, xb) = (t.xc - t.lc / 2.0, t.xc + t.lc / 2.0);
            if pump {
                v.push(tx(xa, xb, t.hs, r * 1.08));
                for x0 in [xa - 0.1, xb] { v.push(tx(x0, x0 + 0.1, t.hs, r * 1.25)); }
            } else {
                v.push(tx(xa, xb, t.hs, r));
                v.push(bx([t.xc, 0.0, t.hs], [t.lc / 2.0 + 0.05, r * 1.1, 0.03]));
            }
            v.push(bx([t.xc, 0.0, (t.hs + t.zb) / 2.0], [t.lc * 0.4, r * 0.8, ((t.hs - t.zb) / 2.0).max(0.02)]));
            for (x0, x1) in [(xa - 0.3, xa - 0.1), (xb + 0.1, xb + 0.3)] {
                v.push(tx(x0, x1, t.hs, r * 0.35));
                v.push(bx([(x0 + x1) / 2.0, 0.0, (t.hs + t.zb) / 2.0], [0.08, r * 0.3, ((t.hs - t.zb) / 2.0).max(0.02)]));
            }
            for &(a, b, zz) in &t.couplings { guard(&mut v, a, b, zz, 0.18); }
            if t.zd > t.zb + 0.01 {
                let hh = (t.zd - t.zb) / 2.0;
                v.push(bx([t.xd, 0.0, t.zb + hh], [t.drv.dims.l / 2.0, t.drv.dims.w * 0.45, hh]));
                if let Some((g, xg, _)) = &t.gb { v.push(bx([*xg, 0.0, t.zb + hh], [g.dims.l / 2.0, g.dims.w * 0.45, hh])); }
            }
            for s in body(&t.drv) { v.push(place(&s, [t.xd, 0.0, t.zd], 0.0)); }
            if let Some((g, xg, zg)) = &t.gb { for s in body(g) { v.push(place(&s, [*xg, 0.0, *zg], 180.0)); } }
        }
        EquipKind::Package => {
            // Skid of two main beams and cross members, and its deck; then what the type carries.
            for sy in [-1.0, 1.0] { v.push(bx([0.0, sy * (d.w / 2.0 - 0.1), 0.1], [d.l / 2.0, 0.1, 0.1])); }
            for k in 0..5 { let xk = -d.l / 2.0 + 0.05 + (d.l - 0.1) * k as f64 / 4.0; v.push(bx([xk, 0.0, 0.08], [0.05, d.w / 2.0 - 0.2, 0.08])); }
            v.push(bx([0.0, 0.0, 0.21], [d.l / 2.0, d.w / 2.0, 0.01]));
            skid(&mut v, d, variant(e));
        }
    }
    v
}

/// The shell radius platforms are built round, for the kinds that take them.
pub fn shell_radius(e: &Equipment) -> Option<f64> {
    match e.kind {
        EquipKind::VerticalVessel | EquipKind::Column | EquipKind::Agitated | EquipKind::Tank => Some(e.dims.d / 2.0),
        _ => None,
    }
}

/// The platforms and ladders of an item, in its own axes (0.3.7): grating in segments round the
/// shell (open where a ladder comes through), a toe plate, handrails with posts, brackets with knee
/// braces back to the shell; and for each platform with a ladder, a caged ladder from the platform
/// below (or grade) up through it.
pub fn platform_shapes(e: &Equipment) -> Vec<Shape> {
    let Some(r) = shell_radius(e) else { return vec![] };
    let mut v = vec![];
    let z: P3 = [0.0, 0.0, 1.0];
    let dir = |a: f64| -> P3 { [a.cos(), a.sin(), 0.0] };
    let tan = |a: f64| -> P3 { [-a.sin(), a.cos(), 0.0] };
    let pt = |rad: f64, a: f64, h: f64| -> P3 { [rad * a.cos(), rad * a.sin(), h] };
    let mut below = 0.0;
    for pl in &e.platforms {
        let (r0, r1) = (r + 0.05, r + 0.05 + pl.width);
        let (a0, a1) = (pl.from.to_radians(), pl.to.to_radians());
        let span = a1 - a0;
        let full = span >= TAU - 1e-6;
        let la = pl.ladder_at.to_radians();
        let rl = r + 0.3;
        let open = 0.35 / rl;
        let ang_off = |a: f64| { let d = (a - la).rem_euclid(TAU); d.min(TAU - d) };
        // Grating and toe plate, about 10° a segment.
        let n = ((span / 10f64.to_radians()).ceil() as usize).max(1);
        let da = span / n as f64;
        for k in 0..n {
            let a = a0 + (k as f64 + 0.5) * da;
            let ax = [dir(a), tan(a), z];
            if !(pl.ladder && ang_off(a) < open + da / 2.0) {
                v.push(Shape::Cuboid { centre: pt((r0 + r1) / 2.0, a, pl.el - 0.015), axes: ax, half: [pl.width / 2.0, r1 * (da / 2.0).tan() + 0.005, 0.015] });
            }
            v.push(Shape::Cuboid { centre: pt(r1 - 0.004, a, pl.el + 0.05), axes: ax, half: [0.004, r1 * (da / 2.0).tan() + 0.005, 0.05] });
        }
        // Handrail (top and knee rails) and posts; brackets and knee braces at the same places.
        for h in [1.1, 0.55] { v.push(Shape::Torus { centre: [0.0, 0.0, pl.el + h], axis: z, start: mul(dir(a0), r1 - 0.025), angle: span, r: 0.022 }); }
        let posts = ((span * r1 / 1.6).ceil() as usize).max(1);
        let m = if full { posts } else { posts + 1 };
        for k in 0..m {
            let a = a0 + span * k as f64 / posts as f64;
            v.push(Shape::tube(pt(r1 - 0.025, a, pl.el), pt(r1 - 0.025, a, pl.el + 1.1), 0.022));
            v.push(Shape::Cuboid { centre: pt((r0 + r1) / 2.0, a, pl.el - 0.08), axes: [dir(a), tan(a), z], half: [pl.width / 2.0, 0.035, 0.05] });
            v.push(Shape::tube(pt(r, a, pl.el - 0.13 - pl.width * 0.8), pt(r1 - 0.1, a, pl.el - 0.12), 0.03));
        }
        // The caged ladder: two stringers, rungs every 300 mm, hoops and straps from 2.2 m up.
        if pl.ladder {
            let (n0, t0) = (dir(la), tan(la));
            let base = mul(n0, rl);
            let at = |s: f64, h: f64| add(add(base, mul(t0, s)), [0.0, 0.0, h]);
            let (z0, z1) = (below, pl.el + 1.1);
            for s in [-0.23, 0.23] { v.push(Shape::tube(at(s, z0), at(s, z1), 0.03)); }
            let mut h = z0 + 0.3;
            while h < pl.el - 0.05 { v.push(Shape::tube(at(-0.23, h), at(0.23, h), 0.012)); h += 0.3; }
            let c0 = z0 + 2.2;
            if z1 > c0 + 0.3 {
                let centre = add(base, mul(n0, 0.36));
                let mut h = c0;
                while h <= z1 + 1e-9 { v.push(Shape::Torus { centre: add(centre, [0.0, 0.0, h]), axis: z, start: mul(t0, -0.36), angle: std::f64::consts::PI, r: 0.02 }); h += 0.9; }
                for k in 0..5 {
                    let b = std::f64::consts::PI * (k as f64 + 0.5) / 5.0;
                    let off = add(mul(t0, -0.36 * b.cos()), mul(n0, 0.36 * b.sin()));
                    v.push(Shape::Cuboid { centre: add(add(centre, off), [0.0, 0.0, (c0 + z1) / 2.0]), axes: [z, n0, t0], half: [(z1 - c0) / 2.0, 0.004, 0.025] });
                }
            }
        }
        below = pl.el;
    }
    v
}

/// Moves a shape from the item's axes to the plot.
pub fn place(s: &Shape, pos: P3, rot: f64) -> Shape {
    let p = |v: P3| add(pos, rot_z(v, rot));
    let r = |v: P3| rot_z(v, rot);
    match s {
        Shape::Frustum { a, b, r1, r2 } => Shape::Frustum { a: p(*a), b: p(*b), r1: *r1, r2: *r2 },
        Shape::Torus { centre, axis, start, angle, r: rr } => Shape::Torus { centre: p(*centre), axis: r(*axis), start: r(*start), angle: *angle, r: *rr },
        Shape::Head { base, dir, r: rr, depth } => Shape::Head { base: p(*base), dir: r(*dir), r: *rr, depth: *depth },
        Shape::Cuboid { centre, axes, half } => Shape::Cuboid { centre: p(*centre), axes: [r(axes[0]), r(axes[1]), r(axes[2])], half: *half },
    }
}

/// A nozzle on the plot: its port and its shapes (neck and flange).
#[derive(Clone, Debug, Serialize)]
pub struct PlacedNozzle {
    pub tag: String,
    pub port: Port,
    pub shapes: Vec<Shape>,
}

pub fn nozzle(e: &Equipment, n: &Nozzle, cat: &Catalogue) -> PlacedNozzle {
    let p = add(e.pos, rot_z(n.pos, e.rot));
    let d = rot_z(n.dir, e.rot);
    let od = cat.od(&n.nps);
    let (fod, thick, y) = cat.flange(&n.nps, n.rating).map(|f| (f.od, f.thick, f.wn_length)).unwrap_or((od * 2.0, od * 0.2, od * 0.5));
    let neck0 = sub(p, mul(d, n.proj.max(y + 0.01)));
    let shapes = vec![
        Shape::tube(neck0, sub(p, mul(d, y)), od / 2.0),
        Shape::Frustum { a: sub(p, mul(d, y)), b: sub(p, mul(d, thick)), r1: od / 2.0 * 1.05, r2: (od / 2.0 * 1.35).min(fod / 2.0) },
        Shape::tube(sub(p, mul(d, thick)), p, fod / 2.0),
    ];
    PlacedNozzle { tag: n.tag.clone(), port: Port { p, d, nps: n.nps.clone(), rating: n.rating, end: "FL" }, shapes }
}

/// The item on the plot: body shapes and nozzles.
/// The item's platforms and ladders on the plot.
pub fn platforms(e: &Equipment) -> Vec<Shape> {
    platform_shapes(e).iter().map(|s| place(s, e.pos, e.rot)).collect()
}

pub fn shapes(e: &Equipment, cat: &Catalogue) -> (Vec<Shape>, Vec<PlacedNozzle>) {
    let body = body(e).iter().map(|s| place(s, e.pos, e.rot)).collect();
    (body, e.nozzles.iter().map(|n| nozzle(e, n, cat)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platforms_ring_the_shell_and_ladders_climb_to_them() {
        let mut e = new(EquipKind::Column, "C-1");
        let r = e.dims.d / 2.0;
        e.platforms = vec![
            crate::model::Platform { el: 6.0, ..Default::default() },
            crate::model::Platform { el: 12.0, from: 90.0, to: 270.0, width: 1.2, ladder: true, ladder_at: 180.0 },
        ];
        let s = platform_shapes(&e);
        // Bounds of what is drawn (a torus's box is loose).
        let bounds = |v: &[&Shape]| { let mut m = crate::parts::Mesh::default(); for x in v { m.shape(x, 24); } let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]); for c in m.pos.chunks(3) { for i in 0..3 { lo[i] = lo[i].min(c[i] as f64); hi[i] = hi[i].max(c[i] as f64); } } (lo, hi) };
        let (lo, hi) = bounds(&s.iter().collect::<Vec<_>>());
        // From grade (the first ladder) to the upper handrail; out to the lower platform's edge.
        assert!(lo[2] < 0.05 && (hi[2] - 13.12).abs() < 0.01, "{lo:?} {hi:?}");
        assert!((hi[0] - (r + 1.05)).abs() < 0.02, "{hi:?}");
        // The upper platform covers the west half only: nothing of it east of the shell.
        let upper: Vec<&Shape> = s.iter().filter(|x| { let (a, b) = x.aabb(); a[2] > 11.5 && b[2] < 13.3 }).collect();
        assert!(!upper.is_empty() && bounds(&upper).1[0] < r * 0.2, "the upper platform stays on its arc: {:?}", bounds(&upper));
        // Kinds without a round shell take none.
        let mut p = new(EquipKind::Pump, "P-1");
        p.platforms = vec![crate::model::Platform::default()];
        assert!(platform_shapes(&p).is_empty());
    }
    use crate::parts::{dist, dot};

    #[test]
    fn every_type_has_its_nozzles_outside_its_body_facing_out() {
        let cat = Catalogue::builtin();
        // Every kind, and every variant of it (0.4.6).
        let all: Vec<(EquipKind, String)> = EquipKind::ALL.iter().flat_map(|k| { let mut v = vec![(*k, String::new())]; v.extend(variants(*k).into_iter().map(|x| (*k, x.0.to_string()))); v }).collect();
        for (k, var) in all {
            let mut e = new_variant(k, &var, "X-1");
            e.pos = [10.0, 5.0, 0.0];
            e.rot = 90.0;
            let (body, noz) = shapes(&e, &cat);
            // (A small motor has no process connections.)
            assert!(!body.is_empty() && (!noz.is_empty() || k == EquipKind::Driver), "{k:?} {var}");
            assert!(!fields(k).is_empty());
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for s in &body { let (a, b) = s.aabb(); for i in 0..3 { lo[i] = lo[i].min(a[i]); hi[i] = hi[i].max(b[i]); } }
            // (A vertical pump hangs its column down into its pit or can, below its base.)
            assert!(lo[2] >= -1e-9 || k == EquipKind::VerticalPump, "{k:?} {var} sits on its base");
            for n in &noz {
                // The face is outside the body's box along its direction, and the port points away.
                let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
                let outside = body.iter().all(|s| { let (a, b) = s.aabb(); (0..3).any(|i| n.port.p[i] < a[i] - 1e-6 || n.port.p[i] > b[i] + 1e-6) });
                assert!(outside, "{k:?} {var} {} face inside the body", n.tag);
                let q = crate::parts::add(n.port.p, crate::parts::mul(n.port.d, 0.3));
                assert!(body.iter().all(|s| { let (a, b) = s.aabb(); (0..3).any(|i| q[i] < a[i] || q[i] > b[i]) }), "{k:?} {var} {} faces into the body", n.tag);
                let _ = (c, dot(n.port.d, n.port.d));
                assert!(n.port.p[2] > 0.3, "{k:?} {var} {} too near the ground", n.tag);
            }
        }
        // Rotation keeps nozzle distances from the origin.
        let mut e = new(EquipKind::Pump, "P-1");
        let a = nozzle(&e, &e.nozzles[0].clone(), &cat).port.p;
        e.rot = 37.0;
        let b = nozzle(&e, &e.nozzles[0].clone(), &cat).port.p;
        assert!((dist(a, [0.0; 3]) - dist(b, [0.0; 3])).abs() < 1e-12);
    }
}
