// 4D (0.4.16): the timeline under the 3D view while Datum Plan's 4D file is open — the date, Play,
// steps, days and weeks, the status date, Planned or Now, what is shown — and the tasks under way,
// each framing its objects when clicked. The engine gives every state; this only shows them.
import { For, Show, createSignal, onCleanup } from "solid-js";
import { Key4D, State4D, PartRef } from "./api";
import { four, fourView, fourDate, fourPlanned, setFourPlanned, refresh4d, fourHideNew, setFourHideNew, fourGhost, setFourGhost, scene, setFocus, setPicked, setSel, close4d } from "./store";
import { STATES_4D } from "./view3d";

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
          <button class="btn sm tlclose" onClick={() => { stop(); close4d(true); }} title="Close the 4D file (the plant is not changed)">Close 4D</button>
        </div>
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
