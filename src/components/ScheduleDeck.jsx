// Jadwal belajar — tumpukan kartu di Dashboard. Klik kartu paling depan untuk
// memutar kartu itu ke belakang dan menampilkan jadwal berikutnya.
// Tambah/ubah/hapus jadwal ada di halaman Jadwal (ikon kalender di navigasi).
import { useEffect, useMemo, useRef, useState } from 'react';
import { orderSchedules, prettyDate, relativeLabel } from '../lib/schedule.js';
import { CheckIcon } from './icons.jsx';
import Reveal from './Reveal.jsx';

// Posisi tiap kartu dalam tumpukan (pos 0 = paling depan)
function cardPosition(pos, flying) {
  const base = {
    transition: 'transform 0.55s cubic-bezier(0.22, 0.68, 0.34, 1), opacity 0.4s ease',
  };
  if (flying) {
    return {
      ...base,
      zIndex: 40,
      opacity: 1,
      transform: 'translate(44px, -8px) rotate(5deg) scale(0.97)',
    };
  }
  if (pos === 0) {
    return { ...base, zIndex: 30, opacity: 1, transform: 'translate(0, 0) rotate(0deg) scale(1)' };
  }
  if (pos === 1) {
    return {
      ...base,
      zIndex: 20,
      opacity: 0.92,
      transform: 'translate(10px, 10px) rotate(2.4deg) scale(0.96)',
    };
  }
  if (pos === 2) {
    return {
      ...base,
      zIndex: 10,
      opacity: 0.62,
      transform: 'translate(18px, 20px) rotate(-2.8deg) scale(0.92)',
    };
  }
  return {
    ...base,
    zIndex: 0,
    opacity: 0,
    transform: 'translate(18px, 20px) rotate(-2.8deg) scale(0.92)',
    pointerEvents: 'none',
  };
}

export default function ScheduleDeck({
  schedules = [],
  onOpenPage,
  className = '',
}) {
  const [rot, setRot] = useState(0);
  const [flyingId, setFlyingId] = useState(null);
  const busyRef = useRef(false);
  const timerRef = useRef(null);

  const ordered = useMemo(() => orderSchedules(schedules), [schedules]);
  const signature = ordered.map((s) => `${s.id}:${s.tanggal}:${s.jam}:${s.judul}`).join('|');

  useEffect(() => {
    clearTimeout(timerRef.current);
    setRot(0);
    setFlyingId(null);
    busyRef.current = false;
  }, [signature]);

  useEffect(() => () => clearTimeout(timerRef.current), []);

  const n = ordered.length;
  const canCycle = n > 1;

  const cycle = () => {
    if (!canCycle || busyRef.current) return;
    busyRef.current = true;
    const front = ordered[rot % n];
    setFlyingId(front.id);
    // Fase 1: kartu depan terangkat; fase 2: pindah ke belakang
    timerRef.current = setTimeout(() => {
      setRot((r) => (r + 1) % n);
      setFlyingId(null);
      timerRef.current = setTimeout(() => {
        busyRef.current = false;
      }, 560);
    }, 260);
  };

  return (
    <Reveal className={className}>
      {n === 0 ? (
        <div className="h-[190px] rounded-[24px] border border-dashed border-[#D8D9E0] bg-[#F8F8FB] p-5 flex flex-col justify-between">
          <div>
            <p className="text-sm font-bold text-charcoal">Belum ada jadwal</p>
            <p className="text-xs text-muted mt-1 leading-relaxed max-w-[300px]">
              Catat seminar online, kelas, atau deadline belajarmu. Nanti tampil sebagai kartu
              di sini.
            </p>
          </div>
          <button
            type="button"
            onClick={onOpenPage}
            className="self-start inline-flex items-center gap-1.5 h-9 px-4 rounded-full bg-[#080812] text-white text-[11px] font-semibold hover:opacity-90 active:scale-95 transition"
          >
            <span className="text-sm leading-none font-bold">+</span>
            <span>Tambah jadwal</span>
          </button>
        </div>
      ) : (
        <>
          <div className="relative h-[222px]">
            {ordered.map((s, i) => {
              const pos = (i - rot + n) % n;
              const isFront = pos === 0;
              const rel = relativeLabel(s);
              const sudahLewat = rel === 'Sudah lewat';
              return (
                <button
                  key={s.id}
                  type="button"
                  onClick={isFront && canCycle && !flyingId ? cycle : undefined}
                  disabled={!isFront || !canCycle}
                  tabIndex={isFront && canCycle ? 0 : -1}
                  aria-hidden={!isFront}
                  aria-label={
                    isFront
                      ? `Jadwal ${rot + 1} dari ${n}: ${s.judul}, ${prettyDate(s.tanggal)}${
                          s.jam ? ` pukul ${s.jam}` : ''
                        }${s.selesai ? ', sudah selesai' : ''}${
                          canCycle ? '. Klik untuk jadwal berikutnya' : ''
                        }`
                      : undefined
                  }
                  className="schedule-card absolute inset-x-0 top-0 h-[190px] text-left rounded-[24px] bg-[#F8F8FB] border border-[#D8D9E0] text-charcoal p-5 overflow-hidden shadow-[0_16px_36px_-20px_rgba(8,8,18,0.28)] disabled:cursor-default focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#080812]"
                  style={cardPosition(pos, flyingId === s.id)}
                >
                  <span className="pointer-events-none absolute -right-12 -top-16 w-44 h-44 rounded-full bg-[#B8F58A]/35 blur-2xl" />
                  <span className="relative h-full flex flex-col justify-between">
                    <span className="flex items-center justify-between gap-2">
                      <span className="flex items-center gap-1.5">
                        <span className="inline-flex items-center gap-1.5 rounded-full bg-white border border-[#D8D9E0] px-2.5 py-1 text-[10px] font-semibold text-charcoal">
                          <span className="w-1.5 h-1.5 rounded-full bg-[#B8F58A]" />
                          Jadwal
                        </span>
                        {rel && (
                          <span
                            className={`rounded-full px-2.5 py-1 text-[10px] font-bold ${
                              sudahLewat
                                ? 'bg-[#ECECF2] text-[#5B5D6B]'
                                : 'bg-[#B8F58A] text-[#080812]'
                            }`}
                          >
                            {rel}
                          </span>
                        )}
                      </span>
                      <span className="flex items-center gap-2">
                        {isFront && (
                          <span className="text-[10px] font-semibold text-[#5B5D6B] tabular-nums">
                            {rot + 1} / {n}
                          </span>
                        )}
                        {s.selesai && (
                          <span className="w-6 h-6 rounded-full bg-[#16A34A] text-white flex items-center justify-center shadow-sm">
                            <CheckIcon className="w-3.5 h-3.5" />
                          </span>
                        )}
                      </span>
                    </span>

                    <span className="block min-w-0">
                      <span className="block text-[20px] md:text-[22px] font-bold leading-snug tracking-tight text-charcoal line-clamp-2 break-words">
                        {s.judul}
                      </span>
                    </span>

                    <span className="flex items-end justify-between gap-3">
                      <span className="text-xs font-medium text-[#5B5D6B]">
                        {prettyDate(s.tanggal)}
                      </span>
                      {s.jam && (
                        <span className="shrink-0 rounded-full bg-[#B8F58A] text-[#080812] px-3.5 py-1 text-sm font-extrabold tabular-nums">
                          {s.jam}
                        </span>
                      )}
                    </span>
                  </span>
                </button>
              );
            })}
          </div>

          <div className="mt-1 flex items-center gap-1" aria-hidden="true">
            {ordered.map((s, i) => (
              <span
                key={s.id}
                className={`h-1.5 rounded-full transition-all duration-300 ${
                  i === rot ? 'w-5 bg-[#080812]' : 'w-1.5 bg-[#D8D9E0]'
                }`}
              />
            ))}
          </div>
        </>
      )}
    </Reveal>
  );
}
