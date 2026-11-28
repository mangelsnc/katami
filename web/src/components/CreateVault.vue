<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import { createVault, type CreatedVault, type HeirInput } from '../api'

const emit = defineEmits<{ created: [CreatedVault]; cancel: [] }>()
const { t } = useI18n()

const MINIMUM_THRESHOLD = 2

type HeirRow = HeirInput & { key: string }

const ids = { name: useId(), heirsTitle: useId(), thresholdTitle: useId(), tooFew: useId() }

let rowsMade = 0
function blankHeir(): HeirRow {
  rowsMade += 1
  return { key: `${ids.heirsTitle}-row-${rowsMade}`, name: '', email: '', phone: '' }
}

const name = ref('')
const threshold = ref(MINIMUM_THRESHOLD)
const heirs = ref<HeirRow[]>([blankHeir(), blankHeir()])
const lowered = ref<number | null>(null)
const busy = ref(false)
const failed = ref(false)

const rows = computed(() => heirs.value.length)
const tooFewHeirs = computed(() => rows.value < MINIMUM_THRESHOLD)
const everyHeirNamed = computed(() => heirs.value.every((heir) => heir.name.trim() !== ''))
const everyHeirReachable = computed(() => heirs.value.every((heir) => heir.email.trim() !== ''))

const canSubmit = computed(
  () =>
    !busy.value &&
    name.value.trim() !== '' &&
    !tooFewHeirs.value &&
    everyHeirNamed.value &&
    everyHeirReachable.value &&
    threshold.value >= MINIMUM_THRESHOLD &&
    threshold.value <= rows.value,
)

const sentence = computed(() =>
  threshold.value === rows.value
    ? t('create.thresholdExplainedAll', { n: rows.value })
    : t('create.thresholdExplained', { k: threshold.value, n: rows.value }),
)

function step(by: number) {
  const next = threshold.value + by
  if (next >= MINIMUM_THRESHOLD && next <= rows.value) {
    threshold.value = next
    lowered.value = null
  }
}

function addHeir() {
  heirs.value.push(blankHeir())
  lowered.value = null
}

function removeHeir(index: number) {
  heirs.value.splice(index, 1)
  lowered.value = null
  if (!tooFewHeirs.value && threshold.value > rows.value) {
    threshold.value = rows.value
    lowered.value = rows.value
  }
}

async function submit() {
  if (!canSubmit.value) {
    return
  }
  busy.value = true
  failed.value = false
  try {
    const listed = heirs.value.map(({ name, email, phone }) => ({ name, email, phone }))
    emit('created', await createVault(name.value.trim(), threshold.value, listed))
  } catch {
    failed.value = true
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <div class="stack" data-testid="create-vault-form">
    <div class="stack-tight">
      <h1 class="title-1">{{ t('create.title') }}</h1>
      <p class="measure">{{ t('create.lead') }}</p>
    </div>

    <form class="stack" @submit.prevent="submit">
      <section class="card">
        <div class="et-field">
          <label class="et-field__label" :for="ids.name">{{ t('create.name') }}</label>
          <input :id="ids.name" v-model="name" class="et-input" type="text" data-testid="vault-name" />
        </div>
      </section>

      <section class="card stack" :aria-labelledby="ids.heirsTitle">
        <div class="stack-tight">
          <h2 :id="ids.heirsTitle" class="title-2">{{ t('create.heirsTitle') }}</h2>
          <p class="body-sm muted measure">{{ t('create.heirsHelp') }}</p>
        </div>

        <div class="et-heirs">
          <fieldset
            v-for="(heir, index) in heirs"
            :key="heir.key"
            class="et-heir"
            :data-testid="`heir-row-${index}`"
          >
            <legend class="label">{{ t('create.heirNumber', { number: index + 1 }) }}</legend>
            <span class="et-heir__n" aria-hidden="true">{{ index + 1 }}</span>
            <div class="et-field">
              <label class="et-field__label" :for="`${heir.key}-name`">{{ t('create.heirName') }}</label>
              <input
                :id="`${heir.key}-name`"
                v-model="heir.name"
                class="et-input"
                type="text"
                :data-testid="`heir-name-${index}`"
              />
            </div>
            <div class="et-field">
              <label class="et-field__label" :for="`${heir.key}-email`">{{ t('create.heirEmail') }}</label>
              <input
                :id="`${heir.key}-email`"
                v-model="heir.email"
                class="et-input"
                type="email"
                :data-testid="`heir-email-${index}`"
              />
            </div>
            <div class="et-field">
              <label class="et-field__label" :for="`${heir.key}-phone`">{{ t('create.heirPhone') }}</label>
              <input
                :id="`${heir.key}-phone`"
                v-model="heir.phone"
                class="et-input"
                type="tel"
                :data-testid="`heir-phone-${index}`"
              />
            </div>
            <button
              type="button"
              class="et-btn et-btn--secondary et-btn--sm"
              :aria-label="t('create.removeHeirNumber', { number: index + 1 })"
              :data-testid="`remove-heir-${index}`"
              @click="removeHeir(index)"
            >
              {{ t('create.removeHeir') }}
            </button>
          </fieldset>
        </div>

        <div>
          <button
            type="button"
            class="et-btn et-btn--secondary"
            data-testid="add-heir"
            @click="addHeir"
          >
            {{ t('create.addHeir') }}
          </button>
        </div>
      </section>

      <section class="card stack" :aria-labelledby="ids.thresholdTitle">
        <div class="stack-tight">
          <h2 :id="ids.thresholdTitle" class="title-2">{{ t('create.thresholdTitle') }}</h2>
          <p class="body-sm muted measure">{{ t('create.thresholdHelp') }}</p>
        </div>

        <div class="et-threshold" role="group" :aria-labelledby="ids.thresholdTitle">
          <div class="et-threshold__row">
            <div class="et-stepper">
              <button
                type="button"
                :aria-label="t('create.fewer')"
                :disabled="threshold <= MINIMUM_THRESHOLD"
                data-testid="threshold-fewer"
                @click="step(-1)"
              >
                −
              </button>
              <output aria-live="polite" data-testid="threshold">{{ threshold }}</output>
              <button
                type="button"
                :aria-label="t('create.more')"
                :disabled="threshold >= rows"
                data-testid="threshold-more"
                @click="step(1)"
              >
                +
              </button>
            </div>
            <span
              v-if="!tooFewHeirs"
              class="et-threshold__dots"
              aria-hidden="true"
              data-testid="threshold-dots"
            >
              <span
                v-for="dot in rows"
                :key="dot"
                :class="['et-threshold__dot', { 'et-threshold__dot--on': dot <= threshold }]"
              ></span>
            </span>
          </div>

          <p v-if="!tooFewHeirs" class="et-threshold__sentence" data-testid="threshold-explained">
            {{ sentence }}
          </p>

          <p v-if="lowered !== null" class="et-field__hint" role="status" data-testid="threshold-lowered">
            {{ t('create.thresholdLowered', { k: lowered }) }}
          </p>

          <p
            v-if="tooFewHeirs"
            :id="ids.tooFew"
            class="et-field__error"
            role="alert"
            data-testid="too-few-heirs"
          >
            {{ t('create.tooFewHeirs') }}
          </p>
        </div>
      </section>

      <div
        v-if="failed"
        class="et-callout et-callout--danger"
        role="alert"
        data-testid="create-error"
      >
        <span class="et-callout__mark" aria-hidden="true">×</span>
        <p class="et-callout__title">{{ t('create.failed') }}</p>
        <p class="et-callout__body">{{ t('create.failedNext') }}</p>
      </div>

      <div class="et-callout et-callout--warning" role="status" data-testid="create-warning">
        <span class="et-callout__mark" aria-hidden="true">!</span>
        <p class="et-callout__title">{{ t('create.beforeYouStartTitle') }}</p>
        <p class="et-callout__body">{{ t('create.beforeYouStart') }}</p>
      </div>

      <div class="button-row">
        <button
          type="submit"
          class="et-btn et-btn--primary"
          :disabled="!canSubmit"
          :aria-describedby="tooFewHeirs ? ids.tooFew : undefined"
          data-testid="create-submit"
        >
          {{ t('create.submit') }}
        </button>
        <button
          type="button"
          class="et-btn et-btn--secondary"
          data-testid="create-cancel"
          @click="emit('cancel')"
        >
          {{ t('create.cancel') }}
        </button>
      </div>
    </form>
  </div>
</template>
