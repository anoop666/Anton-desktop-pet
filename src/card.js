// Lint's profile card: traits, what it learned, and its diary.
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

function render(card) {
  const p = card.profile;
  document.querySelectorAll(".pn").forEach((el) => (el.textContent = p.name));
  document.title = `${p.name}'s card`;
  if (!editingName) $("name").value = p.name;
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
  const rhythm = h.night_owl > 25 ? "You're a night owl, and Lint is turning into one too."
    : h.night_owl < -25 ? "You're an early bird. Lint now gets sleepy late at night."
    : "Lint hasn't worked out your sleep schedule yet.";
  const items = [
    `${hours} hours together over ${Math.max(1, p.days_seen)} day${p.days_seen === 1 ? "" : "s"}.`,
    rhythm,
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
  const url = `http://127.0.0.1:${card.hook_port}`;
  $("hook").textContent =
    `PowerShell:\n  npm run build; if ($?) { curl.exe -X POST ${url}/build/pass } else { curl.exe -X POST ${url}/build/fail }\n\n` +
    `Command Prompt or bash:\n  cargo build && curl -X POST ${url}/build/pass || curl -X POST ${url}/build/fail`;
}

async function refresh() {
  render(await invoke("get_profile"));
}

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

refresh();
setInterval(refresh, 5000);
