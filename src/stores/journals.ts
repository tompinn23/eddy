import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { Channel, invoke } from '@tauri-apps/api/core'
import {get_journals} from "../ipc.ts";


interface JournalData {
  id: string
  state: any,
  events: any[]
  watching: 'watching' | 'offline'
}


export const useJournalStore = defineStore('journals', () => {
  const journals = ref<Record<string, JournalData>>({})
  const activeCmdr = ref<string>("")

  const cmdrNames = computed(() =>
    Object.values(journals.value).map(j => j.state?.cmdr).filter(Boolean)
  )

  const active   = computed(() => activeCmdr.value !== "" ? journals.value[activeCmdr.value] : null)
  const status   = computed(() => active.value?.watching ?? 'offline')
  const events   = computed(() => active.value?.events ?? [])
  const cmdr     = computed(() => active.value?.state?.cmdr ?? '---')
  const system   = computed(() => active.value?.state?.system_name ?? '---')
  const ship     = computed(() => active.value?.state?.ship_type ?? '---')
  const credits  = computed(() => active.value?.state?.credits ?? 0)

  async function initialize() {
    const journals = await get_journals();
    console.log(journals)
    for (const journal of journals) {
      await setupListener(journal.id);
    }
  }

  async function setupListener(id: string) {
    const channel = new Channel()
    channel.onmessage = (message: any) => {
      const [state, event] = message

      if (!journals.value[id]) {
        journals.value[id] = {
          id: id,
          state,
          events: [],
          watching: 'watching',
        }
      }

      if (activeCmdr.value === "") {
        activeCmdr.value = id
        console.log("activating: {}", id)
      }


      journals.value[id].state = state
      if (event.event === 'Shutdown') {
        journals.value[id].watching = 'offline'
      }
      journals.value[id].events.push(event)
    }

    await invoke('listen_journal', { id: id, onEvent: channel })
  }

  async function loadJournal() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Select Elite Dangerous Journal Directory',
    })

    if (!selected) return null

    // First add the directory and get the ID back
    const journalId = await invoke<string>('add_journal', { path: selected })

    await setupListener(journalId, selected);
  }

  return {
    journals,
    activeCmdr,
    cmdrNames,
    active,
    status,
    events,
    cmdr,
    system,
    ship,
    credits,
    initialize,
    loadJournal,
  }
})
