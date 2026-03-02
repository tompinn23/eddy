<script setup>
import { ref } from 'vue'
import { useJournalStore } from '../stores/journals.ts'

const journals = useJournalStore()

const statusLabel = {
  offline:  'Offline',
  idle:     'Idle',
  watching: 'Watching',
  error:    'Error',
}

const cmdrOpen = ref(false)

function selectCmdr(id) {
  journals.setActiveCmdr(id)
  cmdrOpen.value = false
}
</script>
<style scoped>
  .cmdr-name {
    flex-grow: 1;
    text-align: left;
  }
</style>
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

    <div class="status-segment">
      <span class="status-label">CMDR</span>
      <div class="cmdr-dropdown">
        <div class="cmdr-dropdown-sizer" aria-hidden="true">
          <span v-for="entry in journals.commanders" :key="entry.id">{{ entry.name }}</span>
        </div>
        <button
          class="cmdr-dropdown-btn"
          :disabled="journals.commanders.length <= 1"
          @click="cmdrOpen = !cmdrOpen"
          @blur="cmdrOpen = false"
        ><span class="cmdr-name">{{ journals.commanders.find(c => c.id === journals.activeCmdr)?.name ?? '---' }}</span><span v-if="journals.commanders.length > 1" class="cmdr-caret">▾</span></button>
        <div class="cmdr-dropdown-menu" v-show="cmdrOpen">
          <button
            v-for="entry in journals.commanders"
            :key="entry.id"
            class="cmdr-dropdown-item"
            :class="{ active: journals.activeCmdr === entry.id }"
            @mousedown.prevent="selectCmdr(entry.id)"
          >{{ entry.name }}</button>
        </div>
      </div>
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