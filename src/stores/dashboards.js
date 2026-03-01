import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

export const useDashboardStore = defineStore('dashboards', () => {
  const dashboards = ref([
    {
      id: 'overview',
      name: 'Overview',
      columns: [
        { flex: 2, cards: ['EventLog'] },
        { flex: 1, cards: ['FleetCarrier', 'Finances'] },
      ],
    }
  ])

  const activeDashboardId = ref('overview')

  const activeDashboard = computed(
    () => dashboards.value.find((d) => d.id === activeDashboardId.value) ?? dashboards.value[0]
  )

  function setActive(id) {
    activeDashboardId.value = id
  }

  return { dashboards, activeDashboardId, activeDashboard, setActive }
})