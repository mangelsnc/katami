<script setup lang="ts">
import { ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { useModal } from '../modal'

defineProps<{ title: string }>()
const emit = defineEmits<{ confirm: []; cancel: [] }>()
const { t } = useI18n()

const ids = { title: useId(), body: useId() }
const layer = ref<HTMLElement | null>(null)
const dialog = ref<HTMLElement | null>(null)
const keep = ref<HTMLElement | null>(null)

useModal(layer, dialog, keep, () => emit('cancel'))
</script>

<template>
  <div ref="layer" class="dialog-layer">
    <div class="dialog-scrim" aria-hidden="true" @click="emit('cancel')"></div>
    <div class="dialog-frame">
      <div
        ref="dialog"
        class="et-dialog"
        role="dialog"
        aria-modal="true"
        :aria-labelledby="ids.title"
        :aria-describedby="ids.body"
        data-testid="delete-dialog"
      >
        <h2 :id="ids.title" class="et-dialog__title">{{ t('vault.deleteConfirmTitle', { title }) }}</h2>
        <p :id="ids.body" class="dialog-text">{{ t('vault.deleteConfirmBody') }}</p>
        <div class="et-dialog__actions">
          <button
            ref="keep"
            type="button"
            class="et-btn et-btn--quiet"
            data-testid="delete-keep"
            @click="emit('cancel')"
          >
            {{ t('vault.deleteKeep') }}
          </button>
          <button
            type="button"
            class="et-btn et-btn--danger"
            data-testid="delete-confirm"
            @click="emit('confirm')"
          >
            {{ t('vault.deleteConfirm') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
