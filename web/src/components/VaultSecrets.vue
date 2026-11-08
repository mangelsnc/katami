<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import type { CreatedVault } from '../api'

const props = defineProps<{ created: CreatedVault }>()
const emit = defineEmits<{ done: [] }>()
const { t } = useI18n()

type Secret = {
  key: string
  title: string
  purpose: string
  keeper: string
  value: string
  filename: string
}

const ids = { forYou: useId(), forHeirs: useId(), confirm: useId(), secret: useId() }

const forYou = computed<Secret[]>(() => [
  {
    key: 'password',
    title: t('secrets.password.title'),
    purpose: t('secrets.password.purpose'),
    keeper: t('secrets.password.keeper'),
    value: props.created.password,
    filename: `${props.created.vault.name}-vault-password.txt`,
  },
  {
    key: 'destruction',
    title: t('secrets.destruction.title'),
    purpose: t('secrets.destruction.purpose'),
    keeper: t('secrets.destruction.keeper'),
    value: props.created.destruction_key,
    filename: `${props.created.vault.name}-destruction-key.txt`,
  },
])

const forHeirs = computed<Secret[]>(() =>
  props.created.shares.map((share, index) => ({
    key: `share-${index}`,
    title: t('secrets.share.title', {
      number: index + 1,
      heir: share.heir,
      id: shortId(share.heir_id),
    }),
    purpose: t('secrets.share.purpose'),
    keeper: t('secrets.share.keeper', { heir: share.heir }),
    value: share.share,
    filename: `${props.created.vault.name}-share-${share.heir_id}.json`,
  })),
)

const groups = computed(() => [
  { id: ids.forYou, testid: 'secrets-for-you', title: t('secrets.forYou'), secrets: forYou.value },
  {
    id: ids.forHeirs,
    testid: 'secrets-for-heirs',
    title: t('secrets.forHeirs'),
    secrets: forHeirs.value,
  },
])

const thresholdSentence = computed(() => {
  const { threshold, total } = props.created.vault
  return threshold === total
    ? t('create.thresholdExplainedAll', { n: total })
    : t('create.thresholdExplained', { k: threshold, n: total })
})

// Two heirs may share a name, so the heading carries the identifier that does
// not, in the design system's short form (HeirRow); the filename keeps it whole.
function shortId(id: string): string {
  return `${id.slice(0, 4)}…${id.slice(-4)}`
}

const copied = ref<Record<string, boolean>>({})
const confirmed = ref(false)

async function copy(secret: Secret) {
  try {
    await navigator.clipboard.writeText(secret.value)
    copied.value = { ...copied.value, [secret.key]: true }
  } catch {
    // Clipboard permission can be refused. The value is on screen and
    // downloadable, so the owner is never left without a way to keep it.
    copied.value = { ...copied.value, [secret.key]: false }
  }
}

function download(secret: Secret) {
  const url = URL.createObjectURL(new Blob([secret.value], { type: 'text/plain' }))
  const link = document.createElement('a')
  link.href = url
  link.download = secret.filename
  link.click()
  URL.revokeObjectURL(url)
}

function leave() {
  if (confirmed.value) {
    emit('done')
  }
}
</script>

<template>
  <div class="et-onetime" data-testid="secrets-screen">
    <div class="stack-tight">
      <p class="body-sm muted">{{ t('secrets.created', { name: created.vault.name }) }}</p>
      <h1 class="title-1">{{ t('secrets.title') }}</h1>
      <p class="measure">{{ t('secrets.shownOnce') }}</p>
      <div class="et-callout et-callout--warning" role="status" data-testid="secrets-warning">
        <span class="et-callout__mark" aria-hidden="true">!</span>
        <p class="et-callout__title">{{ t('secrets.warningTitle') }}</p>
        <p class="et-callout__body">{{ t('secrets.warningBody') }}</p>
      </div>
    </div>

    <section
      v-for="group in groups"
      :key="group.id"
      class="et-onetime__group"
      :aria-labelledby="group.id"
      :data-testid="group.testid"
    >
      <div class="stack-tight">
        <h2 :id="group.id" class="title-2">{{ group.title }}</h2>
        <p v-if="group.id === ids.forYou" class="body-sm muted measure">
          {{ t('secrets.forYouLead') }}
        </p>
        <template v-else>
          <p class="body-sm muted measure">{{ t('secrets.forHeirsLead') }}</p>
          <p class="measure" data-testid="secrets-threshold">{{ thresholdSentence }}</p>
        </template>
      </div>

      <article
        v-for="secret in group.secrets"
        :key="secret.key"
        class="et-secret"
        :aria-labelledby="`${ids.secret}-${secret.key}`"
        :data-testid="`secret-${secret.key}`"
      >
        <div class="et-secret__head">
          <p
            :id="`${ids.secret}-${secret.key}`"
            class="et-secret__label"
            role="heading"
            aria-level="3"
            data-testid="secret-heading"
          >
            {{ secret.title }}
          </p>
          <span class="et-badge et-badge--once">{{ t('secrets.shownOnceBadge') }}</span>
        </div>
        <p class="secret-purpose" data-testid="secret-purpose">{{ secret.purpose }}</p>
        <p class="et-secret__who" data-testid="secret-keeper">{{ secret.keeper }}</p>
        <div class="et-secret__well">
          <p class="et-secret__value" :data-testid="`value-${secret.key}`">{{ secret.value }}</p>
          <div class="et-secret__actions">
            <button
              type="button"
              class="et-btn et-btn--secondary et-btn--sm"
              :aria-describedby="`${ids.secret}-${secret.key}`"
              :data-testid="`copy-${secret.key}`"
              @click="copy(secret)"
            >
              {{ t('secrets.copy') }}
            </button>
            <button
              type="button"
              class="et-btn et-btn--secondary et-btn--sm"
              :aria-describedby="`${ids.secret}-${secret.key}`"
              :data-testid="`download-${secret.key}`"
              @click="download(secret)"
            >
              {{ t('secrets.download') }}
            </button>
          </div>
        </div>
        <p class="et-secret__status" aria-live="polite" :data-testid="`status-${secret.key}`">
          {{ copied[secret.key] ? t('secrets.copied') : '' }}
        </p>
      </article>
    </section>

    <section class="et-onetime__confirm" :aria-labelledby="ids.confirm">
      <h2 :id="ids.confirm" class="title-2">{{ t('secrets.beforeYouLeave') }}</h2>
      <label class="et-check">
        <input v-model="confirmed" type="checkbox" data-testid="confirm-stored" />
        <span>{{ t('secrets.confirm') }}</span>
      </label>
      <div>
        <button
          type="button"
          class="et-btn et-btn--primary"
          :disabled="!confirmed"
          data-testid="secrets-done"
          @click="leave"
        >
          {{ t('secrets.done') }}
        </button>
      </div>
    </section>
  </div>
</template>
