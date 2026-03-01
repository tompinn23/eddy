<script setup>
import { computed } from 'vue'
import { useJournalStore } from '../stores/journals.ts'

const journals = useJournalStore()
const cmdrNames = computed(() => journals.cmdrNames)

const statusLabel = {
  offline:  'Offline',
  idle:     'Idle',
  watching: 'Watching',
  error:    'Error',
}
</script>

<template>
  <footer class="status-bar">
    <div class="status-segment">
      <div
        class="status-dot"
        :class="{
          error:  journals.status === 'error' || journals.status === 'offline',
          active: journals.status === 'watching',
        }"
      ></div>
      <span class="status-label">Status</span>
      <span class="status-value">{{ statusLabel[journals.status] }}</span>
    </div>

    <div v-if="cmdrNames.length > 1" class="status-segment">
      <span class="status-label">CMDR</span>
      <div class="dashboard-tabs">
        <button
          v-for="name in cmdrNames"
          :key="name"
          class="dashboard-tab"
          :class="{ active: journals.cmdr === name }"
          @click="journals.setActiveCmdr(name)"
        >
          {{ name }}
        </button>
      </div>
    </div>
    <div v-else class="status-segment">
      <span class="status-label">CMDR</span>
      <span class="status-value">{{ journals.cmdr }}</span>
    </div>

    <div class="status-segment">
      <span class="status-label">Ship</span>
      <span class="status-value">{{ journals.ship }}</span>
    </div>
    <div class="status-segment">
      <span class="status-label">System</span>
      <span class="status-value">{{ journals.system }}</span>
    </div>
    <div class="status-segment">
      <span class="status-label">Events</span>
      <span class="status-value">{{ journals.events.length }}</span>
    </div>
  </footer>
</template>
