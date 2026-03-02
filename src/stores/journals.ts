import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { type Commander, type GameState, type JournalEvent, get_journals, add_journal, listen_journal } from '../ipc.ts'

interface JournalData {
  id: string
  state: GameState
  events: JournalEvent[]
  watching: 'watching' | 'offline'
}

export const useJournalStore = defineStore('journals', () => {
  const commanders = ref<Commander[]>([])
  const journals = ref<Record<string, JournalData>>({})
  const activeCmdr = ref<string>('')

  const active   = computed(() => activeCmdr.value !== '' ? journals.value[activeCmdr.value] : null)
  const status   = computed(() => active.value?.watching ?? 'offline')
  const events   = computed(() => active.value?.events ?? [])
  const cmdr     = computed(() => active.value?.state.cmdr ?? '---')
  const system   = computed(() => active.value?.state.system_name ?? '---')
  const ship     = computed(() => active.value?.state.ship_type ?? '---')
  const credits  = computed(() => active.value?.state.credits ?? 0)

  async function initialize() {
    commanders.value = await get_journals()
    for (const cmdr of commanders.value) {
      await setupListener(cmdr.id)
    }
  }

  async function setupListener(id: string) {
    await listen_journal(id, (state, event) => {
      if (!journals.value[id]) {
        journals.value[id] = { id, state, events: [], watching: 'watching' }
      }

      if (activeCmdr.value === '') {
        activeCmdr.value = id
      }

      const journal = journals.value[id]

      if (event.event === 'Empty') {
        journal.watching = 'offline'
      } else if (journal.watching === 'offline') {
        journal.watching = 'watching'
      }

      journal.state = state

      if (event.event === 'Shutdown') {
        journal.watching = 'offline'
      }

      journal.events.push(event)
    })
  }

  async function loadJournal() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Select Elite Dangerous Journal Directory',
    })

    if (!selected) return

    const id = await add_journal(selected)
    commanders.value = await get_journals()
    await setupListener(id)
  }

  async function refreshCommanders() {
    commanders.value = await get_journals()
  }

  function setActiveCmdr(id: string) {
    activeCmdr.value = id
  }

  return {
    commanders,
    journals,
    activeCmdr,
    active,
    status,
    events,
    cmdr,
    system,
    ship,
    credits,
    initialize,
    loadJournal,
    refreshCommanders,
    setActiveCmdr,
  }
})