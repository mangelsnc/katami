<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { createVault, type CreatedVault, type HeirInput } from '../api'

const emit = defineEmits<{ created: [CreatedVault]; cancel: [] }>()
const { t } = useI18n()

const MINIMUM_THRESHOLD = 2

function blankHeir(): HeirInput {
  return { name: '', email: '', phone: '' }
}

const name = ref('')
const threshold = ref(2)
const heirs = ref<HeirInput[]>([blankHeir(), blankHeir()])
const busy = ref(false)
const failed = ref(false)

const namedHeirs = computed(() => heirs.value.filter((heir) => heir.name.trim() !== ''))

const thresholdTooHigh = computed(() => threshold.value > namedHeirs.value.length)
const thresholdTooLow = computed(() => threshold.value < MINIMUM_THRESHOLD)

const canSubmit = computed(
  () =>
    !busy.value &&
    name.value.trim() !== '' &&
    namedHeirs.value.length >= MINIMUM_THRESHOLD &&
    !thresholdTooHigh.value &&
    !thresholdTooLow.value,
)

function addHeir() {
  heirs.value.push(blankHeir())
}

function removeHeir(index: number) {
  heirs.value.splice(index, 1)
}

async function submit() {
  if (!canSubmit.value) {
    return
  }
  busy.value = true
  failed.value = false
  try {
    emit('created', await createVault(name.value.trim(), threshold.value, namedHeirs.value))
  } catch {
    failed.value = true
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <section class="panel">
    <h2 class="title-2">{{ t('create.title') }}</h2>
    <p class="lead">{{ t('create.lead') }}</p>

    <form @submit.prevent="submit">
      <label>
        {{ t('create.name') }}
        <input v-model="name" data-testid="vault-name" />
      </label>

      <h3 class="title-3">{{ t('create.heirsTitle') }}</h3>
      <p class="muted body-sm">{{ t('create.heirsHelp') }}</p>

      <ol class="heirs">
        <li v-for="(heir, index) in heirs" :key="index">
          <label>
            {{ t('create.heirName') }}
            <input v-model="heir.name" :data-testid="`heir-name-${index}`" />
          </label>
          <label>
            {{ t('create.heirEmail') }}
            <input v-model="heir.email" type="email" :data-testid="`heir-email-${index}`" />
          </label>
          <label>
            {{ t('create.heirPhone') }}
            <input v-model="heir.phone" :data-testid="`heir-phone-${index}`" />
          </label>
          <button
            type="button"
            class="quiet"
            :data-testid="`remove-heir-${index}`"
            @click="removeHeir(index)"
          >
            {{ t('create.removeHeir') }}
          </button>
        </li>
      </ol>

      <button type="button" class="quiet" data-testid="add-heir" @click="addHeir">
        {{ t('create.addHeir') }}
      </button>

      <h3 class="title-3">{{ t('create.thresholdTitle') }}</h3>
      <label>
        {{ t('create.threshold') }}
        <input v-model.number="threshold" type="number" min="2" data-testid="threshold" />
      </label>
      <p class="muted body-sm" data-testid="threshold-explained">
        {{ t('create.thresholdExplained', { k: threshold, n: namedHeirs.length }) }}
      </p>

      <p v-if="thresholdTooLow" class="error" data-testid="threshold-too-low" role="alert">
        {{ t('create.thresholdTooLow') }}
      </p>
      <p v-else-if="thresholdTooHigh" class="error" data-testid="threshold-too-high" role="alert">
        {{ t('create.thresholdTooHigh', { n: namedHeirs.length }) }}
      </p>

      <p v-if="failed" class="error" data-testid="create-error" role="alert">
        {{ t('create.failed') }}
      </p>

      <p class="warning">{{ t('create.beforeYouStart') }}</p>

      <div class="actions">
        <button type="submit" :disabled="!canSubmit" data-testid="create-submit">
          {{ t('create.submit') }}
        </button>
        <button type="button" class="quiet" data-testid="create-cancel" @click="emit('cancel')">
          {{ t('create.cancel') }}
        </button>
      </div>
    </form>
  </section>
</template>
