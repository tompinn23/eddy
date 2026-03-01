<script setup>
import { ref, watch } from 'vue'
import { useJournalStore } from '../../stores/journals.ts'

const FC_FUEL_CAPACITY = 1000

const journal = useJournalStore()

const fc = ref({ name: '---', callsign: '---', system: '---', balance: 0, fuel: 0, dockingAccess: '---' })
const fcFuelPct = ref(0)

function formatCredits(n) {
  if (typeof n !== 'number') return '---'
  return n.toLocaleString('en-US') + ' CR'
}

let seenCount = 0

watch(
  () => journal.events.length,
  (len) => {
    const newEvents = journal.events.slice(seenCount)
    seenCount = len
    for (const evt of newEvents) {
      switch (evt.event) {
        case 'CarrierStats':
          fc.value = {
            name:          evt.Name          || fc.value.name,
            callsign:      evt.Callsign      || fc.value.callsign,
            system:        evt.StarSystem    || fc.value.system,
            balance:       evt.CarrierBalance ?? fc.value.balance,
            fuel:          evt.FuelLevel     ?? fc.value.fuel,
            dockingAccess: evt.DockingAccess || fc.value.dockingAccess,
          }
          break
        case 'CarrierJump':
          fc.value = { ...fc.value, system: evt.StarSystem || fc.value.system }
          break
        case 'CarrierDockingPermission':
          fc.value = { ...fc.value, dockingAccess: evt.DockingAccess || fc.value.dockingAccess }
          break
        case 'CarrierDepositFuel':
          fc.value = { ...fc.value, fuel: Math.min(fc.value.fuel + (evt.Amount || 0), FC_FUEL_CAPACITY) }
          break
        case 'CarrierFinance':
          fc.value = { ...fc.value, balance: evt.CarrierBalance ?? fc.value.balance }
          break
      }
    }
    fcFuelPct.value = (fc.value.fuel / FC_FUEL_CAPACITY) * 100
  }
)

watch(
  () => journal.activeCmdr,
  () => {
    fc.value = { name: '---', callsign: '---', system: '---', balance: 0, fuel: 0, dockingAccess: '---' }
    fcFuelPct.value = 0
    seenCount = 0
  }
)
</script>

<template>
  <div class="card">
    <div class="card-header">
      <span class="card-title">Fleet Carrier</span>
      <span class="card-badge">{{ fc.dockingAccess }}</span>
    </div>
    <div class="card-body">
      <div class="data-grid">
        <div class="data-cell">
          <div class="data-label">Name</div>
          <div class="data-value accent-gold">{{ fc.name }}</div>
        </div>
        <div class="data-cell">
          <div class="data-label">Callsign</div>
          <div class="data-value">{{ fc.callsign }}</div>
        </div>
      </div>
      <div class="data-grid">
        <div class="data-cell">
          <div class="data-label">System</div>
          <div class="data-value accent-blue">{{ fc.system }}</div>
        </div>
        <div class="data-cell">
          <div class="data-label">Balance</div>
          <div class="data-value accent-gold">{{ formatCredits(fc.balance) }}</div>
        </div>
      </div>
      <div class="data-cell">
        <div class="data-label">Fuel</div>
        <div class="data-value accent-blue">{{ fc.fuel }} t</div>
        <div class="fuel-bar-track">
          <div class="fuel-bar-fill" :style="{ width: fcFuelPct + '%' }"></div>
        </div>
      </div>
    </div>
  </div>
</template>
