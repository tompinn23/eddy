<script setup>
import { computed } from 'vue'
import { useJournalStore } from '../../stores/journals.ts'

const journal = useJournalStore()
const formattedCredits = computed(() =>
  typeof journal.credits === 'number' ? journal.credits.toLocaleString('en-US') + ' CR' : '---'
)
</script>

<template>
  <div class="card">
    <div class="card-header">
      <span class="card-title">Finances</span>
    </div>
    <div class="card-body">
      <div class="data-grid">
        <div class="data-cell">
          <div class="data-label">Credits</div>
          <div class="data-value accent-gold">{{ formattedCredits }}</div>
        </div>
      </div>
    </div>
  </div>
</template>