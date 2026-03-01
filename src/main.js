import { invoke, Channel } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

/** @typedef {import('./types.js').JournalEvent} JournalEvent */
/** @typedef {import('./types.js').GameState} GameState */
/** @typedef {import('./types.js').JournalChannelMessage} JournalChannelMessage */

// --- DOM References ---
const els = {};
const IDS = [
  "event-log", "event-count",
  "fc-name", "fc-callsign", "fc-system", "fc-balance", "fc-fuel", "fc-fuel-bar", "fc-docking-access",
  "credits",
  "cmdr-name", "status-ship", "status-system", "status-events",
  "status-dot", "status-text",
  "btn-load-journal",
];

// --- State ---
const FC_FUEL_CAPACITY = 1000; // Fleet carrier tritium capacity in tons

const state = {
  cmdr: "---",
  system: "---",
  credits: 0,
  fc: {
    name: "---",
    callsign: "---",
    system: "---",
    balance: 0,
    fuel: 0,
    dockingAccess: "---",
  },
  events: [],
};

// --- Event Type Classification ---
const EVENT_TYPES = {
  FSDJump: { css: "type-fsd", label: "FSD" },
  StartJump: { css: "type-fsd", label: "FSD" },
  Docked: { css: "type-dock", label: "DOCK" },
  Undocked: { css: "type-dock", label: "DOCK" },
  DockingGranted: { css: "type-dock", label: "DOCK" },
  Scan: { css: "type-scan", label: "SCAN" },
  FSSDiscoveryScan: { css: "type-scan", label: "SCAN" },
  FSSAllBodiesFound: { css: "type-scan", label: "SCAN" },
  SAAScanComplete: { css: "type-scan", label: "SCAN" },
  ShieldState: { css: "type-combat", label: "COMBAT" },
  HullDamage: { css: "type-combat", label: "COMBAT" },
  Bounty: { css: "type-combat", label: "COMBAT" },
  Died: { css: "type-combat", label: "COMBAT" },
  MarketBuy: { css: "type-trade", label: "TRADE" },
  MarketSell: { css: "type-trade", label: "TRADE" },
  BuyExplorationData: { css: "type-trade", label: "TRADE" },
  SellExplorationData: { css: "type-trade", label: "TRADE" },
  CarrierStats: { css: "type-system", label: "CARRIER" },
  CarrierJump: { css: "type-fsd", label: "CARRIER" },
  CarrierJumpRequest: { css: "type-fsd", label: "CARRIER" },
  CarrierJumpCancelled: { css: "type-system", label: "CARRIER" },
  CarrierDecommission: { css: "type-combat", label: "CARRIER" },
  CarrierDockingPermission: { css: "type-dock", label: "CARRIER" },
  CarrierFinance: { css: "type-trade", label: "CARRIER" },
  CarrierDepositFuel: { css: "type-scan", label: "CARRIER" },
};

const INTERESTING_EVENTS = new Set(
    ["FSDJump", "Scan", "CarrierJump", "CarrierStats"]
);

function getEventType(event) {
  return EVENT_TYPES[event] || { css: "type-system", label: "SYS" };
}

// --- Rendering ---
function formatTimestamp(iso) {
  if (!iso) return "--:--:--";
  const d = new Date(iso);
  return d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit", second: "2-digit" });
}

function formatCredits(n) {
  if (typeof n !== "number") return "---";
  return n.toLocaleString("en-US") + " CR";
}

function renderEventLog() {
  const list = els["event-log"];
  list.innerHTML = "";

  for (const evt of state.events) {
    const li = document.createElement("li");
    const typeInfo = getEventType(evt.event);

    li.innerHTML = `
      <span class="event-timestamp">${formatTimestamp(evt.timestamp)}</span>
      <span class="event-message">
        <span class="event-type ${typeInfo.css}">${typeInfo.label}</span>
        ${evt.summary || evt.event}
      </span>
    `;
    list.appendChild(li);
  }

  els["event-count"].textContent = `${state.events.length} events`;
  els["status-events"].textContent = state.events.length;

  // Auto-scroll to bottom
  const cardBody = list.closest(".card-body");
  if (cardBody) cardBody.scrollTop = cardBody.scrollHeight;
}

function renderState() {
  els["cmdr-name"].textContent = state.cmdr;
  els["status-ship"].textContent = state.fc.callsign !== "---" ? state.fc.callsign : "---";
  els["status-system"].textContent = state.system;
  els["credits"].textContent = formatCredits(state.credits);

  // Fleet Carrier
  els["fc-name"].textContent = state.fc.name;
  els["fc-callsign"].textContent = state.fc.callsign;
  els["fc-system"].textContent = state.fc.system;
  els["fc-balance"].textContent = formatCredits(state.fc.balance);
  els["fc-fuel"].textContent = `${state.fc.fuel} t`;
  els["fc-docking-access"].textContent = state.fc.dockingAccess;

  const fcFuelPct = FC_FUEL_CAPACITY > 0 ? (state.fc.fuel / FC_FUEL_CAPACITY) * 100 : 0;
  els["fc-fuel-bar"].style.width = `${fcFuelPct}%`;

  renderEventLog();
}

// --- Journal Event Processing ---
/** @param {JournalEvent} entry */
function summarizeEvent(entry) {
  switch (entry.event) {
    case "FSDJump":
      return `Jumped to <strong>${entry.StarSystem}</strong>`;
    case "StartJump":
      return entry.JumpType === "Hyperspace"
        ? `Charging FSD to <strong>${entry.StarSystem}</strong>`
        : "Supercruise";
    case "Docked":
      return `Docked at <strong>${entry.StationName}</strong>`;
    case "Undocked":
      return `Undocked from <strong>${entry.StationName}</strong>`;
    case "DockingGranted":
      return `Docking granted — pad ${entry.LandingPad}`;
    case "Scan":
      return `Scanned <strong>${entry.BodyName || "body"}</strong>`;
    case "FSSDiscoveryScan":
      return `Honk — ${entry.BodyCount} bodies found`;
    case "SAAScanComplete":
      return `Surface scan of <strong>${entry.BodyName}</strong>`;
    case "MarketBuy":
      return `Bought ${entry.Count}x ${entry.Type}`;
    case "MarketSell":
      return `Sold ${entry.Count}x ${entry.Type}`;
    case "SellExplorationData":
      return `Sold exploration data — ${formatCredits(entry.TotalEarnings)}`;
    case "Bounty":
      return `Bounty claimed — ${formatCredits(entry.TotalReward)}`;
    case "Died":
      return "Destroyed";
    case "HullDamage":
      return `Hull damage — ${(entry.Health * 100).toFixed(1)}% remaining`;
    case "LoadGame":
      return `Game loaded — ${entry.Ship}`;
    case "Commander":
      return `CMDR <strong>${entry.Name}</strong>`;
    case "Location":
      return `Located in <strong>${entry.StarSystem}</strong>`;
    case "RefuelAll":
      return `Refueled — ${entry.Amount?.toFixed(2)} t`;
    case "CarrierStats":
      return `Carrier status — <strong>${entry.Name || "---"}</strong> [${entry.Callsign || "---"}]`;
    case "CarrierJump":
      return `Carrier jumped to <strong>${entry.StarSystem}</strong>`;
    case "CarrierJumpRequest":
      return `Carrier jump requested to <strong>${entry.SystemName}</strong>`;
    case "CarrierJumpCancelled":
      return "Carrier jump cancelled";
    case "CarrierDockingPermission":
      return `Docking access set to <strong>${entry.DockingAccess}</strong>`;
    case "CarrierDepositFuel":
      return `Deposited ${entry.Amount} t tritium`;
    case "CarrierFinance":
      return `Carrier balance — ${formatCredits(entry.CarrierBalance)}`;
  }
}

/** @param {JournalEvent} entry */
function processEvent(entry) {
  console.log(`${entry}`);
  entry.summary = summarizeEvent(entry);

  switch (entry.event) {
    case "Commander":
      state.cmdr = entry.Name || state.cmdr;
      break;
    case "LoadGame":
      state.cmdr = entry.Commander || state.cmdr;
      state.credits = entry.Credits ?? state.credits;
      break;
    case "Location":
      state.system = entry.StarSystem || state.system_name;
      break;
    case "FSDJump":
      state.system = entry.StarSystem || state.system_name;
      break;
    case "CarrierStats":
      state.fc.name = entry.Name || state.fc.name;
      state.fc.callsign = entry.Callsign || state.fc.callsign;
      state.fc.system = entry.StarSystem || state.fc.system;
      state.fc.balance = entry.CarrierBalance ?? state.fc.balance;
      state.fc.fuel = entry.FuelLevel ?? state.fc.fuel;
      state.fc.dockingAccess = entry.DockingAccess || state.fc.dockingAccess;
      break;
    case "CarrierJump":
      state.fc.system = entry.StarSystem || state.fc.system;
      break;
    case "CarrierDockingPermission":
      state.fc.dockingAccess = entry.DockingAccess || state.fc.dockingAccess;
      break;
    case "CarrierDepositFuel":
      state.fc.fuel = Math.min(state.fc.fuel + (entry.Amount || 0), FC_FUEL_CAPACITY);
      break;
    case "CarrierFinance":
      state.fc.balance = entry.CarrierBalance ?? state.fc.balance;
      break;
  }

  if(INTERESTING_EVENTS.has(entry.event)) {
    state.events.push(entry);
  }
}

/** @param {GameState} new_state */
async function updateState(new_state) {
  state.cmdr = new_state.cmdr;
  state.credits = new_state.credits;
  state.system = new_state.system_name;
}

// --- Load Journal Directory ---
async function loadJournalDirectory() {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Select Elite Dangerous Journal Directory",
  });

  if (!selected) return; // User cancelled

  /** @type {Channel<JournalChannelMessage>} */
  const events = new Channel();
  events.onmessage = (/** @type {JournalChannelMessage} */ message) => {
    const [state, event] = message;
    updateState(state)
    processEvent(event);
    renderState();
  };

  try {
    await invoke("listen_journal", { path: selected, onEvent: events});
    els["status-dot"].classList.remove("offline");
    els["status-text"].textContent = "Watching";
  } catch (err) {
    els["status-dot"].classList.add("offline");
    els["status-text"].textContent = "Error";
    console.error("Failed to add watch path:", err);
  }
}

// --- Init ---
window.addEventListener("DOMContentLoaded", async () => {
  for (const id of IDS) {
    els[id] = document.getElementById(id);
  }

  els["btn-load-journal"].addEventListener("click", loadJournalDirectory);

  renderState();
});