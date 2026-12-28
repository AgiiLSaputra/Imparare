// Halaman Jadwal — tempat menambah, mengubah, dan menghapus jadwal
// (seminar online, kelas, deadline). Jadwal yang tersimpan tampil sebagai
// tumpukan kartu di Dashboard.
import { useMemo, useState } from 'react';
import { todayISO } from '../lib/date.js';
import {
  dayParts,
  isPast,
  nowKey,
  orderSchedules,
  prettyDate,
  relativeLabel,
} from '../lib/schedule.js';
import { CalendarIcon, CheckIcon, PencilIcon, TrashIcon } from './icons.jsx';
import ConfirmDialog from './ConfirmDialog.jsx';
import Reveal from './Reveal.jsx';
import ParticleBook from './ParticleBook.jsx';

const formKosong = () => ({ judul: '', tanggal: todayISO(), jam: '' });

export default function JadwalPage({
  schedules = [],
  loading = false,
  onCreate,
  onUpdate,
  onDelete,
  onSetDone,
}) {
  const [form, setForm] = useState(formKosong);
  const [editingId, setEditingId] = useState(null);
  const [saving, setSaving] = useState(false);
  const [busyDone, setBusyDone] = useState(null);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [deleteTarget, setDeleteTarget] = useState(null);

  const ordered = useMemo(() => orderSchedules(schedules), [schedules]);
  const now = nowKey();
  const nextUp = ordered.find((s) => !isPast(s, now) && !s.selesai) || null;
  const total = schedules.length;

  const toggleDone = async (s) => {
    if (busyDone !== null) return;
    setBusyDone(s.id);
    setError('');
    setNotice('');
    try {
      await onSetDone(s.id, !s.selesai);
    } catch (err) {
      setError(err.message);
    } finally {
      setBusyDone(null);
    }
  };

  const setField = (key) => (ev) => {
    setForm((f) => ({ ...f, [key]: ev.target.value }));
    setNotice('');
  };

  const resetForm = () => {
    setForm(formKosong());
    setEditingId(null);
    setError('');
  };

  const submit = async (ev) => {
    ev.preventDefault();
    if (saving) return;
    const judul = form.judul.trim();
    if (!judul) {
      setError('Isi nama kegiatannya dulu — misal “Seminar online”.');
      return;
    }
    if (!form.tanggal) {
      setError('Pilih tanggal jadwalnya.');
      return;
    }
    setSaving(true);
    setError('');
    setNotice('');
    try {
      const payload = { judul, tanggal: form.tanggal, jam: form.jam };
      if (editingId) {
        await onUpdate(editingId, payload);
        setEditingId(null);
        setForm(formKosong());
        setNotice('Perubahan jadwal disimpan.');
      } else {
        await onCreate(payload);
        setForm(formKosong());
        setNotice('Jadwal ditambahkan ke Dashboard.');
      }
    } catch (err) {
      setError(err.message);
    } finally {
      setSaving(false);
    }
  };

  const startEdit = (s) => {
    setEditingId(s.id);
    setForm({ judul: s.judul, tanggal: s.tanggal, jam: s.jam });
    setError('');
    setNotice('');
  };

  const confirmDelete = async () => {
    const target = deleteTarget;
    if (!target) return;
    try {
      await onDelete(target.id);
      if (editingId === target.id) resetForm();
      setError('');
      setNotice('Jadwal dihapus.');
    } catch (err) {
      setError(err.message);
    } finally {
      setDeleteTarget(null);
    }
  };

  return (
    <main className="flex-1 flex flex-col min-w-0 relative z-10">
      {/* Hero: judul + karakter */}
      <Reveal className="relative w-full overflow-hidden rounded-[24px] md:rounded-[26px] bg-gradient-to-r from-[#F8F8FB] via-white to-[#F2F3F8] p-5 md:p-7 shadow-[0_4px_16px_rgba(17,17,22,0.02)]">
        <div className="absolute -right-2 -bottom-2 w-28 h-32 md:w-44 md:h-44 opacity-85 z-0">
          <ParticleBook className="w-full h-full" />
        </div>
        <div className="relative z-10 flex flex-col max-w-[70%] md:max-w-[62%]">
          <div className="flex flex-col items-start gap-1">
            <span className="text-[26px] md:text-[34px] font-extrabold text-[#111116] tracking-tight leading-tight">
              Jadwal
            </span>
            <div className="px-2.5 py-0.5 rounded-full bg-[#F3F3F4] shadow-[inset_0_0_0_1px_rgba(216,217,224,0.7)] flex items-center">
              <span className="text-sm font-semibold text-[#111116]">agenda belajar</span>
            </div>
          </div>
          <p className="text-xs md:text-sm text-[#777985] mt-2 leading-relaxed">
            Catat seminar online, kelas, atau deadline belajarmu di sini. Semua jadwal tampil
            sebagai kartu bertumpuk di Dashboard.
          </p>
        </div>
      </Reveal>

      <div className="mt-4 grid gap-4 lg:grid-cols-[minmax(0,1fr)_300px] lg:items-start">
        {/* Form tambah / ubah jadwal */}
        <div className="min-w-0 lg:col-start-1 lg:row-start-1">
          <Reveal
            className="bg-white border border-[#EDEEF4] rounded-[22px] p-5 shadow-[0_8px_30px_rgba(0,0,0,0.03)]"
            delay={60}
          >
            <div className="flex items-center gap-2">
              <h2 className="text-sm font-bold text-charcoal">
                {editingId ? 'Ubah jadwal' : 'Tambah jadwal'}
              </h2>
              <span className="border border-pillborder rounded-full px-2.5 py-0.5 text-[11px] text-charcoal font-semibold bg-white">
                {editingId ? 'ubah' : 'baru'}
              </span>
            </div>

            <form onSubmit={submit} className="mt-3 flex flex-col gap-2.5">
              <div>
                <label
                  htmlFor="jadwal-judul"
                  className="block text-[11px] font-bold text-charcoal mb-1.5"
                >
                  Nama kegiatan
                </label>
                <input
                  id="jadwal-judul"
                  type="text"
                  value={form.judul}
                  onChange={setField('judul')}
                  placeholder="Misal: Seminar online"
                  autoComplete="off"
                  maxLength={200}
                  className="w-full bg-[#F8F8FB] border border-[#D8D9E0] rounded-full px-4 py-2.5 text-xs text-[#111116] placeholder-[#777985] font-medium outline-none focus:ring-2 focus:ring-onyx/20"
                />
              </div>

              <div className="grid gap-2.5 sm:grid-cols-2">
                <div>
                  <label
                    htmlFor="jadwal-tanggal"
                    className="block text-[11px] font-bold text-charcoal mb-1.5"
                  >
                    Tanggal
                  </label>
                  <input
                    id="jadwal-tanggal"
                    type="date"
                    value={form.tanggal}
                    onChange={setField('tanggal')}
                    className="w-full bg-[#F8F8FB] border border-[#D8D9E0] rounded-full px-4 py-2.5 text-xs text-[#111116] font-medium outline-none focus:ring-2 focus:ring-onyx/20"
                  />
                </div>
                <div>
                  <label
                    htmlFor="jadwal-jam"
                    className="block text-[11px] font-bold text-charcoal mb-1.5"
                  >
                    Jam <span className="font-medium text-muted">(opsional)</span>
                  </label>
                  <input
                    id="jadwal-jam"
                    type="time"
                    value={form.jam}
                    onChange={setField('jam')}
                    className="w-full bg-[#F8F8FB] border border-[#D8D9E0] rounded-full px-4 py-2.5 text-xs text-[#111116] font-medium outline-none focus:ring-2 focus:ring-onyx/20"
                  />
                </div>
              </div>

              {error && (
                <p
                  role="alert"
                  className="text-[11px] text-[#8A4B16] bg-[#FFF4EC] border border-[#F5D3B8] rounded-2xl px-3.5 py-2 font-medium"
                >
                  {error}
                </p>
              )}
              {notice && (
                <p
                  role="status"
                  className="text-[11px] text-[#376A0E] bg-[#F1FAE8] border border-[#CDE8B5] rounded-2xl px-3.5 py-2 font-medium"
                >
                  {notice}
                </p>
              )}

              <div className="flex items-center gap-2 pt-0.5">
                {editingId && (
                  <button
                    type="button"
                    onClick={resetForm}
                    className="h-9 px-4 rounded-full border border-[#D8D9E0] bg-white text-[11px] font-semibold text-charcoal hover:bg-[#F2F3F8] transition-colors active:scale-95"
                  >
                    Batal
                  </button>
                )}
                <button
                  type="submit"
                  disabled={saving}
                  className="ml-auto h-9 px-4 rounded-full bg-[#B8F58A] hover:bg-[#a9f074] disabled:opacity-60 text-[11px] font-bold text-[#111116] transition-transform active:scale-95"
                >
                  {saving
                    ? 'Menyimpan…'
                    : editingId
                      ? 'Simpan perubahan'
                      : '+ Tambah jadwal'}
                </button>
              </div>
            </form>
          </Reveal>
        </div>

        {/* Rail kanan: ringkasan + tips */}
        <aside className="flex flex-col gap-4 min-w-0 lg:col-start-2 lg:row-start-1 lg:row-span-2 lg:sticky lg:top-6 lg:self-start">
          <Reveal
            className="rounded-[22px] bg-[#F8F8FB] border border-[#D8D9E0]/60 p-5"
            delay={120}
          >
            <div className="flex items-center gap-2">
              <h2 className="text-sm font-bold text-charcoal">Ringkasan</h2>
              <span className="ml-auto border border-pillborder rounded-full px-2.5 py-0.5 text-[11px] text-charcoal font-semibold bg-white">
                {total} jadwal
              </span>
            </div>
            <div className="mt-3">
              <div className="text-xs text-muted font-medium">Total jadwal</div>
              <div className="text-3xl font-extrabold text-charcoal tracking-tight mt-1">
                {total}
              </div>
            </div>
            <div className="border-t border-[#E4E6ED] my-3.5" />
            <div className="text-xs text-muted font-medium">Jadwal terdekat</div>
            {nextUp ? (
              <div className="mt-2 rounded-2xl bg-white border border-[#E8E9F0] p-3.5">
                <div className="flex flex-wrap items-center gap-1.5">
                  <span className="text-xs font-semibold text-charcoal break-words">
                    {nextUp.judul}
                  </span>
                  {relativeLabel(nextUp, now) && (
                    <span className="rounded-full bg-[#B8F58A] text-[#080812] px-2 py-0.5 text-[10px] font-bold">
                      {relativeLabel(nextUp, now)}
                    </span>
                  )}
                </div>
                <div className="text-[11px] text-muted mt-1">
                  {prettyDate(nextUp.tanggal)}
                  {nextUp.jam ? ` · ${nextUp.jam}` : ' · sepanjang hari'}
                </div>
              </div>
            ) : (
              <p className="text-xs text-muted mt-2 leading-relaxed">
                Belum ada jadwal mendatang. Tambahkan lewat form di samping.
              </p>
            )}
          </Reveal>

          <Reveal
            className="rounded-[20px] bg-gradient-to-r from-[#E9F7DC]/70 to-[#E4E1F0]/30 p-3.5 flex items-start gap-3"
            delay={180}
          >
            <div className="w-8 h-8 rounded-full bg-white flex items-center justify-center shrink-0 shadow-sm text-[#376A0E]">
              <CalendarIcon className="w-4 h-4" />
            </div>
            <div className="flex flex-col min-w-0">
              <span className="text-xs font-semibold text-[#111116]">Tampil sebagai kartu di Dashboard</span>
              <span className="text-xs text-[#777985] mt-0.5 leading-relaxed">
                Klik kartu paling depan di Dashboard untuk memutar ke jadwal berikutnya.
              </span>
            </div>
          </Reveal>
        </aside>

        {/* Daftar semua jadwal */}
        <div className="min-w-0 lg:col-start-1 lg:row-start-2">
          <Reveal
            className="bg-white border border-[#EDEEF4] rounded-[22px] p-5 shadow-[0_8px_30px_rgba(0,0,0,0.03)]"
            delay={120}
          >
            <div className="flex items-center gap-2">
              <h2 className="text-sm font-bold text-charcoal">Semua jadwal</h2>
              <span className="ml-auto border border-pillborder rounded-full px-2.5 py-0.5 text-[11px] text-charcoal font-semibold bg-white">
                {ordered.length} jadwal
              </span>
            </div>

            {loading ? (
              <p className="text-xs text-muted mt-3 italic">Memuat jadwal…</p>
            ) : ordered.length === 0 ? (
              <div className="mt-3 rounded-2xl border border-dashed border-[#D8D9E0] bg-[#F8F8FB] px-4 py-5">
                <p className="text-xs font-bold text-charcoal">Belum ada jadwal</p>
                <p className="text-xs text-muted mt-1 leading-relaxed">
                  Catat seminar online, kelas, atau deadline belajarmu lewat form di atas. Nanti
                  tampil sebagai kartu di Dashboard.
                </p>
              </div>
            ) : (
              <ul className="mt-3 flex flex-col gap-2">
                {ordered.map((s) => {
                  const { day, month } = dayParts(s.tanggal);
                  const rel = relativeLabel(s, now);
                  const sudahLewat = rel === 'Sudah lewat';
                  const active = editingId === s.id;
                  return (
                    <li
                      key={s.id}
                      className={`flex items-center gap-3 rounded-2xl border px-3.5 py-3 transition-colors ${
                        active
                          ? 'border-[#080812] bg-[#F8F8FB]'
                          : 'border-[#EDEEF4] bg-[#F8F8FB]'
                      }`}
                    >
                      <button
                        type="button"
                        onClick={() => toggleDone(s)}
                        disabled={busyDone === s.id}
                        aria-pressed={Boolean(s.selesai)}
                        aria-label={
                          s.selesai
                            ? `Batalkan selesai untuk ${s.judul}`
                            : `Tandai selesai untuk ${s.judul}`
                        }
                        title={s.selesai ? 'Batalkan selesai' : 'Tandai selesai'}
                        className={`shrink-0 w-8 h-8 rounded-full border flex items-center justify-center transition-colors active:scale-95 disabled:opacity-60 ${
                          s.selesai
                            ? 'bg-[#16A34A] border-[#16A34A] text-white'
                            : 'bg-white border-[#D8D9E0] text-[#B4B6C2] hover:text-charcoal hover:border-[#080812]'
                        }`}
                      >
                        <CheckIcon className="w-4 h-4" />
                      </button>

                      <span
                        className={`shrink-0 w-12 text-center rounded-xl bg-white border py-1.5 ${
                          active ? 'border-[#080812]' : 'border-[#D8D9E0]'
                        }`}
                      >
                        <span className="block text-base font-extrabold leading-none text-charcoal tabular-nums">
                          {day}
                        </span>
                        <span className="block text-[9px] font-semibold uppercase text-[#5B5D6B] mt-1">
                          {month}
                        </span>
                      </span>

                      <span className="min-w-0 flex-1">
                        <span className="flex flex-wrap items-center gap-1.5">
                          <span className="text-xs font-semibold text-charcoal break-words">
                            {s.judul}
                          </span>
                          {rel && (
                            <span
                              className={`rounded-full px-2 py-0.5 text-[10px] font-bold ${
                                sudahLewat
                                  ? 'bg-[#ECECF2] text-[#5B5D6B]'
                                  : 'bg-[#B8F58A] text-[#080812]'
                              }`}
                            >
                              {rel}
                            </span>
                          )}
                        </span>
                        <span className="block text-[11px] text-muted mt-1">
                          {prettyDate(s.tanggal)}
                          {s.jam ? ` · ${s.jam}` : ' · sepanjang hari'}
                        </span>
                      </span>

                      <button
                        type="button"
                        onClick={() => startEdit(s)}
                        aria-label={`Ubah jadwal ${s.judul}`}
                        title="Ubah"
                        className="shrink-0 w-8 h-8 rounded-full border border-[#D8D9E0] bg-white flex items-center justify-center text-charcoal hover:bg-[#F2F3F8] transition-colors active:scale-95"
                      >
                        <PencilIcon className="w-3.5 h-3.5" />
                      </button>
                      <button
                        type="button"
                        onClick={() => setDeleteTarget(s)}
                        aria-label={`Hapus jadwal ${s.judul}`}
                        title="Hapus"
                        className="shrink-0 w-8 h-8 rounded-full border border-[#D8D9E0] bg-white flex items-center justify-center text-charcoal hover:text-rose-600 hover:border-rose-200 hover:bg-rose-50 transition-colors active:scale-95"
                      >
                        <TrashIcon className="w-3.5 h-3.5" />
                      </button>
                    </li>
                  );
                })}
              </ul>
            )}
          </Reveal>
        </div>
      </div>

      <ConfirmDialog
        open={Boolean(deleteTarget)}
        title="Hapus jadwal ini?"
        description={
          <>
            Jadwal <span className="font-semibold">“{deleteTarget?.judul ?? ''}”</span> pada{' '}
            {deleteTarget
              ? `${prettyDate(deleteTarget.tanggal)}${
                  deleteTarget.jam ? ` pukul ${deleteTarget.jam}` : ''
                }`
              : ''}{' '}
            akan dihapus.
          </>
        }
        onCancel={() => setDeleteTarget(null)}
        onConfirm={confirmDelete}
      />
    </main>
  );
}
