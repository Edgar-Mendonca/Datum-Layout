// 4D (0.4.16): the timeline under the 3D view while Datum Plan's 4D file is open — the date, Play,
// steps, days and weeks, the status date, Planned or Now, what is shown — and the tasks under way,
// each framing its objects when clicked. The engine gives every state; this only shows them.
import { For, Show, createSignal, onCleanup } from "solid-js";
import { Key4D, State4D, PartRef } from "./api";
import { four, fourView, fourDate, fourPlanned, setFourPlanned, refresh4d, fourHideNew, setFourHideNew, fourGhost, setFourGhost, scene, setFocus, setPicked, setSel, close4d, call, toast, project, sel, picked } from "./store";
import { STATES_4D, snapshot } from "./view3d";

/** (0.4.17) The view as it is, as a PNG with the plan, the date and the legend written in its
 *  corners (for reports). */
export const stamp = async (): Promise<string> => {
  // Without the selection's highlight and arrows: it goes back afterwards.
  const keepSel = sel(), keepPicked = picked();
  if (keepSel || keepPicked.length) { setSel(null); setPicked([]); await new Promise(r => requestAnimationFrame(() => r(null))); }
  const src = snapshot();
  if (keepSel || keepPicked.length) { setSel(keepSel); setPicked(keepPicked); }
  const img = new Image();
  await new Promise<void>(ok => { img.onload = () => ok(); img.onerror = () => ok(); img.src = src; });
  const w = img.naturalWidth || 1280, h = img.naturalHeight || 720;
  const c = document.createElement("canvas"); c.width = w; c.height = h;
  const g = c.getContext("2d");
  if (!g) return src;
  g.fillStyle = "#FFFFFF"; g.fillRect(0, 0, w, h);
  g.drawImage(img, 0, 0);
  const k = Math.max(1, w / 1400), pad = 10 * k, fs = 13 * k;
  const box = (x: number, y: number, bw: number, bh: number) => { g.fillStyle = "rgba(255,255,255,0.92)"; g.fillRect(x, y, bw, bh); g.strokeStyle = "#B9BFC2"; g.lineWidth = k; g.strokeRect(x, y, bw, bh); };
  // The plan and the date, top left.
  const v = fourView(), f = four();
  const head = [`${f?.plan || "4D"}`, `${v?.picture.date ?? fourDate()} · ${fourPlanned() ? "planned" : "now"}`, `${project()?.name ?? ""}`].filter(Boolean);
  g.font = `600 ${fs * 1.15}px sans-serif`;
  const hw = Math.max(...head.map(t => g.measureText(t).width)) + pad * 2;
  box(pad, pad, hw, head.length * fs * 1.5 + pad);
  head.forEach((t, i) => { g.fillStyle = "#0C1A2B"; g.font = `${i === 1 ? 700 : i ? 400 : 600} ${fs * (i === 1 ? 1.3 : 1.05)}px sans-serif`; g.fillText(t, pad * 2, pad + fs * 1.3 + i * fs * 1.5); });
  // The legend with the counts, bottom right.
  const n = v?.picture.counts ?? [0, 0, 0, 0, 0, 0];
  const rows: [string, string][] = STATES_4D.map(([, label, col], i) => [`${label} (${n[i]})`, col] as [string, string]).concat([[`Not in the plan (${n[5]})`, "#D5DCE4"]]);
  g.font = `${fs}px sans-serif`;
  const lw = Math.max(...rows.map(r => g.measureText(r[0]).width)) + fs * 2 + pad * 2, lh = rows.length * fs * 1.45 + pad * 1.5;
  box(w - lw - pad, h - lh - pad, lw, lh);
  rows.forEach(([t, col], i) => { const y = h - lh - pad + pad + i * fs * 1.45; g.fillStyle = col; g.fillRect(w - lw, y, fs, fs); g.fillStyle = "#0C1A2B"; g.fillText(t, w - lw + fs * 1.6, y + fs * 0.85); });
  return c.toDataURL("image/png");
};
const fileSafe = (s: string) => (s || "plan").replace(/[\\/:*?"<>|]+/g, "-");
/** One picture of the view on the date. */
export const snap4d = async () => {
  const d = await stamp();
  const path = await call<string | null>("save_file", { name: `${fileSafe(four()?.plan ?? "4D")} ${fourDate()}.png`, data: d });
  if (path) toast(`Saved the picture for ${fourDate()}.`, true);
};
/** A picture a week from one date to another (at most 260), named by date, into one folder. */
export const series4d = async (from: string, to: string) => {
  if (!from || !to || to < from) { toast("Choose a start date on or before the end date."); return; }
  const keep = fourDate(), files: [string, string][] = [];
  for (let d = from; d <= to && files.length < 260; d = addDays(d, 7)) {
    await refresh4d(d);
    await new Promise(r => requestAnimationFrame(() => r(null)));
    files.push([`${fileSafe(four()?.plan ?? "4D")} ${d}.png`, await stamp()]);
  }
  await refresh4d(keep);
  const dir = await call<string | null>("save_series", { files });
  if (dir) toast(`Saved ${files.length} picture${files.length === 1 ? "" : "s"}, one a week from ${from} to ${to}.`, true);
};

/** A date moved by whole days. */
const addDays = (d: string, n: number) => { const t = Date.parse(`${d}T00:00:00Z`); return Number.isFinite(t) ? new Date(t + n * 86400000).toISOString().slice(0, 10) : d; };

/** Whether a scene part belongs to a 4D object. */
export const partOf = (q: PartRef, k: Key4D) =>
  k.type === "equipment" ? q.line === 0 && q.equip === k.id
    : k.type === "line" ? q.line === k.id
      : k.type === "component" ? q.line !== 0 && q.item === k.id
        : q.kind === (k.type === "member" ? "steel" : k.type) && q.item === k.id;

/** A state in words: "In progress, 25 %". */
export const stateWords = (s: State4D | null) => !s ? "Not in the plan" : `${STATES_4D.find(x => x[0] === s.state)?.[1] ?? s.state}${s.state === "in_progress" ? `, ${s.pct} %` : ""}`;

/** The card's 4D line for an object: its state on the date and its tasks. */
export const Card4D = (p: { k: Key4D }) => {
  const f = () => fourView()?.picture.found.find(x => x.key.type === p.k.type && x.key.id === p.k.id);
  return (
    <Show when={four()}>
      <div class="row card4d"><label>4D ({fourView()?.picture.date})</label>
        <div><b>{stateWords(f()?.state ?? null)}</b>
          <For each={f()?.links ?? []}>{([id, name, role]) => <div class="muted">{id} {name} · {role}</div>}</For>
        </div>
      </div>
    </Show>
  );
};

export const Timeline4D = () => {
  const [playing, setPlaying] = createSignal(false);
  const [series, setSeries] = createSignal(false);
  const [from, setFrom] = createSignal(""), [to, setTo] = createSignal("");
  let timer: number | undefined;
  const steps = () => fourView()?.picture.steps ?? four()?.steps ?? [];
  const at = () => { const s = steps(), d = fourDate(); let i = 0; s.forEach((x, k) => { if (x <= d) i = k; }); return i; };
  const go = (d: string) => refresh4d(d);
  const next = () => { const s = steps(), d = fourDate(), n = s.find(x => x > d); if (n) go(n); else stop(); };
  const prev = () => { const s = steps(), d = fourDate(), p = [...s].reverse().find(x => x < d); if (p) go(p); };
  const stop = () => { setPlaying(false); if (timer) clearInterval(timer); timer = undefined; };
  const play = () => {
    if (playing()) return stop();
    const s = steps();
    if (s.length && fourDate() >= s[s.length - 1]) go(s[0]);
    setPlaying(true);
    timer = window.setInterval(next, 700);
  };
  onCleanup(stop);
  const frameTask = (keys: Key4D[]) => {
    const parts = (scene()?.parts ?? []).filter(q => keys.some(k => partOf(q, k)) && q.t1 > q.t0);
    if (!parts.length) return;
    const lo = [0, 1, 2].map(k => Math.min(...parts.map(q => q.lo[k]))), hi = [0, 1, 2].map(k => Math.max(...parts.map(q => q.hi[k])));
    setSel(null);
    setPicked([...new Set(parts.map(q => q.line || q.equip || q.item))]);
    setFocus({ at: [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2], r: Math.max(1.5, Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / 2) });
  };
  return (
    <Show when={four()}>
      <div class="tl4d">
        <div class="tlrow">
          <b class="tlplan" title={`${four()!.plan} (${four()!.app} ${four()!.version})`}>4D</b>
          <span class="tldate mono">{fourDate()}</span>
          <button class="btn sm play" onClick={play} title="Play the build sequence, one step at a time">{playing() ? "Pause" : "Play"}</button>
          <button class="btn sm" onClick={prev} title="The step before">◀ Step</button>
          <button class="btn sm" onClick={next} title="The next step">Step ▶</button>
          <button class="btn sm" onClick={() => go(addDays(fourDate(), -7))}>−1 wk</button>
          <button class="btn sm" onClick={() => go(addDays(fourDate(), -1))}>−1 d</button>
          <button class="btn sm" onClick={() => go(addDays(fourDate(), 1))}>+1 d</button>
          <button class="btn sm" onClick={() => go(addDays(fourDate(), 7))}>+1 wk</button>
          <input type="date" class="tlpick" value={fourDate()} onChange={e => e.currentTarget.value && go(e.currentTarget.value)} />
          <button class="btn sm" disabled={!four()!.status_date} onClick={() => go(four()!.status_date)} title="The plan's status date">Status date</button>
          <span class="seg">
            <button classList={{ on: !fourPlanned() }} onClick={() => { setFourPlanned(false); refresh4d(); }} title="Actual dates where recorded, the forecast for the rest">Now</button>
            <button classList={{ on: fourPlanned() }} onClick={() => { setFourPlanned(true); refresh4d(); }} title="The baseline (planned) dates">Planned</button>
          </span>
          <label class="chk"><input type="checkbox" checked={fourHideNew()} onChange={e => setFourHideNew(e.currentTarget.checked)} />Hide not started</label>
          <label class="chk"><input type="checkbox" checked={fourGhost()} onChange={e => setFourGhost(e.currentTarget.checked)} />Show removed</label>
          <button class="btn sm snap4d" onClick={() => snap4d()} title="Save a picture of the view on this date, with the date and the legend (PNG)">Picture</button>
          <button class="btn sm" classList={{ on: series() }} onClick={() => { setSeries(!series()); if (!from()) { setFrom(steps()[0] ?? fourDate()); setTo(steps()[steps().length - 1] ?? fourDate()); } }} title="A picture a week between two dates, named by date">Weekly pictures…</button>
          <button class="btn sm tlclose" onClick={() => { stop(); close4d(true); }} title="Close the 4D file (the plant is not changed)">Close 4D</button>
        </div>
        <Show when={series()}>
          <div class="tlrow tlseries"><span class="muted">A picture a week, from</span><input type="date" class="sfrom" value={from()} onChange={e => setFrom(e.currentTarget.value)} /><span class="muted">to</span><input type="date" class="sto" value={to()} onChange={e => setTo(e.currentTarget.value)} />
            <button class="btn sm saveseries" onClick={() => { stop(); series4d(from(), to()); }}>Save the pictures</button><span class="muted">into a folder you choose; the camera stays as it is.</span></div>
        </Show>
        <input type="range" class="tlslider" min={0} max={Math.max(0, steps().length - 1)} value={at()} onInput={e => { const s = steps()[+e.currentTarget.value]; if (s) go(s); }} title="The steps: every day a task starts or finishes" />
        <div class="tlsteps muted"><span>{steps()[0]}</span><span>{steps()[steps().length - 1]}</span></div>
        <div class="tlwork">
          <span class="muted">Under way on {fourDate()}:</span>
          <For each={fourView()?.picture.under_way ?? []} fallback={<span class="muted">no task</span>}>{t =>
            <button class="task4d" classList={{ crit: t.critical }} onClick={() => frameTask(t.keys)} title={`${t.name}: ${t.objects} object${t.objects === 1 ? "" : "s"}${t.critical ? " · critical" : ""}. Click to select and frame them.`}>
              {t.critical ? "◆ " : ""}{t.id} {t.name} · {t.pct} % · {t.objects}
            </button>}
          </For>
        </div>
      </div>
    </Show>
  );
};
