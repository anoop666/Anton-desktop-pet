// Bugsy's profile card: traits, what it learned, and its diary.
const invoke = window.__TAURI__.core.invoke;

const TRAITS = [
  ["curiosity", "Homebody", "Explorer"],
  ["laziness", "Go-getter", "Couch potato"],
  ["drama", "Chill", "Drama queen"],
  ["courage", "Scaredy-moth", "Daredevil"],
  ["affection", "Aloof", "Clingy"],
];

const $ = (id) => document.getElementById(id);
let editingName = false;

// The picture at the top shows whichever avatar is chosen, drawn live.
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
    const a = await window.ModularAvatar.create($("portrait"), `assets/avatar/${id}/`, 92);
    if (portraitId !== id) {
      a.destroy();
      return;
    }
    a.setView({ mode: "happy", facing: 1, accessories: [] });
    portraitAvatar = a;
    img.style.display = "none";
  } catch (e) {
    console.error("Couldn't draw the avatar preview", e);
    img.style.display = "";
  }
}

function render(card) {
  const p = card.profile;
  document.querySelectorAll(".pn").forEach((el) => (el.textContent = p.name));
  document.title = `${p.name}'s card`;
  if (!editingName) $("name").value = p.name;
  $("welcome").hidden = p.named;
  $("keepbtn").textContent = `Keep the name ${p.name}`;
  $("title").textContent = card.title;
  $("level").textContent = card.level;
  const pct = Math.min(100, Math.round((card.xp_into_level / card.xp_for_next) * 100));
  $("xpbar").style.width = `${pct}%`;
  $("xptext").textContent = `${card.xp_into_level} / ${card.xp_for_next} XP to the next level`;

  const traits = $("traits");
  traits.replaceChildren();
  for (const [key, low, high] of TRAITS) {
    const v = p.traits[key];
    const row = document.createElement("div");
    row.className = "trait";
    const ends = document.createElement("div");
    ends.className = "ends";
    const a = document.createElement(v < 50 ? "b" : "span");
    a.textContent = low;
    const b = document.createElement(v >= 50 ? "b" : "span");
    b.textContent = high;
    ends.append(a, b);
    const track = document.createElement("div");
    track.className = "track";
    const dot = document.createElement("div");
    dot.className = "dot";
    dot.style.left = `${v}%`;
    track.append(dot);
    row.append(ends, track);
    traits.append(row);
  }

  const h = p.habits;
  const hours = (h.minutes_together / 60).toFixed(1);
  const rhythm = h.night_owl > 25 ? `You're a night owl, and ${p.name} is turning into one too.`
    : h.night_owl < -25 ? `You're an early bird. ${p.name} now gets sleepy late at night.`
    : `${p.name} hasn't worked out your sleep schedule yet.`;
  const clock = (h) => {
    const d = new Date();
    d.setHours(Math.floor(h), Math.round((h % 1) * 60), 0, 0);
    return d.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  };
  const items = [
    `${hours} hours together over ${Math.max(1, p.days_seen)} day${p.days_seen === 1 ? "" : "s"}.`,
    card.shy ? `${p.name} is still a little shy around you. Pets help.` : `${p.name} is comfortable around you now.`,
    card.knows_your_hours
      ? `You usually start around ${clock(h.start_hour_avg)} and wrap up around ${clock(h.end_hour_avg)}.`
      : `${p.name} is still learning your usual hours.`,
    ...(card.busiest_hour != null ? [`Your busiest hour is usually around ${clock(card.busiest_hour)}.`] : []),
    rhythm,
    `Break reminders: ${h.breaks_reminded} given, ${h.breaks_taken} taken.`,
    `${h.focus_sessions} long focus session${h.focus_sessions === 1 ? "" : "s"} and ${h.long_breaks} long break${h.long_breaks === 1 ? "" : "s"}.`,
    `Builds: ${h.builds_passed} passed, ${h.builds_failed} failed.`,
    `Petted ${h.times_petted} time${h.times_petted === 1 ? "" : "s"}, thrown ${h.times_thrown} time${h.times_thrown === 1 ? "" : "s"}.`,
  ];
  $("learned").replaceChildren(...items.map((t) => Object.assign(document.createElement("li"), { textContent: t })));

  const diary = $("diary");
  diary.replaceChildren(
    ...[...p.diary].reverse().map((d) => {
      const li = document.createElement("li");
      const time = document.createElement("time");
      time.textContent = new Date(d.at * 1000).toLocaleString([], { dateStyle: "medium", timeStyle: "short" });
      li.append(time, document.createTextNode(d.text));
      return li;
    })
  );

  $("quiet").checked = p.quiet;
  if (document.activeElement !== $("avatar")) $("avatar").value = p.avatar || "bugsy";
  showPortrait(p.avatar || "bugsy");
  if (portraitAvatar) portraitAvatar.setView({ mode: "happy", facing: 1, accessories: card.accessories || [] });
  const breaks = $("breaks");
  if (document.activeElement !== breaks) {
    const v = String(p.break_minutes);
    if (![...breaks.options].some((o) => o.value === v)) breaks.add(new Option(`Every ${v} minutes`, v));
    breaks.value = v;
  }
  const url = `http://127.0.0.1:${card.hook_port}`;
  $("hook").textContent =
    `PowerShell:\n  npm run build; if ($?) { curl.exe -X POST ${url}/build/pass } else { curl.exe -X POST ${url}/build/fail }\n\n` +
    `Command Prompt or bash:\n  cargo build && curl -X POST ${url}/build/pass || curl -X POST ${url}/build/fail`;
}

async function refresh() {
  render(await invoke("get_profile"));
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
  const st = await invoke("get_stats");
  const s = st.snapshot;
  $("verdict").textContent = st.verdict;
  meter("cpu", s.cpu, `${Math.round(s.cpu)}%`);
  const ram = s.ram_total ? (s.ram_used * 100) / s.ram_total : 0;
  meter("ram", ram, `${Math.round(ram)}%`);
  const used = s.disk_total ? ((s.disk_total - s.disk_free) * 100) / s.disk_total : 0;
  meter("disk", used, s.disk_total ? `${fmt(s.disk_free)} free` : "n/a");
  const up = `${Math.floor(s.uptime_secs / 3600)} h ${Math.floor((s.uptime_secs % 3600) / 60)} min`;
  const parts = [
    `RAM ${fmt(s.ram_used)} of ${fmt(s.ram_total)}`,
    `Network down ${fmt(s.net_down)}/s, up ${fmt(s.net_up)}/s`,
    s.battery ? `Battery ${s.battery[0]}%${s.battery[1] ? ", charging" : ""}` : null,
    `Up for ${up}`,
  ].filter(Boolean);
  $("extra").textContent = parts.join(" \u00b7 ");
}

async function nameIt(name) {
  await invoke("rename", { name });
  refresh();
}
$("namebtn").addEventListener("click", () => nameIt($("newname").value));
$("newname").addEventListener("keydown", (e) => {
  if (e.key === "Enter") nameIt(e.target.value);
});
$("keepbtn").addEventListener("click", () => nameIt($("name").value));
window.__TAURI__.event.listen("focus-name", () => {
  const field = $("welcome").hidden ? $("name") : $("newname");
  field.focus();
  field.select();
});

$("name").addEventListener("focus", () => (editingName = true));
$("name").addEventListener("blur", async () => {
  editingName = false;
  $("name").value = await invoke("rename", { name: $("name").value });
  refresh();
});
$("name").addEventListener("keydown", (e) => {
  if (e.key === "Enter") e.target.blur();
});
$("quiet").addEventListener("change", (e) => invoke("set_quiet", { quiet: e.target.checked }));
$("pass").addEventListener("click", () => invoke("pretend_build", { passed: true }).then(() => setTimeout(refresh, 300)));
$("fail").addEventListener("click", () => invoke("pretend_build", { passed: false }).then(() => setTimeout(refresh, 300)));

(async () => {
  const sel = $("avatar");
  for (const a of await invoke("list_avatars")) sel.add(new Option(a.label, a.id));
  refresh();
})();
$("avatar").addEventListener("change", async (e) => {
  const id = await invoke("set_avatar", { avatar: e.target.value });
  showPortrait(id);
  refresh();
});
// Switching from the tray menu updates the card right away too.
window.__TAURI__.event.listen("view", (e) => {
  if (e.payload && e.payload.avatar) showPortrait(e.payload.avatar);
});
$("breaks").addEventListener("change", (e) => invoke("set_break_minutes", { minutes: Number(e.target.value) }));

refresh().then(() => {
  if (!$("welcome").hidden) $("newname").focus();
});
refreshStats();
setInterval(refresh, 5000);
setInterval(refreshStats, 2000);
