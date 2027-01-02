# Plan: closing the gaps, 0.3 to 1.0 (agreed 2026-11-19)

After 0.2.14 the user asked where Datum Layout stands against the established plant-design
tools and chose to close the gaps in small numbered steps, built and checked one at a time.
Order agreed: steel, routing, catalogue, drawings, exchange; then big plants and validation.
A real job tried on the user's Windows PC runs alongside; whatever it finds goes first.

## 0.3.x Steel, and first the look

On 2026-11-19 the user found the 3D objects poor next to Datum Pipe's (its 0.7.3–0.7.5 made the
model look as built). The look comes first, copied from Pipe and Mesh into Layout's own code (in
the engine where it is geometry, so glTF gets it too); the steel steps move up by four.

| Step | What |
| --- | --- |
| 0.3.0 | Steel sections table (IPE, HEA, HEB; sourced, area checked) and single members: column, beam, brace |
| 0.3.1 | Light and lines: room light and tone mapping, painted and steel finishes, outlines and edges, zoom to the pointer, smoother curves, plainer large plants |
| 0.3.2 | Fittings as they look: flanges with bolts, nuts and hubs; recognisable valve bodies with handwheels or levers; shaped reducers, tees and olets; weld beads |
| 0.3.3 | Equipment as built: 2:1 heads, skirts and base rings, saddles, flanged nozzles; a pump with baseplate, volute, coupling guard and motor; the rest of the 17 types |
| 0.3.4 | Steel and supports as built: members from their section outline with end plates; shoes, guides, stops and anchors |
| 0.3.5 | Pipe rack as one object (bents, spacing, tiers, width); lines snap to tier elevations |
| 0.3.6 | Supports stand on steel; Check reports a support with nothing under it |
| 0.3.7 | Platforms and ladders on vessels and columns |
| 0.3.8 | Free-standing platforms and stairs; access check (valves reachable from grade or a platform) |
| 0.3.9 | Steel in the take-off with weights; clashes with steel |

All of 0.3 was released, 0.3.0 to 0.3.9 (2026-11-19 to 2026-11-21).

## 0.4.x Routing

| Step | What |
| --- | --- |
| 0.4.0 | Sloped lines (fall written to the PCF) |
| 0.4.1 | Route Again avoids clashes |
| 0.4.2 | Auto-route between two nozzles, along racks |
| 0.4.3 | Move and turn nozzles in 3D; start a line from a nozzle |
| 0.4.4 | Line spacing on racks (flange and insulation) |

All of 0.4 was released, 0.4.0 to 0.4.4 (2026-12-03), and 0.4.5 finished routing off (tier snap on drags, guides and anchors on auto-routed lines, wider search, riser clamps, lighter large plants).

## 0.4.6 on: the equipment library (agreed 2026-12-05)

The user is on a large project and asked for many more equipment assets. Numbered on in 0.4; each
type drawn as it is built, sized on its card, standards named but no tables copied. The user's own
project assets stay private (a template pack on their PC), never in this repository.

| Step | What |
| --- | --- |
| 0.4.6 | Pump types (API 610): OH1–OH6, BB1–BB5, VS1–VS7, as variants chosen on the card |
| 0.4.7 | Compressors (centrifugal split and barrel, integrally geared, screw, reciprocating), motors small and large, steam and gas turbines, gearboxes; positive-displacement pumps (plunger, screw, gear, metering) |
| 0.4.8 | Machinery trains: driver, gearbox and machine on one baseplate |
| 0.4.9 | Skids: lube oil console, seal gas panel, dosing, instrument air, nitrogen, fuel gas, metering |
| 0.4.10 | Refrigeration and cooling: chillers, refrigerant receivers and economisers, cooling towers, double-pipe, hairpin and plate-fin coolers |
| 0.4.11 | Actuated valves (SDV, BDV, MOV, ROV), relief valves with inlet and outlet, double block-and-bleed |

## Revised after the 0.4.11 review (agreed 2026-12-28)

An outside review of 0.4.11 found that the checks could say "clean" when they were not (equipment
never checked against equipment, overlaps missed at zero clearance, P&ID import notes lost), and
that the next value is trust, identity and real vendor models rather than more drawn shapes. The
order from here:

| Step | What |
| --- | --- |
| 0.4.12 | Trust fixes: equipment–equipment clashes; hard clashes at any clearance; an unmeasurable shape never a silent pass; P&ID import notes kept under Checks; double-click places by real footprints; newer files refused, damaged files keep every readable list; Datum Pipe pinned in the exchange proof |
| 0.4.13 | Identity: a valve keeps its P&ID tag and id; matching by id first, with conflicts shown; a line keeps its id when renumbered; the P&ID comparison checks each line's end nozzles and valve tags |
| 0.4.14 | glTF with the plant's structure: items grouped by area and equipment, each node carrying its tag and id |
| 0.4.15–0.4.17 | 4D from Datum Plan (its brief, 2027-01-02): 0.4.15 the engine (read, match, states on a date, checks); 0.4.16 the window (colour by state, legend, timeline, tasks under way); 0.4.17 snapshots |
| 0.5.x | Vendor 3D models: GLB, STL and OBJ in, units and orientation confirmed, nozzles picked on the model, the model file kept with the plant; then STEP through Datum Mesh |

The catalogue gaps below move to a side track, done when a project needs them.

## 0.5.x Catalogue gaps (only with manufacturers' data; now a side track)

| Step | What |
| --- | --- |
| 0.5.0 | Weights for globe, check and ball valves, caps, gaskets, bolts |
| 0.5.1 | Spectacle blinds, spades, spacers |
| 0.5.2 | Control valves and relief valves |
| 0.5.3 | In-line instruments: orifice flanges, meters, thermowells, tappings |
| 0.5.4 | Small bore: socket-weld and threaded fittings and classes |

## 0.6.x Drawings

| Step | What |
| --- | --- |
| 0.6.0 | Plot plan (PDF, SVG) |
| 0.6.1 | General arrangement plans and sections with dimensions |
| 0.6.2 | Title blocks, revisions, drawing list |
| 0.6.3 | Equipment nozzle orientation drawings (isometrics stay in Datum Pipe) |
| 0.6.4 | Full take-off report (PDF) and DXF |

## 0.7.x Exchange and equipment detail

| Step | What |
| --- | --- |
| 0.7.0 | STEP import of vendor equipment (optional engine on first use) |
| 0.7.1 | IFC export |
| 0.7.2 | Equipment detail: skirt openings, saddle positions, pads |

## Later

0.8.x big plants and teams (areas on demand, history, several users); 0.9.x every table checked
against its source, user guide, Windows hardening; then 1.0. From Schema runs alongside (it
waits on Datum Schema's export).
