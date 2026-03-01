<script setup>
import { useDashboardStore } from '../stores/dashboards.js'
import EventLogCard from './cards/EventLogCard.vue'
import FleetCarrierCard from './cards/FleetCarrierCard.vue'
import FinancesCard from './cards/FinancesCard.vue'

const layout = {
  id: 'overview',
  name: 'Overview',
  columns: [
    { flex: 2, cards: ['EventLog'] },
    { flex: 1, cards: ['FleetCarrier', 'Finances'] },
  ],
};

const cardComponents = {
  EventLog: EventLogCard,
  FleetCarrier: FleetCarrierCard,
  Finances: FinancesCard,
}
</script>

<template>
  <div class="dashboard">
    <div
      v-for="(col, colIdx) in layout.columns"
      :key="colIdx"
      class="dashboard-column"
      :style="{ flex: col.flex }"
    >
      <component
        v-for="cardType in col.cards"
        :key="cardType"
        :is="cardComponents[cardType]"
      />
    </div>
  </div>
</template>