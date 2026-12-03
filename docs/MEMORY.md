# Datum Layout: project memory

> **Paste this file at the start of each new session**, or just open the repo: `CLAUDE.md` tells Claude to read it.
> It records what exists, why, and what comes next. Update it at the end of every session.

| | |
| --- | --- |
| **Product** | Datum Layout: 3D plant layout and piping (place equipment from datasheet sizes, route lines between nozzles with spec elbows, reducers and flanges, drop fittings that snap, check clashes, list lines and materials, hand each line to Datum Pipe) |
| **Current version** | 0.4.5 (2026-12-03) |
| **Repo** | `Edgar-Mendonca/Datum-Layout` · branch `claude/hopeful-edison-d99owj` (the first branch pushed, so the default branch) |
| **Stack** | Rust engine (`crates/core`, parry3d for clashes), Tauri 2, SolidJS + strict TypeScript, three.js for the 3D view; no Python |
| **Identifier** | `com.edgarmendonca.datumlayout` · files `.dlayout` (JSON, `format` 1) · installer `DatumLayout-x.y.z-setup.exe` + `SHA256SUMS.txt` · publisher "Datum" |
| **Accent** | Steel `#3A5A78` (`--blue2` `#2E4861`, `--sky` `#B9CCDF`, `--pale` `#EEF3F8`, `--sel` `#DFE8F1`, `--sel2` `#C2D3E4`; dark `#8FB3D9`; File sidebar dark `#1F3247`) |
| **Brief** | `Edgar-Mendonca/Datum` › `briefs/DATUM-LAYOUT.md` (hub session 31): every decision made up front |
| **Reference repos** | `Edgar-Mendonca/Datum` (FAMILY, MEMORY, brain), `Datum-Plan` (shell, updater, hardening), `Datum-Pipe` (3D view, pipe library, PCF reader, units, the skeleton copied), `Datum-Mesh` (3D techniques), `Datum-Schema` (object model, plant package), `Datum-Calc` (units) |

---

## 1. Architecture

`crates/core` is the engine (pure Rust, no Tauri). The model holds only what the designer decides (equipment with sizes and nozzles; lines with a path of corner points and components placed on a segment at a distance); `route::build` derives every part with its shapes and ports from it, so resizing, moving and undo never leave stale geometry. `src-tauri` is the shell: commands, files, options, recovery, plug-in packs, the updater. `ui` is the window: it draws what the engine sends and sends edits as operations.

Coordinates: metres, X east, Y north, Z up, in the engine, the file and PCF; the 3D view turns its group so Z is up in three.js's Y-up world. Units: the engine's display table (`units::shown`) gives every quantity in SI (m, mm, bar, °C) or US (ft, in, psi, °F).

### Files

| File | What it does |
| --- | --- |
| `catalogue/*.csv`, `catalogue/classes/CS1.json`, `catalogue/SOURCES.md` | The tables (pipe ½"–24" with schedules, fittings, flanges class 150/300, valves face-to-face) and the one pipe class, each row with its source |
| `crates/core/src/catalogue.rs` | Reads the tables and classes (built in with `include_str!`, and plug-in packs by the same functions), validates each row, keeps sources, lists what it could not read; `PipeClass::schedule` and `allows` |
| `crates/core/src/parts.rs` | Vector helpers; `Shape` (frustum, torus segment, head, cuboid) with exact bounding boxes; `Port` (position, outward direction, size, rating, BW/FL); `Mesh` (positions, normals, triangles at a level of detail) |
| `crates/core/src/equipment.rs` | The seventeen types (six to 0.2.12): `fields` (which sizes each has), `new` (typical sizes, nozzles, datasheet lines), `shapes` (body and nozzles placed and rotated), `nozzle` (neck + weld-neck flange, port at the face) |
| `crates/core/src/model.rs` | `Project` (plot, areas, equipment, lines, settings, ids), `Equipment`, `Nozzle`, `Line`, `End` (point with open/cap/blind, nozzle, tee branch), `Item` (component on a segment), `normalize` (clamps every value, unique ids and uids, valid references), `.dlayout` read whole or item by item, and write |
| `crates/core/src/doc.rs` | `Op` (SetMeta, SetPlot, SetSettings, AddEquipment, SetEquipment, AddArea, SetArea, Route, SetLine, MoveRun, Drop, MoveItem, SetItem, Resize, SetTerm, Delete, Batch) applied to a copy and kept only on success; snapshot undo/redo |
| `crates/core/src/route.rs` | `build`: per line, the resolved path (ends moved to nozzles and tees), sizes along it (reducers), end fittings (gasket, weld-neck flange, reducer at a nozzle; cap; blind + gasket + flange), spec elbows (R tan θ/2 cut-backs; 90°/45° only; too tight → reported, not drawn), components (valves with flanges, gaskets and bolt sets; flange pairs; tees; reducers; not fitting → reported), pipes between; `nearest`, `free_place` (snapping), `orthogonal` (route legs, never doubling back), `end_port`, `branch_size`, `size_at` |
| `crates/core/src/checks.rs` | `connections` (ports that meet within 0.01 mm), `connection_issues` (open ends, size/end/rating/class mismatches, class rules, missing numbers), `clashes` (convex hulls in parry3d, sweep over bounding boxes, pairs joined within two hops ignored, ground with clearance), `run` |
| `crates/core/src/scene.rs` | One mesh buffer for the view (base64 f32/u32), each part's triangle range, insulation sleeves, ports to route from; large plants (over 1,500 parts) drawn at low detail |
| `crates/core/src/lists.rs` | Line list, equipment and nozzle list, material take-off per line; CSV with the formula guard |
| `crates/core/src/pcf.rs` | PCF writer (per line or all; mm, east–north–up, DN bores, elbow corners, tee centres and branches); `reader`: Datum Pipe's reader, copied for the tests |
| `crates/core/src/gltf.rs` | glTF 2.0 binary writer (a named node and mesh per part, a material per kind, Y up) and `verify` |
| `crates/core/src/examples.rs` | The three examples and "Find the clashes", built through `Doc` operations; `repeated` (the large plant of the speed checks) |
| `crates/core/src/units.rs` | Calc's unit table (NIST SP 811) with Layout's display quantities |
| `crates/core/src/geometry_tests.rs`, `exchange_tests.rs`, `hardening.rs` | Brief §4: parts against tables, ports, gaps, lengths, turns, resizing, branches; PCF read by Pipe's reader, glTF; failed edits, random edits, damaged files, 2,000-part speed gate |
| `crates/core/examples/bridge.rs` | The engine behind the window for the UI tests (stdin/stdout JSON) |
| `crates/core/examples/summary.rs` | Each example's parts and findings, for checking by hand |
| `crates/core/examples/export.rs`, `scripts/verify.sh`, `scripts/pipe-read.rs`, `scripts/gltf-validate.cjs` | The exchange proofs: exports every example; a fresh clone of Datum Pipe reads and solves each line (the reader file is copied into the clone as an example, never linked here); the Khronos validator checks each .glb |
| `src-tauri/src/main.rs` | Commands (state, apply, history, scene, check, lists, examples, catalogue, packs, exports, files, options, recovery, recent, open_url, updates); `guard` (a panic becomes a message), crash.log, atomic saves, read limits |
| `src-tauri/src/update.rs` | Plan's updater (`REPO` = Datum-Layout; requires SHA256SUMS.txt) |
| `ui/src/view3d.tsx` | The 3D view: plot (ground, grid, coordinates, plant north), areas, parts from one buffer with colours per part, picking, selection colours, labels, ports and the route preview, snap marker while dragging, axis arrows (gizmo), standard views and fit, the orbit speed check |
| `catalogue/tees_reducing.csv`, `reducers.csv`, `olets.csv`, `weights.csv` | Researched tables (Texas Flange, Bonney Forge, Wermac) with sources on every row |
| `ui/src/classedit.tsx` | The pipe class editor inside the Library (draft in a Solid store; saved with `Op::SetClass`) |
| `crates/core/src/steel.rs`, `catalogue/steel.csv` | Steel members: frame, section (web, flanges, fillets), shapes as built (setbacks at column faces, end, base and cap plates), length and weight; the sections table |
| `crates/core/src/structure.rs` | Free-standing platforms (`Deck`) and stairs: their steel and shapes; floors and `above_floor` for the access check (0.3.8) |
| `crates/core/src/autoroute.rs` | Square routes round obstacles (0.4.1): obstacle boxes grown by flange radius, insulation and clearance; a grid of the ends, obstacle edges and 1 m steps merged an elbow's room apart; A* pricing length and bends (1.5 m each); `reroute` for a line |
| `crates/core/src/rack.rs` | Pipe racks (0.3.5): members made from a rack, bays, shoe depth, tier elevations for a pipe, snapping a route onto a tier |
| `crates/core/src/package.rs`, `docs/formats/` | The plant package (P&ID → layout): read, import (place/update equipment, list lines), route listed lines; the format document and a worked example |
| `ui/src/library.tsx` | The Library: pipe classes and parts tables with sources |
| `ui/src/shell.tsx` | The workspace after Datum Mesh: steps bar (`Flow`), plant tree (`Tree`: steps, branches, counts, marks, eyes, filter, menus), context bar (`CtxBar`), tool strip (`ToolStrip`), pane grips and the properties card |
| `ui/src/panels.tsx` | Catalogue (the tree's second tab: search, drag source, classes, packs), Inspector (the properties card) (equipment with nozzles and datasheet, line, component, area, plot), bottom panel (Lines with take-off, Equipment, Clashes, Checks) |
| `ui/src/ribbon.tsx`, `cmds.ts` | Title bar, Tell Me, ribbon (Home · Equipment · Piping · Fittings · Check · Lists · View · Help, contextual Format); every command |
| `ui/src/store.ts`, `api.ts`, `units.ts` | Window state (plant, scene, selection, tools, checks), the engine's shapes, display units |
| `ui/src/backstage.tsx`, `print.tsx`, `dialogs.tsx`, `help.tsx`, `roadmap.tsx`, `ui.tsx`, `styles.css`, `index.html` | File page, print (view + lists), dialogs and help pages, ? cards, roadmap, components, the family styles (steel), the icon sprite |
| `tests_ui/run.cjs` | UI tests with the real engine behind the window; product-name guard; screenshots with `SHOTS=dir` |

### Release flow
Bump both Cargo.toml versions, add the CHANGELOG section, keep `docs/site.json` true, run `release.yml` (workflow_dispatch). It builds `DatumLayout-x.y.z-setup.exe` and `SHA256SUMS.txt` and publishes the GitHub release.

---

## 2. Decisions

| Version | Decision | Why |
| --- | --- | --- |
| 0.1.0 | The skeleton is copied from Datum Pipe (whose shell is Plan's), with Plan's newer hardening added: `update.rs`, `guard`, crash.log, atomic saves, read limits, the strict CSP, `panic = "unwind"` | Pipe is the closest relative and already has the three.js view; Plan is the reference for the shell's safety rules |
| 0.1.0 | Print uses the WebView's print dialog (Save as PDF there), as Datum Pipe does, not Plan's direct WebView2 PrintToPdf | Plan's path needs Windows-only crates that cannot be checked from this session; the print page is the family's |
| 0.1.0 | The model stores decisions only (path corner points; components as segment + distance); parts and ports are derived by `route::build` every time | Resizing, moving runs, undo and checks can never disagree with what is drawn |
| 0.1.0 | Coordinates X east, Y north, Z up everywhere in the engine and file | Plant convention and PCF's; the view turns once |
| 0.1.0 | One pipe class, CS1, allowing class 150 and 300 flanges; each line chooses its rating | The brief's "one class, class 150 and 300 flanges"; simplest |
| 0.1.0 | Elbow cut-back is R·tan(θ/2) with R from the table (long radius 1.5 × NPS, ½" 1½"; short radius 1 × NPS from 1"); only 90° and 45° turns | Exact for both angles from one table column |
| 0.1.0 | **Cut:** eccentric reducers (first on the brief's cut list): the catalogue has concentric reducers only | Their offset centreline needs the path to step; later |
| 0.1.0 | **Cut:** the walk view (second on the cut list); shown dimmed on the View tab | Time |
| 0.1.0 | Plug-in packs are folders (CSV + `classes/*.json`), not zip files yet | No zip crate needed for 0.1; the reader functions are the same |
| 0.1.0 | Clashes: each shape as a convex hull (tori cut every 15°) or a box in parry3d, candidates by a sweep over bounding boxes plus clearance, exact convex distance; parts joined port to port or through one part between them (a tight elbow) are never a clash, nor a nozzle's neighbours with its own equipment | parry3d's exact distance with a simple, testable broad phase; 2,376 parts check in about 60 ms |
| 0.1.0 | Routing: a route from a nozzle first leaves along the nozzle by flange + reducer + elbow (rounded up to 50 mm), then orthogonal legs, choosing the leg order that never doubles back and arrives square to the end nozzle | Real routes with few clicks; the engine, not the window, decides |
| 0.1.0 | Dropped components snap to the nearest free straight length (between elbows, end fittings and other components), snapped to 10 mm | "Snaps by its ports, splits the pipe and rejoins it" falls out of the derived parts |
| 0.1.0 | A tee's branch size follows the branch line connected to it (never larger than the run); a reducing tee when smaller | No separate tee size to keep in step |
| 0.1.0 | PCF: valves as VALVE, strainers as FILTER, flanges FLANGE, blinds FLANGE-BLIND, gaskets GASKET (all read by Pipe as rigid or pipe pieces); caps as CAP (Pipe's reader has no cap yet: it reads it as a short pipe and warns); no weights yet | Pipe's reader as it is; the test allows exactly those warnings |
| 0.1.0 | The product-name guard keeps the names only as SHA-256 hashes in `tests_ui/run.cjs` | FAMILY §13: the names may not appear in any file |
| 0.1.0 | UI tests run the window against the real engine (`examples/bridge.rs` over stdin/stdout) instead of a fixed fixture | Routing, dropping, resizing and checking are tested for real, not mocked |
| 0.1.0 | Plants over 1,500 parts draw at low detail; labels thin out past 60 equipment items or 40 lines | Measured: 2,376 parts at low detail = 181k triangles, 123 ms a frame in Chromium's software renderer (no graphics card) in the test; a graphics card is far faster |
| 0.1.0 | `release.yml` ran once on a push to the working branch to be registered (as Datum Calc did), and that trigger was removed at once; later releases use workflow_dispatch | A workflow needs one run before GitHub lists it; tag pushes are blocked from the session |
| 0.1.1 | After every edit `doc::follow_ends` moves each line end to its nozzle or tee and passes the move along the legs: each leg absorbs the part of the move along its own axis, unless that leaves it shorter than flange + two elbows (then it moves whole); a free far end moves too; when the move reaches an attached far end with something left, the line stays and is reported (no automatic jog). Components that no longer fit slide to the nearest free place on their run | Keeps the designer's corners; never silently draws a wrong route; a fully automatic re-route scrambled component positions in trials |
| 0.1.1 | `Op::Reroute` routes orthogonally between the ports through the interior corners, dropping the lead corner next to each attached end (the new route makes its own) | One click fixes a skewed line after equipment turns |
| 0.1.1 | **Publishing releases needs the repository's Actions token to have write access** (Settings › Actions › General › Workflow permissions › Read and write). Until then the release workflow builds the installer and keeps it as a workflow artifact (`DatumLayout-x.y.z`), but the GitHub Release step fails with 403 | Found on the first release run; a repository setting the session cannot change |
| 0.1.2 | `doc::snap` (nearest segment → size there → length → `free_place`) is the one rule for both the drag preview and `Drop` | The marker can never show a place the drop would not use |
| 0.1.2 | A route ends on the window's dblclick event, not on a click with `detail` 2 | Pointer events carry no click count (found by the new branch UI test) |
| 0.1.3 | Datum Pipe's real engine is run against Layout's files in a fresh clone (CI job "exchange"), in addition to the reader copied into the unit tests | The brief: "Layout's export must open in Pipe unchanged"; a clone tests what Pipe does today without linking its code |
| 0.1.5 | The catalogue tables were gathered by an outside assistant from the brief `docs/briefs/CATALOGUE-PACK.md`, then read by the app's own checker, compared with the earlier tables and sanity-checked (sizes and classes growing, duplicates, sources) before merging; disagreements were settled against more than one source (the ¾" long-radius elbow kept at 1⅛") | Quick to gather, but every number is still traceable to a named catalogue page |
| 0.1.5 | Ratings are any of 150, 300, 600, 900, 1500, 2500 (`catalogue::RATINGS`); a valve size missing from the table is interpolated by nominal size between its neighbours of the same kind and class, never a rough guess | Several classes have no 3½" or 22" row; interpolation keeps lengths realistic |
| 0.1.6 | Group edits are engine ops on id lists (`MoveGroup`, `CopyGroup`, `RotateGroup`, `MirrorGroup`, `Delete`); a mirror is a turn to 180° − θ (or −θ) plus nozzles mirrored in their own y, because every equipment body is symmetric about its own x axis; a copy reconnects ends among the copies and frees the others (Point Open) | One rule for every group edit; nothing mirrored that cannot be built |
| 0.1.6 | UI: `picked` (Ctrl+click) is separate from `sel` (the single Inspector item); commands act on `picked` when it is not empty, else on `sel` | Every single-item command keeps working unchanged |
| 0.1.7 | Corner and jog edits are engine ops on the path (index of corner or run); a jog refuses to turn within an elbow's room of a component; `tidy` merges straight corners and zero runs keeping components in place | Routes change without routing again, and nothing ends up on an elbow |
| 0.1.7 | Hiding collapses a part's triangles to a point in the one index buffer (order kept, so picking by triangle still works); the section box uses six clipping planes and picking skips hits outside it; both are view state only, never saved | Keeps one draw call and leaves the model untouched |
| 0.1.8 | Imports read the file's text in the window (a file input; nothing leaves the computer) and send it to the engine as an op (`ImportLineList`, `ImportPcf`), so they undo like any edit and need no new shell command | Small shell, and the bridge tests drive them unchanged |
| 0.1.8 | The line list is matched by line number, or by the number after its size ("8\"-P-1001" matches "10\"-P-1001") since the model renames a line when it is resized | A resized line is reported as a difference, not as two strangers |
| 0.1.8 | PCF import walks each pipeline's end-point graph from a free end, takes elbows' centre points as corners and keeps valves, strainers, tees and reducers as items; flanges, gaskets and bolts are generated again; a reducer next to an end that lands on a free nozzle is the nozzle's own and is dropped | Round trip of every example gives the same lines, parts and findings |
| 0.1.8 (user) | The window is to follow Datum Mesh's shell (steps bar, plant tree with filter, marks and eyes, context bar, tool strip, resizable panes): next release | The user: "improvements on the UI is one of the biggest tasks… look at Datum Mesh and do the same here" |
| 0.1.9 (user) | The window copies Datum Mesh's shell (steps bar, tree with steps, branches, counts, marks and eyes, filter, context bar, tool strip, properties card over the view with grips) into `ui/src/shell.tsx`, adapted to the six steps of a layout (Plot, Equipment, Lines, Fittings, Check, Hand over); the catalogue became the tree's second tab | The user: Mesh's panes look like a commercial app; make Layout the same |
| 0.1.9 | The properties card hides while a tool is active (route, place, measure) and Esc closes it; tree eyes and View › Hide share one hidden list | The card never covers the nozzle being clicked; one idea of "hidden" |
| 0.1.9 | Roadmap re-ordered as PLAN-0.2 proposed: 0.2 pipe classes and fittings (with the valve list, weld count and design rules), 0.3 steel and supports, 0.4 drawings, 0.5 From Schema, 0.6 CAD exchange, 0.7 big models | The work an engineer meets first comes first; Schema's package can wait for its format to settle |
| 0.1.10 | Flow runs from a line's start to its end unless a pump says otherwise (away from its discharge D, into its suction S); the swing-check rule uses that | The examples draw discharge lines from the header to the pump; the rule must not flag correct valves |
| 0.1.10 | A pipe piece under 6 mm between fittings counts as fittings welded straight together; 6 to 50 mm is reported as too short to weld | The router leaves a few millimetres where fittings meet; a real short spool is what matters |
| 0.1.10 | The valve list, weld count and design rules (planned for 0.2) came first as 0.1.10; 0.2 keeps the class editor, eccentric reducers, crosses and sloped lines | Small releases, each finished and tested |
| 0.2.0 (user) | 0.2 is built in small releases the user can look at each morning: 0.2.0 the Library, 0.2.1 more components (eccentric reducers, weldolets), 0.2.2 crosses or polish; not everything at once | The user: "just few things… then it would be good for me to go ahead and view all this" |
| 0.2.0 | The Library shows the catalogue the engine already sends (`catalogue` command); the class's schedule by size uses the engine's rule (last "from" size not above it) | No new engine code, one rule |
| 0.2.1 (user) | The family flow comes first: the user confirmed Schema → Layout → Pipe and asked to perfect it, so From Schema moved ahead of more fittings. Schema does not export yet (its roadmap 0.9.0), so Layout defines the plant package (open JSON, version 1, after Schema's object model: uids, DEXPI class names, line-number objects, components in flow order), reads it, and hands Schema a brief | One contract, written by the reader that needs it, with a worked example both apps test against |
| 0.2.1 | Imported equipment is placed in a row along the plot (the P&ID has no 3D positions); equipment already present keeps its place and only takes data; listed lines are routed only on request (Route Listed Lines), nozzle to nozzle, components spread evenly in the P&ID's order through the snap rule | The designer arranges; the tool never moves what was placed |
| 0.2.2 | Supports went ahead of crosses and eccentric reducers: Datum Pipe already reads SUPPORT records and its stress analysis needs them, so they complete the Layout → Pipe hand-over; crosses and eccentric reducers need deeper routing changes (an offset centreline) and wait | The family flow first |
| 0.2.2 | A support is an item of zero length that splits the pipe (Pipe places supports on nodes); pipe-to-pipe joints there are not welds; it never counts as a clash with its own line or against the class | Matches how the stress model sees it |
| 0.2.3 (user) | Equipment moves by dragging the selected item itself across the plot (first click selects, so a drag elsewhere still orbits); the preview moves the item's own vertices in the one buffer; the engine moves it on release; lines left skewed are routed again as a separate undo step | The user found moving "a bit weird"; the arrows alone were slow and missed |
| 0.2.3 | Arrow keys move along the plant axis nearest to the arrow's direction on screen | Up always means "away from me", whatever the view |
| 0.2.3 | Drags capture the pointer on the canvas (the listeners' own element), and lines are picked within 4 cm (three.js's default is 1 m) | Both made dragging lose the mouse or grab the wrong thing |
| 0.2.3 | Badges compute their words in one function each: Solid splits chained ternaries in markup into separate memos, and one read a cleared check as a list (the window stopped loading plants) | Found by the UI test |
| 0.2.4 | An eccentric reducer is a short sloped run of the path between its two ends (offset by half the change in outside diameter), not an offset stored on the item: the path stays the centreline everywhere, the PCF writes its real end points, and a PCF read back gives the same path. The builder draws that run as the reducer and puts no elbows at its ends | One idea of the centreline for routing, checks and exchange |
| 0.2.4 | The run beyond moves; if the line ends at a nozzle or tee just after (pump suction), the run before moves; Route Again makes eccentric reducers concentric first | The held end never moves |
| 0.2.5 | A cross is a tee item with a second branch opposite the first: one item kind, the tee's centre-to-end dimension, and a branch number on the line end that leaves it (`port`, 0 by default so earlier files read unchanged) | The fewest new ideas; old files keep working |
| 0.2.5 (for Datum Pipe) | Pipe's PCF reader takes CROSS but reads only BRANCH1-POINT: a second branch line written in the same file does not join the cross there. Layout writes both points (the format's way); Pipe should read BRANCH2-POINT too | Noted for Pipe's next session |
| 0.2.6 (user) | Parts data is researched in the app's own session when the network allows: the session environment "Datum-Layout (catalogue research)" allows texasflange.com, wermac.org, bonneyforge.com and weldbend.com. Pages are downloaded into the scratchpad, tables read by a script, and every row cross-checked against a second source where one exists; rows from memory are never used (two research agents that could not reach the sites wrote tables from memory; they were discarded) | The user: "do it by yourself… let us not waste time"; numbers must still be traceable |
| 0.2.6 | A reducing tee's run keeps the equal tee's C (the tables agree for every row); its branch ends at M. A reducer's length comes from its size pair, else the larger size's row | One table each, fallbacks unchanged |
| 0.2.7 | Outlets take no length on the header and split it at their centre (as supports do): Datum Pipe needs a node there. The class's branch table is applied when a branch is routed off a tee (the tee becomes a weldolet or sockolet, or back); Check reports branches made otherwise. Example classes share one table (tee same size; sockolet ≤ 1½" on ≥ 3"; weldolet ≤ half on ≥ 4"; reducing tee otherwise) | A specification's branch table, applied where the designer makes the branch |
| 0.2.7 | Bonney Forge (the trademark owner) over Wermac where their outlet base diameters differ; heights agree everywhere; sockolets kept to ½"–2" (above that the two sources disagree, and socket-weld branches are small bore). Pipe shoes left out: no public table found on the allowed sites | Never invent a dimension |
| 0.2.7 | A new branch takes the New lines size when that is smaller than its tee | Otherwise every branch started at the header's size |
| 0.2.8 | Weights: pipe computed (π (D − t) t ρ, 7850 kg/m³, 8000 for stainless), everything else from `weights.csv` in kg; a fitting in a schedule whose wall is neither STD nor XS is the nearer row scaled by the wall, flagged `est` (≈ in the window). Parts with no source (globe/check/ball valves, gaskets, bolts, caps, crosses) have no weight rather than a guess; the line list counts them (`unweighed`). Weights are empty: no contents or insulation (geometry, not process) | A missing weight is honest; an invented one is not. Datum Pipe reads `WEIGHT` for valves and flanges (`import.rs`), so those matter most |
| 0.2.8 | Weight checks are in the build script (scratchpad), recorded per row in `source`: reducers vs a second maker; elbows, tees, blinds vs their own steel from the dimension tables | One published source per kind exists on the allowed sites; geometry is the independent check |
| 0.2.9 | Butterfly valves are short pattern (double flanged); the long-pattern length is kept in each row's source. Spectacle blinds, spades and spacers deferred: the only tables on the allowed sites reproduce ASME B16.48, which the catalogue must not copy; a manufacturer's table (or the user's own) is needed. A pack can add them once the part exists | Rule: never copy a standard's tables |
| 0.2.10 | The workspace follows Datum Mesh by side-by-side screenshots (Mesh's own UI test run with SHOTS): bottom panel = Mesh's console (folded strip of tabs, opens on demand, full width under the work area); hints in the status bar through a Portal into `hintSlot` (the `.toolhint` classes kept for the tests); line numbers only for the selected/picked lines; the colour key as Mesh's dark results card; a gradient ground from `--vtop`/`--vbot`; −/Fit/+ at the bottom right; the card's head is the object's name | The user: the window felt cluttered and unlike Mesh. Lists open when asked for; the model gets the room |
| 0.2.10 | Pipe classes a plant writes or edits live in `Project.classes` (saved in the `.dlayout`); `Catalogue::for_project` overlays them (same name: the plant's wins) and every shell call uses it; `validate_class` refuses a class the tables cannot make (no pipe in a schedule, unknown component or fitting) with the reason. Renaming moves the lines; a class in use cannot be removed unless the catalogue has one of that name | A class edit must never break routing silently, and a plant must carry its own specification |
| 0.2.10 | The editor offers only schedules the pipe table has for the chosen size; a schedule that does not exist at a larger size in its range is caught by the engine (e.g. 40 from 20" reaches 22") | The check belongs in the engine |
| 0.2.10 | Release number 0.2.10, not 0.3.0: 0.3 stays steel on the roadmap | Keep site.json's roadmap true |
| 0.2.11 | UI changes are agreed first: a screenshot tour (`scratchpad/tools/tour.cjs`, same bridge as the UI test) marked up with numbered proposals (PIL), the user picks, then they are built and checked one test each (UI check 8d) | The user wants to see and agree before a change is made |
| 0.2.11 | A clash `Issue` names its second part (`line2`, `item2`); the view tints only the parts whose box holds the clash point (a line's pipe pieces are item 0, so matching by line alone would tint the whole line) | Show where the clash is, not every pipe of the line |
| 0.2.11 | Plants open coloured by line (the key in the dark card); part kind stays on the bar | Lines told apart at a glance |
| 0.2.12 | What you place lives in the **Parts** panel, docked beside the tree and open while you work (after Mesh's parts panel); the **Library** keeps classes and tables. The user found the catalogue lost behind the tree's tab after placing something | Navigation first, before adding more parts |
| 0.2.13 | New equipment is parametric like the first six (shapes from a few sizes, typical nozzles editable), checked by the engine test that every nozzle face is outside the body and faces out; DEXPI classes used: Vessel, Filter, Furnace, CentrifugalPump, CentrifugalCompressor, ReciprocatingCompressor, TubularHeatExchanger, PlateHeatExchanger, AirCooledHeatExchanger, CustomEquipment (package) | Generated, never downloaded; nozzles always routable |
| 0.2.13 | The Parts panel's Recent row has a fixed height (three parts): a click that updated it moved the list, so a double-click's second click folded a group | Nothing moves under the pointer |
| 0.2.14 | Templates are app-level, not in the plant file: `templates.json` beside `options.json` (the shell reads it into the catalogue at load; `save_template`/`delete_template` rewrite it and reload). Teams share them through packs (`templates/*.json`). Placing goes through `Op::AddFromTemplate`, which validates nozzles via `SetEquipment` | A template is reused across plants; one op keeps undo simple |
| 0.3.0 | Steel members (`model::Member`: role, section by name, two ends, roll) drawn as web and two flanges from `steel.csv` (56 IPE/HEA/HEB rows copied from Datum Mesh's table, each row's area checked against its dimensions); a sloping or level member stands web-up, a vertical one has its web east. Steel is left out of the clash check until 0.3.5 (beams meet columns; pipes will rest on beams) | Family copy, sourced; clashes need the rules of 0.3.2 first |
| 0.3.0 | The plan after 0.2.14: `docs/PLAN-0.3-ON.md` (steel, routing, catalogue, drawings, exchange; three-part version numbers, one checked step at a time) | Agreed with the user 2026-11-19 |
| 0.3.1 | The look after Datum Pipe 0.7.3: RoomEnvironment through PMREM (`scene.environment`, intensity 0.65), NeutralToneMapping, a sky light and a key light on the camera; two finishes as draw groups over the one merged mesh (painted equipment and nozzles; steel for the rest), vertex colours kept for colour-by and selection; outlines by an inverted hull pushed out in clip space (Pipe's shader), edges at 35° rebuilt with what is shown; zoom to the pointer; 28 segments round (40 at high detail). Over 600 parts no outlines, edges or room light (`data-outlined` 0) | Copied from the family; large plants keep their speed |
| 0.3.1 | The look comes before racks: the user judged the 3D objects poor next to Pipe's; steel steps renumbered (racks 0.3.5) | Agreed 2026-11-19 |
| 0.3.2 | Fittings drawn as built in the engine (glTF gets them): flange = raised face + plate + hub; the joint's "bolts" part now has shapes (stud + 2 hex nuts per bolt on PCD = (raised face + OD)/4, drawn at 6 segments) and stays out of the clash check; large plants (over 600 parts) leave bolts and beads out of the picture, and from 0.3.3 draw equipment at pipe fineness; weld beads are thin full tori added in a post-pass at every BW port of elbows, tees, crosses, reducers, caps, olets and flanges; thin tori use 6 sides round the tube; valves after Pipe 0.7.4 (gate body/bonnet/yoke/stem/wheel, globe and ball spheres, ball lever, check cover, butterfly gearbox and wheel, strainer leg and cap). No new part kinds, so take-off, PCF and exchange counts are unchanged | Same look as Pipe, without new parts |
| 0.3.3 | Equipment drawn as built in `equipment::body` with helpers `skirt` (base ring, 8 or 12 anchor chairs), `saddle` (base plate, web to 0.6 r below the centreline, 4 ribs cut to the shell), `manway` (neck, cover pair), `motor` (end bell, 12 fins, terminal box, cowl, feet), `guard` (coupling guard). Nozzle positions and every size field unchanged, so lines and examples do not move; the nozzle test still proves every face clear of every body shape | Look as built without changing the model |
| 0.3.4 | Steel as built in `steel::shapes(m, all, cat)`: `section()` draws web, flanges and four fillet blocks on the open side of each corner (never outside the section's box); a beam or brace end lying on a column's axis (or a brace's on a beam's) stands back by that section's half size along the member, with a 15 mm end plate; columns get a 20 mm base plate (75 mm wider each way), four anchor bolts with nuts, and a cap plate. Supports `support_shapes(c, u, rp, ri, kind)`: shoe (3-plate cradle, web or two webs, base plate; depth clears insulation + 50 mm, min 100 mm), guide angles, stop plates, anchor stiffeners; riser clamp with paired lugs, bolts, anchor gussets. Weights stay the section's. The window has a test hook `__focus(at, r)` beside `__screen` | As built after Pipe 0.7.5; framing kept honest without a rack (0.3.5) |
| 0.3.5 | A pipe rack is one object (`model::Rack`: axis a→b at grade, width, spacing, tiers as top-of-steel elevations, four sections, braced). Its members are derived in `rack::members` (never stored), drawn as one part of kind "rack" (item = rack id) through `steel::shapes` so setbacks, plates and fillets apply; bays = round(length / spacing). Tier snapping lives in the engine: `Op::Route` puts each via corner and free end over a rack within 0.75 m of a tier on `rack::on_tier` (top of steel + shoe depth + OD/2; `rack::shoe_depth` is shared with the support drawing). Racks are left out of clashes until 0.3.9 | One object, so editing a rack never leaves loose members; the rule in the engine |
| 0.3.6 | Supports on steel: `rack::tops` lists the tops of level members (single and rack members; web-up or on-side), `steel_under` finds the highest top under a point within `REACH` (1.5 m); `support_base` is a level support's base (riser clamps not checked). `route::build` adds a stool and a plate where the gap is over 5 mm; `checks::design_rules` reports "nothing under it" (kind rule). The rack example's supports moved onto the bents (8 supports); the "Find the clashes" vessel V-303 moved to E 14, N 11.6 (d 1.0) so it is still exactly one clash | Checked in the engine; the shoe stays one shape plus a stool |
| 0.3.7 | Platforms belong to the equipment (`Equipment.platforms: Vec<Platform>`: floor height above the base, arc from/to in degrees in the item's axes, width, ladder and its angle), for kinds with a round shell (`equipment::shell_radius`: vertical vessel, column, agitated, tank). `platform_shapes` draws grating in 10° segments (open where a ladder comes through), toe plate, two rails as partial tori, posts, brackets and knee braces, and caged ladders from the platform below or grade; drawn as a part of kind "platform" (equip = the item), out of clashes until 0.3.9. Angles kept in degrees in the model are shown with `DegIn` (the unit table's angle is radians; rotation and plant north were shown wrong before) | Platforms move and turn with their item; one card |
| 0.3.8 | Free-standing platforms are `model::Deck` (named so to keep them apart from equipment platforms; "Platform" in the window) and stairs `model::Stair` (foot to top, the slope follows). Drawn in `structure.rs` as parts "deck" and "stair". The access check `checks::access` (run by Check, not by the joint checks, so routing tests stay quiet) puts a valve's operating point at its handwheel or lever (stem from the item's direction) and measures it from the highest floor under it within 0.6 m in plan: grade, decks, equipment platforms; over 2.0 m is reported. Stairs outside 30°–45° are reported. Examples changed to be in reach: pump discharge valves lower, exchanger PF-1/PF-2 with stairs, rack PF-1/PF-2 with stairs, rack drain valve lower | A plain rule, stated in Help |
| 0.3.9 | Steel take-off `lists::steel` groups every rolled member (single, rack, deck) by section with count, length, kg/m (area × 7850) and weight, and where it is; CSV kind "steel". Clashes now take in steel, rack, platform (equipment), deck and stair parts against pipes and equipment, skipping structure–structure pairs, supports against structures, and an equipment platform against its own item and nozzles; findings read "Pipe–steel" or "Equipment–steel". The examples' operating platforms were moved clear of skirts and the exchanger's rear head | Steel joins the checks once it has its own take-off |
| 0.4.0 | A line's fall (`Line.fall`, m/m, signed towards end/start) is applied by the engine in `route::path` (`route::fall`): vertical legs take it up; every other run falls by fall × plan length; a run touching a fixed end (nozzle/tee) stays square; a level ending at a fixed end after a leg is held there and rises back. The drawn points stay level, so editing is unchanged. `route::follow` carries a line's first level with its port when the port moves only vertically (within 2 mm in plan), so branches follow a falling header. Elbows accept turns within 3° of 90°/45°. Fall that cannot be taken is a routing finding | The model falls, the drawing stays easy to edit |
| 0.4.1 | Route Again (`Op::Reroute`) squares first (as before), then, if the line still clashes, asks `autoroute::reroute` for a route round every other part's boxes (the line's own parts and the tees it hangs on excepted), keeps its ends and leads, puts its components back (`doc::set_route`), and keeps the detour only if the line's clashes drop and its routing and design-rule findings do not rise (a detour off the rack leaving supports with nothing under them is refused: in Find the clashes, line B stays over V-303 and the utility line goes round line A). Grid lines closer than 2 × elbow radius + 0.1 m are merged (a must beats an edge, an edge a step), so turns always fit | Clear routes without surprising the designer |
| 0.4.2 | `Op::AutoRoute { from, to, nps }` finds the way with `autoroute::between` (steel boxes grown by pipe radius + clearance, the rest by flange radius + clearance; rack tiers' pipe levels as must grid lines with their inner plan boxes, runs there at 0.25 of their length; level runs below grade + 2.2 m at 1.5×), then adds the line through `Op::Route` with the found corners as its via points, then `doc::rests_on_bents` drops a rest wherever a tier run crosses a bent (0.5 m clear of its turns) | One router for Route Again and auto-route; the line is made the usual way |
| 0.4.3 | `Op::MoveNozzle { equip, nozzle, turn, rise, out }`: turn (degrees about the item's axis) only for round shells (`equipment::shell_radius`) and side nozzles; then `SetEquipment`, `follow_ends`, and up to three passes routing again every line the move left skewed (not those skewed before). The window's arrows map a drag to rise/out/turn (turn snapped so the facing lands on 45°). `doc::set_route` now puts each component back at the nearest point of the new route to where it was in the plant (Route Again renumbers runs; before, items kept their run numbers and could land on another run) | Nozzle edits without breaking lines |
| 0.4.4 | Rack spacing in `rack.rs`: `tier_runs` (a line's level runs along a rack on a tier, from `tier_under` of its pipe level), `spacing` = max(flange_a/2 + r_b, flange_b/2 + r_a, r_a + r_b) + 25 mm, where r is the pipe radius plus insulation (flanges staggered); `too_close` feeds a design rule; `Op::SpaceTier` keeps the first run (one side) and moves each next out just enough (`spaced`), errs when the tier is too narrow, then routes each moved line again (a sideways move tilts its legs) | Spacing in the engine; Route Again squares the legs |
| 0.4.5 | The user chose a 0.4.5 to finish routing before the catalogue. `doc::snap_runs` snaps a level run moved by MoveRun/MoveCorner onto a rack tier (within 0.75 m, legs or free ends either side, no fall). `rests_on_bents` sets guides at the first and last bents, an anchor at the middle (3+), rests between. `autoroute::find` tries margins 6, 15, 30 m. Design rule: a riser clamp needs a level member top within 0.3 m of the pipe in plan and up to 0.6 m below (`rack::steel_beside`). Scene at lod 0: no gaskets, flanges as their plate only, no full rings, no cuboids under 30 mm half size (big plant 242k → 178k triangles) | Numbering by the user; catalogue next |
| 0.1.4 (2026-11-08) | **Parked: a shared "Datum Library"** (data only: tables with sources, checks, a browsable web page; no generator, no installer). The tables keep being built now in Layout's catalogue, in the plug-in-pack format, so they can move there unchanged. Build the library repo when a second app needs the same table (Schema's pipe classes, Pipe's flange and valve weights, Mesh's fasteners); each app then copies a fixed version into its own build (fully offline). An in-app download and update channel only if the data grows large (vendor models) | The user, after weighing it: today the overlap is mostly pipe sizes, apps release often enough to carry data updates, and the download channel is the costly part. Generators stay in each app (each needs its own form: ports, solids, elements) |
| 0.1.0 | Everything built for 0.1 shipped in 0.1.0, because the engine came together in one piece; 0.1.1–0.1.4 polish and prove each part of the plan in its order | Releasing a deliberately cut-down 0.1.0 would only hide working code |

---

## 3. Roadmap

| Version | Scope | State |
| --- | --- | --- |
| 0.1.0 | Shell (renamed, steel, logo, publisher "Datum", updater, CI, release); plot with grid, coordinates and north; 3D view; engine (units, catalogue, parts, ports, six equipment types); placing, routing, Inspector; drag-and-drop fittings, resize, branches; checks, lists, CSV, PCF, glTF; examples | ✅ |
| 0.1.1 | Lines follow moved equipment and tees (`doc::follow_ends`); Route Again (`Op::Reroute`); the square-to-nozzle check | ✅ |
| 0.1.2 | Exact snap preview while dragging (`doc::snap`, shell `snap`), slide a component with its arrow (`MoveItem`), tee → branch routing tested, double-click fix, resize and oversized-branch tests | ✅ |
| 0.1.3 | PCF read and solved by Datum Pipe's own engine (`scripts/verify.sh`, CI job "exchange", docs/verification/0.1.3.md); glTF through the Khronos validator; each check's failing and passing case; take-off test | ✅ |
| 0.1.4 | Examples, print, ? cards, screenshots, README and site, final check | ✅ |
| 0.1.5 | Catalogue merged from the outside helper's tables (flanges 150–2500 with `blind_thick_in`, valves in all classes, fittings); missing valve sizes interpolated (`valve_length`); all six ratings in the model and window; eight example classes; measure tool | ✅ |
| 0.1.6 | Multi-select (Ctrl+click, Select All), group move, copy (Ctrl+D), turn ±90°, mirror east–west / north–south and delete (`Op::MoveGroup`, `CopyGroup`, `RotateGroup`, `MirrorGroup`) | ✅ |
| 0.1.7 | Corners (`Op::MoveCorner`) and jogs (`Op::Jog`, `Op::RemoveJog`, `doc::tidy`); colour by line, class, fluid or size with a key; hide, isolate, show all; section box (clipping planes, picking honours it) | ✅ |
| 0.1.8 | Saved views (`Project.views`, `Op::SetViews`); line list import and check (`Project.line_list`, `ImportLineList`, `UseListedLine`, `checks::line_list_issues`); PCF import (`pcf::import`, `Op::ImportPcf`), proved by reading every example back | ✅ |
| 0.1.9 | The workspace after Datum Mesh's shell (`ui/src/shell.tsx`): steps bar, plant tree (filter, counts, marks, eyes, menus), context bar, tool strip, properties card over the view, resizable panes; site.json and roadmap brought up to date | ✅ |
| 0.1.10 | Valve list (`lists::ValveRow`, CSV "valves"); butt welds counted in the take-off; design rules (`checks::design_rules`: stem down, swing check flowing down, short pipe pieces) | ✅ |
| 0.2.0 | The Library (`ui/src/library.tsx`, after Datum Mesh's materials library): pipe classes (wall by size, components allowed, lines using it, use for new lines) and the parts tables with sources, searchable | ✅ |
| 0.2.1 | From the P&ID: plant package format v1 (`docs/formats/plant-package.md`), import (`package.rs`, `Op::ImportPackage`), Route Listed Lines (`Op::RouteListed`), components' order in the line-list check; brief for Schema's export | ✅ |
| 0.2.2 | Pipe supports (`ItemKind::Support`, `SupportKind`: rest, guide, stop, anchor; zero length, the pipe split at it; PCF `SUPPORT` written and read; rack example supported; proved with Datum Pipe’s real engine) | ✅ |
| 0.2.3 | Drag selected equipment or groups across the plot (live preview, snap, Esc, lines squared again after), arrow-key nudge relative to the screen, Move to…, view cube and status badges after Datum Mesh; pointer-capture and arrow-picking bugs fixed | ✅ |
| 0.2.4 | Eccentric reducers (`Flat`, `Op::SetEccentric`: the reducer becomes a short sloped run, the run beyond or before it offset; builder, PCF REDUCER-ECCENTRIC with FLAT-DIRECTION written and read; proved with Datum Pipe’s real engine) | ✅ |
| 0.2.5 | Crosses (`ItemKind::Cross`; `End::Branch` and `RouteEnd::Branch` gain `port` 0/1, default 0 for older files; scene branch ports carry `branch`; PCF CROSS with BRANCH1/2-POINT written and read) | ✅ |
| 0.2.6 | Reducing tees (`tees_reducing.csv`, `Catalogue::tee_m`, `route::branch_len`) and reducers by size pair (`reducers.csv`, `Catalogue::reducer_h`, `route::red_len`), researched in-session from public catalogues and cross-checked | ✅ |
| 0.2.7 | Weldolets and sockolets (`olets.csv` from Bonney Forge, checked with Wermac; `ItemKind::Weldolet`, `Sockolet`; zero length on the header, PCF OLET written and read); class branch tables (`PipeClass::branches`, `branch_fitting`; routing a branch applies it; Check reports others) | ✅ |
| 0.2.8 | Weights: `weights.csv` (763 rows: fittings STD/XS, WN and blind flanges 150–2500, gate valves 150–600, every row checked against a second source or its own steel); pipe from π(D−t)tρ; `lists::part_kg`; line and take-off weights (CSV, print); PCF `WEIGHT` | ✅ |
| 0.2.9 | Butterfly valves (`ItemKind::Butterfly`; triple offset, double flanged, short pattern, 150/300/600, 3–24"; 27 rows, long pattern checked equal to the gate table); PCF `VYFL` written and read; classes ≤ 600 allow them. Spectacle blinds deferred (only standard reproductions found) | ✅ |
| 0.2.10 | Workspace after Datum Mesh (title bar, folding bottom strip with a Take-off tab, hints in the status bar, quiet view: line numbers on selection, dark folding key, zoom −/Fit/+, soft ground); pipe class editor (`Project.classes`, `Op::SetClass`/`DeleteClass`, `Catalogue::for_project`, `validate_class`; `ui/src/classedit.tsx`) | ✅ |
| 0.2.11 | The eleven agreed UI changes: components under their lines; Piping ribbon without the bar's fields; plot labels every 10 m; tool-strip names at once; equipment card in tabs; menus with icons and keys beside the card; clash badges and tint; a clash selects both (`Issue.line2/item2`), N for the next; no tab focus box; compact folding catalogue; colour by line by default | ✅ |
| 0.2.12 | The Parts panel docked beside the tree (`PartsPanel`, `partsOpen` kept in localStorage); `PART_GROUPS` sub-groups and `PART_WORDS` search; Recent (`useRecent`); double-click places equipment at a free spot; "i" to the Library; the tree's Catalogue tab gone | ✅ |
| 0.2.13 | Eleven more equipment types (`EquipKind` Sphere, Filter, Agitated, Heater, InlinePump, Compressor, RecipCompressor, Kettle, PlateHx, AirCooler, Package): shapes, typical nozzles, datasheets, DEXPI classes, prefixes; package `kind_of` words; Equipment ribbon from `PART_GROUPS`; free-spot placing by size; Recent fixed at one row | ✅ |
| 0.2.14 | Equipment templates: `catalogue::Template`, `Catalogue::add_templates` (user's `templates.json` beside the options; packs' `templates/*.json`), `Op::AddFromTemplate` (new id and tag, nozzles checked as an edit); Save as a template… on the card; Parts › My templates (click, drag, delete) | ✅ |
| 0.2 Pipe classes and fittings | Sloped lines (the class editor shipped in 0.2.10) | 🔜 |
| 0.3.0 | Steel sections (`steel.csv`, 56 IPE/HEA/HEB rows from Datum Mesh, area checked) and members (`model::Member`, `Op::AddMember`/`SetMember`, `steel.rs` shapes, build parts "steel", Parts › Steel and the steel tool, member card, tree, Library page) | ✅ |
| 0.3.1 | Light and lines (after Pipe 0.7.3): room light, tone mapping, painted and steel finishes, outlines, edges, zoom to the pointer, 28 segments; plain drawing over 600 parts | ✅ |
| 0.3.2 | Fittings as they look (after Pipe 0.7.4): raised faces and hubs, bolt studs and nuts, valve bodies with bonnets, yokes, handwheels and levers, tee shoulders, weld beads | ✅ |
| 0.3.3 | Equipment as built: skirts with base rings and chairs, saddles with ribs, manways, tank courses, pump casing, bearing frame, coupling guard and finned motor, and the rest of the 17 types | ✅ |
| 0.3.4 | Steel and supports as built: root fillets, base plates with anchor bolts, cap and end plates, beams stopped at column faces; shoes with cradle, web and base plate, guide angles, stop plates, anchor stiffeners, riser clamps | ✅ |
| 0.3.5 | Pipe rack as one object: bents, tiers, struts and end bracing made from its axis, width, spacing, tiers and sections; lines routed over it go onto the tiers | ✅ |
| 0.3.6 | Supports stand on steel: a stool down to the beam below (within 1.5 m); Check reports a support with nothing under it; the rack example's supports on its bents | ✅ |
| 0.3.7 | Platforms and ladders on vertical vessels, columns, agitated vessels and tanks (grating, toe plate, handrails, brackets; caged ladders); angles shown in degrees (bug fix) | ✅ |
| 0.3.8 | Free-standing platforms and stairs; access check (valve handwheels within 2 m of a floor, stairs 30°–45°); the examples' valves in reach | ✅ |
| 0.3.9 | Steel take-off by section (members, racks, platforms; CSV); clashes of pipes and equipment with steel, racks, platforms and stairs | ✅ |
| 0.3.x The look, and steel | 0.3.0 sections and members; 0.3.1 light and lines; 0.3.2 fittings; 0.3.3 equipment; 0.3.4 steel and supports as built; 0.3.5 racks; 0.3.6 supports on steel; 0.3.7 platforms and ladders; 0.3.8 stairs and access; 0.3.9 steel take-off and clashes (`docs/PLAN-0.3-ON.md`) | ✅ |
| 0.4.0 | Sloped lines: a fall per line (towards its end or start) applied by the engine to the path; legs take it up; nozzle runs stay square; branches follow their tee; reported when it cannot be taken; in the PCF and the line list | ✅ |
| 0.4.1 | Route Again goes round clashes: a square route (A* on a grid of the ends, obstacle edges and steps, turns an elbow apart) kept only if it clears clashes and draws as well; a Route again button on each pipe clash | ✅ |
| 0.4.2 | Auto-route between two nozzles or tee ends (Op::AutoRoute): round obstacles, rack tiers at a quarter cost, low runs at 1.5×, rests on the bents crossed; Piping › Auto-route | ✅ |
| 0.4.3 | Nozzles moved and turned in 3D (Op::MoveNozzle: round a round shell, up, out; arrows and 45° buttons); lines follow and skewed ones route again; components kept in place when a line is routed again; Route a line from a nozzle | ✅ |
| 0.4.4 | Line spacing on racks: the spacing rule (flange beside pipe and insulation, or both insulated pipes, plus 25 mm), Check finds lines too close on a tier, Space the lines per tier on the rack's card | ✅ |
| 0.4.5 | Routing finished off: tier snap when dragging runs and corners; guides and an anchor on auto-routed lines; the router looks up to 30 m out; riser clamps need steel beside them; large plants a quarter lighter | ✅ |
| 0.4.x Routing | 0.4.0 sloped lines; 0.4.1 Route Again avoiding clashes; 0.4.2 auto-route; 0.4.3 nozzles moved in 3D; 0.4.4 rack spacing; 0.4.5 finishing (asked for as 0.4.5 before the catalogue) | ✅ |
| 0.5.x Catalogue gaps | Valve/cap/gasket/bolt weights; spectacle blinds; control and relief valves; instruments; small bore | ⬜ |
| 0.6.x Drawings | Plot plan; GA with dimensions; title blocks; nozzle orientations; take-off report and DXF | ⬜ |
| 0.7.x Exchange | STEP import; IFC export; equipment detail | ⬜ |
| 0.8.x Big plants and teams | Areas on demand, history, several users; From Schema alongside | ⬜ |
| Parked | Datum Library: the shared data repo for every app's tables (see Decisions, 2026-11-08) | 💭 |
| 1.0 | Catalogue validated against its sources, user guide, signed installer | ⬜ |

---

## 4. Session log

### 2026-11-03: Session 1 (0.1.0)
- Read the hub (CLAUDE, MEMORY, FAMILY, BRAND, status 2026-11-01, brain) and the reference apps (Plan's shell and updater, Pipe's shell, 3D view, library, PCF reader and units, Schema's object model, Mesh).
- Built the engine (catalogue with sources, parts, equipment, model, edits, routing, checks with parry3d, lists, PCF, glTF, examples, hardening): 25 engine tests (each several cases), clippy clean, `cargo deny` clean.
- Built the window from Pipe's shell: catalogue panel, 3D view, Inspector, bottom tabs, ribbon, File page, print, help. UI tests (30 checks) drive the real engine through a bridge.
- Released 0.1.0, then 0.1.1 (lines follow moved equipment; Route Again), 0.1.2 (exact snap preview; slide components; branch and double-click fixes), 0.1.3 (PCF read and solved by Datum Pipe's own engine; glTF validated; every check with a failing and passing case; take-off test), 0.1.4 (print and help checks, screenshots, site.json, final check).
- Releases: the release workflow had to run once on a push to be registered; publishing failed with 403 for 0.1.0 and 0.1.2 (also on re-run), while 0.1.1, 0.1.3 and 0.1.4 published at once; 0.1.4 was published last so it is "latest".

**Summary of the run**
- *Released:* 0.1.1, 0.1.3 and 0.1.4 are published on GitHub Releases (0.1.4 is "latest"). 0.1.0 and 0.1.2 built their installers, but the publish step failed twice with 403 "Resource not accessible by integration" (runs 41709198474 and 41711771070; the 0.1.2 run keeps its installer as the artifact DatumLayout-0.1.2). To fill the gap: check Settings › Actions › General › Workflow permissions is "Read and write", re-run those two runs' failed jobs, then re-run the 0.1.4 run (41716004166) so 0.1.4 is "latest" again.
- *What works:* the plot (grid, coordinates, plant north, areas); the six parametric equipment types with nozzles, placed by drag and drop, moved with arrows, edited in the Inspector; routing with orthogonal guides (spec elbows LR/SR at 90°/45°, reducers at nozzles of another size, weld-neck flange + gasket + bolt set at flanged nozzles; tight turns and odd angles reported, not drawn); valves, strainers, flange pairs, tees and reducers that snap onto pipes by the engine's rule (exact preview while dragging) and split them; branches from tees; resizing; moving runs; lines following moved equipment; Route Again; undo/redo; the clash check (pipe–pipe, pipe–equipment, pipe–ground, 25 mm) and the connection, class and number checks; line list, equipment list, take-off, CSV; PCF per line or all (read and solved by Datum Pipe's own engine); glTF (Khronos validator clean); print; ? cards, getting started, glossary, sources; three examples + "Find the clashes"; plug-in packs (folders).
- *Tests:* 31 engine tests (geometry against the tables, ports, gaps, lengths, turns, resizing, branches, moving equipment, every check, take-off, exchange with Pipe's reader, glTF, hardening with random edits, damaged files and a 2,376-part speed gate at about 60 ms); 37 UI checks driving the real engine; `scripts/verify.sh` with Datum Pipe's real engine; clippy and cargo deny clean.
- *Cut (brief's cut order):* eccentric reducers; the walk view. glTF and 45° elbows were kept. Also not done: zip plug-in packs (folders only), valve weights in the PCF, automatic jogs when a move cannot be taken by the runs (reported; Route Again).
- *Speed:* 2,376 parts draw as 181k triangles (low detail above 1,500 parts); 123 ms a frame in Chromium's software renderer with no graphics card in the test machine; not yet measured on a real PC.
- *2-minute demo:* (1) File › Examples › Pump suction and discharge. (2) Drag a Gate valve from the catalogue onto the 6" header between the two tees: the marker shows where it snaps; drop it. (3) Click the header in the Lines tab, Piping › One size larger: the valve, tees, cap, elbow and blind all become 8". (4) F5 (Check): no clashes. (5) Click 4"-P-1003-CS1 in the Lines tab, Home › To Datum Pipe: save the .pcf; in Datum Pipe, File › Import a piping component file.

---

### 2026-11-08: Session 2 (catalogue data)
- Wrote `docs/briefs/CATALOGUE-PACK.md`, a brief for an outside helper to build the parts tables in the app's exact formats (Part A: tables read today; Part B: new part types; Part C: checks and a report).
- Reviewed the first two files: flanges.csv (115 rows, classes 150–2500, all accepted, classes 150/300 match the built-in table to 0.01") and valves.csv (433 rows, all accepted; real swing-check lengths replace the built-in ones, which were globe lengths; class 300 1¼"/1½" check, 16" globe and mm-converted rounding sent back for checking). Not merged yet: the set is merged together when complete.
- Discussed and parked a shared Datum Library (Decisions).

### 2026-11-08: Session 3 (0.1.5 to 0.2)
- The user handed over 0.1.5 to 0.2.0 to be done unattended, in the order of `docs/PLAN-0.2.md` (industry gap analysis): the catalogue, then working with many items, routing edits, views, imports, lists and checks, then the class editor.
- 0.1.5: merged the outside helper's flanges, valves and fittings (see Decisions); eight example classes; all six ratings; measure tool.
- 0.1.6: multi-select and group move, copy, turn, mirror and delete; engine test `groups_move_copy_rotate_and_mirror_cleanly`; UI checks for Ctrl+A, Ctrl+D, mirror and undo.
- 0.1.10: valve list, butt-weld count, design rules (engine tests with failing and passing cases; UI checks for the list, a rule and undo).
- 0.1.9 (the user's request mid-run): Datum Mesh's shell studied (its UI test run for screenshots) and copied: steps bar, plant tree, context bar, tool strip, properties card; UI checks for each; the filter bug the new check found fixed; site.json brought up to date for 0.1.5–0.1.9.
- 0.1.8: saved views; line list import and check; PCF import (round-trip test over every example); UI checks with real file choosers.
- 0.1.7: move corners, add and remove jogs (engine tests on every example line: components return to the same place); colour by with a key; hide/isolate; section box; UI checks for each.

### 2026-11-08: Session 4 (0.2.x)
- The user confirmed the family flow (Schema → Layout → Pipe; PCF as the hand-over, a documented plain-text format we read and write with our own code) and asked for a few small 0.2 releases to view in the morning, the look kept in step with Datum Mesh (Datum Pipe is getting the same).
- 0.2.0: the Library.
- 0.2.9: butterfly valves (Velan dimensions via wermac.org, checked against our gate table); UI check 7o.
- 0.2.8: weights (763-row table, pipe computed), line and take-off weights, PCF WEIGHT; Datum Pipe reads them.
- 0.2.7: weldolets and sockolets (46 rows, all checked against a second source), class branch tables, rack example's drain on a weldolet; verify.sh with Pipe 6cbb95a: all solved.
- 0.2.6 (2026-11-09): the user asked for in-session research instead of waiting for the outside helper; plan in docs/PLAN-0.2-NEXT.md (0.2.6–0.2.10). The default network blocked catalogue sites; a research environment was created (approved by the user). Reducing tees (84 rows) and reducers (91 pairs) read from Texas Flange, cross-checked with Wermac (all agree); verify.sh with Datum Pipe 6cbb95a: all examples solved.
- 0.2.5: crosses; engine test (two branches, PCF both ways, old files), UI check routing the second branch; hardening now drops crosses and supports too.
- 0.2.4: eccentric reducers; two engine tests (free end, pump suction); Datum Pipe eca6ebb read and solved flat-top and flat-bottom files written by a temporary program (removed).
- 0.2.3 (2026-11-09, the user: moving equipment felt weird; more from Datum Mesh): drag on the plot, nudge, Move to…, view cube, status badges; three window bugs found by the new checks.
- 0.2.2: pipe supports; `scripts/verify.sh` with Datum Pipe eca6ebb: every example solved, the rack's lines read with their supports and no warnings.
- 0.2.1: From the P&ID: plant package format, import, Route Listed Lines, component-order check; brief for Schema.

### 2026-11-10: Session 5 (0.2.10, the workspace)
- The user: the UI still did not look like Datum Mesh's and felt cluttered; make it look professional first, with the class editor, so they can evaluate the app.
- Cloned Datum Mesh (read only), ran its UI test with SHOTS to get its screenshots, compared with ours: title bar, bottom console, hints, legend, view ground, card head, tree eyes, steps column.
- 0.2.10: the workspace changes above and the pipe class editor; UI checks 7h2 (editor), 8a (quiet view), 8c (first look, light and dark screenshots).
- Found while validating: no built-in class was invalid except that "bolts" was missing from the validator's list (fixed); test `every_builtin_class_is_valid`.
- The user asked to see screenshots first: a tour of 14 screens, 11 proposals marked up; all agreed; 0.2.11 built them, each with a UI check (8d) and screenshots.
- 2026-11-12: the user found the library small and hard to reach; agreed plan 0.2.12 Parts panel, 0.2.13 more equipment, 0.2.14 the user's own templates.
- 0.2.12 Parts panel, 0.2.13 eleven equipment types, 0.2.14 templates, shipped as agreed (the user checks next morning).
- Disk filled once (target 25 GB): build with `CARGO_INCREMENTAL=0`; Mesh's target removed.

### 2026-11-19: Session 6 (0.3.0)
- Full checks on 0.2.14 (49 engine, 157 UI, licences, Datum Pipe 21/21); a comparison with the established tools for the user; the plan `docs/PLAN-0.3-ON.md` agreed.
- 0.3.0: steel sections and members (column, beam, brace): Parts › Steel, the steel tool in the view (snaps to member ends), the member card, the tree, the Library page.

- 0.3.1: light and lines from Datum Pipe 0.7.3 (room light, finishes, outlines, edges, zoom to the pointer, smoother curves); before/after close-ups compared.

- 0.3.2: fittings as they look (bolts and nuts, raised faces, valve bonnets, yokes, handwheels and levers, tee shoulders, weld beads); valve and fitting close-ups checked.

- 0.3.3: equipment as built (skirts, saddles, manways, tank courses, pump and compressor trains with finned motors, sphere legs and tie rods, and the rest); a gallery of all 17 types compared before and after.

- 0.3.4: steel and supports as built (fillets, base, cap and end plates, beams stopped at column faces; shoes, guides, stops, anchors, riser clamps); close-ups compared before and after.

- 0.3.5: pipe rack as one object (Parts › Steel › Racks, card, tree), lines snap onto its tiers in the engine; the rack example stands on a rack; UI check 8h.

- 0.3.6: supports stand on steel (stool to the beam below); Check reports a support with nothing under it; rack example supports on its bents.

- 0.3.7: platforms and caged ladders on vertical items (Platforms tab); V-301 in the rack example has one; fixed angles shown as radians on the card (rotation, plant north); UI check 8i.

- 0.3.8: free-standing platforms and stairs (Parts › Steel › Access, cards, tree), access check in Check; examples made accessible; UI check 8j.

- 0.3.9: steel take-off (Take-off tab, Steel CSV) and clashes with steel; examples clear of their steel; UI check 8k. The 0.3 series is complete.

- 0.4.0: sloped lines (card Fall, engine applies, legs take it up, branches follow), PCF and line list; UI check 8l.

- 0.4.1: Route Again goes round clashes (autoroute.rs); Route again button on pipe clashes; UI check 8m.

- 0.4.2: auto-route between two nozzles along racks (Piping › Auto-route), rests on bents; UI check 8n.

- 0.4.3: nozzles moved and turned in 3D (arrows, 45° buttons), Route a line from a nozzle; fixed components moving to another run when a line was routed again; UI check 8o.

- 0.4.4: rack spacing (rule, Check, Space the lines on the rack's card); UI check 8p. The 0.4 series is complete.

- 0.4.5: tier snap on drags, guides/anchor on auto-routed lines, wider router search, riser clamp check, lighter large plants.

## 5. Known limits

- Eccentric reducers and the walk view are not in 0.1 (cut list).
- Plug-in packs are folders only (no zip yet).
- Turning equipment, or a move no run can take (a sideways move of a single straight leg), leaves its line skewed and reported until Route Again; Route Again does not yet look for clashes.
- Dimension tables are typical catalogue values; they are checked against their sources before 1.0.
- Datum Pipe's PCF reader has no 22" bore (reads it as 20") and no cap (reads a short pipe): noted for Datum Pipe's chat.
- Not yet run on a real Windows PC by the user; the 3D view was checked in Chromium's software renderer.
- Hub task: add Datum Layout to `apps.json` (id layout, accent #3A5A78), copy `docs/brand/datum-layout-icon.svg` to the hub's `brand/`, and the rest of the hub's list (AppGlyph, phrases, nine-app hero, FAMILY §1, Datum Home's list, brain).

---

## 6. How we work

1. The user reviews a release and sends screenshots.
2. Reproduce first.
3. Big asks get a plan file and questions; build after the answers.
4. Engine first (with a test), then the UI.
5. Check every change in the window (`SHOTS=dir node tests_ui/run.cjs`).
6. Add a UI test for every bug.
7. Run all checks: clippy `-D warnings`, `cargo test` (with the geometry, exchange and hardening tests), the UI type-check and UI tests, `cargo deny check`.
8. Release.
9. Report in plain language: what changed, what was checked, what is not done.
