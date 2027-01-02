# What's new in Datum Layout

## 0.4.17 — 2027-01-02
4D pictures for reports: the last step of the 4D view.

- **Picture** (on the 4D timeline) saves the view as it is on the date, as a PNG. The plan's name, the date, Now or Planned, and the plant's name are written top left; the legend with its counts is written bottom right. The selection's highlight and arrows are left out of the picture.
- **Weekly pictures…** saves one picture a week between two dates (the first and last steps to start with) into a folder you choose, each named by its date. The camera stays as it is, and the timeline goes back to the date it was on.
- **Saved views remember 4D:** Save View while 4D is on remembers it, with Now or Planned. The view comes back in 4D when the plan's 4D file is open, and says so when it isn't.
- **Help:** the 4D help card explains both.

- **0.4.15 and 0.4.16 are in this release.** Their Windows builds stopped on a test that read the 4D example with Windows line ends, so they were never published. The app was not affected, and the test and the example files are fixed.

This completes the 4D view from Datum Plan (0.4.15–0.4.17). Next: vendor 3D models (0.5), and Datum Plan's calendars in the 4D file when they are published.

## 0.4.16 — 2027-01-02
4D in the window: play Datum Plan's build sequence on the 3D model.

- **View › Open 4D** opens Datum Plan's 4D file (`<plan>.d4d.json`) and colours the model by state on the plan's status date:
  - not started: grey, faint, or hidden (a switch);
  - in progress: amber, with its % on the card;
  - complete: green;
  - temporary: purple;
  - removed: hidden, or a faint red ghost (a switch);
  - objects in no task: their own colours, faded.

  Every part takes its object's state, so a valve's flanges and bolts go with the valve. The legend gives the counts for the date. **Colour by › 4D** switches back to it.
- **The timeline under the 3D view:**
  - **Play** steps through every day a task starts or finishes.
  - **Step** back and forward, a day or a week at a time, or type a date.
  - **Status date** jumps to the plan's.
  - **Now / Planned** chooses which dates give the states.
- **Under way** lists the tasks running on the date, with their % and objects, critical ones marked ◆. Click one to select and frame its objects.
- **The card** of a selected equipment item, line or valve shows its 4D state and its tasks with their roles.
- **Checks › 4D:**
  - objects of the plan not found in this plant;
  - how many objects are in no task;
  - a plant changed since the plan was linked (compared with the saved file), or one not yet saved;
  - objects with different roles on overlapping tasks.
- **Remembered:** the 4D file is remembered for each saved plant and opened with it. If it has moved, Layout says so and you can open it again. **Close 4D** forgets it. The plant file never depends on the schedule.
- **Working days:** planned percent counts working days Monday to Friday, until Datum Plan's 4D file carries its calendars (the 4D help card says so).
- **Help:** a new 4D help card.

Next: snapshots of the 4D view for reports (0.4.17).

## 0.4.15 — 2027-01-02
4D, first step: the engine reads Datum Plan's 4D file and works out the state of every object on any date. The window comes in 0.4.16.

- **Reads the 4D file** (`<plan>.d4d.json`, format 1) that Datum Plan writes when a schedule is linked to a Datum Layout plant.
  - It is read item by item: a damaged task or object is left out and listed.
  - A file of a newer format is refused, and nothing is changed.
  - It is read-only: links are made in Datum Plan.
- **Finds each object in the open plant:** by its id first, then by type, kind and tag (ignoring case). A fresh copy of a plant, such as one of the examples, still links up.
  - An untagged valve or fitting is known by `<line number>/<kind><n>`, for example `8"-P-1001-CS1/tee1`, with the plant file's kind names.
- **States on any date,** planned or now:
  - the states are not started, in progress (with %), complete, temporary and removed;
  - they follow each task's role (build, temporary, remove);
  - an object on several tasks follows the task that started last.
- **Planned percent** counts working days, Monday to Friday, until Datum Plan's 4D file carries its calendars. Now percent rises to the task's % on the status date, then to 100 at its finish.
- **Every part of the model takes its object's state:** a line's pipe, a valve's flanges, gaskets and bolts, equipment and steel.
- **For each date it also gives:**
  - the legend's counts;
  - the tasks under way;
  - the timeline's steps (every day a task starts or finishes).
- **4D checks:**
  - objects in the plan but not in the plant;
  - objects of the plant in no task;
  - a plant changed since the plan was linked (by the checksum of the saved file);
  - objects with different roles on tasks that overlap.
- **Tested against Datum Plan's worked example.** All 17 objects are found, by id in its copy and by tag in a fresh copy. On the status date: 9 not started, 5 in progress (the first suction line at 25 %) and 3 complete. Planned: 50 %, 2 of 4 working days. After the last finish, all are complete.

Next: the 4D view in the window (0.4.16): colour by state with a legend, the timeline, and the tasks under way.

## 0.4.14 — 2026-12-28
glTF with the plant's structure: a viewer or another program can tell which object is which.

- **The glTF export is now the plant's tree:**
  - the plant at the top;
  - Equipment: each item, with its body, nozzles and platforms;
  - Piping: each line, with its pipe and fittings, and each valve or component with its own flanges, gaskets and bolts;
  - Steel and access: members, racks, decks and stairs, each by its tag.

  Before, it was a flat list of parts.
- **Each object carries its identity in the file.** Items, lines, components, nozzles and steel have their tag, id and kind, and whether the id came from the P&ID. Lines also carry size, class, rating, fluid, insulation and area. Equipment carries its type and sub-type, and actuated valves their actuator.
- **Checked:** the Khronos glTF validator still reports no errors or warnings on every example. A new test confirms every node is reached once from the plant, and that a P&ID's tags and ids arrive in the file.
- **Help:** the Exports help card explains both exports.
- **Ribbon:** IFC is now marked for 0.7 instead of 0.4.
- **CI:** the automatic checks now run on Linux and Windows. macOS was dropped because its runner kept cancelling, and the app is Windows first.

Next: vendor 3D models (0.5).

## 0.4.13 — 2026-12-28
Identity: items from a P&ID keep who they are through renames and new revisions.

- **Valves keep their P&ID tag and id.** Route Listed Lines gives each valve it places the tag and id the P&ID has for it. Two gate valves on one line, HV-1 and HV-2, stay two different valves. A copied line's valves get no tag, so tags are not doubled.
- **Lines keep their P&ID id.** When the P&ID renumbers a line:
  - its row on the line list is replaced rather than duplicated;
  - the routed line takes the new number, keeping its route and components;
  - a note under Checks › P&ID import says so.
- **Equipment is found by its P&ID id first.**
  - An item renamed on the P&ID is renamed in the model and keeps its place and lines.
  - If the P&ID gives a tag to a different object than the one the model's item belongs to, the import does not merge them. It leaves both as they are and says why under Checks.
- **The P&ID comparison checks more:**
  - Lines are matched by their P&ID id first, then by number.
  - It now checks the nozzles each line starts and ends at (a line on the wrong nozzle is a difference even when everything else matches).
  - It checks every tagged component: on the line, with its tag and kind.
- **The card** shows an item's P&ID id, when it has one.

Next: glTF with the plant's structure, each item carrying its tag and id (0.4.14).

## 0.4.12 — 2026-12-28
Checks you can trust. Fixes for findings from a review of 0.4.11: the checks could say "clean" when they were not.

- **Clashes:**
  - **Equipment against equipment** is now checked. Two items on top of each other were never reported before. An item is never a clash with its own nozzles or platforms.
  - **Hard clashes at any clearance:** two parts that touch or overlap are a hard clash, even with the clearance set to 0. A hard clash is worded apart from a clearance finding, which gives the real gap.
  - **No silent passes:** where a shape cannot be measured exactly, its box is used instead.
- **P&ID import:** what a plant package import or Route Listed Lines could not do is now kept with the plant and shown under Checks › P&ID import, until the next import. This covers:
  - a class with no 3D shape;
  - a nozzle added on top of an item;
  - a size or rating not read;
  - a component with no 3D part;
  - a line left to route by hand.

  It was lost behind the success message before. Non-standard ratings and unread line sizes are now reported too.
- **Placing by double-click:** an item now goes to the nearest free spot by its real footprint, and past the edge of the plot rather than on top of another item. Long items such as trains and cooling towers were sometimes placed overlapping.
- **Files:**
  - A file from a newer version of Datum Layout is refused with a clear message. Before, it was opened with what this version did not know left out, and saving lost it.
  - A damaged file now keeps every list it can read: saved views, line list, pipe classes, steel, racks, decks and stairs, as well as equipment and lines.
- **Exchange proof:** Datum Pipe is pinned to a known version, so the test changes only when we move the pin.
- **Help:** the Clearance help card explains hard and clearance clashes.

Next: identity (0.4.13). A valve keeps its P&ID tag and id, and a line keeps its id when renumbered.

## 0.4.11 — 2026-12-07
Actuated valves, relief valves and double block-and-bleed: the last step of the equipment library.

- **Actuators:** gate, globe, ball and butterfly valves can now have an actuator instead of a handwheel or lever, chosen on the valve's card:
  - **Pneumatic, spring return:** fails safe. Use it for shutdown and blowdown valves (SDV, BDV).
  - **Pneumatic, double acting.**
  - **Electric motor operator:** for motor-operated valves (MOV).

  The tag gives the duty, for example SDV-101, BDV-101, MOV-101 or ROV-101.
- **How actuated valves are drawn and handled:**
  - A gate or globe valve gets a diaphragm case, with a spring can for spring return. A ball or butterfly valve gets a scotch-yoke housing with its cylinder, and a spring can for spring return. An electric operator has its motor, handwheel and control box.
  - The face to face stays the valve's own.
  - The actuator shows in the valve list, the material take-off and the piping component file.
  - Actuated valves are worked remotely, so the access check no longer reports them out of reach.
- **Double block-and-bleed valve** (new): two ball valves and a bleed valve between them in one flanged body, with a lever on each ball.
  - It is about 1.6 ball valves long. This is a rule of thumb, not a table, and its weight in the take-off is marked estimated.
  - It is allowed wherever the pipe class allows ball valves.
  - It goes to Datum Pipe as a valve, described as a double block and bleed, and reads back as one.
  - It is on the Fittings ribbon and in Parts › Valves.
- **Relief valve (PSV)** (new): a spring-loaded relief valve placed like equipment, from Parts › Relief valves.
  - The inlet faces down at its inlet elevation (on its card) and the outlet faces to the side.
  - Route the inlet line from the vessel or line it protects, and the outlet line to the flare or vent header.
  - Its type is its inlet and outlet size, from 1" × 2" to 8" × 10". Changing the type changes both connection sizes.
- **Help:** a new help card explains all three.

This completes the equipment library planned for 0.4. Next: the catalogue (0.5).

## 0.4.10 — 2026-12-07
Refrigeration and cooling: the fifth step of the equipment library.

- **Chiller** (new): evaporator and condenser shells side by side with their water boxes, a centrifugal or screw compressor on top, and the control panel. Connections: chilled water supply and return, cooling water in and out.
- **Cooling tower** (new): one to four induced-draught cells on a basin, with louvres, the fan deck and a fan stack for each cell, and the hot water riser. Connections: hot water in, cold water out, make-up, blowdown. The number of cells is its type; the cell size is on the card.
- **Refrigerant receiver:** a new type of horizontal drum, with its level gauge, equaliser and relief connections.
- **Hairpin and double-pipe exchangers:** new types of the shell-and-tube exchanger. Two legs, one above the other, joined by a return bonnet (hairpin) or a U-bend (double pipe), on two support frames.
- **Plate-fin exchanger:** a new type of the plate exchanger. A brazed aluminium core standing on its frame, with headers near the top and bottom.
- **Lines stay connected:** the new exchanger types keep the tags N1 to N4, so their lines stay connected when you change type.
- **Datasheet:** changing back to a plain drum or exchanger removes the type line from the datasheet.
- **Finding them:** chillers and cooling towers are in Parts › Refrigeration and cooling. A new help card explains these types.
- **Security:** updated the JSON library (serde_json 1.0.157) for two advisories about crafted input.

Next: actuated valves, relief valves and double block-and-bleed (0.4.11).

## 0.4.9 — 2026-12-06
Skids: the fourth step of the equipment library.

- **Package (skid) types**, chosen on its card. Each is drawn on its skid of beams and deck, with its usual connections:
  - **General package:** enclosure and control panel (as before).
  - **Lube oil console (API 614):** reservoir with main and standby pumps, twin coolers and filters. Connections: supply, return, cooling water in and out.
  - **Seal gas panel (API 692):** panel with gauges and controllers, twin filters. Connections: supply, to the seals, vent.
  - **Chemical dosing skid:** bunded tray, tank with mixer, two metering pumps. Connections: fill, injection.
  - **Instrument air package:** compressor enclosure, aftercooler, two dryer towers, receiver. Connections: air out, condensate drain.
  - **Nitrogen generator (PSA):** air filters, two adsorber towers, buffer vessel, analyser panel. Connections: air in, nitrogen out, vent.
  - **Fuel gas conditioning skid:** knock-out drum, twin filter-coalescers, superheater. Connections: gas in and out, liquid drain, heating medium in and out.
  - **Metering skid:** inlet and outlet headers, two meter runs with valves, flow conditioners and meters, analyser cabinet.
- **Changing the type** brings that type's connections; ones a line uses stay.
- **Finding them:** Parts › Packages; search by service (for example "lube oil", "seal gas" or "API 614"). A new help card explains them.

Next: refrigeration and cooling (0.4.10).

## 0.4.8 — 2026-12-05
Machinery trains: the third step of the equipment library.

- **Machinery train** (new): a driver, a gearbox if it needs one, and the machine it drives, on one base frame and lined up on the shaft, with a coupling guard at each coupling. It moves, turns and copies as one item.
- **Six types**, chosen on its card:
  - motor and centrifugal compressor;
  - motor, gearbox and centrifugal compressor;
  - steam turbine and centrifugal compressor;
  - gas turbine, gearbox and centrifugal compressor;
  - motor, gearbox and barrel pump (BB5);
  - steam turbine and barrel pump (BB5).
- **Shafts line up for you:** the gearbox is turned so its high output shaft meets the driven machine, and the driver and gearbox stand on pedestals when the driven shaft is higher.
- **Connections:** suction and discharge on the driven machine; the driver's cooling water, steam or fuel gas connections, and the gearbox's lube oil in and drain, come with them.
- **Changing the type** keeps the suction and discharge and their lines. Connections the new type does not have are removed, unless a line uses one (for any item, not only trains).
- **Finding it:** Parts › Machinery trains, drivers and gearboxes; search "train" or "string". A new help card explains it.

Next: skids (0.4.9).

## 0.4.7 — 2026-12-05
Compressors, drivers, gearboxes and positive-displacement pumps: the second step of the equipment library.

- **Centrifugal compressor types**, chosen on its card:
  - **horizontally split** (API 617, as before);
  - **barrel**, with its end covers;
  - **integrally geared**, a bull gear with a stage at each end of two pinions;
  - **screw** (API 619).
- **Reciprocating compressor**: two, four or six throws. The larger have suction and discharge pulsation bottles, with suction on top of the suction bottle and discharge on the discharge bottle.
- **Driver** (new): a small motor, a large motor with its air-water cooler (cooling water connections), a steam turbine (steam in and exhaust) or a gas turbine package with its filter house, exhaust stack and fuel gas connection.
- **Gearbox** (new): parallel shaft (API 613) or epicyclic, with lube oil in and drain.
- **Positive-displacement pump** (new): plunger (API 674), screw or gear (API 676), or diaphragm metering (API 675).
- **Changing the type** redraws the item and moves its connections to where that type has them; sizes and lines stay, and the lines follow.
- **Finding them:** Parts › Pumps and compressors, and a new group Parts › Drivers and gearboxes. Search by API number or type (for example "API 674" or "epicyclic").
- **Help:** a new help card explains the types.

Next: machinery trains (0.4.8).

## 0.4.6 — 2026-12-05
Pump types (API 610). The first step of a larger equipment library.

- **Types for each pump.** An equipment item can now have a type, chosen on its card (General tab): its shape, typical sizes and the places of its suction and discharge go with it.
- **Centrifugal pump:**
  - **OH1:** overhung, foot mounted;
  - **OH2:** overhung, centreline mounted (as before);
  - **BB1 and BB3:** between bearings, axially split, with the split flange and side nozzles;
  - **BB2:** radially split, with centreline feet and top nozzles;
  - **BB4:** ring sections held by tie bolts;
  - **BB5:** a barrel with its bolted discharge cover.

  Each has bearing housings at both ends, a coupling guard and the motor.
- **Inline pump:**
  - **OH3:** bearing frame and lantern;
  - **OH4:** rigidly coupled;
  - **OH5:** close coupled;
  - **OH6:** high speed, with its gearbox.
- **Vertical pump** (new):
  - **VS1, VS2 and VS3:** wet pit, with diffuser bowls, a volute or an axial-flow bowl;
  - **VS4 and VS5:** sump pumps under a cover plate;
  - **VS6 and VS7:** can pumps.

  The discharge head and motor stand at grade, and the column hangs down by its setting depth.
- **Changing a pump's type** redraws it and moves its suction and discharge to where that type has them. Their sizes and lines stay, the lines follow, and a line left skewed is routed again.
- **Finding them:** search the Parts panel by type (for example "BB5" or "can"). The type shows in the plant tree and on the datasheet.
- **Help:** a new help card explains the types.

Next: compressors, drivers, gearboxes and positive-displacement pumps (0.4.7).

## 0.4.5 — 2026-12-03
Routing, finished off.

- **Tier snap on edits:** drag a level run or a corner over a pipe rack to within 0.75 m of a tier, and the run goes onto the tier, its shoe on the beam, as routing already did. The legs at its ends take up the step.
- **Supports on auto-routed lines:** a line auto-routed along a rack gets guides on the first and last bents it crosses, an anchor on the middle one, and rests between. Before, it had only rests.
- **The router looks further:** when there is no way within 6 m of a line's ends, Route Again and auto-route look up to 15 m, then 30 m, out.
- **Riser clamps:** Check reports a clamp on an upright pipe with no beam beside it to bear on (within 0.3 m of the pipe, up to 0.6 m below the clamp).
- **Large plants are quicker:** over 600 parts, flanges are drawn as their plates, gaskets (hidden between flanges) are left out, and so are handwheel rims and very small plates. The 2,000-part test plant draws about a quarter fewer triangles.

Next: the catalogue gaps, which need manufacturers' data.

## 0.4.4 — 2026-12-03
Line spacing on racks. This closes the routing series, 0.4.

- **The spacing rule:** lines side by side on a rack's tier need, centre to centre, the larger of two allowances, plus a 25 mm gap:
  - one line's flange beside the other's pipe and insulation (flanges staggered), either way round;
  - both pipes with their insulation.
- **Check** reports neighbouring lines on a tier closer than that, with the distance and what they need.
- **Space the lines:** each tier on the rack's card has this button. It moves the lines on that tier apart just enough, keeping the first line where it is, and squares each moved line's legs again. If the lines no longer fit inside the rack, it says how much width is missing.

The 0.4 series is done: sloped lines, Route Again round clashes, auto-route along racks, nozzles moved in 3D, and rack spacing. Next is 0.5, the catalogue gaps, which need manufacturers' data.

## 0.4.3 — 2026-12-03
Nozzles moved and turned in 3D, and a line started from a nozzle.

- **Nozzle arrows:** select a nozzle (from its item's Nozzles tab, or right-click it › Select nozzle) and drag its arrows in the 3D view:
  - **up or down** the shell;
  - **out**, for a longer neck;
  - **round** a round shell (a vertical vessel, column, agitated vessel or tank), to the nearest 45° of facing.
- **Turn buttons:** the nozzle's card has 45° clockwise and anticlockwise buttons.
- **Lines follow.** A line left leaving its nozzle at an angle is routed again, and so is a branch whose tee the move shifted.
- **Components stay put:** when a line is routed again (by a turn, or by Route Again), its valves, tees and rests go back to the nearest point of the new route to where they were. Before, they could land on a different run.
- **Route a line from a nozzle:** right-click a nozzle › Route a line from N1, then click the corners as usual.

Next: line spacing on racks (0.4.4).

## 0.4.2 — 2026-12-03
Auto-route between two nozzles, along racks.

- **Auto-route** (Piping): click a nozzle (or a tee's branch end), then the one to route to. The engine finds the way and adds the line, with its elbows, flanges and reducers placed as for any line.
- **How the way is found:**
  - it goes round equipment, steel, platforms and other lines, with the clearance;
  - it leaves and arrives along each nozzle's own run;
  - its turns are an elbow's room apart, with as few bends as it can.
- **Along racks:** a run on a pipe rack's tier counts for a quarter of its length, and a run below 2.2 m outside a rack counts for one and a half times its length. So a line between two vessels goes up onto the rack, its shoes on the tier beams, rather than across the plot at head height.
- **Rests on the bents:** where the new line runs along a rack's tier, it gets a rest on each bent it crosses.
- **Route Again** shares the same router. Its button now reads "Auto-route" beside it on the ribbon.

Next: move and turn nozzles in 3D, and start a line from a nozzle (0.4.3).

## 0.4.1 — 2026-12-03
Route Again goes round what a line clashes with.

- **Route Again** (Piping, or the new **Route again** button beside a pipe clash in the Clashes list; of two pipes the button moves the smaller) still squares the line to its nozzles and tees first. If the line then still clashes with equipment, steel, platforms or another line, it is routed round them.
- **How the new route is found:**
  - it is square and leaves and arrives along each nozzle's own run;
  - it keeps the clearance plus the flange radius and the insulation;
  - its turns are always far enough apart for their elbows;
  - it has as few bends as it can.
- **The line keeps its components:** valves and supports go back on the new route, where they were or at the nearest free place.
- **A detour is kept only if it is better:** it must clear clashes without adding routing problems or design-rule findings, such as a support left with nothing under it. Otherwise the squared route stays, and the message says how many clashes are left.
- **In the "Find the clashes" example**, Route again takes the utility line round line A. Line B stays over vessel V-303: the only way round leaves the rack and its supports with nothing under them, so moving the vessel is the fix. The drain 10 mm above the ground stays reported too.

Next: auto-route between two nozzles, along racks (0.4.2).

## 0.4.0 — 2026-12-03
Sloped lines. The first step of 0.4, routing.

- **Fall:** a line can fall so it drains, from 1:1000 to 1:50, towards its end or its start, chosen on its card. The line stays as you drew it, level, and the model falls:
  - every run falls by its length in plan;
  - the vertical legs stretch or shorten to take the fall up;
  - a run that leaves a nozzle or a tee stays square to it, and a level that ends at one is held there and rises back from it.
- **Branches follow:** a branch off a falling header moves down with its tee, to its first vertical leg.
- **Elbows** on a sloped line are fitted a little off square (within 3°), as they are built.
- **When a fall can't be taken** (a level between two nozzles with no vertical leg, or a leg too short for the fall), the line is reported, with what to do.
- **Datum Pipe:** the fall goes over in the PCF's coordinates. The line list (and its CSV) has a Fall column.
- **Supports** stay level under a sloped pipe and stand on the steel below with a stool.

Next: Route Again avoids clashes (0.4.1).

## 0.3.9 — 2026-11-21
Steel in the take-off and the clash check. This closes the 0.3 series.

- **Steel take-off:** the Take-off tab lists the rolled steel by section. Each row gives the number of members, the total length, the mass per metre and the weight, and which members, racks and platforms it is in, with a total. **Steel CSV** exports it. Grating, plates, stairs, ladders and handrails are not weighed.
- **Clashes with steel:** Check finds pipes and equipment that touch or come within the clearance of steel members, pipe racks, platforms, stairs, and platforms on equipment ("Pipe–steel", "Equipment–steel"). A few pairs are left out because they meet by design:
  - steel against steel;
  - a support against the steel it stands on;
  - a stair against its platform;
  - an equipment platform against its own item.
- **The examples are clean:** two of 0.3.8's operating platforms touched the vessels' skirts, and the exchanger's touched its rear head. They were moved and resized.

The 0.3 series is done: the model looks as built, and the plant has its steel, racks, supports on steel, platforms, ladders and stairs, an access check, and a steel take-off. Next is 0.4, routing: sloped lines first.

## 0.3.8 — 2026-11-21
Free-standing platforms, stairs and an access check.

- **Platform** (Parts › Steel › Access): click two opposite corners. The floor goes at the working elevation. It stands on legs, at most 6 m apart, with edge beams and joists at most 1.5 m apart. It has grating, toe plates and handrails. Its card changes the floor, the corners and the sections.
- **Stair:** click its foot, then its top. Over a platform, it lands at the platform's floor. It has stringers, treads about 180 mm apart, and handrails. Its card shows the rise, the run and the slope.
- **Access check:**
  - Check (F5) reports a valve whose handwheel or lever is more than 2 m above the floor under it, and gives the height. The floor can be grade, a platform, or a platform on equipment, reaching 0.6 m beyond its edge.
  - Check also reports a stair steeper than 45° or shallower than 30°.
- **The examples are in reach:**
  - The pump discharge valves sit lower on their risers.
  - The exchanger and the pipe rack runs each have two operating platforms with stairs.
  - The rack's drain valve is lower.

Next: steel in the take-off with weights, and in the clash check (0.3.9).

## 0.3.7 — 2026-11-21
Platforms and ladders on vessels and columns.

- **Platforms:** on the new Platforms tab of a vertical vessel, column, agitated vessel or tank, **Add a platform**. Each has:
  - a floor height above the item's base;
  - an arc (all round, or part of it);
  - a width out from the shell.
- **How it is drawn:** grating, a toe plate, handrails with posts, and brackets with knee braces back to the shell. It moves and turns with the item and goes to the glTF.
- **Caged ladders** climb from the platform below, or from grade, up through the platform. A ladder has rungs every 300 mm, hoops and straps from 2.2 m up, and handholds above the floor. The ladder can go on any part of the arc, or be taken off.
- **The example "Small pipe rack run"** has a platform with a caged ladder on V-301.
- **Fixed:** the card showed angles kept in degrees (an item's rotation, plant north) as if they were radians: 90° read as 5157. They now show in degrees.

Next: free-standing platforms and stairs, and an access check (0.3.8).

## 0.3.6 — 2026-11-21
Supports stand on the steel.

- **On the steel.** A pipe support on a level run looks for the top of a beam under it: a single beam, or a rack's tier beam or strut. Where the beam is lower than the shoe, the support gets a stool down to it, with a plate on the beam (within 1.5 m).
- **Check reports a support with nothing under it.** A support with no beam within 1.5 m below its base is listed under Check, with where it is and what to do: put a beam or a rack tier under it, or move it onto one.
- **The rack example** has its supports on the rack's bents: guides at the ends, a rest and an anchor on each line.
- **The "Find the clashes" example** has its planted vessel V-303 between two bents, still under line B.
- Riser clamps on upright pipes are not checked yet. They bear on steel beside the pipe.

Next: platforms and ladders on vessels and columns (0.3.7).

## 0.3.5 — 2026-11-21
The pipe rack as one object.

- **Pipe rack** (Parts › Steel › Racks): click where it starts and where it ends. The rack has:
  - bents of two columns with a beam at each tier;
  - struts along both sides at each tier;
  - bracing in the end bays.
- **Its card** sets the width, the bay spacing (evened out over the length), the tiers as elevations of the top of steel, the sections of the columns, beams, struts and braces, and whether the end bays are braced. The rack is made again at once. Bays, bents and tiers are listed on the card.
- **Lines go onto the tiers.** Route a line over a rack, and a corner or free end within 0.75 m of a tier goes onto that tier, so the pipe's shoe stands on the beam. The shoe's depth clears the insulation.
- **The example "Small pipe rack run"** now stands on a real rack. Its two lines rest on its two tiers.
- A rack is picked, hidden, moved, copied in a group and deleted as one item. It appears under Steel in the plant tree.

Next: supports standing on the steel, with Check reporting a support with nothing under it (0.3.6).

## 0.3.4 — 2026-11-21
A better 3D model, part 4: steel and supports as built (after Datum Pipe).

- **Steel members** have the root fillets between web and flanges. A column stands on a base plate with four anchor bolts and nuts, and has a cap plate on top.
- **Beams and braces stop at the face of the column** they frame into and end in an end plate. Before, they ran through to the column's centre.
- **Pipe shoes:** a cradle under the pipe, a web (two on large pipes) and a base plate, deep enough to clear the insulation.
- **Guides, stops and anchors:** a guide has a guide angle each side of the base plate, and a line stop a stop plate before and after it. An anchor has stiffeners across the web and stop plates.
- **Riser clamps:** on an upright pipe, a support is a clamp with paired lugs and their bolts. An anchor adds gussets under the lugs.
- Weights in the take-off are still the section's. The plates are for the picture only.

Next: the pipe rack as one object (0.3.5).

## 0.3.3 — 2026-11-21
A better 3D model, part 3: equipment as built.

- **Vessels and columns** stand on a skirt with its base ring and anchor-bolt chairs. They have manways with bolted covers and lifting lugs on the top head.
- **Horizontal drums, exchangers and kettles** sit on saddles (base plate, web and ribs). Exchangers show their body flanges and channel cover.
- **Tanks** have a bottom plate, shell courses, the top curb angle, a shell manway and a roof manway.
- **Pumps** are drawn as they are built: the casing and its cover, bearing frame, coupling guard, and a finned motor with its terminal box and fan cowl, on a baseplate. In-line pumps have a motor stool and an upright motor.
- **Compressors** have a split casing with bearing housings, a coupling guard and the driver. Reciprocating compressors have distance pieces, flanged cylinders, a flywheel and a motor.
- **The rest:** spheres stand on legs with crossed tie rods; filters have leg plates and a cover davit; agitated vessels a gearbox, motor stool and motor; heaters corner columns, stack rings and a cap; air coolers braced legs, fan hubs and drive motors; plate exchangers their tie bolts; packages a skid frame and a control panel.
- Every nozzle stays where it was, so your lines do not move. The proportions are for the picture only.

Next: steel and supports as built (0.3.4).

## 0.3.2 — 2026-11-20
A better 3D model, part 2: fittings as they look (after Datum Pipe).

- **Flanges** have a raised face, a plate and a hub tapering to the pipe.
- **Bolts and nuts.** Every flanged joint is drawn with its studs on the bolt circle and a nut on each side. The count, diameter and length are the ones the take-off already lists.
- **Valves you can recognise.** Gate valves have a body, bonnet, yoke, stem and handwheel. Globe and ball valves have round bodies, and ball valves a lever. Check valves have a bolted cover, butterfly valves a gearbox and wheel, and strainers a leg with its cap.
- **Tees** have a shoulder where the branch leaves the run.
- **Weld beads.** A thin ring marks each butt weld at an elbow, tee, reducer, cap, olet or weld-neck flange.
- The glTF export carries the same detail. Bolt sets are left out of the clash check, as they sit inside their flanges.

Next: equipment as built (0.3.3).

## 0.3.1 — 2026-11-19
A better 3D model, part 1: the light and the lines (after Datum Pipe).

- **Light.** The plant is lit as in a room: soft reflections that show a pipe's roundness, a key light from over your shoulder and a low sky light, with colours that read true.
- **Two finishes.** Equipment is painted (matt); pipe, fittings, flanges, valves and steel are steel (with a soft sheen).
- **Outlines.** Every solid has a thin dark outline, and a fine line marks the edges where pieces meet, as drawings show them.
- **Smoother curves.** Pipes and bends have 28 sides instead of 18, so they stay round close up.
- **Zoom to the pointer.** The mouse wheel zooms towards the pointer, as CAD programs do.
- **A quieter plot.** The grid and area boxes are fainter, so the model stands out.
- **Large plants** (over 600 parts) are drawn without outlines, edges or reflections, so they stay quick.

Next: fittings, equipment, and steel and supports drawn as they are built (0.3.2 to 0.3.4). The steel steps that follow are renumbered (racks are now 0.3.5); the plan is in `docs/PLAN-0.3-ON.md`.

## 0.3.0 — 2026-11-19
Steel, first step: sections and members. The start of the 0.3 series (racks, platforms, ladders and stairs follow, one step at a time; the plan is in `docs/PLAN-0.3-ON.md`).

- **Steel sections:** a table of 56 rolled I and H sections (IPE, HEA, HEB), each row with its source, and its area checked against its own dimensions. The Library shows them under **Steel sections**, with mass per metre.
- **Columns, beams and braces** from Parts › Steel:
  - **Column:** one click per column; it stands from grade to the working elevation on the bar.
  - **Beam:** two clicks at the working elevation; each end snaps to a nearby column top.
  - **Brace:** its foot at grade, then its top.
  - Esc stops; drag a member in from the panel as well.
- **The member card:** tag, kind, section (from the table), turn (web upright or on its side), both ends, and the length, mass per metre and weight. Delete removes it.
- **In the plant:** members are listed under Steel in the tree (with the eye to hide them), drawn as their real section in the 3D view and in the glTF export, and move with a group.
- **Not yet:** steel is left out of the clash check until supports can stand on it (0.3.2, 0.3.5), because beams meet columns and pipes will rest on beams.

## 0.2.14 — 2026-11-12
Your own equipment templates.

- **Save as a template.** Set an item up the way you use it (its sizes, nozzles and datasheet), then use Save as a template… on its card. Name it, for example "Pump 50 m³/h".
- **Place it again in any plant.** It appears under Parts › My templates. Click it to put it in a free spot, or drag it onto the plot. It gets the next free tag, with everything else as you saved it.
- **Kept for every plant** with Datum Layout's settings on this computer. Hover a template and × deletes it.
- **For a team:** templates in a pack's `templates` folder (one template, or a list, as JSON) appear for everyone who adds the pack, marked with the pack's name. A template that cannot be used (for example a nozzle with no real pipe size) is listed as a warning, not loaded.

## 0.2.13 — 2026-11-12
Eleven more kinds of equipment: seventeen in all.

- **Vessels and tanks:** spherical tank (on legs), filter vessel, agitated vessel (with its drive), beside the vertical vessel, horizontal drum and storage tank.
- **Columns and heaters:** fired heater (radiant box, convection section and stack).
- **Pumps and compressors:** inline pump, centrifugal compressor (with its driver on a baseplate), reciprocating compressor (opposed cylinders).
- **Heat exchangers:** kettle reboiler, plate exchanger, air cooler (bay on legs, with headers and fans).
- **Packages:** a skid, for vendor packages.

Each is drawn from its sizes like the first six: change a diameter or a length on the properties card and it follows. Each comes with typical nozzles you can add to, move or remove, a short datasheet, its DEXPI class, and a tag prefix (K for compressors, H for heaters, PK for packages…). Every one is in the Parts panel, on the Equipment tab and in Ctrl+K. A plant package from Datum Schema places them by their class.

**Fixed:** the first click of a double-click in the Parts panel could add a row to Recent and push the list down, so the second click folded a group. Recent now keeps one row of the last three parts used, so nothing moves under the pointer.

## 0.2.12 — 2026-11-12
The Parts panel: what you place, always to hand.

- **Docked beside the tree** and open while you work: place an item and keep going, without switching tabs. Tools › Parts (or its ×) shows or hides it, and the app remembers your choice.
- **Sub-groups** as you look for things: vessels and tanks, columns, pumps, heat exchangers; isolation, regulating and non-return valves, strainers; in-line fittings, branches, supports.
- **Search by name or by use**: "isolation" finds the gate, ball and butterfly valves; "olet", "nrv" or "separator" work too.
- **Recent**: the parts you used last, at the top.
- **Double-click** equipment to place it at once in a free spot; drag and click work as before.
- **"i" on a part** opens its dimensions in the Library (or, for equipment, how it is drawn).
- **Clearer names**: **Parts** is what you place; the **Library** holds the pipe classes and dimension tables. The tree shows only your plant; pipe classes and packs sit at the bottom of the Parts panel.

## 0.2.11 — 2026-11-10
The eleven changes agreed from the marked-up screenshots.

- **Tree.** Each line holds its own valves and fittings: unfold a line to see them. The Valves and fittings step lists each kind once, with its count; a click shows that kind under its lines.
- **Ribbon.** The Piping tab keeps only commands. The size, class, rating and elevation of new lines are set once, on the bar under the ribbon.
- **Plot.** Coordinates every 10 m along the edges, none on top of each other at the corner, and the north arrow kept clear of them.
- **Tool strip.** Each tool's name shows the moment you point at it, and the active tool stays lit.
- **Properties card.** Equipment opens in three tabs (General · Nozzles · Datasheet), so each fits without scrolling. Picking a nozzle opens its tab; another item opens on General.
- **Right-click menus.** Icons and shortcuts beside each item, including Hide (H) and Show only this (I). The menu opens beside the properties card, never over it.
- **Clashes in 3D.** After a check, each clash has a red numbered badge in the view, and the parts at the clash are tinted red.
- **Going to a clash.** A click on a clash selects both lines (or the line and the equipment) and frames the pair. N steps to the next clash.
- **Ribbon tabs.** No dark box around a tab after a click.
- **Catalogue.** Compact tiles, three to a row, in groups that fold: everything fits on one screen.
- **Colours.** Plants open coloured by line, with the key in its dark card. Colour by part kind is one click away on the bar.

## 0.2.10 — 2026-11-10
A cleaner workspace after Datum Mesh, and a pipe class editor.

**The workspace.** The window now follows Datum Mesh's layout, compared screenshot by screenshot:
- The title bar names the app, then the plant in bold with its equipment, lines and units. New and Open sit beside Save.
- The lists live in a strip of tabs along the bottom (Lines, Take-off, Equipment, Valves, Clashes, Checks), folded until you open one, so the 3D view gets the room. Drag its edge to size it; the chevron folds it again.
- Hints move from over the model into the status bar, which keeps to one line: what is happening, the hint, the counts, then the badges.
- The 3D view has a soft ground, light or dark with the theme. Line numbers show only for the selected line; equipment tags stay. The colour key is a dark card you can fold away. Zoom out, Fit and zoom in sit at the bottom right.
- The properties card opens with the object's name. The tree's eyes show on hover, or when something is hidden. The steps column is tighter.

**The pipe class editor.** In the Library, Edit… changes a class for this plant, and Copy as a new class… or + New pipe class starts one. You can set:
- name, material and description
- flange ratings and sizes
- schedules by size, with each size's wall shown as you choose
- the components allowed and their sizes
- the branch table, rows in order

The engine checks the class before it is saved (every size needs a pipe in its schedule; every component and fitting must be one it makes) and says what is wrong. The class is kept in the plant's file: the plant's copy is used in place of the catalogue's, and the Library marks it. Renaming a class moves its lines with it, and Back to the catalogue's removes the copy.

**Fixed.** The bolt sets every example class lists are now recognised by the class check.

## 0.2.9 — 2026-11-09
Butterfly valves.

**The valve.** A triple-offset butterfly valve, double flanged, short pattern, class 150, 300 and 600 from 3" (4" in class 600) to 24". It is less than half the length of a gate valve: 140 mm against 267 mm for a 6" class 150. Drop it from Fittings › Valves or the catalogue, as with any valve. It has a stem and a gearbox with a handwheel, turned the way you set; Check reports a stem pointing down.

**Where it goes.** The valve list, the take-off and the plant package (`butterfly`). Datum Pipe gets a `VALVE` with SKEY `VYFL`, and a PCF read back keeps it a butterfly valve. Every example class rated to 600 allows it from 3" to 24".

**Source.** Face-to-face lengths come from a manufacturer's dimension table as tabulated on wermac.org. The same table gives long-pattern lengths, and all 27 of those equal the gate valve lengths already in the catalogue, which come from a different manufacturer.

Spectacle blinds, spades and spacers are not in this release. The only public tables found reproduce a standard, which the catalogue does not copy; they wait for a manufacturer's table.

## 0.2.8 — 2026-11-09
Weights for every pipe, fitting, flange and gate valve, in the lists and in the file for Datum Pipe.

**Where they show.** The line list has each line's empty (dry) weight; the material take-off has each row's, in the CSV and printed too. The PCF gives every component its `WEIGHT`, so Datum Pipe's analysis carries valves and flanges at their real weight.

**Where they come from.** Pipe is weighed from its own diameter and wall. Its weights match the published B36.10 weights to within 1.5 %. Fittings (elbows, tees, reducers in standard weight and extra strong), weld-neck and blind flanges (class 150 to 2500) and flanged gate valves (class 150 to 600) come from a new weight table with 763 rows, each naming its source. Every row was checked: reducers against a second maker's table, and elbows, tees and blinds against the weight of their own steel. A schedule whose wall is neither STD nor XS is scaled by its wall; the take-off marks it ≈. The Library has the table under **Weights**.

**Not yet weighed.** Globe, check and ball valves, gaskets, bolts and caps have no weight source yet; a + after a line's weight says so. Contents and insulation are not included: Datum Layout models geometry, not the process.

## 0.2.7 — 2026-11-09
Weldolets and sockolets, and a branch table in every pipe class.

**Branch outlets.** A weldolet (butt weld) or sockolet (socket weld, ½"–2") sits on the header without cutting it into a tee; its height above the header, base and outlet diameters and weight come from the outlet table. Drop one from the catalogue or Fittings › Branch and route its branch.

**The class decides.** Every example class now has a branch table, as a real specification does: a tee for the same size, a sockolet for branches up to 1½" on headers of 3" and up, a weldolet for branches up to half the header on 4" and up, and a reducing tee otherwise. Routing a branch off a tee makes the fitting the class gives; Check reports any branch made otherwise. A branch takes the New lines size when that is smaller than its tee. The Library shows each class's branch table.

**To Datum Pipe.** Written as an OLET with its centre and branch point; the header is split at the outlet so Datum Pipe's model has a node there. Datum Pipe's own engine reads the pipe rack example, whose drain now leaves through a weldolet, and solves it. Files read back keep their outlets.

**Sources.** Outlet dimensions and weights from Bonney Forge's Branch Connections catalogue, every height checked against wermac.org's table.

## 0.2.6 — 2026-11-09
Reducing tees and reducers from their own tables, read from manufacturers' catalogues and checked row by row.

**Reducing tees.** Every run × branch listed from ¾" to 24": the branch now ends at its own centre-to-end (M) instead of the run's, so a 6" × 3" tee's branch starts 124 mm from the run's centreline, not 143 mm. Crosses use the same table for each branch.

**Reducers.** Every large × small pair listed from ¾" to 24", end to end, for concentric and eccentric reducers and for the reducers at nozzles.

**Sources.** Read from Texas Flange's public tables in the app's own session; every reducing tee to 4" and 73 reducer pairs checked against wermac.org's table in millimetres, all agreeing; the 22" reducer pairs taken from it. Both tables are in the Library with their sources.

## 0.2.5 — 2026-11-09
Crosses.

**Two branches.** Fittings › Cross (or drag Cross from the catalogue onto a pipe) puts a cross on the line and starts routing its first branch; the second branch, opposite the first, is routed from the cross's properties or by clicking its blue end while routing. Each branch takes its own size: a reducing cross when they are smaller than the run. The class allows a cross wherever it allows a tee.

**Lists and exchange.** The take-off names equal and reducing crosses. The piping component file writes a CROSS with both branch points, and reading it back reconnects both branch lines. Files saved before keep their tee branches unchanged.

## 0.2.4 — 2026-11-09
Eccentric reducers.

**Flat on top or at the bottom.** Select a reducer in a level run and choose its flat side in the properties: flat on top for a pump suction (no vapour pocket), flat at the bottom for a rack or a line that must drain. The run beyond it moves up or down by half the change in diameter and the next corner takes it up; when the line ends at a nozzle just after (a pump suction), the run before it moves instead. Concentric puts it back exactly.

**To Datum Pipe.** Written as an eccentric reducer with its flat direction; Datum Pipe's own engine reads it and solves the line. Piping component files read back keep it eccentric. The take-off names it, flat side and all.

## 0.2.3 — 2026-11-09
Moving equipment made easy, the view cube, and status badges.

**Drag it where it goes.** Select equipment (or a group), then drag it across the plot: it follows the mouse as you go, snapping to a tenth of the grid (hold Shift for finer), with the distance shown. Let go and the lines connected follow; any line left skewed is routed square again through its own corners (Ctrl+Z keeps it as it was). Esc while dragging puts it back.

**Nudge and type.** The arrow keys move the selection one grid step the way they point on the screen (Shift: a tenth). Right-click equipment for Move to… (type its position), Turn 90° and Copy beside it.

**Fixed.** Dragging an arrow could lose the mouse part-way, and the arrows took clicks a metre away from them; an arrow pointing straight at you (the vertical one in plan) is now hidden so the item under it can be dragged.

**View cube.** After Datum Mesh's: click a face (Top, South, East…) to look from it, an edge to look from between two faces, or a corner for an isometric view; the house button fits the plant.

**Status badges.** Check (not run, out of date, findings or clean), Routing (lines to fix or square) and P&ID (differences with the line list or plant package), each a click away from what it is about.

## 0.2.2 — 2026-11-08
Pipe supports, handed to Datum Pipe with each line.

**Supports.** Rests (a shoe under the pipe), guides, line stops and anchors. Piping › Supports puts one on the middle of the selected run, or drag Pipe support from the catalogue onto a pipe; choose what it holds in its properties. On a vertical run it is drawn as a clamp. The tree lists them, and the take-off counts them.

**To Datum Pipe.** Each support is written into the piping component file at its point, with what it holds, and the pipe is split there so the stress model has a node. Datum Pipe's own engine reads the pipe rack example's lines with their supports, with no warnings, and solves them. Piping component files read back into Layout keep their supports.

**Example 3.** The pipe rack now has rests, guides and an anchor on both lines.

## 0.2.1 — 2026-11-08
From the P&ID: a plant package brings the P&ID's equipment and lines into the layout, and the 3D model is checked against it.

**Plant package.** Equipment › Plant Package (or Lists › Import) reads the open plant package format (docs/formats/plant-package.md) that Datum Schema will export: equipment with its class, datasheet values and nozzles; lines with their number, size, class, rating, fluid, insulation, both ends and their components in flow order; every object with the P&ID's stable id. New equipment is placed in a row to be arranged; equipment already in the plant is updated. Importing again updates, never duplicates.

**Route Listed Lines.** Each listed line from nozzle to nozzle is routed and its valves and strainers are placed along it in the P&ID's order. Branches and open ends are left to route by hand, and the checks say which.

**3D vs P&ID.** The checks now also compare each line's components and their order with the P&ID, as well as lines missing or extra, size, class, rating, fluid and insulation.

**For Datum Schema.** The format document, a worked example (docs/formats/pump-transfer.package.json) and a brief for Schema's export (docs/briefs/SCHEMA-PLANT-PACKAGE.md).

## 0.2.0 — 2026-11-08
The Library: every pipe class and parts table, browsable, with its source.

**Pipe classes.** Each class's material, flange ratings, sizes and elbows; its wall schedule size by size with the pipe's outside diameter and wall; the components it allows and in which sizes; how many lines use it. "Use for new lines" sets it for the next lines you route.

**Parts tables.** Pipe (267 sizes and schedules), butt-weld fittings, flanges (½" to 24", class 150 to 2500, weld-neck and blind) and valves (466 rows), row by row, each with its source.

**Search.** Find a class, a size (6, 1-1/2), a valve type or a flange class (2500). Open the Library from the steps bar, Help › Library, Piping › Library, or by clicking a pipe class in the catalogue.

## 0.1.10 — 2026-11-08
The valve list, butt welds in the take-off, and design rules in the checks.

**Valve list.** Lists › Valve List (and its CSV): every valve and strainer with its tag, type, size, class, line, position and the way its stem points. Click a row to select the valve.

**Butt welds.** The material take-off counts the butt welds of each line by size: every joint where pipe, fittings and weld-neck flanges meet.

**Design rules.** The checks now also find a valve stem pointing down, a swing check valve in a run flowing down (the flow runs from a line's start to its end, or away from a pump's discharge), and pipe pieces between fittings too short to weld well (6 to 50 mm).

## 0.1.9 — 2026-11-08
A new workspace, laid out like Datum Mesh's: the work in order, everything in the plant at a glance.

**Steps bar.** At the far left: Plot, Equipment, Lines, Fittings, Check and Hand over, each marked when done. A click opens that step's ribbon tab.

**Plant tree.** Everything in the plant in that order: the plot and areas; equipment with its nozzles (and the line on each); lines and the line list; valves and fittings grouped by kind; the check's findings; saved views and the hand-over files. Click a row to select it (Ctrl+click adds to a group), double-click to zoom to it, right-click to hide, isolate, export or delete it. Each row's eye shows or hides it in the view. A filter finds any tag, line number or valve. The catalogue is the tree's second tab.

**Context bar.** Under the ribbon, whatever the tab: size, class and rating for new lines, the working elevation, colour by, labels, section box, show all, the standard views and the units.

**Tool strip and properties card.** Beside the tree, the open tab's most used tools. The properties of what is selected open on a card over the view, as a compact grid; Esc or × closes it, and it steps aside while routing or placing. The tree and the card can be widened by dragging their edge.

## 0.1.8 — 2026-11-08
Saved views, a line list to check against, and lines read from piping component files.

**Saved views.** View › Save View keeps the camera, the colours, hidden or isolated items and the section box under a name, saved with the plant. View › Views brings one back, renames or deletes it.

**Line list.** Lists › Import › Line List reads a CSV line list (columns found by name: line number, size, class, rating, fluid, insulation, from, to, notes; Datum Layout's own export reads back). The list is kept with the plant, and the checks show lines missing from the model, lines not on the list, and any difference in size, class, rating, fluid or insulation. In the Inspector, "From the line list" gives a line the listed values.

**PCF lines.** Lists › Import › PCF Lines adds the lines of a piping component file: corners, valves, strainers, tees and reducers, with flanges, gaskets and bolts generated from the class. Ends on a free nozzle connect to it, and a run from another line's tee becomes its branch. Every example written to PCF reads back into the same lines.

## 0.1.7 — 2026-11-08
Shape routes without routing them again, and choose what the view shows.

**Move a corner.** Select a line: its corners show as amber dots. Click one and drag its arrows; the runs on both sides stay square and the elbows follow. A corner next to a nozzle or tee slides along the run that leaves it.

**Jogs.** Select a run and choose Piping › Add Jog (J), or right-click a pipe › Add a jog here: the run steps up a metre (sideways on a vertical run) with four elbows, to pass over or round something. Drag the new middle run to place it. Remove Jog straightens it again, and components come back where they were.

**Colour by.** View › Colour by: part kind, or every line's parts by line number, pipe class, fluid or size, with a key in the corner of the view.

**Hide and isolate.** Hide (H) the selection, Isolate (I) to show only the selection, Show All (Shift+H). Hidden items still count in the checks, lists and exports.

**Section box.** View › Section Box draws only what is inside a box round the selection (or the whole plant); set each face in its panel.

## 0.1.6 — 2026-11-08
Work with many items at once: select several, then move, copy, turn, mirror or delete them together.

**Select several.** Ctrl+click equipment and lines in the view to add or remove them; Home › Select All (Ctrl+A) picks everything. The Inspector lists the selection and the status bar counts it.

**Move together.** Drag the selection's arrows: every picked item moves by the same amount, and lines connected to items left behind follow their nozzles.

**Copy, turn and mirror.** Home › Arrange › Copy (Ctrl+D) places a copy beside the selection: lines between copied equipment connect to the copies and get new numbers, the equipment new tags. Turn ±90° turns the selection about its centre; Mirror east–west and north–south make the opposite hand, nozzles and all.

**Delete together.** Delete removes every picked item in one step; Undo brings them back.

## 0.1.5 — 2026-11-08
The catalogue grows: flanges to class 2500, valves in every class, eight example pipe classes, and a measure tool.

**Flanges in six classes.** Weld-neck and blind flanges now come in class 150, 300, 600, 900, 1500 and 2500, ½" to 24" wherever they are made, each row from a named manufacturer's catalogue. A blind flange can have its own thickness where it differs from the weld-neck's.

**Valves in every class.** Gate, globe, swing-check and ball valves in all six classes, from manufacturers' catalogues. Swing-check valves now have their own lengths (they used globe lengths before). Where a size is not listed, its length is worked out between the neighbouring sizes.

**Fittings checked.** Elbows, tees, reducers and caps from a fittings catalogue, with short-radius elbows from 1".

**Eight example pipe classes.** Carbon steel 150, 300, 600 and 900/1500, low-temperature carbon steel, stainless steel 316 and utility water, as well as CS1. Pick one for new lines on the Piping tab, or for a line in the Inspector.

**Measure.** View › Measure (or M): click two points on parts or the plot to see the distance, its east, north and elevation parts, and the horizontal distance.

## 0.1.4 — 2026-11-03
Datum Layout 0.1 is complete: the examples, printing, help and pictures, checked end to end.

**Examples.** File › Examples opens the pump suction and discharge, the exchanger hook-up and the small pipe rack run with no clashes and no errors, and "Find the clashes" with exactly its three planted problems. Every line of every example is read and solved by Datum Pipe.

**Print.** File › Print (Ctrl+P) puts the 3D view as it is on screen on its own page with a title block, then the line list, the equipment list with nozzles and the material take-off, on any paper, with a header and footer; Save as PDF in the print window makes a PDF.

**Help.** Every ribbon group and panel has its ? card; Help › Getting Started walks through placing equipment, routing lines and handing over; the glossary explains the plant-design words; Help › Sources lists where every catalogue table comes from.

**Pictures.** New screenshots of the pump example, a valve being dropped onto the header, the clash list and the line list.

## 0.1.3 — 2026-11-03
The hand-over to Datum Pipe, proved.

**Datum Pipe reads every line.** Every line of every example is exported as a piping component file and read by Datum Pipe's own engine, which then solves it: the same nodes, bends, tees, valves, flanges and reducers. The record is in docs/verification/0.1.3.md, and the check now runs on every change.

**glTF checked.** Every example's 3D model passes the Khronos glTF validator with no errors and no warnings.

**Checks.** Every check has a failing and a passing case in the tests. A component a class does not allow is now named properly ("a 16\" ball valve is not allowed by class CS1").

**Lists.** The material take-off is tested against what example 1 holds: valves, tees, reducers, flanges, one gasket and one bolt set per flanged joint, and the pipe length of each line.

## 0.1.2 — 2026-11-03
Dropping and moving fittings, and branches, made exact.

**See where it snaps.** While you drag a valve or fitting over a pipe, the marker shows exactly where it will land (the nearest free straight length between elbows, flanges and other components), or turns red and says why it cannot go there.

**Slide a component along its run.** Select a valve, strainer, tee or reducer and drag its amber arrow; it moves to the nearest free place, or onto another run of the line.

**Branches.** Dropping a tee starts routing its branch at once; double-click (or right-click) ends the branch at a free point, or click a nozzle. Fixed: a double-click did not end a route.

**Resizing.** A line's reducers keep the size after them when the line is resized, and a branch larger than its run is reported as a mismatch at the tee.

## 0.1.1 — 2026-11-03
Lines now follow the equipment they connect to.

**Move equipment, keep the lines.** When you move a vessel, pump or exchanger, each line on its nozzles follows: the move passes along the line's runs, each run stretching along its own direction, so the route stays square and its corners stay where they can. A run too short for its fittings moves whole instead. Branches follow their tees, and components slide along their run when it gets shorter.

**Route Again.** Turning equipment, or a move no run can take, leaves a line skewed: it is reported ("route it again"), and Piping › Route Again (or the button in the Inspector) routes it square between its ends through its corners, keeping its components on their runs.

**A new check.** A line that no longer leaves its nozzle or tee square to it is reported, even when it has no turn.

## 0.1.0 — 2026-11-03
The first release: lay out a plant in 3D, route its pipes, check them and hand each line to Datum Pipe.

**The plot.** A site grid with east and north coordinates, the plant north arrow, the ground and areas. Grid spacing, extent, north and ground are set in the Inspector.

**Equipment from its datasheet.** Six types: vertical vessel, horizontal drum, storage tank, column, centrifugal pump with motor and baseplate, and shell-and-tube exchanger. Drag one from the catalogue onto the plot, then set its tag, position, rotation, sizes, nozzles (size, rating, facing, position, direction) and datasheet lines. Drag its arrows to move it.

**Routing.** Piping › Route Line: click a nozzle, the corners and the other nozzle. Long-radius elbows appear at every turn (short radius by choice), a reducer where the nozzle and line sizes differ, and a weld-neck flange, gasket and bolt set at each flanged nozzle. Turns that are not 90° or 45°, and turns too tight for their elbow, are reported and not drawn.

**Drag and drop fittings.** Gate, globe, check and ball valves, strainers, flange pairs, tees and reducers snap onto the pipe, take the line's size and class, and split the pipe. A tee starts a branch. Change a line's size and every component re-sizes; move a straight run and the elbows follow; undo everything.

**Checks.** Clashes between pipes, pipes and equipment, and pipes and the ground, with a 25 mm clearance; open ends; size, rating and end mismatches; components the line's class does not allow; lines without a number. Click a finding to go to it.

**Lists and exports.** The line list, the equipment list with nozzles and the material take-off per line, each to CSV. A piping component file (.pcf) per line or for the whole plant that Datum Pipe reads; glTF 2.0 for any 3D viewer; print or save as PDF.

**A catalogue of generated parts.** Pipe ½" to 24", 90° and 45° elbows, equal and reducing tees, concentric reducers, caps, weld-neck and blind flanges in class 150 and 300, gaskets and bolt sets, and four valve types, each from a table whose rows name their source. One pipe class (carbon steel). Plug-in packs add your company's classes and parts.

**Examples.** A pump suction and discharge, an exchanger hook-up with a bypass, a small pipe rack run, and "Find the clashes" with three planted problems.
