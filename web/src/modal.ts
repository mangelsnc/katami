import { onMounted, onUnmounted, type Ref } from 'vue'

// Keeps keyboard focus inside a modal dialog while it is mounted, makes the
// page behind it inert, closes it on Escape, and hands focus back to whatever
// opened it. layer is the dialog's outermost element: the scrim inside it
// stays clickable.
export function useModal(
  layer: Ref<HTMLElement | null>,
  dialog: Ref<HTMLElement | null>,
  initial: Ref<HTMLElement | null>,
  cancel: () => void,
) {
  let opener: Element | null = null
  let inerted: Element[] = []

  function focusable(): HTMLElement[] {
    return [
      ...(dialog.value?.querySelectorAll<HTMLElement>(
        'input:not(:disabled), textarea:not(:disabled), button:not(:disabled)',
      ) ?? []),
    ]
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault()
      cancel()
      return
    }
    if (event.key !== 'Tab') {
      return
    }
    const elements = focusable()
    if (elements.length === 0) {
      return
    }
    const first = elements[0]
    const last = elements[elements.length - 1]
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault()
      last.focus()
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault()
      first.focus()
    }
  }

  function onFocusin(event: FocusEvent) {
    const target = event.target
    if (dialog.value === null || (target instanceof Node && dialog.value.contains(target))) {
      return
    }
    ;(initial.value ?? focusable()[0])?.focus()
  }

  function inertSiblings() {
    for (let node = layer.value; node !== null && node !== document.body; node = node.parentElement) {
      for (const sibling of node.parentElement?.children ?? []) {
        if (sibling !== node && !sibling.hasAttribute('inert')) {
          sibling.setAttribute('inert', '')
          inerted.push(sibling)
        }
      }
    }
  }

  onMounted(() => {
    opener = document.activeElement
    inertSiblings()
    document.addEventListener('keydown', onKeydown)
    document.addEventListener('focusin', onFocusin)
    initial.value?.focus()
  })

  onUnmounted(() => {
    document.removeEventListener('keydown', onKeydown)
    document.removeEventListener('focusin', onFocusin)
    inerted.forEach((element) => element.removeAttribute('inert'))
    inerted = []
    if (opener instanceof HTMLElement && opener.isConnected) {
      opener.focus()
    }
  })
}
