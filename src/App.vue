<script setup>
import AppHeader from './components/AppHeader.vue'
import DashboardView from './components/DashboardView.vue'
import StatusBar from './components/StatusBar.vue'
import {useJournalStore} from "./stores/journals.ts";
import {onMounted} from "vue";

const journals = useJournalStore();

onMounted(async () =>  {
  await journals.initialize();
})

</script>

<template>
  <div class="app-shell">
    <AppHeader />
    <DashboardView />
    <StatusBar />
  </div>
</template>