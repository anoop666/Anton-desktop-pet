// Draws whatever Bugsy's brain (in Rust) says Bugsy is doing.
const tauri = window.__TAURI__;
const invoke = tauri.core.invoke;

const pet = document.getElementById("pet");
const moth = document.getElementById("moth");
const bubble = document.getElementById("bubble");
const particles = document.getElementById("particles");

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
};
const ACCESSORIES = ["scarf", "headlamp", "glasses", "crown", "hardhat", "sign"];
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
    console.error("Couldn't load the modular avatar, showing Bugsy instead", e);
    avatarId = "bugsy";
    moth.style.display = "";
  }
}

function apply(v) {
  useAvatar(v.avatar || "bugsy");
  if (avatar) avatar.setView(v);
  if (pet.dataset.mode !== v.mode) pet.dataset.mode = v.mode;
  const [eyes, mouth] = LOOK[v.mode] || LOOK.idle;
  moth.dataset.eyes = eyes;
  moth.dataset.mouth = mouth;
  pet.classList.toggle("left", v.facing < 0);
  pet.dataset.wall = String(v.wall || 0);
  pet.style.transform = `scale(${v.scale})`;
  for (const a of ACCESSORIES) moth.classList.toggle(`has-${a}`, v.accessories.includes(a));

  bubble.style.bottom = `${Math.round(104 * v.scale)}px`;
  bubble.classList.toggle("stats", v.bubble_kind === "stats");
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

tauri.event.listen("view", (e) => apply(e.payload));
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
  invoke("toggle_sleep");
});
