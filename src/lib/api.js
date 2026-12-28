// Klien API ke backend Rust (Tauri command + SQLite lokal di folder penyimpanan)
import { invoke } from '@tauri-apps/api/core';

async function call(cmd, args) {
  try {
    return await invoke(cmd, args);
  } catch (err) {
    throw new Error(typeof err === 'string' ? err : err?.message || 'Kesalahan tidak diketahui.');
  }
}

export const api = {
  // Daftar entri terbaru di atas (pengurutan juga dilakukan backend)
  list: () => call('list_entries'),
  // Tambah entri baru
  create: (data) => call('create_entry', { data }),
  // Ubah entri berdasarkan id
  update: (id, data) => call('update_entry', { id, data }),
  // Hapus entri berdasarkan id
  remove: (id) => call('delete_entry', { id }),
  // Kelompok belajar: daftar + jumlah entri, tambah, hapus
  groups: {
    list: () => call('list_groups'),
    create: (data) => call('create_group', { data }),
    remove: (id) => call('delete_group', { id }),
  },
  // Draw belajar: daftar ringkas (label + judul), buka kanvas, simpan, ubah, hapus
  drawings: {
    list: (entryId) => call('list_drawings', { entryId: entryId ?? null }),
    get: (id) => call('get_drawing', { id }),
    create: (data) => call('create_drawing', { data }),
    update: (id, data) => call('update_drawing', { id, data }),
    remove: (id) => call('delete_drawing', { id }),
  },
  // Jadwal: daftar (urut tanggal & jam), tambah, ubah, hapus, centang selesai
  schedules: {
    list: () => call('list_schedules'),
    create: (data) => call('create_schedule', { data }),
    update: (id, data) => call('update_schedule', { id, data }),
    remove: (id) => call('delete_schedule', { id }),
    setDone: (id, selesai) => call('set_schedule_done', { id, selesai }),
  },
  // Checklist proyek: daftar (dengan poin), tambah, hapus, poin, reset centang
  checklists: {
    list: () => call('list_checklists'),
    create: (data) => call('create_checklist', { data }),
    remove: (id) => call('delete_checklist', { id }),
    addItem: (id, data) => call('add_checklist_item', { id, data }),
    updateItem: (itemId, data) => call('update_checklist_item', { id: itemId, data }),
    removeItem: (itemId) => call('remove_checklist_item', { id: itemId }),
    reset: (id) => call('reset_checklist', { id }),
  },
  // Library referensi: daftar, tambah, ubah, hapus + kelompoknya
  resources: {
    list: () => call('list_resources'),
    create: (data) => call('create_resource', { data }),
    update: (id, data) => call('update_resource', { id, data }),
    remove: (id) => call('delete_resource', { id }),
  },
  resourceGroups: {
    list: () => call('list_resource_groups'),
    create: (data) => call('create_resource_group', { data }),
    remove: (id) => call('delete_resource_group', { id }),
  },
  // Pengaturan folder penyimpanan database SQLite
  settings: {
    get: () => call('get_settings'),
    chooseDataDir: () => call('choose_data_dir'),
  },
};
