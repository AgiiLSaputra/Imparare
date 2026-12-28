import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke } from '@tauri-apps/api/core'
import './index.css'
import App from './App.jsx'

// Tautan sumber & referensi (target="_blank") dibuka di browser default,
// bukan di jendela WebView baru.
document.addEventListener('click', (e) => {
  const link = e.target instanceof Element ? e.target.closest('a[href]') : null
  if (!link) return
  const href = link.getAttribute('href') || ''
  if (!/^https?:\/\//i.test(href)) return
  e.preventDefault()
  invoke('open_external', { url: href }).catch(() => {})
})

// Splash screen: sembunyikan setelah data awal siap, minimal 1,7 dtk agar bar terisi penuh
const splash = document.getElementById('splash')
if (splash) {
  const shownAt = performance.now()
  let hidden = false
  const hide = () => {
    if (hidden) return
    hidden = true
    const wait = Math.max(0, 1700 - (performance.now() - shownAt))
    setTimeout(() => {
      splash.classList.add('splash-hide')
      setTimeout(() => splash.remove(), 400)
    }, wait)
  }
  window.addEventListener('imparare:ready', hide, { once: true })
  // Cadangan bila pemuatan awal gagal/terlalu lama
  setTimeout(hide, 6000)
}

createRoot(document.getElementById('root')).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
