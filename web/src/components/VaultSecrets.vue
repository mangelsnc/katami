<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import type { CreatedVault } from '../api'

const props = defineProps<{ created: CreatedVault }>()
const emit = defineEmits<{ done: [] }>()
const { t } = useI18n()

type Item = {
  key: string
  kind: 'password' | 'destruction' | 'share'
  title: string
  purpose: string
  keeper: string
  value: string
  filename: string
}

const items = computed<Item[]>(() => [
  {
    key: 'password',
    kind: 'password',
    title: t('secrets.password.title'),
    purpose: t('secrets.password.purpose'),
    keeper: t('secrets.password.keeper'),
    value: props.created.password,
    filename: `${props.created.vault.name}-vault-password.txt`,
  },
  {
    key: 'destruction',
    kind: 'destruction',
    title: t('secrets.destruction.title'),
    purpose: t('secrets.destruction.purpose'),
    keeper: t('secrets.destruction.keeper'),
    value: props.created.destruction_key,
    filename: `${props.created.vault.name}-destruction-key.txt`,
  },
  ...props.created.shares.map((share, index) => ({
    key: `share-${index}`,
    kind: 'share' as const,
    title: t('secrets.share.title', { heir: share.heir, id: shortId(share.heir_id) }),
    purpose: t('secrets.share.purpose', { heir: share.heir }),
    keeper: t('secrets.share.keeper', { heir: share.heir }),
    value: share.share,
    filename: `${props.created.vault.name}-share-${share.heir_id}.json`,
  })),
])

// Two heirs may share a name, so the heading carries the identifier that
// does not. Shortened because it is read, not typed: the filename keeps the
// whole of it.
function shortId(id: string): string {
  return id.slice(0, 8)
}

const stored = ref<Record<string, boolean>>({})
const copied = ref<Record<string, boolean>>({})
const confirmed = ref(false)

const allStored = computed(() => items.value.every((item) => stored.value[item.key] === true))
const canLeave = computed(() => allStored.value && confirmed.value)

const remaining = computed(
  () => items.value.filter((item) => stored.value[item.key] !== true).length,
)

async function copy(item: Item) {
  try {
    await navigator.clipboard.writeText(item.value)
    copied.value = { ...copied.value, [item.key]: true }
  } catch {
    // Clipboard permission can be refused. The value is on screen and
    // downloadable, so the owner is never left without a way to keep it.
    copied.value = { ...copied.value, [item.key]: false }
  }
}

function download(item: Item) {
  const url = URL.createObjectURL(new Blob([item.value], { type: 'text/plain' }))
  const link = document.createElement('a')
  link.href = url
  link.download = item.filename
  link.click()
  URL.revokeObjectURL(url)
}

function leave() {
  if (canLeave.value) {
    emit('done')
  }
}
</script>

<template>
  <section class="panel secrets">
    <h2 class="title-2">{{ t('secrets.title', { name: created.vault.name }) }}</h2>

    <p class="warning strong" data-testid="secrets-warning">
      {{ t('secrets.shownOnce') }}
    </p>
    <p class="lead">{{ t('secrets.lead', { n: items.length }) }}</p>

    <ol class="items">
      <li
        v-for="item in items"
        :key="item.key"
        :class="['item', item.kind, { stored: stored[item.key] }]"
        :data-testid="`secret-${item.key}`"
      >
        <h3 class="title-3">{{ item.title }}</h3>
        <p class="purpose">{{ item.purpose }}</p>
        <p class="keeper">{{ item.keeper }}</p>

        <pre class="value secret" :data-testid="`value-${item.key}`">{{ item.value }}</pre>

        <div class="actions">
          <button type="button" :data-testid="`copy-${item.key}`" @click="copy(item)">
            {{ copied[item.key] ? t('secrets.copied') : t('secrets.copy') }}
          </button>
          <button type="button" :data-testid="`download-${item.key}`" @click="download(item)">
            {{ t('secrets.download') }}
          </button>
        </div>

        <label class="stored-check">
          <input
            v-model="stored[item.key]"
            type="checkbox"
            :data-testid="`stored-${item.key}`"
          />
          {{ t('secrets.storedIt') }}
        </label>
      </li>
    </ol>

    <p v-if="!allStored" class="muted body-sm" data-testid="secrets-remaining">
      {{ t('secrets.remaining', { count: remaining }) }}
    </p>

    <label class="confirm">
      <input
        v-model="confirmed"
        type="checkbox"
        :disabled="!allStored"
        data-testid="confirm-stored"
      />
      {{ t('secrets.confirm') }}
    </label>

    <button type="button" :disabled="!canLeave" data-testid="secrets-done" @click="leave">
      {{ t('secrets.done') }}
    </button>
  </section>
</template>
