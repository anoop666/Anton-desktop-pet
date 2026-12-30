// Draws whatever Anton's brain (in Rust) says Anton is doing.
const tauri = window.__TAURI__;
const invoke = tauri.core.invoke;

const pet = document.getElementById("pet");
const moth = document.getElementById("moth");
const bubble = document.getElementById("bubble");
const particles = document.getElementById("particles");
const timerBadge = document.getElementById("timer-badge");
const mic = document.getElementById("mic");
const friendBox = document.getElementById("friend");

// Which face goes with which mood: [eyes, mouth]
const LOOK = {
  walk: ["open", "smile"],
  idle: ["open", "smile"],
  groom: ["closed", "smile"],
  chase: ["sparkle", "open"],
  shy: ["closed", "wavy"],
  climb: ["closed", "wavy"],
  sign: ["happy", "smile"],
  hungry: ["tired", "open"],
  sleep: ["closed", "flat"],
  tired: ["tired", "wavy"],
  held: ["wide", "open"],
  falling: ["wide", "open"],
  dizzy: ["dizzy", "wavy"],
  celebrate: ["happy", "grin"],
  faint: ["x", "tongue"],
  wake: ["tired", "open"],
  happy: ["happy", "grin"],
  supervise: ["open", "flat"],
  hidden: ["closed", "flat"],
  dance: ["happy", "grin"],
  shiver: ["wide", "wavy"],
  fan: ["tired", "open"],
  dodge: ["wide", "open"],
  windy: ["closed", "wavy"],
  impressed: ["sparkle", "open"],
};
const CONFETTI = ["#F6C744", "#E0603F", "#6FB3E0", "#8E83A3", "#7BC47F", "#F08FA4"];

let seen = null;
let bubbleText = null;

// Which avatar draws the pet: "bugsy" is the built-in moth, anything else is a
// modular avatar in src/assets/avatar/<id>/.
let avatarId = "bugsy";
let avatar = null;

async function useAvatar(id) {
  if (id === avatarId) return;
  avatarId = id;
  if (id === "bugsy" || typeof window.ModularAvatar === "undefined") {
    if (avatar) avatar.destroy();
    avatar = null;
    moth.style.display = "";
    return;
  }
  try {
    const a = await window.ModularAvatar.create(pet, `assets/avatar/${id}/`, 110);
    if (avatarId !== id) {
      a.destroy();
      return;
    }
    if (avatar) avatar.destroy();
    avatar = a;
    moth.style.display = "none";
    if (seen) avatar.setView(seen);
  } catch (e) {
    console.error("Couldn't load the modular avatar, showing the moth instead", e);
    avatarId = "bugsy";
    moth.style.display = "";
  }
}

// ---- The friend: a second, smaller pet that plays alongside ------------------------

let friendId = null;
let friend = null;
let friendMood = "happy";
const FRIEND_MOODS = ["happy", "chase", "idle", "dance", "groom"];

async function useFriend(id) {
  if (id === friendId) return;
  friendId = id;
  if (friend && friend.destroy) friend.destroy();
  friend = null;
  friendBox.innerHTML = "";
  friendBox.classList.toggle("on", !!id);
  if (!id) return;
  if (id === "bugsy" || typeof window.ModularAvatar === "undefined") {
    const img = document.createElement("img");
    img.src = "bugsy-happy.svg";
    img.alt = "";
    img.className = "bounce";
    img.style.width = "70px";
    friendBox.appendChild(img);
    friend = { setView() {}, destroy() {} };
    return;
  }
  try {
    const a = await window.ModularAvatar.create(friendBox, `assets/avatar/${id}/`, 70);
    if (friendId !== id) return a.destroy();
    friend = a;
  } catch (e) {
    friendBox.classList.remove("on");
  }
}

setInterval(() => {
  if (!friend || !seen) return;
  friendMood = seen.mode === "dance" ? "dance" : FRIEND_MOODS[Math.floor(Math.random() * FRIEND_MOODS.length)];
  friend.setView({ mode: friendMood, facing: Math.random() < 0.5 ? 1 : -1, accessories: [] });
}, 4000);

// ---- Focus timer badge -------------------------------------------------------------

let focus = null;
function tickTimer() {
  if (!focus) return;
  const left = Math.max(0, Math.round((focus.ends - Date.now()) / 1000));
  const m = Math.floor(left / 60);
  const s = String(left % 60).padStart(2, "0");
  timerBadge.querySelector(".left").textContent = `${m}:${s}`;
  const done = focus.total ? 100 - (left / focus.total) * 100 : 0;
  timerBadge.style.setProperty("--p", `${done.toFixed(1)}%`);
}
setInterval(tickTimer, 1000);

function apply(v) {
  useAvatar(v.avatar || "bugsy");
  useFriend(v.friend || null);
  if (avatar) avatar.setView(v);
  if (pet.dataset.mode !== v.mode) pet.dataset.mode = v.mode;
  const [eyes, mouth] = LOOK[v.mode] || LOOK.idle;
  moth.dataset.eyes = eyes;
  moth.dataset.mouth = mouth;
  pet.classList.toggle("left", v.facing < 0);
  pet.dataset.wall = String(v.wall || 0);
  pet.style.transform = `scale(${v.scale})`;
  const wanted = new Set(v.accessories.map((a) => `has-${a}`));
  for (const c of [...moth.classList]) if (c.startsWith("has-") && !wanted.has(c)) moth.classList.remove(c);
  for (const c of wanted) moth.classList.add(c);
  document.body.classList.toggle("saver", !!v.saver);
  if (v.theme && document.body.dataset.theme !== v.theme) document.body.dataset.theme = v.theme;

  focus = v.focus || null;
  timerBadge.classList.toggle("on", !!focus);
  timerBadge.classList.toggle("break", !!focus && focus.phase === "break");
  tickTimer();
  mic.classList.toggle("on", !!v.listening);

  bubble.style.bottom = `${Math.round(104 * v.scale)}px`;
  bubble.className = bubble.classList.contains("show") ? "show" : "";
  if (v.bubble_kind && v.bubble_kind !== "say") bubble.classList.add(v.bubble_kind);
  if (v.bubble && v.bubble !== bubbleText) {
    bubble.textContent = v.bubble;
    bubble.classList.add("show");
  } else if (!v.bubble) {
    bubble.classList.remove("show");
  }
  bubbleText = v.bubble;

  if (seen) {
    if (v.hearts > seen.hearts) hearts(v.scale);
    if (v.confetti > seen.confetti) confetti(v.scale);
  }
  seen = v;
}

function hearts(scale) {
  for (let i = 0; i < 3; i++) {
    const h = document.createElement("span");
    h.className = "heart";
    h.textContent = "\u2665";
    h.style.setProperty("--dx", `${(i - 1) * 18}px`);
    h.style.bottom = `${Math.round(75 * scale)}px`;
    h.style.animationDelay = `${i * 0.12}s`;
    particles.appendChild(h);
    setTimeout(() => h.remove(), 1800);
  }
}

function confetti(scale) {
  if (document.body.classList.contains("saver")) return;
  for (let i = 0; i < 26; i++) {
    const b = document.createElement("span");
    b.className = "bit";
    const angle = Math.PI * (0.1 + 0.8 * Math.random());
    const dist = 50 + Math.random() * 60;
    b.style.setProperty("--dx", `${Math.cos(angle) * dist * (Math.random() < 0.5 ? -1 : 1)}px`);
    b.style.setProperty("--dy", `${-Math.sin(angle) * dist}px`);
    b.style.setProperty("--rot", `${Math.round(Math.random() * 720 - 360)}deg`);
    b.style.background = CONFETTI[i % CONFETTI.length];
    b.style.bottom = `${Math.round(60 * scale)}px`;
    particles.appendChild(b);
    setTimeout(() => b.remove(), 1600);
  }
}

// ---- Sounds and spoken answers -------------------------------------------------------

const sounds = {};
function playSound(name, volume) {
  try {
    const a = (sounds[name] ||= new Audio(`assets/sounds/${name}.wav`));
    a.volume = Math.max(0, Math.min(1, volume));
    a.currentTime = 0;
    a.play().catch(() => {});
  } catch (e) {
    /* no audio device */
  }
}

// Spoken answers use the voices built into Windows. Nothing goes online.
function speak(text) {
  if (!("speechSynthesis" in window)) return;
  const say = () => {
    const u = new SpeechSynthesisUtterance(text);
    // Only voices installed on this PC: the "Online" ones would send the text to a server.
    const local = speechSynthesis.getVoices().filter((v) => v.localService && !/online/i.test(v.name));
    const voice = local.find((v) => v.lang && v.lang.startsWith("en")) || local[0];
    if (!voice) return;
    u.voice = voice;
    u.rate = 1.05;
    u.pitch = 1.15;
    speechSynthesis.cancel();
    speechSynthesis.speak(u);
  };
  if (speechSynthesis.getVoices().length) say();
  else speechSynthesis.addEventListener("voiceschanged", say, { once: true });
}

tauri.event.listen("view", (e) => apply(e.payload));
tauri.event.listen("sfx", (e) => playSound(e.payload.name, e.payload.volume));
tauri.event.listen("speak", (e) => speak(e.payload));
invoke("ready");

pet.addEventListener("mousedown", (e) => {
  if (e.button === 0) invoke("pointer_down");
});
window.addEventListener("mouseup", (e) => {
  if (e.button === 0) invoke("pointer_up");
});
pet.addEventListener("dblclick", () => invoke("open_card"));
window.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  invoke("pet_menu");
});
