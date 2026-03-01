import {invoke} from "@tauri-apps/api/core";

export interface Commander {
    id: string,
    name: string | null,
    journal_dir: string,
    capi_link: 'Linked' | 'Expired' | 'Unlinked',
}

export async function get_journals(): Promise<Array<Commander>> {
    return await invoke<Array<Commander>>('retrieve_journals');
}

export async function link_capi(id: string): Promise<void> {
    return await invoke('link_capi', { id });
}