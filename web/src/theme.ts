import { onUnmounted } from 'vue'

export const DARK_SCHEME_QUERY = '(prefers-color-scheme: dark)'

// Every owner screen, the check-in page included, takes the owner themes
// (ADR 0026, section 8).
export function useOwnerTheme() {
  const scheme = window.matchMedia(DARK_SCHEME_QUERY)
  const apply = () => {
    document.documentElement.dataset.theme = scheme.matches ? 'owner-dark' : 'owner-light'
  }
  apply()
  scheme.addEventListener('change', apply)
  onUnmounted(() => scheme.removeEventListener('change', apply))
}
