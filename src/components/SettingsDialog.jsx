// Dialog pengaturan: mengatur folder penyimpanan database SQLite.
// Saat folder diganti, data lama otomatis disalin bila folder tujuan belum punya database.
import { useEffect, useState } from 'react';
import { api } from '../lib/api.js';
import { CloseIcon, FolderIcon } from './icons.jsx';

export default function SettingsDialog({ open, onClose, onChanged }) {
  const [settings, setSettings] = useState(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');

  useEffect(() => {
    if (!open) return undefined;
    let alive = true;
    setError('');
    setNotice('');
    api.settings
      .get()
      .then((s) => {
        if (alive) setSettings(s);
      })
      .catch((err) => {
        if (alive) setError(`Gagal memuat pengaturan: ${err.message}`);
      });
    return () => {
      alive = false;
    };
  }, [open]);

  if (!open) return null;

  const pilihFolder = async () => {
    if (busy) return;
    setBusy(true);
    setError('');
    setNotice('');
    try {
      const res = await api.settings.chooseDataDir();
      if (!res) return; // dialog dibatalkan
      setSettings(res);
      if (!res.changed) {
        setNotice('Folder penyimpanan tidak berubah.');
        return;
      }
      setNotice(
        res.copied
          ? 'Data lama disalin ke folder baru dan aplikasi sudah memuat ulang datanya.'
          : 'Folder penyimpanan diganti. Aplikasi memakai data yang ada di folder tersebut.',
      );
      onChanged?.(res);
    } catch (err) {
      setError(`Gagal mengganti folder: ${err.message}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-white/60 backdrop-blur-sm backdrop-enter"
      role="dialog"
      aria-modal="true"
      aria-labelledby="settings-title"
    >
      <div className="w-full max-w-[460px] bg-white rounded-3xl p-6 md:p-7 shadow-2xl shadow-purple-950/10 sheet-enter">
        <div className="flex items-start justify-between gap-3 mb-1">
          <div className="flex items-center gap-3">
            <span className="w-11 h-11 rounded-full bg-[#F2F3F8] flex items-center justify-center text-[#111116] shadow-sm shrink-0">
              <FolderIcon className="w-5 h-5" />
            </span>
            <div>
              <h2 id="settings-title" className="text-lg font-bold tracking-tight text-[#111116]">
                Pengaturan Penyimpanan
              </h2>
              <p className="text-[11px] text-[#777985] font-medium">
                Lokasi database SQLite Imparare
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Tutup pengaturan"
            className="w-8 h-8 rounded-full bg-[#F2F3F8] hover:bg-[#E4E6ED] flex items-center justify-center text-[#111116] transition-colors shrink-0"
          >
            <CloseIcon className="w-4 h-4" />
          </button>
        </div>

        <div className="mt-5">
          <p className="text-xs font-bold text-[#111116]">Folder penyimpanan data</p>
          <p className="text-[11px] text-[#777985] mt-0.5 leading-relaxed">
            Semua catatan, kelompok, checklist, library, dan gambar disimpan di file{' '}
            <span className="font-semibold text-charcoal">learninglog.db</span> di dalam folder ini.
          </p>
          <div className="mt-2.5 rounded-2xl bg-[#F2F3F8] px-4 py-3">
            <p className="text-xs font-semibold text-[#111116] break-all leading-relaxed">
              {settings?.dataDir ?? 'Memuat…'}
            </p>
          </div>
          <p className="text-[11px] text-[#777985] mt-2 leading-relaxed">
            Saat folder diganti, data lama disalin ke folder baru bila di sana belum ada database.
            Bila sudah ada, aplikasi langsung memakai database di folder tersebut.
          </p>
        </div>

        {error && (
          <div className="mt-3 rounded-2xl bg-[#FFF4EC] border border-[#F5D3B8] px-4 py-2.5 text-xs text-[#8A4B16] font-medium">
            ⚠️ {error}
          </div>
        )}
        {notice && (
          <div className="mt-3 rounded-2xl bg-[#F5FBEF] border border-[#CDEBB0] px-4 py-2.5 text-xs text-[#3D6B1F] font-medium">
            {notice}
          </div>
        )}

        <div className="mt-5 flex items-center gap-2.5">
          <button
            type="button"
            onClick={onClose}
            className="flex-1 py-2.5 px-5 rounded-full bg-white border border-[#D8D9E0] text-[#111116] text-xs font-semibold hover:bg-[#F2F3F8] active:scale-95 transition"
          >
            Tutup
          </button>
          <button
            type="button"
            onClick={pilihFolder}
            disabled={busy}
            className="flex-1 py-2.5 px-5 rounded-full bg-[#080812] text-white text-xs font-semibold shadow-sm hover:opacity-90 active:scale-95 disabled:opacity-60 transition"
          >
            {busy ? <span className="inline-block animate-pulse">Memilih folder…</span> : 'Pilih Folder…'}
          </button>
        </div>
      </div>
    </div>
  );
}
