// Util jadwal — dipakai kartu Jadwal di Dashboard dan halaman Jadwal
import { BULAN_PENDEK, addDaysISO, toISO, todayISO } from './date.js';

const HARI = ['Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab'];

// Kunci urut "YYYY-MM-DD HH:MM" (format tanggal & jam sudah tervalidasi backend)
export function whenKey(s) {
  return `${s.tanggal} ${s.jam}`;
}

export function nowKey() {
  const d = new Date();
  const hh = String(d.getHours()).padStart(2, '0');
  const mm = String(d.getMinutes()).padStart(2, '0');
  return `${toISO(d)} ${hh}:${mm}`;
}

export function sortSchedules(list) {
  return [...list].sort((a, b) => whenKey(a).localeCompare(whenKey(b)) || a.id - b.id);
}

// Jadwal tanpa jam dianggap berlangsung sepanjang hari (baru lewat setelah harinya berganti)
export function isPast(s, now = nowKey()) {
  if (!s.jam) return s.tanggal < now.slice(0, 10);
  return whenKey(s) < now;
}

// Urut mulai dari jadwal terdekat yang belum lewat; jadwal lama diputar ke belakang
export function orderSchedules(list) {
  const sorted = sortSchedules(list);
  const now = nowKey();
  const first = sorted.findIndex((s) => !isPast(s, now));
  const start = first >= 0 ? first : 0;
  return [...sorted.slice(start), ...sorted.slice(0, start)];
}

// "Sen, 28 Des 2026"
export function prettyDate(iso) {
  const [y, m, d] = iso.split('-').map(Number);
  const dt = new Date(y, m - 1, d);
  return `${HARI[dt.getDay()]}, ${d} ${BULAN_PENDEK[m - 1]} ${y}`;
}

// Label singkat: "Hari ini" / "Besok" / "Sudah lewat" / ''
export function relativeLabel(s, now = nowKey()) {
  if (isPast(s, now)) return 'Sudah lewat';
  const today = todayISO();
  if (s.tanggal === today) return 'Hari ini';
  if (s.tanggal === addDaysISO(today, 1)) return 'Besok';
  return '';
}

export function dayParts(iso) {
  const [, m, d] = iso.split('-').map(Number);
  return { day: d, month: BULAN_PENDEK[m - 1] };
}
