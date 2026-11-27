import { onUnmounted } from 'vue'

export const DARK_SCHEME_QUERY = '(prefers-color-scheme: dark)'

// Every owner screen, the check-in page included, takes the owner themes; the
// unlock page alone takes the heir themes (ADR 0026, section 8).
export type Audience = 'owner' | 'heir'

export function useTheme(audience: Audience) {
  const scheme = window.matchMedia(DARK_SCHEME_QUERY)
  const apply = () => {
    document.documentElement.dataset.theme = `${audience}-${scheme.matches ? 'dark' : 'light'}`
  }
  apply()
  scheme.addEventListener('change', apply)
  onUnmounted(() => scheme.removeEventListener('change', apply))
}
