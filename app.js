const badge = document.getElementById("wasm-badge");

let wasm;
try {
  wasm = await import("./pkg/print_wasm.js");
  await wasm.default();
  if (badge) {
    badge.textContent = "Rust + WASM Active";
    badge.classList.add("active");
  }
} catch (err) {
  console.error("Rust + WASM bundle failed to load:", err);
  if (badge) badge.textContent = "WASM Required";
  throw err;
}

const syncScreenTier = () => {
  document.documentElement.dataset.screen = wasm.viewport_tier(window.innerWidth);
};
syncScreenTier();
window.addEventListener("resize", syncScreenTier);

const CATEGORIES = JSON.parse(wasm.categories_json());
const STORAGE_KEY = "iq_city_print_hub_queue_v1";

let currentCategory = CATEGORIES[0] || "All";
let currentQuery = "";
let picks = [];

try {
  const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || "[]");
  if (Array.isArray(saved)) picks = saved.filter((n) => Number.isInteger(n));
} catch {
  picks = [];
}

const tabsEl = document.getElementById("tabs");
const gridEl = document.getElementById("service-grid");
const searchEl = document.getElementById("search");
const countEl = document.getElementById("checklist-count");
const clearBtn = document.getElementById("clear-checklist");

function savePicks() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(picks));
  } catch {
    // ignore storage errors
  }
}

function updateChecklistBar() {
  const { count } = JSON.parse(wasm.queue_summary_json(picks.join(",")));
  if (countEl) countEl.textContent = String(count);
}

function renderTabs() {
  if (!tabsEl) return;
  tabsEl.replaceChildren(
    ...CATEGORIES.map((cat) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = cat;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", String(cat === currentCategory));
      btn.onclick = () => {
        currentCategory = cat;
        renderTabs();
        renderServices();
      };
      return btn;
    })
  );
}

function renderServices() {
  if (!gridEl) return;
  const items = JSON.parse(wasm.services_json(currentCategory, currentQuery));
  if (items.length === 0) {
    const empty = document.createElement("p");
    empty.className = "section-sub";
    empty.textContent = "No matching print services found. Try clearing your search!";
    gridEl.replaceChildren(empty);
    return;
  }

  gridEl.replaceChildren(
    ...items.map((item) => {
      const card = document.createElement("article");
      card.className = "module-card";

      const cat = document.createElement("span");
      cat.className = "module-cat";
      cat.textContent = item.category;

      const title = document.createElement("h3");
      title.className = "module-title";
      title.textContent = item.title;

      const spec = document.createElement("p");
      spec.className = "module-spec";
      spec.textContent = item.spec;

      const note = document.createElement("p");
      note.className = "module-note";
      note.textContent = item.summary;

      const pickBtn = document.createElement("button");
      pickBtn.type = "button";
      const inList = picks.includes(item.id);
      pickBtn.className = `pick-btn${inList ? " picked" : ""}`;
      pickBtn.textContent = inList ? "In Print List ✓" : "+ Add to Print List";
      pickBtn.onclick = () => {
        picks = picks.includes(item.id)
          ? picks.filter((id) => id !== item.id)
          : [...picks, item.id];
        savePicks();
        updateChecklistBar();
        renderServices();
      };

      card.append(cat, title, spec, note, pickBtn);
      return card;
    })
  );
}

if (searchEl) {
  searchEl.addEventListener("input", (e) => {
    currentQuery = e.target.value || "";
    renderServices();
  });
}

if (clearBtn) {
  clearBtn.addEventListener("click", () => {
    picks = [];
    savePicks();
    updateChecklistBar();
    renderServices();
  });
}

renderTabs();
updateChecklistBar();
renderServices();
