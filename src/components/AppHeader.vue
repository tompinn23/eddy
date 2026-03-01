<script setup>
import { ref } from 'vue'
import DirectoriesModal from './DirectoriesModal.vue'

const showModal = ref(false)
</script>

<template>
  <header class="app-header">
    <div class="app-logo">EDD <span class="logo-accent">//</span> Dashboard</div>
    <div class="header-controls">
      <button @click="showModal = true">Directories</button>
    </div>
  </header>
  <DirectoriesModal v-if="showModal" @close="showModal = false" />
</template>
