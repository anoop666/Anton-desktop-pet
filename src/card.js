// Anton's den: home, focus timer, Keeper, personality and settings in one window.
const T = window.__TAURI__;
const invoke = T.core.invoke;
const listen = T.event.listen;

const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const { dataset, ...rest } = props;
  const n = Object.assign(document.createElement(tag), rest);
  if (dataset) Object.assign(n.dataset, dataset);
  n.append(...kids.filter((k) => k != null));
  return n;
};

let card = null; // get_profile
let S = null; // settings
let status = null; // get_status
let view = null; // the pet's latest view, for the focus timer
let editingName = false;

// ---- Theme ---------------------------------------------------------------------------

const THEMES = [
  ["lamplight", "Lamplight", "linear-gradient(135deg,#2a2540,#b9aecf 60%,#f5c451)"],
  ["ocean", "Ocean", "linear-gradient(135deg,#0f2a3d,#9cc7e6 60%,#4fc3d9)"],
  ["forest", "Forest", "linear-gradient(135deg,#14301f,#a9cfb2 60%,#9fd36b)"],
  ["sakura", "Sakura", "linear-gradient(135deg,#3a1526,#f2c4d6 60%,#f49ab8)"],
  ["ember", "Ember", "linear-gradient(135deg,#341608,#e6b9a1 60%,#ff9d5c)"],
];
const darkQuery = window.matchMedia("(prefers-color-scheme: dark)");
function applyTheme() {
  const root = document.documentElement;
  const theme = (S && S.theme) || "lamplight";
  const pick = (S && S.appearance) || "auto";
  root.dataset.theme = theme;
  root.dataset.mode = pick === "auto" ? (darkQuery.matches ? "dark" : "light") : pick;
  document.querySelectorAll(".theme-swatch").forEach((b) => b.setAttribute("aria-checked", String(b.dataset.theme === theme)));
  document.querySelectorAll("[data-mode-pick]").forEach((b) => b.setAttribute("aria-selected", String(b.dataset.modePick === pick)));
}
darkQuery.addEventListener("change", applyTheme);
for (const [id, label, art] of THEMES) {
  const b = document.createElement("button");
  b.className = "theme-swatch";
  b.setAttribute("role", "radio");
  b.dataset.theme = id;
  const i = document.createElement("i");
  i.style.background = art;
  b.append(i, label);
  b.addEventListener("click", () => {
    S.theme = id;
    applyTheme();
    saveSettings();
  });
  document.getElementById("themes").append(b);
}
document.querySelectorAll("[data-mode-pick]").forEach((b) =>
  b.addEventListener("click", () => {
    S.appearance = b.dataset.modePick;
    applyTheme();
    saveSettings();
  })
);

// ---- Weather picture -------------------------------------------------------------------

const ICONS = {
  sun: '<circle class="sun" cx="24" cy="24" r="9"/><g class="sun">' + [0, 45, 90, 135, 180, 225, 270, 315].map((a) => `<rect x="22.6" y="5" width="2.8" height="6" rx="1.4" transform="rotate(${a} 24 24)"/>`).join("") + "</g>",
  moon: '<path class="moon" d="M30 8a16 16 0 1 0 10 25A13 13 0 0 1 30 8Z"/>',
  cloud: '<path class="cloud" d="M14 36h20a8 8 0 0 0 0-16 11 11 0 0 0-21 3 6.5 6.5 0 0 0 1 13Z"/>',
};
function skyIcon(w) {
  const sky = w.sky;
  const body = w.is_day ? ICONS.sun : ICONS.moon;
  const small = (svg) => `<g transform="translate(-6 -8) scale(0.75)">${svg}</g>`;
  if (sky === "Clear") return body;
  if (sky === "Cloudy") return small(body) + ICONS.cloud;
  if (sky === "Fog") return ICONS.cloud.replace('d="M14 36', 'd="M14 30') + '<path class="fog" d="M10 38h28M14 43h20"/>';
  if (sky === "Rain") return ICONS.cloud.replace("M14 36", "M14 30").replace("a8 8 0 0 0 0-16", "a8 8 0 0 0 0-16").replace('h20a8', 'h20a8') + '<path class="drop" d="M17 36l-2 6M25 36l-2 6M33 36l-2 6"/>';
  if (sky === "Snow") return ICONS.cloud.replace("M14 36", "M14 30") + '<circle class="flake" cx="17" cy="39" r="2.2"/><circle class="flake" cx="25" cy="42" r="2.2"/><circle class="flake" cx="33" cy="39" r="2.2"/>';
  if (sky === "Storm") return ICONS.cloud.replace("M14 36", "M14 30") + '<path class="bolt" d="M25 31l-6 9h5l-3 7 8-10h-5l3-6Z"/>';
  return ICONS.cloud;
}

// ---- Tabs ----------------------------------------------------------------------------

function showTab(name) {
  const [tab, anchor] = String(name || "home").split(":");
  if (!$(`tab-${tab}`)) return;
  document.querySelectorAll(".tab").forEach((b) => {
    if (b.dataset.tab === tab) b.setAttribute("aria-current", "page");
    else b.removeAttribute("aria-current");
  });
  document.querySelectorAll(".panel").forEach((p) => (p.hidden = p.id !== `tab-${tab}`));
  $("panels").scrollTop = 0;
  if (anchor && $(`set-${anchor}`)) $(`set-${anchor}`).scrollIntoView({ block: "start" });
  if (tab === "keeper") loadKeeper();
}
document.querySelectorAll(".tab").forEach((b) => b.addEventListener("click", () => showTab(b.dataset.tab)));
document.addEventListener("click", (e) => {
  const go = e.target.closest("[data-goto]");
  if (go) showTab(go.dataset.goto);
  const act = e.target.closest("[data-act]");
  if (act) invoke("pet_action", { action: act.dataset.act });
});
listen("den-tab", (e) => showTab(e.payload));

// ---- Portrait ------------------------------------------------------------------------

let portraitId = "bugsy";
let portraitAvatar = null;
async function showPortrait(id) {
  if (id === portraitId) return;
  portraitId = id;
  if (portraitAvatar) portraitAvatar.destroy();
  portraitAvatar = null;
  const img = $("portrait-bugsy");
  if (id === "bugsy" || typeof window.ModularAvatar === "undefined") {
    img.style.display = "";
    return;
  }
  try {
    const a = await window.ModularAvatar.create($("portrait"), `assets/avatar/${id}/`, 112);
    if (portraitId !== id) return a.destroy();
    a.setView({ mode: "happy", facing: 1, accessories: [] });
    portraitAvatar = a;
    img.style.display = "none";
  } catch (e) {
    console.error("Couldn't draw the avatar preview", e);
    img.style.display = "";
  }
}

// ---- Home ----------------------------------------------------------------------------

const TRAITS = [
  ["curiosity", "Homebody", "Explorer"],
  ["laziness", "Go-getter", "Couch potato"],
  ["drama", "Chill", "Drama queen"],
  ["courage", "Scaredy-moth", "Daredevil"],
  ["affection", "Aloof", "Clingy"],
];
const hm = (mins) => (mins < 60 ? `${mins} min` : `${Math.floor(mins / 60)}h ${String(mins % 60).padStart(2, "0")}m`);
const plural = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;
const clockAt = (secs) => new Date(secs * 1000).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });

function renderProfile(c) {
  card = c;
  const p = c.profile;
  document.querySelectorAll(".pn").forEach((n) => (n.textContent = p.name));
  document.title = p.name;
  if (!editingName) $("name").value = p.name;
  $("title").textContent = c.title;
  $("level").textContent = c.level;
  const frac = Math.min(1, c.xp_into_level / Math.max(1, c.xp_for_next));
  $("xpring").style.strokeDashoffset = String(339.3 * (1 - frac));
  $("xptext").textContent = `${c.xp_into_level} of ${c.xp_for_next} XP to level ${c.level + 1}`;
  showPortrait(p.avatar || "bugsy");
  if (portraitAvatar) portraitAvatar.setView({ mode: "happy", facing: 1, accessories: c.accessories || [] });

  const t = p.today || {};
  const rows = [
    ["At the keyboard", hm(t.active_minutes || 0)],
    ["Focus", t.focus_sessions ? `${plural(t.focus_sessions, "session")}, ${hm(t.focus_minutes)}` : "None yet"],
    ["Best typing speed", t.best_wpm >= 1 ? `${Math.round(t.best_wpm)} wpm` : "Not measured yet"],
    ["Builds", `${t.builds_passed || 0} passed, ${t.builds_failed || 0} failed`],
    ["Commits", String(t.commits || 0)],
    ["Breaks", String(t.breaks || 0)],
  ];
  $("today").replaceChildren(...rows.flatMap(([k, v]) => [el("dt", { textContent: k }), el("dd", { textContent: v })]));

  // Personality
  $("traits").replaceChildren(
    ...TRAITS.map(([key, low, high]) => {
      const v = p.traits[key];
      return el(
        "div",
        { className: "trait" },
        el("div", { className: "ends" }, el(v < 50 ? "b" : "span", { textContent: low }), el(v >= 50 ? "b" : "span", { textContent: high })),
        el("div", { className: "track" }, Object.assign(el("div", { className: "dot" }), { style: `left:${v}%` }))
      );
    })
  );
  const h = p.habits;
  const clock = (hr) => {
    const d = new Date();
    d.setHours(Math.floor(hr), Math.round((hr % 1) * 60), 0, 0);
    return d.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  };
  const learned = [
    `${(h.minutes_together / 60).toFixed(1)} hours together over ${plural(Math.max(1, p.days_seen), "day")}.`,
    c.shy ? `${p.name} is still a little shy around you. Pets help.` : `${p.name} is comfortable around you now.`,
    c.knows_your_hours ? `You usually start around ${clock(h.start_hour_avg)} and wrap up around ${clock(h.end_hour_avg)}.` : `${p.name} is still learning your usual hours.`,
    c.busiest_hour != null ? `Your busiest hour is usually around ${clock(c.busiest_hour)}.` : null,
    h.night_owl > 25 ? `You're a night owl, and ${p.name} is turning into one too.` : h.night_owl < -25 ? `You're an early bird. ${p.name} now gets sleepy late at night.` : `${p.name} hasn't worked out your sleep schedule yet.`,
    `Break reminders: ${h.breaks_reminded} given, ${h.breaks_taken} taken.`,
    `${plural(h.focus_sessions, "focus session")} and ${plural(h.long_breaks, "long break")}.`,
    `Builds: ${h.builds_passed} passed, ${h.builds_failed} failed.`,
    `Petted ${plural(h.times_petted, "time")}, thrown ${plural(h.times_thrown, "time")}.`,
  ].filter(Boolean);
  $("learned").replaceChildren(...learned.map((x) => el("li", { textContent: x })));
  $("diary").replaceChildren(
    ...[...p.diary].reverse().map((d) =>
      el("li", {}, el("time", { textContent: new Date(d.at * 1000).toLocaleString([], { dateStyle: "medium", timeStyle: "short" }) }), d.text)
    )
  );

  // Settings that live outside `settings`
  $("quiet").checked = p.quiet;
  if (document.activeElement !== $("avatar")) $("avatar").value = p.avatar || "bugsy";
  const breaks = $("breaks");
  if (document.activeElement !== breaks) {
    const v = String(p.break_minutes);
    if (![...breaks.options].some((o) => o.value === v)) breaks.add(new Option(`Every ${v} minutes`, v));
    breaks.value = v;
  }
  const url = `http://127.0.0.1:${c.hook_port}`;
  $("hook").textContent =
    `PowerShell:\n  npm run build; if ($?) { curl.exe -X POST ${url}/build/pass } else { curl.exe -X POST ${url}/build/fail }\n\n` +
    `Command Prompt or bash:\n  cargo build && curl -X POST ${url}/build/pass || curl -X POST ${url}/build/fail`;

  if (!p.welcomed && $("tour").hidden && !tourShownThisSession) openTour();
}

function renderStatus(st) {
  status = st;
  // Weather
  const hasCity = !!(S && S.weather_city);
  $("home-city-row").hidden = hasCity;
  $("weather-link").hidden = !hasCity;
  $("weather-ask").hidden = !st.weather;
  if (st.weather) {
    const w = st.weather;
    $("weather").textContent = `${Math.round(w.temp)}° and ${w.words} in ${w.place}${Math.abs(w.feels - w.temp) >= 3 ? `, feels like ${Math.round(w.feels)}°` : ""}.`;
    $("sky").hidden = false;
    $("sky-icon").innerHTML = skyIcon(w);
    $("sky-temp").textContent = `${Math.round(w.temp)}°`;
    $("sky-words").textContent = `${w.words[0].toUpperCase()}${w.words.slice(1)}, ${w.place.split(",")[0]}`;
  } else {
    $("sky").hidden = true;
    $("weather").textContent = st.weather_error
      ? `Couldn't get the weather: ${st.weather_error}.`
      : hasCity ? "Checking the sky..." : "Tell Anton your city and it dresses for the weather.";
  }
  const ws = $("weather-status");
  ws.className = `status ${st.weather_error ? "bad" : st.weather ? "good" : ""}`;
  ws.textContent = st.weather_error ? st.weather_error : st.weather ? `Showing ${st.weather.place}: ${Math.round(st.weather.temp)}°, ${st.weather.words}.` : "";

  // Meetings
  const ms = st.meetings || [];
  const list = $("meetings");
  if (!S || !S.calendar) {
    list.replaceChildren(el("li", { className: "none" }, "No calendar yet. ", el("button", { className: "link", textContent: "Add one", dataset: { goto: "settings:calendar" } })));
  } else if (!ms.length) {
    list.replaceChildren(el("li", { className: "none", textContent: st.calendar_error ? "Couldn't read the calendar." : "Nothing in the next week." }));
  } else {
    const today = new Date().toDateString();
    list.replaceChildren(
      ...ms.slice(0, 4).map((m) => {
        const d = new Date(m.start * 1000);
        const when = d.toDateString() === today ? clockAt(m.start) : d.toLocaleString([], { weekday: "short", hour: "numeric", minute: "2-digit" });
        return el("li", {}, el("span", { textContent: m.title }), el("time", { textContent: when }));
      })
    );
  }
  const cs = $("calendar-status");
  cs.className = `status ${st.calendar_error ? "bad" : ""}`;
  cs.textContent = st.calendar_error ? st.calendar_error : S && S.calendar ? `${plural(ms.length, "meeting")} coming up in the next week.` : "";

  const vs = $("voice-status");
  vs.className = `status ${st.voice_error ? "bad" : st.listening ? "good" : ""}`;
  vs.textContent = st.voice_error || (st.listening ? "Listening for \"Hey Anton\"." : S && S.voice ? "Starting the microphone..." : "");
  $("hotkey-status").className = "status bad";
  $("hotkey-status").textContent = st.hotkey_error || "";
  if (document.activeElement !== $("autostart")) $("autostart").checked = st.autostart;
  if (!$("phrases").children.length) {
    $("phrases").replaceChildren(...st.phrases.map((ph) => el("li", { textContent: `"${ph[0].toUpperCase()}${ph.slice(1)}"` })));
  }
}

const fmt = (b) => {
  const u = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (b >= 1024 && i < u.length - 1) { b /= 1024; i++; }
  return `${b.toFixed(i === 0 || b >= 100 ? 0 : 1)} ${u[i]}`;
};
function meter(id, pct, label) {
  const bar = $(id);
  bar.style.width = `${Math.max(0, Math.min(100, pct))}%`;
  bar.className = pct > 85 ? "hot" : pct > 65 ? "warm" : "";
  $(`${id}v`).textContent = label;
}
async function refreshStats() {
  if ($("tab-home").hidden) return;
  const st = await invoke("get_stats");
  const s = st.snapshot;
  $("verdict").textContent = st.verdict;
  meter("cpu", s.cpu, `${Math.round(s.cpu)}%`);
  const ram = s.ram_total ? (s.ram_used * 100) / s.ram_total : 0;
  meter("ram", ram, `${Math.round(ram)}%`);
  const used = s.disk_total ? ((s.disk_total - s.disk_free) * 100) / s.disk_total : 0;
  meter("disk", used, s.disk_total ? `${fmt(s.disk_free)} free` : "n/a");
  const parts = [
    `Memory ${fmt(s.ram_used)} of ${fmt(s.ram_total)}`,
    `network ${fmt(s.net_down)}/s down, ${fmt(s.net_up)}/s up`,
    s.battery ? `battery ${s.battery[0]}%${s.battery[1] ? ", charging" : ""}` : null,
    s.wpm >= 1 ? `typing ${Math.round(s.wpm)} wpm` : null,
  ].filter(Boolean);
  $("extra").textContent = `${parts.join(", ")}.`;
}

// Name
$("name").addEventListener("focus", () => (editingName = true));
$("name").addEventListener("blur", async () => {
  editingName = false;
  $("name").value = await invoke("rename", { name: $("name").value });
  refresh();
});
$("name").addEventListener("keydown", (e) => e.key === "Enter" && e.target.blur());
listen("focus-name", () => {
  showTab("home");
  $("name").focus();
  $("name").select();
});

// ---- Focus ---------------------------------------------------------------------------

function tickFocus() {
  const f = view && view.focus;
  const btn = $("focus-toggle");
  const homeBtn = $("focusbtn");
  if (!f) {
    const mins = S ? S.focus_minutes : 25;
    $("dialtime").textContent = `${mins}:00`;
    $("dialphase").textContent = "Ready when you are";
    $("dialring").style.strokeDashoffset = "552.9";
    $("dial").classList.remove("break");
    btn.textContent = homeBtn.textContent = "Start focus";
    return;
  }
  const left = Math.max(0, Math.round((f.ends - Date.now()) / 1000));
  $("dialtime").textContent = `${Math.floor(left / 60)}:${String(left % 60).padStart(2, "0")}`;
  $("dialphase").textContent = f.phase === "work" ? "Focusing. Anton is keeping quiet." : "Break time. Stretch, sip, breathe.";
  $("dial").classList.toggle("break", f.phase === "break");
  $("dialring").style.strokeDashoffset = String(552.9 * (left / Math.max(1, f.total)));
  btn.textContent = homeBtn.textContent = f.phase === "work" ? "Stop focus" : "Skip the break";
}
setInterval(tickFocus, 1000);
$("focus-toggle").addEventListener("click", () => invoke("pet_action", { action: "focus" }));
listen("view", (e) => {
  view = e.payload;
  if (view.avatar) showPortrait(view.avatar);
  tickFocus();
});

// ---- Settings ------------------------------------------------------------------------

let saving = null;
function saveSettings() {
  clearTimeout(saving);
  saving = setTimeout(async () => {
    S = await invoke("set_settings", { settings: S });
    renderSettings();
    setTimeout(refreshStatus, 1500);
    setTimeout(refreshStatus, 5000);
  }, 250);
}

function renderSettings() {
  if (!S) return;
  applyTheme();
  document.querySelectorAll("[data-set]").forEach((input) => {
    if (document.activeElement === input) return;
    const v = S[input.dataset.set];
    if (input.type === "checkbox") input.checked = !!v;
    else if (input.tagName === "SELECT") {
      const s = String(v);
      if (![...input.options].some((o) => o.value === s)) input.add(new Option(s, s));
      input.value = s;
    } else input.value = v;
  });
  if (document.activeElement !== $("city")) $("city").value = S.weather_city || "";
  if (document.activeElement !== $("calendar")) $("calendar").value = S.calendar || "";
  if (document.activeElement !== $("summary-hour")) $("summary-hour").value = S.summary_hour == null ? "auto" : String(S.summary_hour);
  $("focus-minutes").value = String(S.focus_minutes);
  $("focus-break").value = String(S.focus_break_minutes);

  $("repos").replaceChildren(
    ...(S.git_repos.length
      ? S.git_repos.map((r) =>
          el("li", {}, el("span", { className: "p", title: r }, r.split(/[\\/]/).pop(), el("small", { textContent: r })), el("button", {
            textContent: "Remove",
            onclick: async () => { S = await invoke("git_remove_repo", { path: r }); renderSettings(); },
          }))
        )
      : [el("li", { className: "p" }, el("span", { className: "p", textContent: "No repositories yet." }))])
  );
  $("launcher").replaceChildren(
    ...(S.launcher.length
      ? S.launcher.map((l, i) =>
          el("li", {}, el("span", { className: "p", title: l.path }, l.name, el("small", { textContent: l.path })), el("button", {
            textContent: "Remove",
            onclick: async () => { S = await invoke("launcher_remove", { index: i }); renderSettings(); },
          }))
        )
      : [el("li", {}, el("span", { className: "p", textContent: "Nothing yet." }))])
  );
  renderClipsTab();
}

document.querySelectorAll("[data-set]").forEach((input) => {
  input.addEventListener(input.type === "range" ? "input" : "change", () => {
    const key = input.dataset.set;
    if (input.type === "checkbox") S[key] = input.checked;
    else if (input.type === "range") S[key] = Number(input.value);
    else if ("num" in input.dataset) S[key] = Number(input.value);
    else S[key] = input.value;
    saveSettings();
  });
});
{
  const sh = $("summary-hour");
  sh.add(new Option("Around 6 pm", "auto"));
  for (let h = 12; h <= 23; h++) {
    const d = new Date();
    d.setHours(h, 0, 0, 0);
    sh.add(new Option(`At ${d.toLocaleTimeString([], { hour: "numeric" })}`, String(h)));
  }
  sh.addEventListener("change", () => {
    S.summary_hour = sh.value === "auto" ? null : Number(sh.value);
    saveSettings();
  });
}
$("focus-minutes").addEventListener("change", (e) => { S.focus_minutes = Number(e.target.value); saveSettings(); });
$("focus-break").addEventListener("change", (e) => { S.focus_break_minutes = Number(e.target.value); saveSettings(); });
$("city-save").addEventListener("click", () => { S.weather_city = $("city").value.trim(); saveSettings(); });
$("home-city-save").addEventListener("click", () => {
  const city = $("home-city").value.trim();
  if (!city) return $("home-city").focus();
  S.weather_city = city;
  $("weather").textContent = "Checking the sky...";
  saveSettings();
});
$("home-city").addEventListener("keydown", (e) => e.key === "Enter" && $("home-city-save").click());
$("city").addEventListener("keydown", (e) => e.key === "Enter" && $("city-save").click());
$("calendar-save").addEventListener("click", () => { S.calendar = $("calendar").value.trim(); saveSettings(); });
$("calendar-file").addEventListener("click", async () => {
  const s = await invoke("calendar_pick_file").catch((e) => alertStatus("calendar-status", e));
  if (s) { S = s; renderSettings(); setTimeout(refreshStatus, 1500); }
});
$("repo-add").addEventListener("click", async () => {
  try {
    const s = await invoke("git_add_repo");
    if (s) { S = s; renderSettings(); }
  } catch (e) {
    alertStatus("hotkey-status", e);
    $("repos").append(el("li", { className: "p" }, el("span", { className: "p", textContent: String(e) })));
  }
});
$("launch-app").addEventListener("click", async () => { const s = await invoke("launcher_add", { folder: false }); if (s) { S = s; renderSettings(); } });
$("launch-folder").addEventListener("click", async () => { const s = await invoke("launcher_add", { folder: true }); if (s) { S = s; renderSettings(); } });
$("autostart").addEventListener("change", async (e) => {
  try { e.target.checked = await invoke("set_autostart", { on: e.target.checked }); } catch (err) { e.target.checked = !e.target.checked; }
});
$("quiet").addEventListener("change", (e) => invoke("set_quiet", { quiet: e.target.checked }));
$("breaks").addEventListener("change", (e) => invoke("set_break_minutes", { minutes: Number(e.target.value) }));
$("avatar").addEventListener("change", async (e) => {
  showPortrait(await invoke("set_avatar", { avatar: e.target.value }));
  refresh();
});
$("pass").addEventListener("click", () => invoke("pretend_build", { passed: true }).then(() => setTimeout(refresh, 300)));
$("fail").addEventListener("click", () => invoke("pretend_build", { passed: false }).then(() => setTimeout(refresh, 300)));
$("replay-tour").addEventListener("click", () => openTour(true));
function alertStatus(id, msg) {
  const n = $(id);
  n.className = "status bad";
  n.textContent = String(msg);
}

// ---- Keeper --------------------------------------------------------------------------

let items = [];
let current = null;
let keeperView = "notes";
let edTimer = null;

document.querySelectorAll(".seg button").forEach((b) =>
  b.addEventListener("click", () => {
    keeperView = b.dataset.view;
    document.querySelectorAll(".seg button").forEach((x) => x.setAttribute("aria-selected", String(x === b)));
    $("keeper-notes").hidden = keeperView !== "notes";
    $("keeper-shots").hidden = keeperView !== "shots";
    $("keeper-clips").hidden = keeperView !== "clips";
    loadKeeper();
  })
);

async function loadKeeper() {
  items = await invoke("keeper_list");
  if (keeperView === "notes") renderItems();
  else if (keeperView === "shots") renderShots();
  else renderClips();
}

const toLocalInput = (secs) => {
  const d = new Date(secs * 1000);
  const pad = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
};

function renderItems() {
  const q = $("search").value.trim().toLowerCase();
  const shown = items
    .filter((i) => i.kind !== "screenshot")
    .filter((i) => !q || `${i.title} ${i.note} ${i.files.join(" ")}`.toLowerCase().includes(q))
    .sort((a, b) => (b.pinned - a.pinned) || b.updated - a.updated);
  $("items").replaceChildren(
    ...(shown.length
      ? shown.map((i) => {
          const meta = [];
          if (i.remind_at && !i.reminded) meta.push(el("span", { className: "bell", textContent: `Reminder ${new Date(i.remind_at * 1000).toLocaleString([], { dateStyle: "short", timeStyle: "short" })}` }));
          if (i.files.length) meta.push(el("span", { textContent: plural(i.files.length, "file") }));
          if (i.pinned) meta.push(el("span", { textContent: "Pinned" }));
          const li = el("li", { tabIndex: 0 }, el("span", { className: "t", textContent: i.title || firstLine(i.note) || "Untitled note" }), el("span", { className: "m" }, ...meta));
          li.setAttribute("aria-selected", String(current && current.id === i.id));
          li.addEventListener("click", () => openItem(i.id));
          li.addEventListener("keydown", (e) => e.key === "Enter" && openItem(i.id));
          return li;
        })
      : [el("li", { className: "empty-list", textContent: q ? "Nothing matches." : "No notes yet." })])
  );
  if (current) {
    const fresh = items.find((i) => i.id === current.id);
    if (!fresh) closeEditor();
    else if (document.activeElement !== $("ed-title") && document.activeElement !== $("ed-note")) {
      current = fresh;
      fillEditor();
    } else {
      current.files = fresh.files;
      renderFiles();
    }
  }
}
const firstLine = (s) => (s || "").split("\n").find((l) => l.trim()) || "";
$("search").addEventListener("input", renderItems);

function openItem(id) {
  current = items.find((i) => i.id === id) || null;
  fillEditor();
  renderItems();
}
function closeEditor() {
  current = null;
  $("editor-body").hidden = true;
  $("editor-empty").hidden = false;
}
function fillEditor() {
  if (!current) return closeEditor();
  $("editor-empty").hidden = true;
  $("editor-body").hidden = false;
  $("ed-title").value = current.title;
  $("ed-note").value = current.note;
  $("ed-remind").value = current.remind_at ? toLocalInput(current.remind_at) : "";
  $("ed-pin").checked = !!current.pinned;
  $("ed-saved").textContent = current.remind_at && current.reminded ? "Reminder delivered." : "";
  renderFiles();
}

async function renderFiles() {
  const box = $("ed-files");
  const id = current.id;
  box.replaceChildren(
    ...current.files.map((name) => {
      const thumb = el("img", { alt: "" });
      invoke("keeper_thumb", { id, name }).then((src) => (src ? (thumb.src = src) : thumb.remove()));
      const btn = (text, cmd) => el("button", { textContent: text, onclick: () => invoke(cmd, { id, name }).catch(() => {}) });
      const isImage = /\.png$/i.test(name);
      return el(
        "div",
        { className: "file" },
        thumb,
        el("span", { className: "fname", textContent: name, title: name }),
        el(
          "span",
          { className: "fbtns" },
          btn("Open", "keeper_open_file"),
          btn("Show in folder", "keeper_reveal_file"),
          btn("Save a copy", "keeper_save_file_as"),
          isImage ? btn("Copy picture", "keeper_copy_image") : null,
          el("button", { textContent: "Remove", onclick: () => invoke("keeper_remove_file", { id, name }) })
        )
      );
    })
  );
}

function saveCurrent() {
  clearTimeout(edTimer);
  $("ed-saved").textContent = "Saving...";
  edTimer = setTimeout(async () => {
    if (!current) return;
    current = await invoke("keeper_save", { item: current });
    $("ed-saved").textContent = "Saved.";
  }, 450);
}
$("ed-title").addEventListener("input", (e) => { current.title = e.target.value; saveCurrent(); });
$("ed-note").addEventListener("input", (e) => { current.note = e.target.value; saveCurrent(); });
$("ed-pin").addEventListener("change", (e) => { current.pinned = e.target.checked; saveCurrent(); });
$("ed-remind").addEventListener("change", (e) => {
  current.remind_at = e.target.value ? Math.floor(new Date(e.target.value).getTime() / 1000) : null;
  current.reminded = false;
  saveCurrent();
});
$("ed-clear-remind").addEventListener("click", () => { $("ed-remind").value = ""; current.remind_at = null; current.reminded = false; saveCurrent(); });
$("ed-add-files").addEventListener("click", async () => {
  const saved = await invoke("keeper_add_files", { id: current.id }).catch((e) => ($("ed-saved").textContent = String(e)));
  if (saved && saved.id) { current = saved; renderFiles(); }
});
$("ed-delete").addEventListener("click", async () => {
  if (!current) return;
  const label = current.title || firstLine(current.note) || "this note";
  if (!confirm(`Delete "${label}" and its files from the Keeper?`)) return;
  await invoke("keeper_delete", { id: current.id });
  closeEditor();
  loadKeeper();
});
async function newNote() {
  showTab("keeper");
  const item = await invoke("keeper_save", { item: { title: "", note: "", files: [], kind: "note" } });
  items.push(item);
  current = item;
  fillEditor();
  renderItems();
  $("ed-title").focus();
}
$("new-note").addEventListener("click", newNote);
$("new-note-2").addEventListener("click", newNote);

function renderShots() {
  const shots = items.filter((i) => i.kind === "screenshot").sort((a, b) => b.created - a.created);
  $("shot-grid").replaceChildren(
    ...(shots.length
      ? shots.map((s) => {
          const name = s.files[0];
          const img = el("img", { alt: s.title });
          if (name) invoke("keeper_thumb", { id: s.id, name }).then((src) => src && (img.src = src));
          const b = (text, cmd) => el("button", { textContent: text, onclick: () => invoke(cmd, { id: s.id, name }).catch(() => {}) });
          return el("div", { className: "shot" }, img, el("div", { className: "cap", textContent: s.title }), el("div", { className: "fbtns" },
            b("Copy", "keeper_copy_image"), b("Save a copy", "keeper_save_file_as"), b("Open", "keeper_open_file"),
            el("button", { className: "danger", textContent: "Delete", onclick: async () => { await invoke("keeper_delete", { id: s.id }); loadKeeper(); } })));
        })
      : [el("p", { className: "hint", textContent: "No screenshots yet." })])
  );
}

function renderClipsTab() {
  if (!S) return;
  $("clips-off").hidden = S.clipboard;
  $("clips-on-view").hidden = !S.clipboard;
}
async function renderClips() {
  renderClipsTab();
  if (!S || !S.clipboard) return;
  const clips = await invoke("clip_list");
  $("clip-list").replaceChildren(
    ...(clips.length
      ? clips.map((c) =>
          el("li", { title: "Click to copy", onclick: () => invoke("clip_copy", { text: c.text }) }, el("time", { textContent: clockAt(c.at) }), c.text.length > 400 ? `${c.text.slice(0, 400)}...` : c.text)
        )
      : [el("li", { textContent: "Copy something and it shows up here." })])
  );
}
$("clips-on").addEventListener("click", () => { S.clipboard = true; saveSettings(); setTimeout(renderClips, 400); });
$("clips-clear").addEventListener("click", async () => { await invoke("clip_clear"); renderClips(); });
listen("keeper-changed", () => !$("tab-keeper").hidden && loadKeeper());

// ---- First-run walkthrough -----------------------------------------------------------

let tourStep = 0;
let tourShownThisSession = false;
function openTour(replay = false) {
  tourShownThisSession = true;
  tourStep = card && card.profile.named ? 1 : 0;
  $("tour").hidden = false;
  showStep();
  if (tourStep === 0) setTimeout(() => $("newname").focus(), 50);
}
function showStep() {
  document.querySelectorAll(".tour-step").forEach((s) => (s.hidden = Number(s.dataset.step) !== tourStep));
  document.querySelectorAll(".dots i").forEach((d, i) => d.classList.toggle("on", i === tourStep));
  $("tour-next").textContent = tourStep === 0 ? "Name it" : tourStep === 3 ? "Done" : "Next";
  if (tourStep === 0 && card) $("newname").placeholder = card.profile.name;
}
async function finishTour() {
  $("tour").hidden = true;
  await invoke("welcome_done");
  if (card && !card.profile.named) await invoke("rename", { name: card.profile.name });
  refresh();
}
$("tour-next").addEventListener("click", async () => {
  if (tourStep === 0) {
    await invoke("rename", { name: $("newname").value || (card ? card.profile.name : "Anton") });
    await refresh();
  }
  if (tourStep === 3) {
    const city = $("tour-city").value.trim();
    if (city && S) { S.weather_city = city; saveSettings(); }
    return finishTour();
  }
  tourStep++;
  showStep();
});
$("newname").addEventListener("keydown", (e) => e.key === "Enter" && $("tour-next").click());
$("tour-skip").addEventListener("click", finishTour);
$("tour").addEventListener("keydown", (e) => e.key === "Escape" && finishTour());

// ---- Start ---------------------------------------------------------------------------

async function refresh() {
  renderProfile(await invoke("get_profile"));
}
async function refreshStatus() {
  renderStatus(await invoke("get_status"));
}
listen("settings-changed", async () => {
  S = await invoke("get_settings");
  renderSettings();
  refresh();
});

(async () => {
  for (const a of await invoke("list_avatars")) $("avatar").add(new Option(a.label, a.id));
  S = await invoke("get_settings");
  renderSettings();
  await refresh();
  await refreshStatus();
  invoke("ready"); // asks the pet to send its state, so the focus timer shows right away
  const tab = await invoke("take_pending_tab");
  if (tab) showTab(tab);
  refreshStats();
  tickFocus();
})();
setInterval(refresh, 5000);
setInterval(refreshStatus, 10000);
setInterval(refreshStats, 2000);

// No browser menu (Back, Refresh, Print) in the den. Text boxes keep theirs for copy and paste.
document.addEventListener("contextmenu", (e) => {
  if (!e.target.closest("input, textarea")) e.preventDefault();
});
