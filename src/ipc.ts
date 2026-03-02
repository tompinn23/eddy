import { Channel, invoke } from '@tauri-apps/api/core'

// ── Types mirroring state.rs ─────────────────────────────────────────────────

export interface FuelTanks {
  main: number
  reserve: number
}

export interface ModuleModifier {
  label: string
  less_is_good: number | null
  original_value: number | null
  value: number | null
  value_str: string | null
  value_str_localised: string | null
}

export interface ModuleEngineering {
  blueprint_id: number
  blueprint_name: string
  engineer: string | null
  engineer_id: number
  experimental_effect: string | null
  experimental_effect_localised: string | null
  level: number
  modifiers: ModuleModifier[]
  quality: number
}

export interface Module {
  ammo_in_clip: number | null
  ammo_in_hopper: number | null
  engineering: ModuleEngineering | null
  health: number
  item: string
  on: boolean
  priority: number
  slot: string
  value: number | null
}

export interface Suit {
  suit_id: number
  edmc_name: string
  loc_name: string
  name: string
  mods: string[]
  id: number | null
}

export interface SuitLoadout {
  loadout_slot_id: number
  current_suit: Suit
  name: string
  slots: Record<string, string>
}

export interface BackpackContents {
  component: Record<string, number>
  consumable: Record<string, number>
  item: Record<string, number>
  data: Record<string, number>
}

export interface PowerplayInfo {
  power: string | null
  rank: number | null
  merits: number | null
  votes: number | null
  time_pledged: number | null
}

// Ranked(i32, i32) | Progress(String) — serde default encoding
export type EngineerProgress =
  | { Ranked: [number, number] }
  | { Progress: string }

export interface GameState {
  journal_id: number
  game_language: string | null
  game_version: string | null
  game_build: string | null

  cmdr: string | null
  captain: string | null
  cargo: Record<string, number>
  credits: number
  fid: string | null
  horizons: boolean | null
  odyssey: boolean
  loan: number | null

  raw: Record<string, number>
  manufactured: Record<string, number>
  encoded: Record<string, number>

  engineers: Record<string, EngineerProgress>
  rank: Record<string, [number, number]>
  reputation: Record<string, number>
  statistics: Record<string, number>

  role: string | null
  friends: string[]

  ship_id: number | null
  ship_ident: string | null
  ship_name: string | null
  ship_type: string | null
  hull_value: number | null
  modules_value: number | null
  unladen_mass: number | null
  cargo_capacity: number | null
  max_jump_range: number | null
  fuel_capacity: FuelTanks | null
  rebuy: number | null
  modules: Record<string, Module>
  cargo_json: string | null
  route: string | null

  is_docked: boolean
  on_foot: boolean

  component: Record<string, number>
  item: Record<string, number>
  consumable: Record<string, number>
  data: Record<string, number>

  backpack: BackpackContents
  backpack_json: string | null
  ship_locker_json: string | null

  // HashMap<i64, _> keys become strings in JSON
  suits: Record<string, Suit>
  suit_loadouts: Record<string, SuitLoadout>
  suit_current: number | null
  suit_loadout_current: number | null

  taxi: boolean
  dropship: boolean

  star_pos: number[]
  system_address: number | null
  system_name: string | null
  system_population: number | null
  body: string | null
  body_id: number | null
  body_type: string | null
  station_name: string | null
  station_type: string | null
  market_id: number | null
  nav_route: string | null

  power_play: PowerplayInfo
}

// JournalEvent uses #[serde(tag = "event")] — every variant has an `event`
// discriminator. Specific fields vary per event; access with type narrowing.
export interface JournalEvent {
  event: string
  timestamp?: string
  [key: string]: unknown
}

// ── Types mirroring lib.rs FrontendCommander ─────────────────────────────────

export interface Commander {
  id: string
  name: string | null
  journal_dir: string
  capi_link: 'Linked' | 'Expired' | 'Unlinked'
}

// ── Command wrappers ─────────────────────────────────────────────────────────

export function get_journals(): Promise<Commander[]> {
  return invoke<Commander[]>('retrieve_journals')
}

export function add_journal(path: string): Promise<string> {
  return invoke<string>('add_journal', { path })
}

export async function listen_journal(
  id: string,
  onMessage: (state: GameState, event: JournalEvent) => void,
): Promise<void> {
  const channel = new Channel<[GameState, JournalEvent]>()
  channel.onmessage = ([state, event]) => onMessage(state, event)
  return invoke('listen_journal', { id, onEvent: channel })
}

export function link_capi(id: string): Promise<void> {
  return invoke('link_capi', { id })
}