<script setup>
import { ref, watch, nextTick } from 'vue'
import { useJournalStore } from '../../stores/journals.ts'

const EVENT_TYPES = {
  FSDJump:                  { css: 'type-fsd',    label: 'FSD'     },
  StartJump:                { css: 'type-fsd',    label: 'FSD'     },
  Docked:                   { css: 'type-dock',   label: 'DOCK'    },
  Undocked:                 { css: 'type-dock',   label: 'DOCK'    },
  DockingGranted:           { css: 'type-dock',   label: 'DOCK'    },
  Scan:                     { css: 'type-scan',   label: 'SCAN'    },
  FSSDiscoveryScan:         { css: 'type-scan',   label: 'SCAN'    },
  FSSAllBodiesFound:        { css: 'type-scan',   label: 'SCAN'    },
  SAAScanComplete:          { css: 'type-scan',   label: 'SCAN'    },
  ShieldState:              { css: 'type-combat', label: 'COMBAT'  },
  HullDamage:               { css: 'type-combat', label: 'COMBAT'  },
  Bounty:                   { css: 'type-combat', label: 'COMBAT'  },
  Died:                     { css: 'type-combat', label: 'COMBAT'  },
  MarketBuy:                { css: 'type-trade',  label: 'TRADE'   },
  MarketSell:               { css: 'type-trade',  label: 'TRADE'   },
  BuyExplorationData:       { css: 'type-trade',  label: 'TRADE'   },
  SellExplorationData:      { css: 'type-trade',  label: 'TRADE'   },
  CarrierStats:             { css: 'type-system', label: 'CARRIER' },
  CarrierJump:              { css: 'type-fsd',    label: 'CARRIER' },
  CarrierJumpRequest:       { css: 'type-fsd',    label: 'CARRIER' },
  CarrierJumpCancelled:     { css: 'type-system', label: 'CARRIER' },
  CarrierDecommission:      { css: 'type-combat', label: 'CARRIER' },
  CarrierDockingPermission: { css: 'type-dock',   label: 'CARRIER' },
  CarrierFinance:           { css: 'type-trade',  label: 'CARRIER' },
  CarrierDepositFuel:       { css: 'type-scan',   label: 'CARRIER' },
}

const LOGGED_EVENTS = new Set(Object.keys(EVENT_TYPES))

function getEventType(name) {
  return EVENT_TYPES[name] ?? { css: 'type-system', label: 'SYS' }
}

function formatTimestamp(iso) {
  if (!iso) return '--:--:--'
  return new Date(iso).toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit', second: '2-digit' })
}

function summarize(entry) {
  switch (entry.event) {
    case 'FSDJump':               return `Jumped to <strong>${entry.StarSystem}</strong>`
    case 'StartJump':             return entry.JumpType === 'Hyperspace'
                                    ? `Charging FSD to <strong>${entry.StarSystem}</strong>`
                                    : 'Supercruise'
    case 'Docked':                return `Docked at <strong>${entry.StationName}</strong>`
    case 'Undocked':              return `Undocked from <strong>${entry.StationName}</strong>`
    case 'DockingGranted':        return `Docking granted — pad ${entry.LandingPad}`
    case 'Scan':                  return `Scanned <strong>${entry.BodyName || 'body'}</strong>`
    case 'FSSDiscoveryScan':      return `Honk — ${entry.BodyCount} bodies found`
    case 'SAAScanComplete':       return `Surface scan of <strong>${entry.BodyName}</strong>`
    case 'MarketBuy':             return `Bought ${entry.Count}x ${entry.Type}`
    case 'MarketSell':            return `Sold ${entry.Count}x ${entry.Type}`
    case 'SellExplorationData':   return `Sold exploration data — ${entry.TotalEarnings?.toLocaleString('en-US')} CR`
    case 'Bounty':                return `Bounty claimed — ${entry.TotalReward?.toLocaleString('en-US')} CR`
    case 'Died':                  return 'Destroyed'
    case 'HullDamage':            return `Hull damage — ${(entry.Health * 100).toFixed(1)}% remaining`
    case 'CarrierStats':          return `Carrier status — <strong>${entry.Name || '---'}</strong> [${entry.Callsign || '---'}]`
    case 'CarrierJump':           return `Carrier jumped to <strong>${entry.StarSystem}</strong>`
    case 'CarrierJumpRequest':    return `Carrier jump requested to <strong>${entry.SystemName}</strong>`
    case 'CarrierJumpCancelled':  return 'Carrier jump cancelled'
    case 'CarrierDockingPermission': return `Docking access set to <strong>${entry.DockingAccess}</strong>`
    case 'CarrierDepositFuel':    return `Deposited ${entry.Amount} t tritium`
    case 'CarrierFinance':        return `Carrier balance — ${entry.CarrierBalance?.toLocaleString('en-US')} CR`
    default:                      return entry.event
  }
}

const journal = useJournalStore()
const cardBody = ref(null)
const log = ref([])
let seenCount = 0

watch(
  () => journal.events.length,
  async (len) => {
    const newEvents = journal.events.slice(seenCount)
    seenCount = len
    for (const evt of newEvents) {
      if (LOGGED_EVENTS.has(evt.event)) {
        log.value.push({ ...evt, summary: summarize(evt), typeInfo: getEventType(evt.event) })
      }
    }
    await nextTick()
    if (cardBody.value) cardBody.value.scrollTop = cardBody.value.scrollHeight
  }
)

watch(
  () => journal.activeCmdr,
  () => { log.value = []; seenCount = 0 }
)
</script>

<template>
  <div class="card fh-card">
    <div class="card-header">
      <span class="card-title">Event Log</span>
      <span class="card-badge">{{ log.length }} events</span>
    </div>
    <div class="card-body" ref="cardBody">
      <ul class="event-log">
        <li v-for="(evt, idx) in log" :key="idx">
          <span class="event-timestamp">{{ formatTimestamp(evt.timestamp) }}</span>
          <span class="event-message">
            <span class="event-type" :class="evt.typeInfo.css">{{ evt.typeInfo.label }}</span>
            <span v-html="evt.summary"></span>
          </span>
        </li>
      </ul>
    </div>
  </div>
</template>
