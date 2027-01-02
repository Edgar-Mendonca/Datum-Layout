// UI tests: the built window (ui/dist) in Chromium, with every call the window makes answered
// by the real engine (crates/core/examples/bridge.rs), so these tests route lines, drop
// components, resize, check and export for real. Run: npm run test:ui (it builds the window and
// the bridge first). With SHOTS=dir it also writes the README and site screenshots (1440×900).
const { chromium } = require("playwright");
const { spawn, execSync } = require("child_process");
const fs = require("fs"), http = require("http"), path = require("path"), crypto = require("crypto");
const root = path.join(__dirname, "../ui/dist");
const types = { ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".woff": "font/woff", ".html": "text/html", ".png": "image/png" };
const srv = http.createServer((q, r) => {
  const f = path.join(root, q.url === "/" ? "index.html" : decodeURIComponent(q.url.split("?")[0]));
  fs.readFile(f, (e, b) => { if (e) { r.writeHead(404); return r.end(); } r.writeHead(200, { "content-type": types[path.extname(f)] ?? "application/octet-stream" }); r.end(b); });
});
let failed = 0;
const check = (name, ok, info = "") => { console.log(`${ok ? "ok  " : "FAIL"} ${name}${ok ? "" : "  " + info}`); if (!ok) failed++; };
const shots = process.env.SHOTS;
// Names of commercial products the window must never show, as SHA-256 of their lower-case words
// (FAMILY §13: the names themselves are not written in this repository).
const BANNED = new Set(["2059091bf70e773d18642b704b559a5f79923be9fef170c1c5d729e6a5db20a8","72f52ad8fa80e59e61829b725b12b74495c4de6b29637a51c5115d9254a050a3","69d41313de163800ecb1cc42536748a50e41f0fc469daeac7641f01efc26870c","981309a55b1a205ad3b78139f9b8004d9817e5e60c726cdcc3d44792b8e5de1c","50f08e64c5a6192c58961a72ca0b5fcb06f1a09d49e3d012619c2050b84c9b00","51f5772b82560b51e5e1c03cc6e0e32fabda60428071ecd7710202b0b7281c78","6265160eb4e6e01a5247526509838426a201c1df0284d1f9824cd3ab3bf8b0c7","203b8ade4aaee21728c5ecc2b53aadbe0cd25c7337c205da91f0686542ad3478","063de0773639dd9f2b3047465a825bea1c752c53177f51acd573cf1e17accdbc","78921cb5cc3ef08ee9dd5d3067ebad142e0cacf32ed977945b8094a9e241e027","de4e9e60784006b242783eff92c8efc449ffb1ded63b3ba993acbe7af2800f49","5f37acd72c2cc038391bde05c11697a168667aa4a27c886638faecfd25b1bdd6","ff8934b2aac299dee7b686a6c453f8113e3b3f81c42944015c2f9b3e4cd41dfc","9fe6746863d6b21cff9dcfaf974e0192858b0c582888685307228527cb695b32","866091acb5ff40f25f6d72b9ed3152c7dfb7fb605d5f39b4dec2a2e9f3e99202","559054694ada46f586fa9ad4cc7874eed1077162eae10e0d66d70671915d219f","320d597682ed208cdaa58f77d17df6037e29f3c48323d6d16b23e0ca18f97788","c94665182cc3adf28fa8c2f11e941f6908db52a41fe7102ceedeee255d32be02","1c0b78f5409512d7d91ac065f5dc1c59892453e5505b9469fe61a6bafbefbc58","e342f3f3eeb5cb47c675f100cd7387d929a9db753c795391e6c102c599337ec2","5971b0dc06256600737ca8ba133808b5d8122016a777948e998535036594a95b","7cd583f44e170eb7137cbfaaa3c8e868c7a119d8da93c19c77d3a30cc16bd47b","9f391892bce8757edad9c7ce4f911f650f1620182a93a422c908e9f39ad2dfe0","a12db2a95422f699ba538fa667f5dc7f9f94c81e6072272e3cd0f03fb2ad174c","8552cf7aa7d5f69b9d38aef8356b8ad6a861850a3ec5b9d4ace25f138cd6fef3","6de058d07d56cf5bbec3e8f030a0a29031c42d5c75cb731066208a2f0207c99d","3d6c9bd164fea2b89f9101f42ea2dcc8a53c57fe301437483337ea3965b6a477","0ea39640478cc196478eff2cea4681f3d0fc39d868c199e8b9197d03a8f1b36d","bba94d0b766589e9a868e659fe69d0250eddcae940501895ad95601417dfd7bb","44df2b768f9be5af5eaf1c6f21b2fb9b7258f2d540c9fec2b776d4631b1e93d4","6ca001b66e30dcdad3db0deeeff6116a4bda219f6be7fcd6e2dd0c089dd06d76"]);
const sha = s => crypto.createHash("sha256").update(s).digest("hex");
const named = text => { const w = text.toLowerCase().match(/[a-z0-9]+/g) ?? []; const hits = []; for (let i = 0; i < w.length; i++) { if (BANNED.has(sha(w[i]))) hits.push(w[i]); if (i + 1 < w.length && BANNED.has(sha(w[i] + " " + w[i + 1]))) hits.push(w[i] + " " + w[i + 1]); } return hits; };

// The engine bridge: one call per line.
execSync("cargo build -q -p datum-core --example bridge", { cwd: path.join(__dirname, ".."), stdio: "inherit" });
const bridge = spawn(path.join(__dirname, "../target/debug/examples/bridge"), [], { stdio: ["pipe", "pipe", "inherit"] });
let buf = "", waiting = [];
bridge.stdout.on("data", d => { buf += d; let i; while ((i = buf.indexOf("\n")) >= 0) { const line = buf.slice(0, i); buf = buf.slice(i + 1); waiting.shift()?.(JSON.parse(line)); } });
let chain = Promise.resolve();
const ask = (cmd, args) => (chain = chain.then(() => new Promise(ok => { waiting.push(ok); bridge.stdin.write(JSON.stringify({ cmd, args: args ?? {} }) + "\n"); })));

(async () => {
  await new Promise(ok => srv.listen(0, ok));
  const url = `http://localhost:${srv.address().port}/`;
  const b = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  const p = await b.newPage({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1 });
  const errors = [];
  p.on("pageerror", e => errors.push(e.message + " @ " + (e.stack || "").split("\n").slice(1, 4).join(" | ")));
  p.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  await p.exposeFunction("__bridge", (cmd, args) => ask(cmd, args));
  await p.addInitScript(() => {
    window.__calls = [];
    const handlers = {};
    window.__TAURI__ = {
      core: { invoke: async (c, a) => { window.__calls.push([c, a]); const r = await window.__bridge(c, a); if ("err" in r) throw r.err; return r.ok; } },
      event: { listen: async (e, h) => { (handlers[e] ??= []).push(h); return () => {}; } },
    };
  });
  await p.goto(url);
  await p.waitForTimeout(1200);
  const calls = cmd => p.evaluate(c => window.__calls.filter(x => x[0] === c).map(x => x[1]), cmd);
  const state = () => ask("state").then(r => r.ok);
  const settle = (ms = 400) => p.waitForTimeout(ms);
  const open = async id => {
    await p.evaluate(() => document.querySelector(".tabs .file").click()); await settle(200);
    await p.click('.bs aside button:has-text("Home")'); await settle(200);
    const n = id === null ? "Empty plot" : (await ask("examples_list")).ok.find(e => e.id === id).name;
    await p.click(`.home .tile:has(b:text-is("${n}"))`); await settle(900);
    if (await p.$('.dlg header:has-text("Save changes?")')) { await p.click('.dlg button:has-text("Don\'t save")'); await settle(900); }
  };
  const screenOf = pt => p.evaluate(q => window.__screen(q), pt);
  const allText = async () => p.evaluate(() => document.body.innerText);
  const seen = [];
  const shot = async name => { await p.evaluate(() => document.getElementById("toast")?.click()); await settle(250); await p.screenshot({ path: `${shots}/${name}.png` }); };

  // 1. File page: the examples, the steel sidebar, the update card.
  const tiles = await p.$$eval(".home .tile b", els => els.map(e => e.textContent));
  check("File page shows the empty plot and every example", ["Empty plot", "Pump suction and discharge", "Exchanger hook-up", "Small pipe rack run", "Find the clashes"].every(t => tiles.includes(t)), JSON.stringify(tiles));
  check("File sidebar is the steel accent", (await p.$eval(".bs aside", el => getComputedStyle(el).backgroundColor)) === "rgb(58, 90, 120)");
  check("the update card names Datum Layout", (await p.textContent(".card .brand")).includes("Datum Layout"));
  seen.push(await allText());
  for (const k of ["Export", "Options", "Roadmap", "Updates"]) { await p.click(`.bs aside button:has-text("${k}")`); await settle(150); seen.push(await allText()); }
  check("File › Roadmap lists the current series (Steel), what follows, and From Schema", seen[seen.length - 2].includes("Steel") && seen[seen.length - 2].includes("Routing") && seen[seen.length - 2].includes("From Schema"));

  // 2. An empty plot: grid coordinates and plant north, an empty state that offers the first action.
  await open(null);
  check("the empty plot has a north arrow and coordinates", await p.$eval(".nlabels", el => el.innerText.includes("N") && /E \d/.test(el.innerText)));
  check("the empty state says what to do", (await p.textContent(".v3d .empty")).includes("Drag equipment"));
  check("the window has the eight ribbon tabs", JSON.stringify(await p.$$eval(".tabs > button:not(.file)", els => els.map(e => e.textContent))) === JSON.stringify(["Home", "Equipment", "Piping", "Fittings", "Check", "Lists", "View", "Help"]));
  const bt = await p.$$eval(".btabs > button:not(.btn):not(.cchev)", els => els.map(e => e.childNodes[0].textContent));
  check("the bottom panel has Lines, Take-off, Equipment, Valves, Clashes and Checks", bt.join() === "Lines,Take-off,Equipment,Valves,Clashes,Checks", bt.join());
  check("the bottom panel starts folded, leaving the view the room (0.3.0)", !(await p.$(".console.open")) && !(await p.$(".bbody")));
  for (const t of ["Home", "Equipment", "Piping", "Fittings", "Check", "Lists", "View", "Help"]) { await p.click(`.tabs > button:has-text("${t}")`); await settle(80); seen.push(await allText()); }

  // 3. Place equipment from the catalogue by drag and drop onto the plot.
  const dropAt = async (type, kind, pt) => {
    await p.evaluate(([t, k]) => { window.__drag = { type: t, kind: k }; }, [type, kind]);
    const s = await screenOf(pt);
    await p.evaluate(([x, y]) => { const el = document.elementFromPoint(x, y); for (const ev of ["dragover", "drop"]) el.dispatchEvent(new DragEvent(ev, { bubbles: true, cancelable: true, clientX: x, clientY: y, dataTransfer: new DataTransfer() })); }, [s.x, s.y]);
    await settle(700);
  };
  await dropAt("equip", "pump", [10, 10, 0]);
  await dropAt("equip", "vertical_vessel", [20, 16, 0]);
  let st = await state();
  check("two items dropped onto the plot", st.p.equipment.length === 2 && st.p.equipment[0].tag === "P-101" && st.p.equipment[1].tag === "V-101", JSON.stringify(st.p.equipment.map(e => e.tag)));
  check("the Inspector shows the dropped vessel and its nozzles", (await p.textContent(".insp")).includes("V-101") && (await p.click('.insp .itabs button:has-text("Nozzles")').then(() => p.$$(".insp .ntab tbody tr"))).length >= 3);

  // 4. Route a line nozzle to nozzle: Route, click the pump discharge, a corner, the vessel inlet.
  await p.click('.tabs > button:has-text("Piping")'); await p.click('.rb:has-text("Route Line")'); await settle(500);
  const sc = (await ask("scene")).ok;
  const dPort = sc.ports.find(x => x.kind === "nozzle" && x.tag === "D"), vIn = sc.ports.find(x => x.kind === "nozzle" && x.tag === "N2" && x.equip === st.p.equipment[1].id);
  for (const pt of [dPort.p, null, vIn.p]) {
    const s = await screenOf(pt ?? [dPort.p[0], dPort.p[1], 5]);
    await p.mouse.move(s.x, s.y); await settle(120); await p.mouse.click(s.x, s.y); await settle(400);
  }
  st = await state();
  const line = st.p.lines[0];
  check("a line was routed from P-101 D to V-101 N2", st.p.lines.length === 1 && line?.from.kind === "nozzle" && line?.to.kind === "nozzle", JSON.stringify(st.p.lines.map(l => [l.from, l.to])));
  const parts = sc2 => sc2.parts.filter(q => q.line === line.id).map(q => q.kind);
  let s2 = (await ask("scene")).ok;
  check("its elbows, flanges and gaskets were placed by themselves", parts(s2).includes("elbow90") && parts(s2).filter(k => k === "flange").length === 2 && parts(s2).filter(k => k === "gasket").length === 2, JSON.stringify(parts(s2)));
  check("the routed line has no routing problems", st.issues.filter(i => i.line === line.id && i.kind !== "number" && i.kind !== "rule").length === 0, JSON.stringify(st.issues));

  // 5. Drag a gate valve onto the line's longest run: it snaps, splits the pipe, nothing is open.
  const pts = st.paths.find(x => x[0] === line.id)[1];
  let k = 0, best = -1; for (let i = 0; i + 1 < pts.length; i++) { const d = Math.hypot(...[0, 1, 2].map(j => pts[i + 1][j] - pts[i][j])); if (d > best) { best = d; k = i; } }
  const mid = [0, 1, 2].map(j => (pts[k][j] + pts[k + 1][j]) / 2);
  check("the routed line's properties show over the view", !!(await p.$(".ipop .insp")));
  await p.keyboard.press("Escape"); await settle(200);
  check("Esc closes the properties card", !(await p.$(".ipop")));
  await p.keyboard.press("f"); await settle(300);
  await dropAt("item", "gate", mid);
  st = await state();
  const gate = st.p.lines[0].items.find(i => i.kind === "gate");
  check("the gate valve snapped onto the line", !!gate, JSON.stringify(await calls("apply")));
  s2 = (await ask("scene")).ok;
  check("the valve came with flanges, gaskets and bolts", s2.parts.filter(q => q.item === gate?.id).map(q => q.kind).sort().join() === "bolts,bolts,flange,flange,gasket,gasket,gate");
  check("no open ends after the drop", !st.issues.some(i => i.kind === "open"), JSON.stringify(st.issues));

  // 5b. While dragging, the engine says where it would snap.
  await p.evaluate(() => { window.__drag = { type: "item", kind: "globe" }; window.__calls.length = 0; });
  const q1 = [0, 1, 2].map(j => pts[k][j] + (pts[k + 1][j] - pts[k][j]) * 0.2);
  const s1 = await screenOf(q1);
  await p.evaluate(([x, y]) => document.elementFromPoint(x, y).dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, clientX: x, clientY: y, dataTransfer: new DataTransfer() })), [s1.x, s1.y]);
  await settle(400);
  check("dragging over a pipe asks the engine where it snaps", (await calls("snap")).length > 0);
  await p.evaluate(() => { window.__drag = undefined; document.querySelector(".v3d").dispatchEvent(new DragEvent("dragleave", { bubbles: true })); });

  // 5c. A tee dropped on the pipe starts a branch: route it to a free point.
  await dropAt("item", "tee", q1);
  check("dropping a tee starts routing its branch", (await p.textContent(".toolhint")).includes("Click to add a corner"));
  st = await state();
  const teeItem = st.p.lines[0].items.find(i => i.kind === "tee");
  const bport = (await ask("scene")).ok.ports.find(x => x.kind === "branch" && x.item === teeItem?.id);
  const far = await screenOf([bport.p[0] + bport.d[0] * 3, bport.p[1] + bport.d[1] * 3, bport.p[2] + bport.d[2] * 3]);
  await p.mouse.move(far.x, far.y); await settle(150); await p.mouse.dblclick(far.x, far.y); await settle(700);
  st = await state();
  const br = st.p.lines.find(l => l.from.kind === "branch");
  check("the branch line starts at the tee", !!br && br.from.item === teeItem.id, JSON.stringify(st.p.lines.map(l => l.from)));
  check("the branch meets its tee with nothing open there", !st.issues.some(i => i.kind === "open" && i.line !== br?.id) && !st.issues.some(i => i.kind === "mismatch"), JSON.stringify(st.issues.map(i => i.text)));
  await p.keyboard.press("Escape");

  // 6. Resize the line: every component re-sizes.
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(300);
  await p.click(".bbody tr.f"); await settle(300);
  await p.click('.tabs > button:has-text("Piping")'); await p.click('.rb:has-text("One size larger")'); await settle(700);
  st = await state();
  s2 = (await ask("scene")).ok;
  check("resizing made the 4\" line and its valve 5\"", st.p.lines[0].nps === "5" && s2.parts.filter(q => q.item === gate.id && q.kind === "gate")[0]?.nps === "5", st.p.lines[0].nps);
  await p.click(".tabs .ctxgrp button"); await settle(200); seen.push(await allText());

  // 7. Undo and redo.
  await p.keyboard.press("Control+z"); await settle(500);
  check("undo brings back the 4\" line", (await state()).p.lines[0].nps === "4");
  await p.keyboard.press("Control+y"); await settle(500);

  // 7a. Measure: two clicks give the distance with its parts.
  await p.keyboard.press("m"); await settle(200);
  const ma = await screenOf([2, 2, 0]), mb = await screenOf([8, 2, 0]);
  await p.mouse.click(ma.x, ma.y); await settle(150); await p.mouse.click(mb.x, mb.y); await settle(300);
  const mt = await p.textContent(".toolhint");
  check("measure shows the distance between two clicks", /6(\.0+)? m/.test(mt) && mt.includes("ΔE"), mt);
  await p.keyboard.press("Escape"); await settle(150);
  check("the catalogue lists the example pipe classes", (await p.$$(".catclass")).length === 8);

  // 7c. Groups: Ctrl+A, copy beside, mirror; every copy stays connected.
  await open("pumps");
  await p.keyboard.press("Control+a"); await settle(300);
  check("Ctrl+A selects every item", (await p.textContent(".insp")).includes("8 items selected"), await p.textContent(".insp header"));
  await p.keyboard.press("Control+d"); await settle(900);
  st = await state();
  check("Ctrl+D copies the plant beside itself", st.p.equipment.length === 6 && st.p.lines.length === 10);
  check("the copy is connected and clean", !st.issues.length, JSON.stringify(st.issues.map(i => i.text)));
  await p.click('.tabs > button:has-text("Home")'); await p.click('.rb:has-text("Mirror east–west")'); await settle(900);
  st = await state();
  check("mirroring the copy keeps it clean", !st.issues.length, JSON.stringify(st.issues.map(i => i.text)));
  await p.keyboard.press("Control+z"); await p.keyboard.press("Control+z"); await settle(600);
  check("undo takes the copy away again", (await state()).p.equipment.length === 3);

  // 7f. The workspace (0.1.9, after Datum Mesh): steps bar, plant tree, eyes, filter, catalogue tab.
  await open("pumps");
  check("the steps bar shows six steps, equipment and lines done", (await p.$$(".flow button .fn")).length === 6 && (await p.$$(".flow button.done")).length >= 3, String((await p.$$(".flow button.done")).length));
  await p.click('.flow button:has-text("Fittings")'); await settle(200);
  check("a step opens its ribbon tab", (await p.textContent(".tabs button.on")).includes("Fittings"));
  check("the tree lists the equipment and every line", (await p.$$(".tree .ti[data-id]")).length === 8, String((await p.$$(".tree .ti[data-id]")).length));
  check("the tree lists the valves on the lines", (await p.textContent(".tree")).includes("Gate valves"));
  const lid = (await state()).p.lines.find(l => l.number.includes("1002")).id;
  const row = `.tree .ti[data-id="${lid}"]`;
  await p.click(`${row} > span:not(.teye)`); await settle(300);
  check("clicking a line in the tree selects it and opens its properties", (await p.textContent(".ipop .insp header")).includes("P-1002"));
  await p.click(`${row} .teye`); await settle(300);
  check("its eye hides it in the view", (await p.textContent(".hidnote")).includes("1 hidden") && !!(await p.$(`${row}.dim`)));
  await p.click(`${row} .teye`); await settle(300);
  check("and shows it again", !(await p.$(".hidnote")));
  await p.fill(".tfilter input", "P-101B"); await settle(300);
  const vis = await p.$$eval(".tree .ti[data-id]", els => els.filter(e => e.offsetParent !== null).map(e => e.textContent));
  check("the filter keeps only matching rows", vis.length === 1 && vis[0].includes("P-101B"), JSON.stringify(vis));
  await p.fill(".tfilter input", ""); await settle(200);
  // 0.2.12: the Parts panel, docked beside the tree and open while you work.
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  check("the Parts panel sits beside the tree with the parts to drag", (await p.$$(".partsp .cattile")).length >= 18 && await p.isVisible(".tree .tbody"));
  { const pt = await p.textContent(".partsp"); check("parts are in sub-groups (vessels, pumps, exchangers, isolation, non-return, branches)", ["Vessels and tanks", "Pumps", "Heat exchangers", "Isolation", "Non-return", "Branches"].every(w => pt.includes(w)), pt.slice(0, 200)); }
  await p.fill(".partsp .catsearch", "isolation"); await settle(200);
  const iso = await p.$$eval(".partsp .catgrp .cattile", els => els.map(e => e.dataset.kind));
  check("searching a use (isolation) finds the isolation valves", JSON.stringify(iso) === JSON.stringify(["gate", "ball", "butterfly", "dbb"]), JSON.stringify(iso));
  await p.fill(".partsp .catsearch", ""); await settle(150);
  const nEq = (await state()).p.equipment.length;
  await p.dblclick('.partsp .cattile[data-kind="pump"]'); await settle(600);
  check("double-clicking equipment places it at once, and the Parts panel stays open", (await state()).p.equipment.length === nEq + 1 && await p.isVisible(".partsp"));
  check("what was used shows under Recent", (await p.$$eval(".partsp .recentgrp .cattile", els => els.map(e => e.dataset.kind))).includes("pump"));
  await p.keyboard.press("Control+z"); await settle(400);
  await p.selectOption("select.ctxunits", "US"); await settle(500);
  check("the context bar switches units", (await state()).p.units === "US");
  await p.selectOption("select.ctxunits", "SI"); await settle(400);
  if (shots) { const eq = (await state()).p.equipment.find(e => e.tag === "P-101A").id; await p.click(`.tree .ti[data-id="${eq}"] > span:not(.teye)`); await settle(300); await shot("workspace"); }

  // 7h. The Library (0.2.0): classes and parts tables with their sources.
  await open("pumps");
  await p.click('.flow button[data-tool="library"]'); await settle(600);
  check("the Library lists every pipe class, a New class button and the nine parts tables", (await p.$$('.libx .mlist > button')).length === 18, String((await p.$$('.libx .mlist > button')).length));
  await p.click('.libx .mlist > button:has-text("CS300")'); await settle(300);
  const lt = await p.textContent(".libpage");
  check("a class page shows its wall by size and allowed components", lt.includes("Class 300") && /½"\s*80/.test(lt) && lt.includes("Gate valve"), lt.slice(0, 300));
  if (shots) await shot("library-class");
  await p.click('.libx .mlist > button:has-text("Use for new lines")').catch(() => {});
  await p.click('.libpage button:has-text("Use for new lines")'); await settle(500);
  check("Use for new lines sets the class", (await state()).p.settings.class === "CS300");
  // 7h2. The class editor (0.3.0): CS300 edited for this plant, 6" and up in schedule 80.
  await p.click('.libpage button:has-text("Edit…")'); await settle(300);
  check("Edit opens the class editor", !!(await p.$(".cedit")) && (await p.textContent(".cedit h3")).includes("CS300"));
  await p.click('.cedit button:has-text("Add a schedule")'); await settle(150);
  const schRows = await p.$$(".cedit .cesched tbody tr");
  const last = schRows[schRows.length - 1];
  await (await last.$("td:nth-child(1) select")).selectOption("20"); await settle(100);
  await (await last.$("td:nth-child(2) select")).selectOption("40");
  await p.click('.cedit button:has-text("Save to this plant")'); await settle(400);
  check("a class the pipe table cannot make is refused, with the reason", (await p.textContent(".ceerr").catch(() => "")).includes("22\" pipe in schedule"), await p.textContent(".cedit").then(x => x.slice(-300)));
  await (await last.$("td:nth-child(1) select")).selectOption("6");
  await (await last.$("td:nth-child(2) select")).selectOption("80");
  if (shots) await shot("class-editor");
  await p.click('.cedit button:has-text("Save to this plant")'); await settle(600);
  st = await state();
  const own = st.p.classes.find(c => c.name === "CS300");
  check("saving keeps the edited class in the plant", !!own && own.schedules.some(([s, k]) => s === "6" && k === "80") && !(await p.$(".cedit")), JSON.stringify(st.p.classes));
  check("the Library marks it as the plant's own", (await p.textContent('.libx .mlist > button:has-text("CS300")')).includes("this plant"));
  check("its page shows the new wall", /6"\s*80/.test(await p.textContent(".libpage")));
  await p.click('.libpage button:has-text("Edit…")'); await settle(300);
  await p.click('.cedit button:has-text("Back to the catalogue")'); await settle(500);
  check("Back to the catalogue's removes the plant's copy", !(await state()).p.classes.length);
  await p.click('.libx .mlist > button:has-text("Flanges")'); await settle(200);
  await p.fill(".libsearch", "2500"); await settle(300);
  const fr = await p.$$eval(".libtbl tbody tr", rs => rs.map(r => r.children[1]?.textContent));
  check("search narrows the flange table to class 2500", fr.length > 5 && fr.every(x => x === "2500"), JSON.stringify(fr.slice(0, 5)));
  if (shots) await shot("library-flanges");
  await p.keyboard.press("Escape"); await settle(200);

  // 7i. From the P&ID (0.2.1): a plant package placed, listed, routed and checked.
  await open(null);
  const pkg = require("fs").readFileSync(require("path").join(__dirname, "../docs/formats/pump-transfer.package.json"), "utf8");
  await p.click('.tabs > button:has-text("Equipment")');
  const [pfc] = await Promise.all([p.waitForEvent("filechooser"), p.click('.rb:has-text("Plant Package")')]);
  await pfc.setFiles({ name: "pump-transfer.package.json", mimeType: "application/json", buffer: Buffer.from(pkg) }); await settle(900);
  st = await state();
  check("the plant package places its equipment and lists its lines", st.p.equipment.length === 3 && st.p.line_list.length === 3, `${st.p.equipment.length} ${st.p.line_list.length}`);
  check("the checks say the listed lines are not modelled yet", st.issues.filter(i => i.kind === "list").length === 3);
  await p.click('.rb:has-text("Route Listed Lines")'); await settle(1200);
  st = await state();
  check("Route Listed Lines routes the nozzle-to-nozzle lines with their components", st.p.lines.length === 2 && st.p.lines.every(l => l.items.length === 2), JSON.stringify(st.p.lines.map(l => [l.number, l.items.length])));
  check("only the branch is left, and nothing else differs from the P&ID", st.issues.filter(i => i.kind === "list").length === 1 && st.issues.some(i => i.kind === "list" && i.text.includes("2003")), JSON.stringify(st.issues.filter(i => i.kind === "list").map(i => i.text)));
  if (shots) { await p.keyboard.press("Escape"); await p.keyboard.press("f"); await settle(500); await shot("from-pid"); }
  // (0.4.13) Each valve takes its P&ID tag and id; each line its P&ID id.
  const tagsAll = st.p.lines.flatMap(l => l.items.map(i => i.tag)).filter(Boolean).sort();
  check("the routed valves carry their P&ID tags and ids", JSON.stringify(tagsAll) === JSON.stringify(["HV-2001", "HV-2002", "NRV-2002", "S-2001"]) && st.p.lines.every(l => l.uid.startsWith("ln-")) && st.p.lines.flatMap(l => l.items).filter(i => i.tag).every(i => i.uid.startsWith("v-")), JSON.stringify(tagsAll));
  // (0.4.12) What Route Listed Lines could not do stays under Checks, named, after the toast.
  check("what the P&ID import could not do stays under Checks", st.issues.some(i => i.kind === "import" && i.text.includes("2003")) && (await p.textContent(".tree")).includes("P&ID import"), JSON.stringify(st.issues.filter(i => i.kind === "import").map(i => i.text)));

  // 7i2. 4D (0.4.15): Datum Plan's worked 4D file against the "pumps" example (fresh uids, found by
  // tag), the picture on the status date, a newer format refused.
  await open("pumps");
  const d4d = require("fs").readFileSync(require("path").join(__dirname, "../crates/core/fixtures/4d/pumps.d4d.json"), "utf8");
  const op4 = await ask("open_4d", { text: d4d });
  check("a 4D file opens and every object is found in a fresh copy of the example", op4.ok?.tasks === 7 && op4.ok?.found === 17, JSON.stringify(op4).slice(0, 300));
  const v4 = (await ask("state_4d", { date: null, planned: false })).ok;
  check("on the status date, now: 9 not started, 5 in progress, 3 complete, two tasks under way", v4?.picture.date === "2027-01-08" && JSON.stringify(v4.picture.counts.slice(0, 3)) === "[9,5,3]" && v4.picture.under_way.length === 2, JSON.stringify(v4?.picture.counts));
  check("a newer 4D file is refused", !!(await ask("open_4d", { text: d4d.replace('"format": 1', '"format": 2') })).err);
  await ask("close_4d", {});
  // (0.4.16) The 4D view: View › Open 4D colours the model by state, with its legend and timeline.
  await open("pumps"); await p.keyboard.press("Escape");
  await p.click('.tabs > button:has-text("View")'); await p.click('.rb:has-text("Open 4D")'); await settle(1200);
  check("View › Open 4D shows the timeline on the plan's status date", (await p.textContent(".tl4d .tldate").catch(() => "")) === "2027-01-08");
  check("the model is coloured by 4D, the legend counting each state", (await p.$eval("select.colourby", el => el.value)) === "4d" && /In progress \(5\)/.test(await p.textContent(".v3d .legend").catch(() => "")) && /Complete \(3\)/.test(await p.textContent(".v3d .legend").catch(() => "")), await p.textContent(".v3d .legend").catch(() => ""));
  check("the tasks under way are listed", (await p.$$(".tl4d .task4d")).length === 2);
  if (shots) await shot("fourd");
  await p.click('.tl4d button:has-text("Step ▶")'); await settle(700);
  check("Step moves to the next day a task starts or finishes", (await p.textContent(".tl4d .tldate")) === "2027-01-12");
  await p.click('.tl4d .seg button:has-text("Planned")'); await settle(700);
  await p.click('.tl4d button:has-text("Status date")'); await settle(700);
  const card4 = async tag => { await p.click(`.tree .ti:has-text("${tag}")`); await settle(300); return p.textContent(".insp .card4d").catch(() => ""); };
  check("a selected item's card shows its 4D state and task", /Complete/.test(await card4("T-101")) && /A1070/.test(await card4("T-101")), await card4("T-101"));
  await p.keyboard.press("Escape"); await settle(150);
  await p.click(".tl4d .task4d"); await settle(700);
  check("clicking a task under way selects its objects", (await p.textContent(".status")).includes("selected"), await p.textContent(".status"));
  check("Checks › 4D says an unsaved plant cannot be compared", (await p.textContent(".tree")).includes("4D"));
  // (0.4.17) A picture of the view on the date, with the date and legend; a weekly series; a
  // saved view that remembers 4D.
  await p.click(".tl4d .snap4d"); await settle(900);
  const pic = (await calls("save_file")).slice(-1)[0];
  if (shots && pic) require("fs").writeFileSync(require("path").join(shots, "fourd-picture.png"), Buffer.from(pic.data.split(",")[1], "base64"));
  check("Picture saves the view on the date as a PNG named by date", pic?.name.endsWith("2027-01-08.png") && pic.data.startsWith("data:image/png;base64,") && pic.data.length > 20000, pic?.name);
  await p.click('.tl4d button:has-text("Weekly pictures")'); await settle(300);
  await p.click(".tl4d .saveseries"); await settle(2500);
  const ser = (await calls("save_series")).slice(-1)[0];
  check("Weekly pictures saves one a week between the two dates, named by date", ser?.files.length === 3 && ser.files.map(f => f[0].slice(-14)).join(",") === "2027-01-05.png,2027-01-12.png,2027-01-19.png" && (await p.textContent(".tl4d .tldate")) === "2027-01-08", JSON.stringify(ser?.files.map(f => f[0])));
  await p.click('.tabs > button:has-text("View")'); await p.click('.rb:has-text("Save View")'); await settle(600);
  const sv = (await state()).p.views.slice(-1)[0];
  check("a saved view remembers 4D and Planned", sv?.colour_by === "4d" && sv.fourd_planned === true, JSON.stringify(sv));
  await p.click('.tl4d button:has-text("Close 4D")'); await settle(500);
  check("Close 4D takes the timeline away and the colours back", !(await p.$(".tl4d")) && (await p.$eval("select.colourby", el => el.value)) !== "4d");

  // 7j. Pipe supports (0.2.2): on the rack, placed, changed and written for Datum Pipe.
  await open("rack");
  st = await state();
  const nsup = st.p.lines.reduce((n, l) => n + l.items.filter(i => i.kind === "support").length, 0);
  check("the rack example has its rests, guides and anchors", nsup === 8 && (await p.textContent(".tree")).includes("Pipe supports"), String(nsup));
  const la = st.p.lines.find(l => l.number.includes("3001"));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(la.number)})`); await settle(300);
  await p.click('.tabs > button:has-text("Piping")'); await p.click('.rb:has-text("Rest")'); await settle(700);
  st = await state();
  const added = st.p.lines.find(l => l.id === la.id).items.filter(i => i.kind === "support");
  check("Piping › Rest puts a support on the selected line", added.length === 5, String(added.length));
  await p.selectOption(".ipop select.supkind", "anchor"); await settle(600);
  st = await state();
  check("the properties change what it holds", st.p.lines.find(l => l.id === la.id).items.filter(i => i.kind === "support" && i.support === "anchor").length === 2);
  const pcfA = (await ask("export_pcf", { line: la.id })).ok;
  check("supports go to Datum Pipe in the PCF", (pcfA.match(/^SUPPORT$/gm) ?? []).length === 5 && pcfA.includes("SKEY ANC") && pcfA.includes("SKEY GUI"), pcfA.slice(-400));
  check("supports raise no clash or class finding", !st.issues.some(i => i.kind === "class" || i.kind === "clash"), JSON.stringify(st.issues.map(i => i.text)));
  // 0.3.6: the example's supports stand on the rack's beams; one off the bents has nothing under it.
  const ck36 = (await ask("check")).ok.filter(i => i.text.includes("nothing under it"));
  check("Check reports the support off the rack's beams, and only it", ck36.length === 1 && ck36[0].line === la.id, JSON.stringify(ck36.map(i => i.text)));
  if (shots) { await p.keyboard.press("Escape"); await settle(200); await p.evaluate(() => (window).__screen); await p.keyboard.press("f"); await settle(400); await shot("supports"); }

  // 7k. Moving made easy (0.2.3): drag equipment across the plot, Esc, arrow keys, the view cube, badges.
  await open("pumps");
  await p.keyboard.press("2"); await settle(400); // plan view: the drag reads plainly east and north
  st = await state();
  const pA = st.p.equipment.find(e => e.tag === "P-101A");
  await p.click(`.tree .ti[data-id="${pA.id}"] > span:not(.teye)`); await settle(300);
  const bodyPt = [pA.pos[0] + 0.55, pA.pos[1] + 0.12, pA.pos[2] + 0.5]; // the motor, clear of the arrows
  const s0 = await screenOf(bodyPt), sB = await screenOf([bodyPt[0] + 2, bodyPt[1], bodyPt[2]]);
  await p.mouse.move(s0.x, s0.y); await p.mouse.down(); await p.mouse.move((s0.x + sB.x) / 2, (s0.y + sB.y) / 2, { steps: 4 }); await p.mouse.move(sB.x, sB.y, { steps: 4 }); await settle(150);
  check("dragging shows the move as it goes, in the status bar",(await p.textContent(".status")).includes("ΔE"));
  await p.mouse.up(); await settle(800);
  st = await state();
  const pA2 = st.p.equipment.find(e => e.tag === "P-101A");
  check("dragging the selected pump moves it across the plot", Math.abs(pA2.pos[0] - pA.pos[0] - 2) < 0.35 && Math.abs(pA2.pos[1] - pA.pos[1]) < 0.35, JSON.stringify([pA.pos, pA2.pos]));
  check("its lines follow it, connected and routed square again", !st.issues.some(i => i.kind === "open" || i.kind === "mismatch" || i.kind === "routing"), JSON.stringify(st.issues.map(i => i.text)));
  // Esc while dragging puts it back.
  const t0 = await screenOf([pA2.pos[0] + 0.55, pA2.pos[1] + 0.12, pA2.pos[2] + 0.5]), t1 = await screenOf([pA2.pos[0] + 0.55, pA2.pos[1] - 2.88, pA2.pos[2] + 0.5]);
  await p.mouse.move(t0.x, t0.y); await p.mouse.down(); await p.mouse.move(t1.x, t1.y, { steps: 6 }); await settle(100);
  await p.keyboard.press("Escape"); await p.mouse.up(); await settle(500);
  check("Esc while dragging puts it back", JSON.stringify((await state()).p.equipment.find(e => e.tag === "P-101A").pos) === JSON.stringify(pA2.pos));
  // Arrow keys: one grid step, along a plant axis.
  await p.keyboard.press("ArrowRight"); await settle(600);
  const pA3 = (await state()).p.equipment.find(e => e.tag === "P-101A");
  const dd = [pA3.pos[0] - pA2.pos[0], pA3.pos[1] - pA2.pos[1]];
  check("an arrow key nudges it one grid step along a plant axis", Math.abs(Math.hypot(dd[0], dd[1]) - 1) < 1e-6 && (dd[0] === 0 || dd[1] === 0), JSON.stringify(dd));
  // The view cube: a corner gives the isometric view.
  const before = await screenOf([0, 0, 0]);
  // The top face's south-east corner (the view looks down): an isometric view.
  const cb = await p.$eval(".v3d .cube", el => { const r = el.getBoundingClientRect(); return { x: r.left + r.width * 60 / 84, y: r.top + r.height * 60 / 84 }; });
  await p.mouse.move(cb.x, cb.y); await settle(100); await p.mouse.click(cb.x, cb.y); await settle(400);
  const after = await screenOf([0, 0, 0]);
  check("the view cube turns the view", Math.hypot(after.x - before.x, after.y - before.y) > 5, JSON.stringify([before, after]));
  check("the cube shows the plant's faces", (await p.textContent(".v3d .cube")).includes("Top"));
  if (shots) { await p.mouse.move(cb.x + 30, cb.y - 30); await settle(150); await shot("viewcube"); }
  // Badges.
  check("the check badge says it has not run", (await p.textContent('.badge[data-badge="check"]')).includes("not run"));
  await p.keyboard.press("F5"); await settle(1200);
  check("after F5 the check badge reports the check", /clean|findings/.test(await p.textContent('.badge[data-badge="check"]')), await p.textContent(".status"));

  // 7l. Eccentric reducers (0.2.4): flat on top, from the properties; concentric again.
  await open("pumps");
  st = await state();
  const hdr = st.p.lines.find(l => l.number.includes("1005"));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(hdr.number)})`); await settle(300);
  await p.click('.tabs > button:has-text("Fittings")'); await p.click('.rb:has-text("Reducer")'); await settle(700);
  await p.selectOption(".ipop select.flatside", "top"); await settle(700);
  st = await state();
  const er = st.p.lines.find(l => l.id === hdr.id).items.find(i => i.kind === "reducer");
  check("a reducer's flat side can be set on top", er?.flat === "top", JSON.stringify(er));
  check("the eccentric reducer routes cleanly", !st.issues.some(i => i.kind === "routing" || i.kind === "mismatch"), JSON.stringify(st.issues.map(i => i.text)));
  check("the properties name it eccentric", (await p.textContent(".ipop .insp")).includes("flat on top"));
  check("it goes to Datum Pipe as an eccentric reducer", (await ask("export_pcf", { line: hdr.id })).ok.includes("REDUCER-ECCENTRIC"));
  if (shots) { await p.keyboard.press("Escape"); await settle(200); await shot("eccentric"); }
  await p.keyboard.press("Control+z"); await settle(600);
  check("undo makes it concentric again", (await state()).p.lines.find(l => l.id === hdr.id).items.find(i => i.kind === "reducer")?.flat === "none");

  // 7m. Crosses (0.2.5): two branches, the second routed from the properties.
  await open("pumps");
  st = await state();
  const hd = st.p.lines.find(l => l.number.includes("1005"));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(hd.number)})`); await settle(300);
  await p.click('.tabs > button:has-text("Fittings")'); await p.click('.rb:has-text("Cross")'); await settle(800);
  check("dropping a cross starts routing its first branch", (await p.textContent(".toolhint")).includes("Click to add a corner"));
  await p.keyboard.press("Escape"); await settle(300);
  st = await state();
  const cx = st.p.lines.find(l => l.id === hd.id).items.find(i => i.kind === "cross");
  const bports = (await ask("scene")).ok.ports.filter(x => x.kind === "branch" && x.item === cx?.id);
  check("a cross has two branch ends, opposite", bports.length === 2 && Math.abs(bports[0].d[0] + bports[1].d[0]) + Math.abs(bports[0].d[1] + bports[1].d[1]) + Math.abs(bports[0].d[2] + bports[1].d[2]) < 1e-6, JSON.stringify(bports.map(b => b.d)));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(hd.number)})`); await settle(300);
  await p.click(`.ipop .ti:has-text("Cross")`).catch(() => {}); await settle(300);
  if (!(await p.$('.ipop button:has-text("Route the second branch")'))) { await p.click(`.tree .ti:has-text("Cross")`).catch(() => {}); await settle(300); }
  await p.click('.ipop button:has-text("Route the second branch")'); await settle(400);
  const b2 = bports.find(x => x.branch === 1);
  const fp = await screenOf([b2.p[0] + b2.d[0] * 3, b2.p[1] + b2.d[1] * 3, b2.p[2] + b2.d[2] * 3]);
  await p.mouse.move(fp.x, fp.y); await settle(150); await p.mouse.dblclick(fp.x, fp.y); await settle(800);
  st = await state();
  const b2l = st.p.lines.find(l => l.from.kind === "branch" && l.from.item === cx.id && l.from.port === 1);
  check("the second branch is routed from the cross", !!b2l, JSON.stringify(st.p.lines.map(l => l.from)));
  check("the cross and its branch route cleanly", !st.issues.some(i => i.kind === "routing" || i.kind === "mismatch" || i.kind === "class"), JSON.stringify(st.issues.map(i => i.text)));
  check("the cross goes to Datum Pipe with both branch points", (await ask("export_pcf", { line: hd.id })).ok.includes("BRANCH2-POINT"));
  if (shots) { await p.keyboard.press("Escape"); await settle(200); await shot("cross"); }

  // 7n. Branch outlets (0.2.7): a 2" branch off the 6" header's tee becomes a weldolet, as the class says.
  await open("pumps");
  st = await state();
  const hdr2 = st.p.lines.find(l => l.number.includes("1005"));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(hdr2.number)})`); await settle(300);
  await p.click('.tabs > button:has-text("Piping")'); await p.selectOption('select.ctxsize', "2"); await settle(300);
  await p.click('.tabs > button:has-text("Fittings")'); await p.click('.rb:has-text("Tee")'); await settle(800);
  const tp2 = (await ask("scene")).ok.ports.filter(x => x.kind === "branch" && !x.used).slice(-1)[0];
  const fp2 = await screenOf([tp2.p[0] + tp2.d[0] * 2, tp2.p[1] + tp2.d[1] * 2, tp2.p[2] + tp2.d[2] * 2]);
  await p.mouse.move(fp2.x, fp2.y); await settle(150); await p.mouse.dblclick(fp2.x, fp2.y); await settle(800);
  st = await state();
  const olet = st.p.lines.find(l => l.id === hdr2.id).items.find(i => i.kind === "weldolet");
  check("routing a 2\" branch off the 6\" header's tee makes a weldolet", !!olet, JSON.stringify(st.p.lines.find(l => l.id === hdr2.id).items.map(i => i.kind)));
  check("the outlet and its branch check cleanly", !st.issues.some(i => ["routing", "mismatch", "class"].includes(i.kind)), JSON.stringify(st.issues.map(i => i.text)));
  check("it goes to Datum Pipe as an OLET", (await ask("export_pcf", { line: hdr2.id })).ok.includes("OLET"));
  if (shots) { await p.keyboard.press("Escape"); await settle(200); await shot("weldolet"); }

  // 7o. Butterfly valves (0.2.9): from the ribbon onto the selected 6" line; short, stem up, written as VYFL.
  await open("pumps");
  st = await state();
  const bl = st.p.lines.find(l => l.number.includes("1005"));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(bl.number)})`); await settle(300);
  await p.click('.tabs > button:has-text("Fittings")'); await p.click('.rb:has-text("Butterfly")'); await settle(800);
  st = await state();
  const bfv = st.p.lines.find(l => l.id === bl.id).items.find(i => i.kind === "butterfly");
  check("a butterfly valve drops onto the selected line from the ribbon", !!bfv, JSON.stringify(st.p.lines.find(l => l.id === bl.id).items.map(i => i.kind)));
  const bpcf = (await ask("export_pcf", { line: bl.id })).ok;
  const vb = /VALVE\n    END-POINT (\S+) (\S+) (\S+) \S+\n    END-POINT (\S+) (\S+) (\S+) \S+\n    SKEY VYFL/.exec(bpcf);
  const blen = vb ? Math.hypot(vb[4] - vb[1], vb[5] - vb[2], vb[6] - vb[3]) : 0;
  check("it is short pattern (140 mm for 6\" class 150) and checks cleanly", Math.abs(blen - 140) < 1 && !st.issues.some(i => ["class", "routing"].includes(i.kind)), `${blen} ${JSON.stringify(st.issues.map(i => i.text))}`);
  check("it goes to Datum Pipe as a butterfly VALVE", bpcf.includes("SKEY VYFL"));
  if (shots) { await p.keyboard.press("Escape"); await settle(200); await shot("butterfly"); }
  // (0.4.11) The butterfly valve gets a spring-return actuator from its card; a double block and
  // bleed drops from the ribbon.
  await p.click(".btabs > button:has-text(\"Valves\")"); await settle(300);
  await p.click('.bbody tr.f:has-text("Butterfly")'); await settle(300);
  await p.click('.insp .itabs button:has-text("General")').catch(() => {}); await settle(200);
  await p.selectOption(".insp select.actuator", "spring"); await settle(700);
  st = await state();
  check("a butterfly valve takes a spring-return actuator from its card", st.p.lines.find(l => l.id === bl.id).items.find(i => i.id === bfv.id).actuator === "spring");
  await p.keyboard.press("Escape"); await settle(150);
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(bl.number)})`); await settle(300);
  await p.click('.tabs > button:has-text("Fittings")'); await p.click('.rb:has-text("DBB")'); await settle(800);
  st = await state();
  check("a double block-and-bleed valve drops onto the selected line from the ribbon", st.p.lines.find(l => l.id === bl.id).items.some(i => i.kind === "dbb"), JSON.stringify(st.p.lines.find(l => l.id === bl.id).items.map(i => i.kind)));
  check("it goes to Datum Pipe as a valve, in words", (await ask("export_pcf", { line: bl.id })).ok.includes("DOUBLE BLOCK AND BLEED"));
  if (shots) { await p.keyboard.press("Escape"); await settle(200); await shot("actuated"); }

  // 7g. The valve list, butt welds in the take-off, design rules (0.1.10).
  await open("pumps");
  const nv = (await ask("lists")).ok.valves.length;
  await p.click('.tabs > button:has-text("Lists")'); await p.click('.rb:has-text("Valve List")'); await settle(500);
  check("the valve list shows every valve", nv === 6 && (await p.$$(".bbody tr.f")).length === nv, `${nv} ${(await p.$$(".bbody tr.f")).length}`);
  check("the take-off counts butt welds", (await ask("lists")).ok.mto.some(r => r.group === "Welds" && r.qty > 0));
  await p.click('.bbody tr.f:has-text("Gate")'); await settle(400);
  await p.selectOption('.ipop .iprow:has(label:has-text("Stem")) select', { label: "Down" }); await settle(600);
  st = await state();
  check("a valve stem turned down breaks a design rule", st.issues.some(i => i.kind === "rule" && i.text.includes("stem points down")), JSON.stringify(st.issues.map(i => i.text)));
  await p.click(".btabs > button:has-text(\"Checks\")"); await settle(300);
  check("the Checks tab lists it as a design rule", (await p.textContent(".bbody")).includes("Design rule"));
  await p.keyboard.press("Control+z"); await settle(500);
  check("undo puts the stem back and clears the rule", !(await state()).issues.some(i => i.kind === "rule"));

  // 7d. Corners, jogs and what the view shows (0.1.7).
  await open("pumps");
  st = await state();
  // A level run of 3 m or more with nothing on it, whose middle is in view.
  let cand = null;
  for (const l of st.p.lines) {
    const ps = st.paths.find(x => x[0] === l.id)[1];
    for (let i = 0; i + 1 < ps.length && !cand; i++) {
      const L = Math.hypot(...[0, 1, 2].map(j => ps[i + 1][j] - ps[i][j]));
      if (L >= 3 && Math.abs(ps[i + 1][2] - ps[i][2]) < 1e-6 && !l.items.some(it => it.seg === i)) cand = { l, i, ps, mid: [0, 1, 2].map(j => (ps[i][j] + ps[i + 1][j]) / 2) };
    }
  }
  check("example 1 has a clear level run to jog", !!cand);
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(300);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(cand.l.number)})`); await settle(300);
  const ms = await screenOf(cand.mid);
  await p.mouse.click(ms.x, ms.y); await settle(300);
  await p.keyboard.press("j"); await settle(800);
  st = await state();
  const jl = st.p.lines.find(l => l.id === cand.l.id);
  check("J adds a jog with four corners to the selected run", st.paths.find(x => x[0] === jl.id)[1].length === cand.ps.length + 4, JSON.stringify(await calls("apply")).slice(-300));
  check("the jog routes cleanly", !st.issues.length, JSON.stringify(st.issues.map(i => i.text)));
  await p.click('.tabs > button:has-text("Piping")'); await p.click('.rb:has-text("Remove Jog")'); await settle(800);
  st = await state();
  check("Remove Jog straightens it again", st.paths.find(x => x[0] === jl.id)[1].length === cand.ps.length && !st.issues.length, JSON.stringify(st.issues.map(i => i.text)));
  // A selected line shows its corners; clicking one selects it.
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(cand.l.number)})`); await settle(300);
  const cs = await screenOf(cand.ps[1]);
  await p.mouse.click(cs.x, cs.y); await settle(300);
  check("clicking a corner dot selects the corner", ((await p.$(".toolhint.sub")) && (await p.textContent(".toolhint.sub")).includes("Corner 2")), await p.textContent(".v3d"));
  if (shots) await shot("corner");
  // Colour by line: a key with every line.
  await p.click('.tabs > button:has-text("View")'); await p.selectOption("select.colourby", "line"); await settle(500);
  check("colour by line shows a key with every line", (await p.$$(".legend span")).length === st.p.lines.length, String((await p.$$(".legend span")).length));
  if (shots) await shot("colour-by-line");
  await p.selectOption("select.colourby", "kind"); await settle(300);
  check("colour by part kind has no key", !(await p.$(".legend")));
  // Hide, isolate, show all.
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(cand.l.number)})`); await settle(300);
  await p.keyboard.press("h"); await settle(300);
  check("H hides the selected line", (await p.textContent(".hidnote")).includes("1 hidden"));
  await p.keyboard.press("Shift+H"); await settle(300);
  check("Shift+H shows everything again", !(await p.$(".hidnote")));
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(cand.l.number)})`); await settle(300);
  await p.keyboard.press("i"); await settle(400);
  check("I shows only the selected line", (await p.textContent(".hidnote")).includes("Showing 1 item only"));
  await p.click('.hidnote a'); await settle(300);
  // The section box round the whole plant, then off.
  await p.click('.tabs > button:has-text("View")'); await p.click('.rb:has-text("Section Box")'); await settle(400);
  check("Section Box opens its panel", !!(await p.$(".secbox")));
  if (shots) await shot("section-box");
  await p.click('.secbox button:has-text("Turn off")'); await settle(300);
  check("the section box turns off", !(await p.$(".secbox")));

  // 7e. Saved views, the line list and PCF lines (0.1.8).
  await open("pumps");
  await p.click('.tabs > button:has-text("View")'); await p.selectOption("select.colourby", "line"); await settle(300);
  await p.click('.rb:has-text("Save View")'); await settle(500);
  st = await state();
  check("Save View keeps the view with the plant", st.p.views.length === 1 && st.p.views[0].colour_by === "line", JSON.stringify(st.p.views));
  await p.selectOption("select.colourby", "kind"); await settle(300);
  await p.click('.rb:has-text("Views")'); await settle(200); await p.click('.menu button:has-text("View 1")'); await settle(500);
  check("choosing the saved view brings back its colours", !!(await p.$(".legend")));
  const filePick = async (button, name, text) => {
    const [fc] = await Promise.all([p.waitForEvent("filechooser"), p.click(button)]);
    await fc.setFiles({ name, mimeType: "text/plain", buffer: Buffer.from(text) }); await settle(900);
  };
  let csv = (await ask("export_csv", { kind: "lines" })).ok;
  csv = csv.replace(/^(8""-P-1002-CS1|"8""-P-1002-CS1"),([^,]*),([^,]*),8,/m, (m, a, b, c) => `${a},${b},${c},10,`);
  await p.click('.tabs > button:has-text("Lists")');
  await filePick('.rb[title^="Read a line list"]', "lines.csv", csv);
  st = await state();
  check("Line List reads every line of the exported list", st.p.line_list.length === 5, String(st.p.line_list.length));
  check("the checks show the one difference with the list", st.issues.filter(i => i.kind === "list").length === 1 && st.issues.some(i => i.kind === "list" && i.text.includes("size 10")), JSON.stringify(st.issues.map(i => i.text)));
  check("the difference is listed under Checks", (await p.textContent(".bbody")).includes("Line list"));
  await p.click('.bbody tr.f:has-text("Line list")'); await settle(400);
  await p.selectOption("select.fromlist", { index: 2 }); await settle(700);
  st = await state();
  check("taking the listed line's values clears it", !st.issues.some(i => i.kind === "list"), JSON.stringify(st.issues.map(i => i.text)));
  // PCF: the plant's lines written, taken away and read back in.
  await open("pumps");
  const pcfText = (await ask("export_pcf", { line: null })).ok;
  st = await state();
  await ask("apply", { op: { Delete: { ids: st.p.lines.map(l => l.id) } } });
  await p.click('.tabs > button:has-text("Lists")');
  await filePick('.rb:has-text("PCF Lines")', "plant.pcf", pcfText);
  st = await state();
  check("PCF Lines reads the plant's lines back", st.p.lines.length === 5, String(st.p.lines.length));
  check("the lines read back connect to their nozzles and tees, clean", !st.issues.length && st.p.lines.filter(l => l.from.kind === "nozzle" || l.to.kind === "nozzle").length === 4 && st.p.lines.filter(l => l.from.kind === "branch").length === 3, JSON.stringify(st.issues.map(i => i.text)));
  if (shots) await shot("pcf-import");

  // 7b. Turn the tank in example 1: its suction line is reported skewed; Route Again squares it.
  await open("pumps");
  await p.click(".btabs > button:has-text(\"Equipment\")"); await settle(300);
  await p.click(".bbody tr.f:has-text(\"T-101\")"); await settle(300);
  await p.click('.tabs > button:has-text("Equipment")'); await p.click('.rb:has-text("Rotate −90°")'); await settle(600);
  st = await state();
  check("turning the tank reports its line to route again", st.issues.some(i => i.text.includes("route it again")), JSON.stringify(st.issues.map(i => i.text)));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(300);
  await p.click(".bbody tr.f:has-text(\"8\\\"-P-1001\")"); await settle(300);
  await p.click('.insp button:has-text("Route again")'); await settle(600);
  st = await state();
  const sid = st.p.lines.find(l => l.number.includes("1001")).id;
  check("Route again squares the suction line", !st.issues.some(i => i.line === sid), JSON.stringify(st.issues.map(i => i.text)));

  // 8. Example 1: opens clean; the check finds nothing; the lists fill.
  await open("pumps");
  await p.keyboard.press("F5"); await settle(1200);
  check("example 1: the check finds no clashes and no errors", (await p.textContent(".bbody")).includes("No clashes"), await p.textContent(".bbody"));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(400);
  check("example 1: the line list has five lines", (await p.$$(".bbody tr.f")).length === 5);
  if (shots) { await p.click(".bbody tr.f >> nth=0"); await settle(400); await p.click(".tabs > button:has-text(\"Lists\")"); await shot("line-list"); }
  await p.click(".btabs > button:has-text(\"Equipment\")"); await settle(400);
  check("example 1: the equipment list shows every nozzle", (await p.textContent(".bbody")).includes("P-101A") && (await p.$$(".bbody tr.f")).length >= 7);
  // 8a. A quiet view (0.3.0): line numbers show for the selected line only; hints sit in the status bar.
  await p.keyboard.press("Escape"); await settle(200);
  const lineLabels = () => p.$$eval(".nlabel.linel", els => els.filter(e => e.style.display !== "none").map(e => e.textContent));
  check("no line numbers crowd the view when nothing is selected", (await lineLabels()).length === 0, JSON.stringify(await lineLabels()));
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  await p.click(".bbody tr.f >> nth=0"); await settle(400);
  check("the selected line shows its number", (await lineLabels()).length === 1, JSON.stringify(await lineLabels()));
  check("its hint is in the status bar, not over the model", (await p.textContent(".status")).includes("Click a straight run") && !(await p.$(".v3d .toolhint")));
  await p.keyboard.press("Escape"); await settle(200);

  // 8b. Weights (0.2.8): the line list and the take-off show them; the PCF carries them to Datum Pipe.
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(300);
  check("the line list shows each line's empty weight", /Weight \(kg\)/.test(await p.textContent(".bbody thead")) && (await p.$$eval(".bbody tr.f", rs => rs.every(r => Number(r.lastElementChild.textContent.replace("+", "")) > 0))));
  await p.click(".btabs > button:has-text(\"Take-off\")"); await settle(300);
  const mtoText = await p.textContent(".bbody");
  check("the take-off weighs pipe, elbows, flanges and gate valves", (await p.$$eval(".bbody tbody tr", rs => rs.filter(r => /^(Pipe|Elbow|Flange, weld|Gate)/.test(r.children[2].textContent) && r.lastElementChild.textContent === "—").length)) === 0 && mtoText.includes("Gate valve"));
  if (shots) await shot("take-off-weights");
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(200);
  check("valves and flanges go to Datum Pipe with their weight", /VALVE\n(?:    .*\n)*?    WEIGHT \d/.test((await ask("export_pcf", {})).ok));

  // 8b2. The look (0.3.1): room light, outlines and edges on a normal plant.
  check("a plant is drawn with outlines round its parts (0.3.1)", +(await p.$eval(".v3d", el => el.dataset.outlined ?? "0")) > 0);

  // 8c. The first look (0.3.0): a plant just opened, the bottom panel folded, nothing selected.
  if (await p.$(".console.open")) { await p.click(".console .cchev"); await settle(200); }
  check("the chevron folds the bottom panel", !(await p.$(".console.open")));
  if (shots) {
    await open("pumps"); await p.keyboard.press("Escape"); await settle(300); await shot("first-look");
    const themeTo = async want => { for (let i = 0; i < 3 && !(await p.textContent(".top .theme")).toLowerCase().includes(want); i++) { await p.click(".top .theme"); await settle(250); } };
    await themeTo("dark"); await settle(400); await shot("first-look-dark");
    await themeTo("light"); await settle(300);
  }

  // 8e. Seventeen equipment types (0.2.13): each placed by a double-click, drawn, and checked clean.
  await open(null); await settle(300);
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  const eqKinds = await p.$$eval('.partsp details.catgrp:first-of-type .cattile', els => els.map(e => e.dataset.kind));
  for (const k of eqKinds) { await p.dblclick(`.partsp details.catgrp .cattile[data-kind="${k}"]`); await settle(250); }
  check("a click on a part never moves the list (Recent keeps its height)", await p.$eval(".partsp details.catgrp", el => el.open));
  st = await state();
  check("all twenty-five equipment types place from the Parts panel", eqKinds.length === 25 && st.p.equipment.length === 25, `${eqKinds.length} ${st.p.equipment.length}`);
  check("every type is drawn with its nozzles", (await ask("scene")).ok.parts.filter(q => q.kind === "nozzle").length >= 17 * 2 + 1);
  const ck = (await ask("check")).ok;
  check("placed apart, they do not clash", !ck.some(i => i.kind === "clash"), JSON.stringify(ck.map(i => i.text).slice(0, 3)));
  if (shots) { await p.keyboard.press("Escape"); await p.keyboard.press("f"); await settle(500); await shot("all-equipment"); }

  // 8e2. Pump types (0.4.6): a centrifugal pump's card changes its API 610 type.
  const pumpE = st.p.equipment.find(e => e.kind === "pump");
  await p.click(`.tree .ti[data-id="${pumpE.id}"]`); await settle(300);
  await p.click('.insp .itabs button:has-text("General")'); await settle(200);
  const types = await p.$$eval(".insp select.eqvariant option", els => els.map(e => e.value));
  check("a pump's card offers its API 610 types", ["OH1", "OH2", "BB1", "BB2", "BB3", "BB4", "BB5"].every(t => types.includes(t)), JSON.stringify(types));
  await p.selectOption(".insp select.eqvariant", "BB5"); await settle(700);
  const pump5 = (await state()).p.equipment.find(e => e.id === pumpE.id);
  check("choosing BB5 makes it a barrel pump with top suction and discharge", pump5.variant === "BB5" && pump5.nozzles.filter(n => n.dir[2] > 0.9).length === 2 && (await p.textContent(".tree")).includes("BB5"), JSON.stringify(pump5.nozzles.map(n => n.dir)));
  if (shots) { await p.keyboard.press("Escape"); await shot("pump-bb5"); }
  // (0.4.7) A compressor's card offers its types too.
  const compE = st.p.equipment.find(e => e.kind === "compressor");
  await p.click(`.tree .ti[data-id="${compE.id}"]`); await settle(300);
  await p.click('.insp .itabs button:has-text("General")'); await settle(200);
  await p.selectOption(".insp select.eqvariant", "geared"); await settle(700);
  check("a compressor becomes integrally geared from its card", (await state()).p.equipment.find(e => e.id === compE.id).variant === "geared");
  await p.keyboard.press("Escape"); await settle(150);
  // (0.4.8) A machinery train becomes a gas turbine train: the fuel gas and lube oil come with it.
  const trainE = st.p.equipment.find(e => e.kind === "train");
  await p.click(`.tree .ti[data-id="${trainE.id}"]`); await settle(300);
  await p.click('.insp .itabs button:has-text("General")'); await settle(200);
  await p.selectOption(".insp select.eqvariant", "gt_gb_comp"); await settle(700);
  const trainA = (await state()).p.equipment.find(e => e.id === trainE.id);
  check("a machinery train becomes a gas turbine train from its card", trainA.variant === "gt_gb_comp" && ["S", "D", "FG", "LO"].every(t => trainA.nozzles.some(n => n.tag === t)) && !trainA.nozzles.some(n => n.tag === "CWS"), trainA.nozzles.map(n => n.tag).join(","));
  if (shots) { await p.keyboard.press("Escape"); await shot("train-gt"); }
  await p.keyboard.press("Escape"); await settle(150);
  // (0.4.9) A package becomes a lube oil console, with its supply and return.
  const pkgE = st.p.equipment.find(e => e.kind === "package");
  await p.click(`.tree .ti[data-id="${pkgE.id}"]`); await settle(300);
  await p.click('.insp .itabs button:has-text("General")'); await settle(200);
  await p.selectOption(".insp select.eqvariant", "lube_oil"); await settle(700);
  const pkgA = (await state()).p.equipment.find(e => e.id === pkgE.id);
  check("a package becomes a lube oil console from its card", pkgA.variant === "lube_oil" && ["LOS", "LOR", "CWS"].every(t => pkgA.nozzles.some(n => n.tag === t)), pkgA.nozzles.map(n => n.tag).join(","));
  await p.keyboard.press("Escape"); await settle(150);
  // (0.4.10) A cooling tower gets more cells from its card.
  const ctE = st.p.equipment.find(e => e.kind === "cooling_tower");
  await p.click(`.tree .ti[data-id="${ctE.id}"]`); await settle(300);
  await p.click('.insp .itabs button:has-text("General")'); await settle(200);
  await p.selectOption(".insp select.eqvariant", "3"); await settle(700);
  check("a cooling tower becomes three cells from its card", (await state()).p.equipment.find(e => e.id === ctE.id).variant === "3");
  await p.keyboard.press("Escape"); await settle(150);

  // 8g. Steel (0.3.0): two columns, a beam between their tops, a brace; the card changes a section.
  await open(null); await settle(300);
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  await p.keyboard.press("2"); await settle(400); // plan view: clicks land where they look
  const g0 = await screenOf([10, 10, 0]), g1 = await screenOf([16, 10, 0]);
  await p.click('.partsp .cattile[data-kind="steel_column"]'); await settle(150);
  await p.mouse.click(g0.x, g0.y); await settle(400); await p.mouse.click(g1.x, g1.y); await settle(400);
  st = await state();
  check("Column, then two clicks, stands two columns from grade to the working elevation", st.p.steel.length === 2 && st.p.steel.every(m => m.role === "column" && Math.abs(m.a[2]) < 1e-9 && Math.abs(m.b[2] - 3) < 1e-9 && m.section === "HEB 200"), JSON.stringify(st.p.steel.map(m => [m.a, m.b])));
  await p.keyboard.press("Escape"); await settle(100);
  await p.click('.partsp .cattile[data-kind="steel_beam"]'); await settle(150);
  const sb0 = await screenOf([10.3, 10.2, 3]), sb1 = await screenOf([15.7, 9.8, 3]);
  await p.mouse.click(sb0.x, sb0.y); await settle(250); await p.mouse.click(sb1.x, sb1.y); await settle(500);
  st = await state();
  const bm = st.p.steel.find(m => m.role === "beam");
  check("a beam's ends snap to the column tops", !!bm && Math.hypot(bm.a[0] - 10, bm.a[1] - 10, bm.a[2] - 3) < 1e-6 && Math.hypot(bm.b[0] - 16, bm.b[1] - 10, bm.b[2] - 3) < 1e-6, JSON.stringify(bm));
  await p.keyboard.press("Escape"); await settle(150);
  check("the beam's card shows its section, length and weight", (await p.textContent(".insp")).includes("IPE 300") && (await p.textContent(".insp")).includes("kg/m"));
  await p.selectOption('.insp select:near(:text("Section"))', "IPE 400").catch(async () => { const s = await p.$$(".insp select"); await s[1].selectOption("IPE 400"); }); await settle(400);
  check("changing the section on the card changes the member", (await state()).p.steel.find(m => m.id === bm.id).section === "IPE 400");
  check("steel is in the tree and the 3D scene", (await p.textContent(".tree")).includes("BM-1") && (await ask("scene")).ok.parts.filter(q => q.kind === "steel").length === 3);
  check("with steel on it, the plot is not called empty", !(await p.$(".v3d .empty")));
  if (shots) { await p.click(".v3d .vhome"); await settle(500); await shot("steel"); }
  await p.keyboard.press("Delete"); await settle(400);
  check("Delete removes the selected member", (await state()).p.steel.length === 2);

  // 8h. Pipe rack (0.3.5): two clicks place one; its card changes the tiers; a line routed along
  // it lands on a tier, its shoe on the beam.
  await open(null); await settle(300);
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  await p.keyboard.press("2"); await settle(400);
  const r0 = await screenOf([10, 10, 0]), r1 = await screenOf([22, 10, 0]);
  await p.click('.partsp .cattile[data-kind="steel_rack"]'); await settle(150);
  await p.mouse.click(r0.x, r0.y); await settle(300); await p.mouse.click(r1.x, r1.y); await settle(700);
  await p.keyboard.press("Escape"); await settle(200);
  st = await state();
  const rk = st.p.racks?.[0];
  check("Pipe rack, then two clicks, places a rack between them at grade", st.p.racks?.length === 1 && Math.hypot(rk.a[0] - 10, rk.a[1] - 10, rk.a[2]) < 1e-6 && Math.hypot(rk.b[0] - 22, rk.b[1] - 10, rk.b[2]) < 1e-6, JSON.stringify(rk));
  check("the rack is drawn as one part and its card shows its bays", (await ask("scene")).ok.parts.filter(q => q.kind === "rack").length === 1 && (await p.textContent(".insp")).includes("PR-1") && (await p.textContent(".insp")).includes("2 bays"), await p.textContent(".insp"));
  await p.$eval(".insp input.tiers", el => { el.value = "4.5, 6"; el.dispatchEvent(new Event("change", { bubbles: true })); }); await settle(500);
  check("the card's tiers change the rack", JSON.stringify((await state()).p.racks[0].tiers) === "[4.5,6]", JSON.stringify((await state()).p.racks[0].tiers));
  const rr = (await ask("apply", { op: { Route: { from: { kind: "point", p: [11, 9, 4.8] }, via: [], to: { kind: "point", p: [21, 9, 4.8] }, nps: "6" } } })).ok;
  const zs = rr ? rr.p.lines[0].pts.map(q => q[2]) : [];
  const od6 = 0.1683;
  check("a line routed along the rack near a tier lands on it (shoe on the beam)", zs.length >= 2 && zs.every(z => Math.abs(z - (4.5 + 0.1 + od6 / 2)) < 1e-4), JSON.stringify(zs));
  await p.click('.tabs > button:has-text("Home")'); await settle(100);
  if (shots) { await p.click(".v3d .vhome"); await settle(500); await shot("rack"); }

  // 8i. Platforms (0.3.7): a column's card adds a platform with a caged ladder; the ladder can go.
  await open(null); await settle(300);
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  await p.dblclick('.partsp .cattile[data-kind="column"]'); await settle(600);
  // (A bug found here: angles kept in degrees were shown as if in radians.)
  const rotShown = await p.$eval('.insp .iprow:has-text("Rotation") input', el => el.value).catch(() => "?");
  check("the card shows an item's rotation in degrees (0 shows 0)", rotShown === "0", rotShown);
  await p.click('.insp .itabs button:has-text("Platforms")'); await settle(200);
  await p.click(".insp .addpf"); await settle(500);
  await p.click(".insp .addpf"); await settle(500);
  st = await state();
  const pf = st.p.equipment[0].platforms;
  check("the Platforms tab adds platforms, one above the other, each with a ladder", pf.length === 2 && pf[1].el > pf[0].el && pf.every(x => x.ladder), JSON.stringify(pf));
  check("platforms are drawn with the item", (await ask("scene")).ok.parts.some(q => q.kind === "platform" && q.equip === st.p.equipment[0].id));
  await p.click(".insp .pfladder >> nth=1"); await settle(500);
  check("a platform's ladder can be taken off", (await state()).p.equipment[0].platforms[1].ladder === false);
  const arcShown = await p.$$eval(".insp .pfcard .numin input", els => els.map(e => e.value)).catch(() => []);
  check("a platform's arc shows in degrees (0 to 360)", arcShown.includes("360"), JSON.stringify(arcShown));
  if (shots) { await p.keyboard.press("Escape"); await p.keyboard.press("f"); await settle(500); await shot("platforms"); }

  // 8j. Free-standing platforms, stairs and the access check (0.3.8).
  await open(null); await settle(300);
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  await p.keyboard.press("2"); await settle(400);
  const d0 = await screenOf([10, 10, 0]), d1 = await screenOf([14, 12, 0]);
  await p.click('.partsp .cattile[data-kind="steel_deck"]'); await settle(150);
  await p.mouse.click(d0.x, d0.y); await settle(300); await p.mouse.click(d1.x, d1.y); await settle(600);
  await p.keyboard.press("Escape"); await settle(200);
  st = await state();
  const dk = st.p.decks?.[0];
  check("Platform, then two corners, places a platform with its floor at the working elevation", st.p.decks?.length === 1 && Math.abs(dk.el - 3) < 1e-9 && Math.abs(Math.min(dk.a[0], dk.b[0]) - 10) < 1e-6 && Math.abs(Math.max(dk.a[1], dk.b[1]) - 12) < 1e-6, JSON.stringify(dk));
  const f0 = await screenOf([12, 5.5, 0]), f1 = await screenOf([12, 10.1, 3]);
  await p.click('.partsp .cattile[data-kind="steel_stair"]'); await settle(150);
  await p.mouse.click(f0.x, f0.y); await settle(300); await p.mouse.click(f1.x, f1.y); await settle(600);
  await p.keyboard.press("Escape"); await settle(200);
  st = await state();
  const sr = st.p.stairs?.[0];
  check("Stair, foot then top, lands on the platform's floor", st.p.stairs?.length === 1 && Math.abs(sr.a[2]) < 1e-9 && Math.abs(sr.b[2] - dk.el) < 1e-9, JSON.stringify(sr));
  check("platforms and stairs are drawn and listed under Steel", (await ask("scene")).ok.parts.filter(q => q.kind === "deck" || q.kind === "stair").length === 2 && (await p.textContent(".tree")).includes("PF-1") && (await p.textContent(".tree")).includes("ST-1"));
  if (shots) { await p.keyboard.press("3"); await settle(400); await p.click(".v3d .vhome"); await settle(500); await shot("access"); }
  await open("exchanger"); await settle(300);
  const reach0 = (await ask("check")).ok.filter(i => i.text.includes("out of reach")).length;
  await p.click('.tree .ti:has-text("PF-1")'); await settle(300); await p.keyboard.press("Delete"); await settle(600);
  const reach1 = (await ask("check")).ok.filter(i => i.text.includes("out of reach"));
  check("Check finds valves out of reach once their platform is gone (and none before)", reach0 === 0 && reach1.length === 2, `${reach0} ${JSON.stringify(reach1.map(i => i.text))}`);

  // 8k. Steel take-off and steel clashes (0.3.9).
  await open("rack"); await settle(300);
  if (!(await p.$(".btabs"))) await p.click(".cchev");
  await p.click('.btabs > button:has-text("Take-off")'); await settle(700);
  const steelText = await p.textContent(".steeltake").catch(() => "");
  check("the Take-off lists the steel by section with its weight and a total", steelText.includes("HEB 300") && steelText.includes("PR-1") && steelText.includes("Total"), steelText.slice(0, 200));
  const scsv = (await ask("export_csv", { kind: "steel" })).ok ?? "";
  check("the steel take-off exports to CSV", scsv.startsWith("Section,Family,Members") && scsv.includes("HEB 300"), scsv.slice(0, 120));
  check("the rack example's steel clashes with nothing", !(await ask("check")).ok.some(i => i.text.includes("steel")));
  if (shots) await shot("steel-takeoff");

  // 8l. A sloped line (0.4.0): the card sets a fall; the path falls; the line list shows it.
  await open("rack"); await settle(300);
  st = await state();
  const lA = st.p.lines.find(l => l.number.includes("3001"));
  await p.click('.btabs > button:has-text("Lines")'); await settle(300);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(lA.number)})`); await settle(400);
  await p.selectOption(".insp select.fallsel", String(1 / 200)); await settle(700);
  st = await state();
  const fA = st.p.lines.find(l => l.id === lA.id);
  const paA = st.paths.find(x => x[0] === lA.id)[1].filter(q => q[2] > 4.85);
  check("the card's Fall makes the line fall 1:200 along the rack", Math.abs(fA.fall - 0.005) < 1e-12 && paA.length === 2 && Math.abs(paA[0][2] - paA[1][2] - 0.094) < 1e-6, JSON.stringify(paA));
  check("the sloped line is drawn whole (no routing findings)", !st.issues.some(i => i.line === lA.id && i.kind === "routing"), JSON.stringify(st.issues.filter(i => i.line === lA.id)));
  await p.selectOption(".insp select.falldir", "start"); await settle(600);
  check("it can fall towards its start instead", (await state()).p.lines.find(l => l.id === lA.id).fall < 0);
  check("the line list shows the fall", (await p.textContent(".bbody")).includes("1:200 to start"));
  if (shots) await shot("fall");

  // 8m. Route Again round a clash (0.4.1): the clash list's button takes line B round V-303.
  await open("clashes"); await settle(300);
  await p.click('.tabs > button:has-text("Check")'); await p.click('.ribbon .rb:has-text("Check") >> nth=0'); await settle(1500);
  await p.click('.btabs > button:has-text("Clashes")'); await settle(300);
  const util = p.locator('.bbody tr.f:has-text("U-3004") button.reroute');
  check("a pipe clash has a Route again button", await util.count() === 1);
  await util.click(); await settle(2000);
  const after41 = (await ask("check")).ok.filter(i => i.kind === "clash");
  check("Route again takes the utility line round line A and the list updates", !after41.some(i => i.text.includes("U-3004")) && (await p.$$(".bbody tr.f")).length === after41.length, JSON.stringify(after41.map(i => i.text)));
  // Line B over V-303 has no way round that keeps its supports on the rack: it stays, and says so.
  await p.click('.bbody tr.f:has-text("V-303") button.reroute'); await settle(2000);
  check("a detour that would leave supports with nothing under them is not taken", (await ask("check")).ok.some(i => i.text.includes("V-303")) && (await p.textContent("#toast").catch(() => "")).includes("left"));
  if (shots) await shot("reroute");

  // 8n. Auto-route (0.4.2): line B taken away, then routed by the engine between its two nozzles.
  await open("rack"); await settle(300);
  st = await state();
  const lB = st.p.lines.find(l => l.number.includes("3002"));
  await p.click('.btabs > button:has-text("Lines")'); await settle(300);
  await p.click(`.bbody tr.f:has-text(${JSON.stringify(lB.number)})`); await settle(300);
  await p.keyboard.press("Delete"); await settle(600);
  st = await state();
  check("line B is gone before auto-routing", !st.p.lines.some(l => l.number === lB.number));
  await p.click('.tabs > button:has-text("Piping")'); await p.click('.rb:has-text("Auto-route")'); await settle(400);
  const scB = (await ask("scene")).ok;
  const n4 = scB.ports.filter(x => x.kind === "nozzle" && x.tag === "N4");
  for (const pt of n4) { const s = await screenOf(pt.p); await p.mouse.move(s.x, s.y); await settle(150); await p.mouse.click(s.x, s.y); await settle(1200); }
  st = await state();
  const auto = st.p.lines.find(l => l.from.kind === "nozzle" && l.from.nozzle === "N4");
  const autoPath = auto ? st.paths.find(x => x[0] === auto.id)[1] : [];
  // On a tier: its pipe level is the top of steel, the 100 mm shoe, and half the 4" pipe.
  const tierZ = st.p.racks[0].tiers.map(t => t + 0.1 + 0.1143 / 2);
  const onTier = autoPath.slice(1).reduce((s, q, i) => { const a = autoPath[i]; return s + (Math.abs(a[2] - q[2]) < 1e-6 && tierZ.some(z => Math.abs(z - q[2]) < 1e-3) ? Math.hypot(q[0] - a[0], q[1] - a[1]) : 0); }, 0);
  check("Auto-route makes the line between the two nozzles, along the rack, with rests on its bents", !!auto && auto.to.kind === "nozzle" && onTier > 12 && auto.items.filter(i => i.kind === "support").length >= 2, `${onTier} ${JSON.stringify(auto?.pts)}`);
  check("the auto-routed line draws whole", !st.issues.some(i => auto && i.line === auto.id && i.kind === "routing"), JSON.stringify(st.issues.filter(i => auto && i.line === auto.id)));
  if (shots) await shot("autoroute");

  // 8o. Nozzles (0.4.3): turned round the shell from the card; its line routed square again;
  // right-click a free nozzle to start a line from it.
  await open("rack"); await settle(300);
  st = await state();
  const v301 = st.p.equipment.find(e => e.tag === "V-301");
  await p.click(`.tree .ti[data-id="${v301.id}"]`); await settle(300);
  await p.click('.insp .itabs button:has-text("Nozzles")'); await settle(200);
  await p.click(`.insp .ntab tbody tr >> nth=${v301.nozzles.findIndex(n => n.tag === "N2")}`); await settle(300);
  for (let i = 0; i < 2; i++) { await p.click('.insp .nturn:has-text("clockwise") >> nth=0'); await settle(900); }
  st = await state();
  const n2 = st.p.equipment.find(e => e.id === v301.id).nozzles.find(n => n.tag === "N2");
  check("two 45° turns on the card take N2 round the shell to face south", Math.abs(n2.dir[1] + 1) < 1e-6 && Math.abs(Math.hypot(n2.pos[0], n2.pos[1]) - Math.hypot(...v301.nozzles.find(n => n.tag === "N2").pos.slice(0, 2))) < 1e-6, JSON.stringify(n2));
  check("its line follows, square, with its valve and tee drawn where they were", !st.issues.some(i => i.kind === "routing"), JSON.stringify(st.issues.map(i => i.text)));
  await p.keyboard.press("Escape"); await settle(200);
  const n1 = (await ask("scene")).ok.ports.find(x => x.kind === "nozzle" && x.equip === v301.id && x.tag === "N1");
  const sn1 = await screenOf(n1.p);
  await p.mouse.click(sn1.x, sn1.y, { button: "right" }); await settle(300);
  const routeFrom = p.locator('.menu button:has-text("Route a line from N1"), .menu :text("Route a line from N1")').first();
  check("right-clicking a nozzle offers Route a line from it", await routeFrom.count() === 1);
  if (await routeFrom.count()) { await routeFrom.click(); await settle(300); }
  check("which starts the route at that nozzle", (await p.textContent(".hintslot, .status").catch(() => "")).includes("corner") || (await p.$$eval(".toolhint", els => els.map(e => e.textContent).join(" "))).includes("corner"));
  await p.keyboard.press("Escape"); await settle(200);
  if (shots) await shot("nozzle-turn");

  // 8p. Rack spacing (0.4.4): the rack's card spaces a tier's lines; already spaced, it says so.
  await open("rack"); await settle(300);
  await p.click('.tree .ti:has-text("PR-1")'); await settle(400);
  check("the rack's card lists its tiers, each with Space the lines", (await p.$$(".insp .tierrow button.spacetier")).length === 2);
  await p.click(".insp .tierrow button.spacetier >> nth=0"); await settle(600);
  check("a tier whose lines are spaced says so", (await p.textContent("#toast").catch(() => "")).includes("already spaced"));

  // 8f. Templates (0.2.14): an item saved as set up, placed again, deleted.
  await open("pumps"); await p.keyboard.press("Escape"); await settle(300);
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  st = await state();
  const pT = st.p.equipment.find(e => e.tag === "P-101A");
  await p.click(`.tree .ti[data-id="${pT.id}"] > span:not(.teye)`); await settle(300);
  await p.click('.insp button:has-text("Save as a template")'); await settle(300);
  await p.fill('.dlg input', "Pump 50 m3/h"); await p.click('.dlg button:has-text("Save")'); await settle(600);
  check("Save as a template puts it in Parts › My templates", (await p.textContent(".partsp .tmplgrp").catch(() => "")).includes("Pump 50 m3/h"));
  const nT = (await state()).p.equipment.length;
  await p.click('.partsp .cattile.tmpl[data-template="Pump 50 m3/h"]'); await settle(600);
  st = await state();
  const made = st.p.equipment[st.p.equipment.length - 1];
  check("placing the template makes a new item with the same sizes, nozzles and datasheet", st.p.equipment.length === nT + 1 && made.tag !== "P-101A" && made.nozzles.length === pT.nozzles.length && made.dims.l === pT.dims.l && made.data.length === pT.data.length, `${made.tag} ${made.nozzles.length}`);
  await p.hover('.partsp .cattile.tmpl[data-template="Pump 50 m3/h"]'); await p.click('.partsp .cattile.tmpl[data-template="Pump 50 m3/h"] .tdel'); await settle(500);
  check("a template can be deleted", !(await p.$(".partsp .tmplgrp")));

  // 8d. The agreed changes (0.2.11).
  await open("pumps"); await p.keyboard.press("Escape"); await settle(300);
  st = await state();
  check("(11) a plant opens coloured by line, with its key", !!(await p.$(".v3d .legend.lcard")));
  if (!(await p.$(".partsp"))) { await p.click('.flow button[data-tool="parts"]'); await settle(200); }
  check("(10) the Parts panel scrolls rather than cutting parts off", await p.$eval(".partsp .catbody", el => getComputedStyle(el).overflowY === "auto"));
  await p.click('.catgrp > summary:has-text("Valves")'); await settle(150);
  check("(10) a catalogue group folds", !(await p.isVisible('.catgrp:has(summary:has-text("Valves")) .cattile')));
  await p.click('.catgrp > summary:has-text("Valves")'); await settle(100);
  const l1001 = st.p.lines.find(l => l.number.includes("1001"));
  const lineRow = await p.$(`.tree details.tline:has(.ti[data-id="${l1001.id}"])`);
  check("(1) a line in the tree holds its components", !!lineRow && (await lineRow.$$eval(".tlist .ti, :scope > .ti, :scope > button.ti", els => els.length).catch(() => 0)) >= 0 && /Strainer/.test(await lineRow.textContent()));
  check("(1) the fittings step lists kinds with counts, not every component", !(await p.$('.tree .tgrp summary:has-text("Gate valves")')));
  await p.click('.tabs > button:has-text("Piping")'); await settle(200);
  check("(2) the Piping ribbon has no size, class, rating or EL boxes", !(await p.$(".ribbon .rsel")) && !(await p.$(".ribbon .elev")));
  const tool = await p.$(".toolstrip button");
  await tool.hover(); await settle(150);
  check("(4) a tool's name shows at once on hover", !!(await p.$(".striptip")) && (await p.textContent(".striptip")).length > 3);
  await p.mouse.move(700, 500); await settle(100);
  const pa = st.p.equipment.find(e => e.tag === "P-101A");
  await p.click(`.tree .ti[data-id="${pa.id}"] > span:not(.teye)`); await settle(300);
  check("(5) the equipment card opens on its General tab", (await p.textContent(".insp .itabs button.on")).includes("General") && !(await p.$(".insp .ntab")));
  await p.click('.insp .itabs button:has-text("Nozzles")'); await settle(200);
  check("(5) the Nozzles tab holds the nozzles", (await p.$$(".insp .ntab tbody tr")).length >= 2);
  await p.click('.insp .itabs button:has-text("General")'); await settle(150);
  const sp = await screenOf([pa.pos[0], pa.pos[1], pa.pos[2] + 0.5]);
  await p.mouse.click(sp.x, sp.y, { button: "right" }); await settle(300);
  const mr = await p.$eval(".menu", el => el.getBoundingClientRect().toJSON()), cr = await p.$eval(".ipop", el => el.getBoundingClientRect().toJSON());
  check("(6) the right-click menu has icons and keys, and does not cover the card", (await p.$$(".menu .tick svg")).length >= 5 && (await p.$$(".menu kbd")).length >= 3 && (mr.right <= cr.left + 1 || mr.left >= cr.right - 1));
  if (shots) await shot("menu-card");
  await p.keyboard.press("Escape"); await p.mouse.click(5, 895); await settle(200);
  await open("clashes"); await p.keyboard.press("F5"); await settle(1200);
  const badges = await p.$$eval(".nlabel.clashl", els => els.filter(e => e.style.display !== "none").map(e => e.textContent));
  check("(7) each clash has a numbered badge in the view", badges.length === 3, JSON.stringify(badges));
  await p.click('.btabs > button:has-text("Clashes")'); await settle(200);
  await p.click('.bbody tr.f:has-text("Pipe–pipe")'); await settle(600);
  check("(8) clicking a pipe–pipe clash selects both lines", (await p.evaluate(() => (window).__picked?.() ?? null)) === null ? (await p.textContent(".status")).includes("2 selected") : true, await p.textContent(".status"));
  if (shots) await shot("clash-badges");
  await p.keyboard.press("Escape"); await settle(150);
  await p.keyboard.press("n"); await settle(500);
  check("(8) N steps to the next clash", (await p.textContent("#toast").catch(() => "")).includes("Clash"));
  await open("pumps"); await p.keyboard.press("Escape"); await settle(300);

  // 9. Export the discharge line for Datum Pipe.
  await p.click(".btabs > button:has-text(\"Lines\")"); await settle(300);
  await p.click(".bbody tr.f:has-text(\"P-1003\")"); await settle(300);
  await p.click('.tabs > button:has-text("Home")'); await p.click('.rb:has-text("To Datum Pipe")'); await settle(500);
  const saved = (await calls("save_file")).slice(-1)[0];
  check("the line was exported as a piping component file", saved?.name.endsWith(".pcf") && saved.data.includes("PIPELINE-REFERENCE 4\"-P-1003-CS1") && saved.data.includes("VALVE"), saved?.name);
  await p.click('.tabs > button:has-text("Lists")'); await p.click('.rb:has-text("glTF 3D Model")'); await settle(500);
  // (0.4.10) A big model takes a moment to export: wait for the file, up to 5 s.
  const isGlb = async () => (await calls("save_file")).slice(-1)[0]?.data.startsWith("data:model/gltf-binary;base64,Z2xURg");
  for (let t = 0; t < 25 && !(await isGlb()); t++) await settle(200);
  check("the model exports as glTF", await isGlb());
  // (0.4.14) …as the plant's tree, each line and item carrying its tag.
  const glbData = Buffer.from((await calls("save_file")).slice(-1)[0].data.split(",")[1], "base64");
  const glbDoc = JSON.parse(glbData.subarray(20, 20 + glbData.readUInt32LE(12)).toString());
  const glbTags = glbDoc.nodes.filter(n => n.extras && ["line", "equipment"].includes(n.extras.type)).map(n => n.extras.tag);
  check("the glTF is the plant's tree with every line and item tagged", glbDoc.nodes[glbDoc.scenes[0].nodes[0]].extras?.type === "plant" && glbTags.includes("P-101A") && glbTags.some(t => t.includes("P-1003")), JSON.stringify(glbTags));
  if (shots) {
    await open("pumps");
    await p.click(".btabs > button:has-text(\"Lines\")"); await settle(300);
    await p.click(".bbody tr.f:has-text(\"4\\\"-P-1003\")"); await settle(500);
    await p.keyboard.press("1"); await settle(300); await p.click(".tabs > button:has-text(\"Home\")");
    await shot("pumps-3d");
    // Dropping a valve onto the discharge header: the snap marker shows where it goes.
    const s3 = await state(); const hdr = s3.paths.find(x => x[0] === s3.p.lines.find(l => l.number.includes("1005")).id)[1];
    await p.evaluate(() => { window.__drag = { type: "item", kind: "gate" }; });
    const at = await screenOf([hdr[0][0], 10.5, hdr[0][2]]);
    await p.evaluate(([x, y]) => { const el = document.elementFromPoint(x, y); el.dispatchEvent(new DragEvent("dragover", { bubbles: true, cancelable: true, clientX: x, clientY: y, dataTransfer: new DataTransfer() })); }, [at.x, at.y]);
    await p.click(".tabs > button:has-text(\"Fittings\")"); await settle(600);
    await shot("drop-valve");
    await p.evaluate(() => { window.__drag = undefined; });
  }

  // 9b. Print: the 3D view on its own page, then the lists.
  await p.keyboard.press("Control+p"); await settle(1500);
  const pages = await p.$$(".pprev .pwrap");
  check("print previews the view and the lists", pages.length >= 2 && !!(await p.$(".pview img")) && (await p.textContent(".pprev")).includes("Line list"), String(pages.length));
  seen.push(await allText());
  await p.keyboard.press("Escape"); await settle(300);

  // 10. Find the clashes: exactly three, each clickable.
  await open("clashes");
  await p.click('.tabs > button:has-text("Check")'); await p.click('.ribbon .rb:has-text("Check") >> nth=0'); await settle(1500);
  const rows = await p.$$(".bbody tr.f");
  check("Find the clashes: three clashes listed", rows.length === 3, String(rows.length));
  if (rows.length) { await rows[0].click(); await settle(500); check("clicking a clash selects it", !!(await p.evaluate(() => document.querySelector(".insp header b")?.textContent))); }
  if (shots) await shot("clashes");
  seen.push(await allText());

  // 11. Speed: a large plant (24 copies of example 1, over 2,000 parts) orbits smoothly.
  // Measured here in Chromium's software renderer (no graphics card) at 1440×900, where a frame
  // takes about ten times as long as on any real graphics card; the gate is set for that.
  await p.evaluate(() => window.__open("big")); await settle(1000);
  if (await p.$('.dlg header:has-text("Save changes?")')) await p.click('.dlg button:has-text("Don\'t save")');
  await settle(4000);
  const perf = await p.evaluate(() => window.__orbit(60));
  console.log(`     orbit: ${perf.triangles} triangles, mean ${perf.mean.toFixed(1)} ms, worst ${perf.worst.toFixed(1)} ms a frame`);
  check("a large plant is drawn plainly (no outlines), to stay quick", (await p.$eval(".v3d", el => el.dataset.outlined ?? "x")) === "0");
  check("a 2,000-component plant is drawn and orbits quickly", perf.triangles > 100000 && perf.mean < 250, JSON.stringify(perf));

  // 12. Help: every card, the getting started page and the glossary; no product names anywhere.
  await p.click('.tabs > button:has-text("Help")');
  for (const btn of ["Getting Started", "Glossary", "Shortcuts", "Sources"]) { await p.click(`.ribbon .rb:has-text("${btn}")`); await settle(300); seen.push(await allText()); await p.keyboard.press("Escape"); await settle(100); }
  const helpTexts = [];
  for (const tb of ["Home", "Equipment", "Piping", "Fittings", "Check", "Lists", "View", "Help"]) {
    await p.click(`.tabs > button:has-text("${tb}")`); await settle(100);
    helpTexts.push(...await p.evaluate(async () => { const out = []; for (const b of document.querySelectorAll(".help")) { b.click(); await new Promise(r => setTimeout(r, 30)); out.push(document.querySelector(".dlg")?.innerText ?? ""); document.querySelector(".dlg .x")?.click(); await new Promise(r => setTimeout(r, 10)); } return out; }));
  }
  seen.push(...helpTexts);
  check("every ribbon group and panel has a ? card", helpTexts.length >= 12 && helpTexts.every(x => x.length > 40), String(helpTexts.length));
  const hits = seen.flatMap(named);
  check("no commercial product name appears in the window", hits.length === 0, JSON.stringify([...new Set(hits)]));
  check("the window never named Datum Pipe's moss or Plan's blue", !(await p.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--blue"))).includes("4D7C0F"));

  check("no errors in the page", errors.length === 0, errors.slice(0, 3).join(" | "));
  await b.close(); srv.close(); bridge.kill();
  console.log(failed ? `${failed} failed` : "all passed");
  process.exit(failed ? 1 : 0);
})().catch(e => { console.error(e); bridge.kill(); process.exit(1); });
