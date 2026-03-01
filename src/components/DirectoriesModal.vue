<script setup lang="ts">
import {onMounted, ref} from 'vue'
import {useJournalStore} from "../stores/journals.ts";

import {Commander, get_journals, link_capi} from "../ipc.ts";

const emit = defineEmits(['close'])

const journal = useJournalStore()


const statusLabel = {
  idle: 'Idle',
  watching: 'Watching',
  error: 'Error',
}

const getCapiButtonText = (cmdr: Commander) => {
  if (linking.value === cmdr.id) return 'Linking...'

  const labels = {
    'Expired': 'Re-link CAPI',
    'Unlinked': 'Link CAPI',
    'Linked': 'Linked',
  }

  return labels[cmdr.capi_link] ?? 'Link CAPI'
}

let directories = ref<Array<Commander>>([]);

onMounted(async () => {
  directories.value = await get_journals();
});

async function loadAnother() {
  await journal.loadJournal();
  directories.value = await get_journals();
}

const linking = ref<string | null>(null);

async function linkCapi(cmdr: Commander) {
  linking.value = cmdr.id;
  try {
    console.log(await link_capi(cmdr.id));
    directories.value = await get_journals();
    console.log(directories.value)
  } finally {
    linking.value = null;
  }
}

</script>

<template>
  <Teleport to="body">
    <div class="modal-overlay" @click.self="emit('close')">
      <div class="modal">
        <div class="modal-header">
          <span class="modal-title">Watched Directories</span>
          <button class="modal-close" @click="emit('close')">×</button>
        </div>

        <div class="modal-body">
          <div v-if="directories.length === 0" class="modal-empty">
            No directories loaded yet.
          </div>
          <div
            v-for="cmdr in directories"
            class="dir-row"
          >
            <div class="dir-cmdr">{{ cmdr.name ?? '---'}}</div>
            <div class="dir-path">{{ cmdr.journal_dir }}</div>
            <button
                class="dir-capi-btn"
                :class="{'dir-capi-btn-linked': cmdr.capi_link === 'Linked'}"
                :disabled="linking === cmdr.id || cmdr.capi_link === 'Linked'"
                @click="linkCapi(cmdr)"
            >{{ getCapiButtonText(cmdr) }}</button>
          </div>
        </div>

        <div class="modal-footer">
          <button @click="loadAnother">+ Load Another</button>
        </div>
      </div>
    </div>
  </Teleport>
</template>
