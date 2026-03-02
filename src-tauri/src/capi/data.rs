use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use macros::AutoFrom;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProfileResponse {
    pub commander: Commander,
    pub last_starport: LastStarport,
    pub last_system: LastSystem,
    pub ship: Ship,
    #[serde(default)]
    pub ships: ShipsCollection,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum ShipsCollection {
    Array(Vec<Ship>),
    Map(HashMap<String, Ship>),
}

impl Default for ShipsCollection {
    fn default() -> Self {
        ShipsCollection::Array(Vec::new())
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Commander {
    pub name: String,
    pub id: i64,
    pub docked: bool,
    pub alive: bool,
    pub credits: i64,
    #[serde(default)]
    pub debt: i64,
    pub current_ship_id: i64,
    pub rank: Ranks,
    #[serde(default)]
    pub capabilities: Capabilities,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Ranks {
    #[serde(default)]
    pub combat: i32,
    #[serde(default)]
    pub trade: i32,
    #[serde(default)]
    pub explore: i32,
    #[serde(default)]
    pub cqc: i32,
    #[serde(default)]
    pub empire: i32,
    #[serde(default)]
    pub federation: i32,
    #[serde(default)]
    pub power: i32,
    #[serde(default)]
    pub service: i32,
    #[serde(default)]
    pub crime: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    #[serde(default)]
    pub horizons: bool,
    #[serde(default)]
    pub can_buy_cobra_mk_iv: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LastStarport {
    pub name: String,
    pub id: i64,
    #[serde(default)]
    pub faction: Option<String>,
    #[serde(default)]
    pub minorfaction: Option<String>,
    #[serde(default)]
    pub services: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LastSystem {
    pub name: String,
    #[serde(default)]
    pub faction: Option<String>,
    pub id: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Ship {
    pub id: i64,
    pub name: String,
    pub value: ShipValue,
    #[serde(default)]
    pub free: bool,
    #[serde(default)]
    pub ship_name: Option<String>,
    #[serde(default, rename = "shipID")]
    pub ship_id: Option<String>,
    #[serde(default)]
    pub station: Option<Station>,
    #[serde(default)]
    pub starsystem: Option<StarSystem>,
    pub alive: bool,
    #[serde(default)]
    pub health: Health,
    #[serde(default)]
    pub cockpit_breached: bool,
    #[serde(default)]
    pub oxygen_remaining: f64,
    #[serde(default)]
    pub modules: HashMap<String, ModuleSlot>,
    #[serde(default)]
    pub launch_bays: HashMap<String, LaunchBay>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ShipValue {
    pub hull: i64,
    pub modules: i64,
    pub cargo: i64,
    pub total: i64,
    pub unloaned: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Station {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StarSystem {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub systemaddress: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    #[serde(default)]
    pub hull: f64,
    #[serde(default)]
    pub shield: f64,
    #[serde(default)]
    pub shieldup: bool,
    #[serde(default)]
    pub integrity: f64,
    #[serde(default)]
    pub paintwork: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ModuleSlot {
    pub module: Module,
    #[serde(default)]
    pub engineer: Option<Engineer>,
    #[serde(default, rename = "WorkInProgress_modifications")]
    pub work_in_progress_modifications: Option<serde_json::Value>,
    #[serde(default)]
    pub special_modifications: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Module {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub loc_name: Option<String>,
    #[serde(default)]
    pub loc_description: Option<String>,
    pub value: i64,
    #[serde(default)]
    pub free: bool,
    #[serde(default)]
    pub health: f64,
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub priority: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Engineer {
    pub engineer_name: String,
    pub engineer_id: i64,
    pub recipe_name: String,
    pub recipe_loc_name: String,
    #[serde(default)]
    pub recpie_loc_description: Option<String>,
    pub recipe_level: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LaunchBay {
    pub name: String,
    #[serde(default)]
    pub loc_name: Option<String>,
    #[serde(default)]
    pub rebuilds: i32,
    #[serde(default)]
    pub loadout: Option<String>,
    #[serde(default)]
    pub loadout_name: Option<String>,
}


#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ShipyardResponse {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub outpost_type: Option<String>,
    #[serde(default)]
    pub imported: HashMap<String, String>,
    #[serde(default)]
    pub exported: HashMap<String, String>,
    #[serde(default)]
    pub services: Services,
    #[serde(default)]
    pub economies: HashMap<String, Economy>,
    #[serde(default)]
    pub prohibited: HashMap<String, String>,
    #[serde(default)]
    pub modules: HashMap<String, StationModule>,
    #[serde(default)]
    pub ships: Ships,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Services {
    #[serde(default)]
    pub dock: ServiceStatus,
    #[serde(default)]
    pub contacts: ServiceStatus,
    #[serde(default)]
    pub exploration: ServiceStatus,
    #[serde(default)]
    pub commodities: ServiceStatus,
    #[serde(default)]
    pub refuel: ServiceStatus,
    #[serde(default)]
    pub repair: ServiceStatus,
    #[serde(default)]
    pub rearm: ServiceStatus,
    #[serde(default)]
    pub outfitting: ServiceStatus,
    #[serde(default)]
    pub shipyard: ServiceStatus,
    #[serde(default)]
    pub crewlounge: ServiceStatus,
    #[serde(default)]
    pub searchrescue: ServiceStatus,
    #[serde(default)]
    pub techbroker: ServiceStatus,
    #[serde(default)]
    pub stationmenu: ServiceStatus,
    #[serde(default)]
    pub shop: ServiceStatus,
    #[serde(default)]
    pub engineer: ServiceStatus,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStatus {
    Ok,
    Unavailable,
    Private,
    #[default]
    Unknown,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Economy {
    pub name: String,
    pub proportion: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StationModule {
    pub id: i64,
    #[serde(default)]
    pub category: Option<String>,
    pub name: String,
    pub cost: i64,
    #[serde(default)]
    pub sku: Option<String>,
    /// Stock level: -1 means unlimited
    #[serde(default)]
    pub stock: i32,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Ships {
    #[serde(default)]
    pub shipyard_list: HashMap<String, ShipyardShip>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ShipyardShip {
    pub id: i64,
    pub name: String,
    pub basevalue: i64,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub stock: i32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketResponse {
    pub id: String,
    pub name: String,
    pub outpost_type: String,
    #[serde(default)]
    pub imported: HashMap<String, String>,
    #[serde(default)]
    pub exported: HashMap<String, String>,
    pub services: Services,
    #[serde(default)]
    pub economies: HashMap<String, Economy>,
    #[serde(default)]
    pub prohibited: HashMap<String, String>,
    #[serde(default)]
    pub commodities: Vec<Commodity>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Commodity {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub legality: String,
    pub buy_price: i64,
    pub sell_price: i64,
    pub mean_price: i64,
    pub demand_bracket: u8,
    pub stock_bracket: u8,
    pub stock: i64,
    pub demand: i64,
    #[serde(default)]
    pub status_flags: Vec<String>,
    pub category_name: String,
    #[serde(rename = "locName")]
    pub loc_name: String,
}