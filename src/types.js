/**
 * @file Type definitions for the Tauri journal event channel.
 *
 * The channel sends a tuple [GameState, JournalEvent] serialized as a JSON array.
 * - GameState fields use snake_case (Rust default serde).
 * - JournalEvent inner structs use PascalCase (via serde rename).
 */

// ─── GameState ───────────────────────────────────────────────

/**
 * @typedef {Object} FuelTanks
 * @property {number} main
 * @property {number} reserve
 */

/**
 * @typedef {Object} GameState
 * @property {string|null} game_language
 * @property {string|null} game_version
 * @property {string|null} game_build
 * @property {string|null} captain
 * @property {Object<string, number>} cargo
 * @property {number} credits
 * @property {string|null} fid
 * @property {boolean|null} horizons
 * @property {boolean} odyssey
 * @property {number|null} loan
 * @property {Object<string, number>} raw
 * @property {Object<string, number>} manufactured
 * @property {Object<string, number>} encoded
 * @property {Object<string, number>} rank
 * @property {Object<string, number>} reputation
 * @property {string|null} role
 * @property {string[]} friends
 * @property {number|null} ship_id
 * @property {string|null} ship_ident
 * @property {string|null} ship_name
 * @property {string|null} ship_type
 * @property {number|null} hull_value
 * @property {number|null} modules_value
 * @property {number|null} unladen_mass
 * @property {number|null} cargo_capacity
 * @property {number|null} max_jump_range
 * @property {FuelTanks|null} fuel_capacity
 * @property {number|null} rebuy
 * @property {boolean} is_docked
 * @property {boolean} on_foot
 * @property {boolean} taxi
 * @property {boolean} dropship
 * @property {number[]} star_pos
 * @property {number|null} system_address
 * @property {string|null} system_name
 * @property {number|null} system_population
 * @property {string|null} body
 * @property {number|null} body_id
 * @property {string|null} body_type
 * @property {string|null} station_name
 * @property {string|null} station_type
 * @property {number|null} market_id
 */

// ─── JournalEvent (base fields) ─────────────────────────────

/**
 * Base fields present on every journal event.
 * @typedef {Object} JournalEventBase
 * @property {string} event - Event type name (e.g. "CarrierStats", "FSDJump")
 * @property {string} timestamp - ISO 8601 UTC timestamp
 */

// ─── Carrier Events ─────────────────────────────────────────

/**
 * @typedef {Object} CarrierStatsFinance
 * @property {number} AvailableBalance
 * @property {number} CarrierBalance
 * @property {number} ReserveBalance
 * @property {number} [ReservePercent]
 * @property {number} [TaxRate]
 * @property {number} [TaxRate_outfitting]
 * @property {number} [TaxRate_pioneersupplies]
 * @property {number} [TaxRate_rearm]
 * @property {number} [TaxRate_refuel]
 * @property {number} [TaxRate_repair]
 * @property {number} [TaxRate_shipyard]
 */

/**
 * @typedef {Object} CarrierStatsCrewItem
 * @property {boolean} Activated
 * @property {string} CrewRole
 * @property {string} [CrewName]
 * @property {boolean} [Enabled]
 */

/**
 * @typedef {Object} CarrierStatsSpaceUsage
 * @property {number} Cargo
 * @property {number} CargoSpaceReserved
 * @property {number} Crew
 * @property {number} FreeSpace
 * @property {number} ModulePacks
 * @property {number} ShipPacks
 * @property {number} TotalCapacity
 */

/**
 * @typedef {JournalEventBase & Object} CarrierStatsEvent
 * @property {"CarrierStats"} event
 * @property {boolean} AllowNotorious
 * @property {string} Callsign
 * @property {number} CarrierID
 * @property {string} [CarrierType]
 * @property {CarrierStatsCrewItem[]} Crew
 * @property {string} DockingAccess
 * @property {CarrierStatsFinance} Finance
 * @property {number} FuelLevel
 * @property {number} JumpRangeCurr
 * @property {number} JumpRangeMax
 * @property {Array<{PackTheme: string, PackTier: number}>} ModulePacks
 * @property {string} Name
 * @property {boolean} PendingDecommission
 * @property {Array<{PackTheme: string, PackTier: number}>} ShipPacks
 * @property {CarrierStatsSpaceUsage} SpaceUsage
 */

/**
 * @typedef {JournalEventBase & Object} CarrierJumpEvent
 * @property {"CarrierJump"} event
 * @property {string} Body
 * @property {number} BodyID
 * @property {string} BodyType
 * @property {boolean} Docked
 * @property {number} MarketID
 * @property {string} StarSystem
 * @property {number} SystemAddress
 * @property {string} StationName
 * @property {string} [StationType]
 */

/**
 * @typedef {JournalEventBase & Object} CarrierJumpRequestEvent
 * @property {"CarrierJumpRequest"} event
 * @property {string} [Body]
 * @property {number} BodyID
 * @property {number} CarrierID
 * @property {string} [CarrierType]
 * @property {string} [DepartureTime]
 * @property {number} SystemAddress
 * @property {string} SystemName
 */

/**
 * @typedef {JournalEventBase & Object} CarrierJumpCancelledEvent
 * @property {"CarrierJumpCancelled"} event
 * @property {number} CarrierID
 */

/**
 * @typedef {JournalEventBase & Object} CarrierDockingPermissionEvent
 * @property {"CarrierDockingPermission"} event
 * @property {boolean} AllowNotorious
 * @property {number} CarrierID
 * @property {string} [CarrierType]
 * @property {string} DockingAccess
 */

/**
 * @typedef {JournalEventBase & Object} CarrierDepositFuelEvent
 * @property {"CarrierDepositFuel"} event
 * @property {number} Amount
 * @property {number} CarrierID
 * @property {string} [CarrierType]
 * @property {number} Total
 */

/**
 * @typedef {JournalEventBase & Object} CarrierFinanceEvent
 * @property {"CarrierFinance"} event
 * @property {number} AvailableBalance
 * @property {number} CarrierBalance
 * @property {number} CarrierID
 * @property {string} [CarrierType]
 * @property {number} ReserveBalance
 * @property {number} ReservePercent
 * @property {number} [TaxRate]
 */

// ─── Navigation Events ──────────────────────────────────────

/**
 * @typedef {JournalEventBase & Object} FSDJumpEvent
 * @property {"FSDJump"} event
 * @property {string} Body
 * @property {number} BodyID
 * @property {string} BodyType
 * @property {number} FuelLevel
 * @property {number} FuelUsed
 * @property {number} JumpDist
 * @property {string} StarSystem
 * @property {number} SystemAddress
 * @property {number[]} StarPos
 */

/**
 * @typedef {JournalEventBase & Object} StartJumpEvent
 * @property {"StartJump"} event
 * @property {string} JumpType
 * @property {string} [StarSystem]
 * @property {number} [SystemAddress]
 */

/**
 * @typedef {JournalEventBase & Object} LocationEvent
 * @property {"Location"} event
 * @property {boolean} Docked
 * @property {string} Body
 * @property {number} BodyID
 * @property {string} BodyType
 * @property {string} StarSystem
 * @property {number} SystemAddress
 * @property {string} [StationName]
 * @property {string} [StationType]
 * @property {number} [MarketID]
 */

// ─── Docking Events ─────────────────────────────────────────

/**
 * @typedef {JournalEventBase & Object} DockedEvent
 * @property {"Docked"} event
 * @property {string} StationName
 * @property {string} StationType
 * @property {string} StarSystem
 * @property {number} MarketID
 */

/**
 * @typedef {JournalEventBase & Object} UndockedEvent
 * @property {"Undocked"} event
 * @property {string} StationName
 * @property {string} StationType
 * @property {number} MarketID
 */

/**
 * @typedef {JournalEventBase & Object} DockingGrantedEvent
 * @property {"DockingGranted"} event
 * @property {number} LandingPad
 * @property {number} MarketID
 * @property {string} StationName
 * @property {string} StationType
 */

// ─── Commander / LoadGame ───────────────────────────────────

/**
 * @typedef {JournalEventBase & Object} CommanderEvent
 * @property {"Commander"} event
 * @property {string} Name
 * @property {string} FID
 */

/**
 * @typedef {JournalEventBase & Object} LoadGameEvent
 * @property {"LoadGame"} event
 * @property {string} Commander
 * @property {string} FID
 * @property {string} Ship
 * @property {number} ShipID
 * @property {string} ShipName
 * @property {string} ShipIdent
 * @property {number} FuelLevel
 * @property {number} FuelCapacity
 * @property {number} Credits
 * @property {number} Loan
 * @property {boolean} [Horizons]
 * @property {boolean} [Odyssey]
 */

// ─── Scanning Events ────────────────────────────────────────

/**
 * @typedef {JournalEventBase & Object} ScanEvent
 * @property {"Scan"} event
 * @property {string} BodyName
 * @property {number} BodyID
 * @property {string} [StarType]
 * @property {string} [PlanetClass]
 */

/**
 * @typedef {JournalEventBase & Object} FSSDiscoveryScanEvent
 * @property {"FSSDiscoveryScan"} event
 * @property {number} BodyCount
 * @property {number} NonBodyCount
 * @property {string} SystemName
 * @property {number} SystemAddress
 */

/**
 * @typedef {JournalEventBase & Object} SAAScanCompleteEvent
 * @property {"SAAScanComplete"} event
 * @property {string} BodyName
 * @property {number} BodyID
 * @property {number} ProbesUsed
 * @property {number} EfficiencyTarget
 */

// ─── Trade Events ───────────────────────────────────────────

/**
 * @typedef {JournalEventBase & Object} MarketBuyEvent
 * @property {"MarketBuy"} event
 * @property {string} Type
 * @property {number} Count
 * @property {number} BuyPrice
 * @property {number} TotalCost
 */

/**
 * @typedef {JournalEventBase & Object} MarketSellEvent
 * @property {"MarketSell"} event
 * @property {string} Type
 * @property {number} Count
 * @property {number} SellPrice
 * @property {number} TotalSale
 */

/**
 * @typedef {JournalEventBase & Object} SellExplorationDataEvent
 * @property {"SellExplorationData"} event
 * @property {number} BaseValue
 * @property {number} Bonus
 * @property {number} TotalEarnings
 */

// ─── Combat Events ──────────────────────────────────────────

/**
 * @typedef {JournalEventBase & Object} BountyEvent
 * @property {"Bounty"} event
 * @property {string} Target
 * @property {number} TotalReward
 * @property {number} VictimFaction
 */

/**
 * @typedef {JournalEventBase & Object} DiedEvent
 * @property {"Died"} event
 * @property {string} [KillerName]
 * @property {string} [KillerShip]
 */

/**
 * @typedef {JournalEventBase & Object} HullDamageEvent
 * @property {"HullDamage"} event
 * @property {number} Health
 * @property {boolean} [PlayerPilot]
 * @property {boolean} [Fighter]
 */

// ─── Fuel Events ────────────────────────────────────────────

/**
 * @typedef {JournalEventBase & Object} RefuelAllEvent
 * @property {"RefuelAll"} event
 * @property {number} Cost
 * @property {number} Amount
 */

/**
 * @typedef {JournalEventBase & Object} FuelScoopEvent
 * @property {"FuelScoop"} event
 * @property {number} Scooped
 * @property {number} Total
 */

// ─── Union Type ─────────────────────────────────────────────

/**
 * @typedef {CarrierStatsEvent | CarrierJumpEvent | CarrierJumpRequestEvent |
 *   CarrierJumpCancelledEvent | CarrierDockingPermissionEvent |
 *   CarrierDepositFuelEvent | CarrierFinanceEvent |
 *   FSDJumpEvent | StartJumpEvent | LocationEvent |
 *   DockedEvent | UndockedEvent | DockingGrantedEvent |
 *   CommanderEvent | LoadGameEvent |
 *   ScanEvent | FSSDiscoveryScanEvent | SAAScanCompleteEvent |
 *   MarketBuyEvent | MarketSellEvent | SellExplorationDataEvent |
 *   BountyEvent | DiedEvent | HullDamageEvent |
 *   RefuelAllEvent | FuelScoopEvent |
 *   JournalEventBase} JournalEvent
 */

// ─── Channel Message ────────────────────────────────────────

/**
 * The Tauri channel sends (GameState, JournalEvent) as a JSON array.
 * @typedef {[GameState, JournalEvent]} JournalChannelMessage
 */

export {};