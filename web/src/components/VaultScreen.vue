<script setup lang="ts">
import { computed, ref, useId } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  addDocument,
  deleteDocument,
  hasStatus,
  listDocuments,
  openVault,
  readDocument,
  type DocumentSummary,
  type Vault,
  type VaultDocument,
} from '../api'
import DestroyDialog from './DestroyDialog.vue'
import DeleteDialog from './DeleteDialog.vue'

const props = defineProps<{ vault: Vault }>()
const emit = defineEmits<{ back: []; destroyed: [string]; 'signed-out': [] }>()
const { t } = useI18n()

const ids = {
  password: useId(),
  passwordHint: useId(),
  promptNote: useId(),
  documents: useId(),
  destroy: useId(),
  title: useId(),
  body: useId(),
  bodyHint: useId(),
}

type View = 'prompt' | 'opened' | 'add' | 'document'
// refused answers /open; closed answers a document route, where no password
// was sent, so its 403 can only mean the session's key is gone.
type PromptNote = 'refused' | 'closed' | 'failed'
type Failure = { kind: 'list' } | { kind: 'read'; document: string } | { kind: 'delete' }

const view = ref<View>('prompt')
const password = ref('')
const promptNote = ref<PromptNote | null>(null)
const busy = ref(false)
const documents = ref<DocumentSummary[] | null>(null)
const failure = ref<Failure | null>(null)
const reading = ref<VaultDocument | null>(null)
const draft = ref({ title: '', body: '' })
const draftKept = ref(false)
const addFailed = ref(false)
const pendingDelete = ref<DocumentSummary | null>(null)
const destroying = ref(false)

const meta = computed(() =>
  props.vault.threshold === props.vault.total
    ? t('vaults.thresholdAll', { n: props.vault.total })
    : t('vaults.threshold', { k: props.vault.threshold, n: props.vault.total }),
)

const retryable = computed(() => failure.value?.kind === 'list' || failure.value?.kind === 'read')

function close() {
  draftKept.value = view.value === 'add'
  view.value = 'prompt'
  password.value = ''
  promptNote.value = 'closed'
  documents.value = null
  reading.value = null
  failure.value = null
  pendingDelete.value = null
}

// True when the refusal took the screen away from the open vault.
function leftTheVault(error: unknown): boolean {
  if (hasStatus(error, 401)) {
    emit('signed-out')
    return true
  }
  if (hasStatus(error, 403)) {
    close()
    return true
  }
  return false
}

// A listing or read that runs while a write is in flight on the instance can
// answer 500 (a torn read, T-029 gap C). It is retried once; a second 500 is
// reported, never shown as an empty answer.
async function withOneRetry<T>(request: () => Promise<T>): Promise<T> {
  try {
    return await request()
  } catch (error) {
    if (!hasStatus(error, 500)) {
      throw error
    }
    return request()
  }
}

function isSummaryList(value: unknown): value is DocumentSummary[] {
  return (
    Array.isArray(value) &&
    value.every((item) => typeof item?.id === 'string' && typeof item?.title === 'string')
  )
}

function isDocument(value: unknown): value is VaultDocument {
  const item = value as Partial<VaultDocument> | null
  return (
    typeof item?.id === 'string' && typeof item.title === 'string' && typeof item.body === 'string'
  )
}

async function loadDocuments() {
  failure.value = null
  try {
    const listed = await withOneRetry(() => listDocuments(props.vault.id))
    if (!isSummaryList(listed)) {
      throw new TypeError('malformed listing')
    }
    documents.value = listed
  } catch (error) {
    if (!leftTheVault(error)) {
      documents.value = null
      failure.value = { kind: 'list' }
    }
  }
}

async function open() {
  if (busy.value || password.value === '') {
    return
  }
  busy.value = true
  promptNote.value = null
  try {
    await openVault(props.vault.id, password.value)
  } catch (error) {
    if (hasStatus(error, 401)) {
      emit('signed-out')
    } else {
      promptNote.value = hasStatus(error, 403) ? 'refused' : 'failed'
    }
    return
  } finally {
    busy.value = false
  }
  password.value = ''
  if (draftKept.value) {
    draftKept.value = false
    view.value = 'add'
    return
  }
  view.value = 'opened'
  await loadDocuments()
}

async function showOpened() {
  view.value = 'opened'
  reading.value = null
  addFailed.value = false
  if (documents.value === null) {
    await loadDocuments()
  }
}

async function read(document: string) {
  failure.value = null
  try {
    const found = await withOneRetry(() => readDocument(props.vault.id, document))
    if (!isDocument(found)) {
      throw new TypeError('malformed document')
    }
    reading.value = found
    view.value = 'document'
  } catch (error) {
    if (!leftTheVault(error)) {
      failure.value = { kind: 'read', document }
    }
  }
}

function retry() {
  const failed = failure.value
  if (failed?.kind === 'read') {
    void read(failed.document)
  } else {
    void loadDocuments()
  }
}

function startAdding() {
  draft.value = { title: '', body: '' }
  addFailed.value = false
  view.value = 'add'
}

async function save() {
  if (busy.value || draft.value.title.trim() === '') {
    return
  }
  busy.value = true
  addFailed.value = false
  try {
    await addDocument(props.vault.id, draft.value.title.trim(), draft.value.body)
  } catch (error) {
    if (!leftTheVault(error)) {
      addFailed.value = true
    }
    return
  } finally {
    busy.value = false
  }
  draft.value = { title: '', body: '' }
  view.value = 'opened'
  await loadDocuments()
}

async function confirmDelete() {
  const document = pendingDelete.value
  if (document === null) {
    return
  }
  pendingDelete.value = null
  failure.value = null
  try {
    await deleteDocument(props.vault.id, document.id)
  } catch (error) {
    if (!leftTheVault(error)) {
      failure.value = { kind: 'delete' }
    }
    return
  }
  documents.value = documents.value?.filter((listed) => listed.id !== document.id) ?? null
  await loadDocuments()
}
</script>

<template>
  <div class="stack" data-testid="vault-screen">
    <template v-if="view === 'prompt'">
      <div class="stack-tight">
        <div>
          <button type="button" class="et-btn et-btn--quiet et-btn--sm" @click="emit('back')">
            {{ t('vault.backToVaults') }}
          </button>
        </div>
        <h1 class="title-1" data-testid="vault-name">{{ vault.name }}</h1>
      </div>

      <form class="card stack" data-testid="vault-prompt" @submit.prevent="open">
        <div class="stack-tight">
          <h2 class="title-2">{{ t('vault.promptTitle') }}</h2>
          <p class="body-sm muted measure">{{ t('vault.promptLead') }}</p>
        </div>

        <div
          v-if="promptNote === 'closed'"
          :id="ids.promptNote"
          class="et-callout et-callout--info"
          role="note"
          data-testid="vault-closed"
        >
          <span class="et-callout__mark" aria-hidden="true">i</span>
          <p class="et-callout__title">{{ t('vault.closed') }}</p>
          <p class="et-callout__body">
            {{ t('vault.closedNext') }}
            <template v-if="draftKept">{{ t('vault.draftKept') }}</template>
          </p>
        </div>
        <div
          v-else-if="promptNote !== null"
          :id="ids.promptNote"
          class="et-callout et-callout--danger"
          role="alert"
          data-testid="vault-refused"
        >
          <span class="et-callout__mark" aria-hidden="true">×</span>
          <p class="et-callout__title">
            {{ promptNote === 'refused' ? t('vault.refused') : t('vault.openFailed') }}
          </p>
          <p class="et-callout__body">
            {{ promptNote === 'refused' ? t('vault.refusedNext') : t('vault.tryAgain') }}
          </p>
        </div>

        <div class="et-field">
          <label class="et-field__label" :for="ids.password">{{ t('vault.password') }}</label>
          <p :id="ids.passwordHint" class="et-field__hint">{{ t('vault.passwordHint') }}</p>
          <input
            :id="ids.password"
            v-model="password"
            class="et-input et-input--mono"
            type="password"
            autocomplete="off"
            spellcheck="false"
            :aria-invalid="promptNote === 'refused' ? 'true' : undefined"
            :aria-describedby="
              promptNote === null ? ids.passwordHint : `${ids.passwordHint} ${ids.promptNote}`
            "
            data-testid="vault-password"
          />
        </div>

        <div>
          <button
            type="submit"
            class="et-btn et-btn--primary"
            :disabled="busy || password === ''"
            data-testid="vault-open-submit"
          >
            {{ t('vault.open') }}
          </button>
        </div>
      </form>

      <section class="card stack-tight" :aria-labelledby="ids.destroy">
        <h2 :id="ids.destroy" class="title-2">{{ t('vault.destroyTitle') }}</h2>
        <p class="body-sm muted measure">{{ t('vault.lostPassword') }}</p>
        <div class="section-action">
          <button
            type="button"
            class="et-btn et-btn--secondary"
            data-testid="vault-destroy"
            @click="destroying = true"
          >
            {{ t('vault.destroy') }}
          </button>
        </div>
      </section>
    </template>

    <template v-else-if="view === 'opened'">
      <div class="stack-tight">
        <div>
          <button type="button" class="et-btn et-btn--quiet et-btn--sm" @click="emit('back')">
            {{ t('vault.backToVaults') }}
          </button>
        </div>
        <div class="section-head">
          <h1 class="title-1" data-testid="vault-name">{{ vault.name }}</h1>
          <button
            type="button"
            class="et-btn et-btn--primary"
            data-testid="add-document"
            @click="startAdding"
          >
            {{ t('vault.add') }}
          </button>
        </div>
        <p class="muted">{{ meta }}</p>
      </div>

      <section class="stack-tight" :aria-labelledby="ids.documents">
        <div class="section-head">
          <h2 :id="ids.documents" class="title-2">{{ t('vault.documentsTitle') }}</h2>
          <p v-if="documents !== null" class="body-sm muted" data-testid="vault-count">
            {{ t('vault.count', { n: documents.length }, documents.length) }}
          </p>
        </div>
        <p class="body-sm muted measure">{{ t('vault.documentsLead') }}</p>

        <div
          v-if="failure !== null"
          class="et-callout et-callout--danger"
          role="alert"
          data-testid="vault-failure"
        >
          <span class="et-callout__mark" aria-hidden="true">×</span>
          <p class="et-callout__title">
            {{ failure.kind === 'delete' ? t('vault.deleteFailed') : t('vault.loadFailed') }}
          </p>
          <div class="et-callout__body">
            <div class="callout-content">
              <p>{{ t('vault.tryAgain') }}</p>
              <div v-if="retryable">
                <button
                  type="button"
                  class="et-btn et-btn--secondary et-btn--sm"
                  data-testid="vault-retry"
                  @click="retry"
                >
                  {{ t('vault.retry') }}
                </button>
              </div>
            </div>
          </div>
        </div>

        <template v-if="documents !== null">
          <div v-if="documents.length === 0" class="et-vaults">
            <div class="et-empty" data-testid="vault-empty">
              <p>{{ t('vault.empty') }}</p>
            </div>
          </div>
          <ul v-else class="et-vaults" data-testid="document-list">
            <li
              v-for="document in documents"
              :key="document.id"
              class="et-vault"
              data-testid="document-row"
            >
              <span class="et-vault__lock">
                <svg
                  aria-hidden="true"
                  width="24"
                  height="24"
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  stroke-width="1.5"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                >
                  <path d="M7 3h7l4 4v14H7z" />
                  <path d="M14 3v4h4M10 12h5M10 16h5" />
                </svg>
              </span>
              <div class="et-vault__main">
                <p class="et-vault__name" data-testid="document-title">{{ document.title }}</p>
              </div>
              <div class="button-row">
                <button
                  type="button"
                  class="et-btn et-btn--secondary et-btn--sm"
                  :aria-label="t('vault.readNamed', { title: document.title })"
                  data-testid="read-document"
                  @click="read(document.id)"
                >
                  {{ t('vault.read') }}
                </button>
                <button
                  type="button"
                  class="et-btn et-btn--secondary et-btn--sm"
                  :aria-label="t('vault.deleteNamed', { title: document.title })"
                  data-testid="delete-document"
                  @click="pendingDelete = document"
                >
                  {{ t('vault.delete') }}
                </button>
              </div>
            </li>
          </ul>
        </template>
      </section>

      <section class="card stack-tight" :aria-labelledby="ids.destroy">
        <h2 :id="ids.destroy" class="title-2">{{ t('vault.destroyTitle') }}</h2>
        <p class="body-sm muted measure">{{ t('vault.destroyLead') }}</p>
        <div class="section-action">
          <button
            type="button"
            class="et-btn et-btn--secondary"
            data-testid="vault-destroy"
            @click="destroying = true"
          >
            {{ t('vault.destroy') }}
          </button>
        </div>
      </section>

      <DeleteDialog
        v-if="pendingDelete !== null"
        :title="pendingDelete.title"
        @confirm="confirmDelete"
        @cancel="pendingDelete = null"
      />
    </template>

    <template v-else-if="view === 'add'">
      <div class="stack-tight">
        <div>
          <button type="button" class="et-btn et-btn--quiet et-btn--sm" @click="showOpened">
            {{ t('vault.backTo', { name: vault.name }) }}
          </button>
        </div>
        <h1 class="title-1">{{ t('document.addTitle') }}</h1>
      </div>

      <form class="stack" data-testid="document-form" @submit.prevent="save">
        <div class="card stack">
          <div class="et-field">
            <label class="et-field__label" :for="ids.title">{{ t('document.title') }}</label>
            <input
              :id="ids.title"
              v-model="draft.title"
              class="et-input"
              type="text"
              data-testid="document-title-input"
            />
          </div>
          <div class="et-field">
            <label class="et-field__label" :for="ids.body">{{ t('document.body') }}</label>
            <p :id="ids.bodyHint" class="et-field__hint">{{ t('document.bodyHint') }}</p>
            <textarea
              :id="ids.body"
              v-model="draft.body"
              class="et-input"
              rows="12"
              :aria-describedby="ids.bodyHint"
              data-testid="document-body-input"
            ></textarea>
          </div>
        </div>

        <div
          v-if="addFailed"
          class="et-callout et-callout--danger"
          role="alert"
          data-testid="add-error"
        >
          <span class="et-callout__mark" aria-hidden="true">×</span>
          <p class="et-callout__title">{{ t('document.addFailed') }}</p>
          <p class="et-callout__body">{{ t('document.addFailedNext') }}</p>
        </div>

        <div class="button-row">
          <button
            type="submit"
            class="et-btn et-btn--primary"
            :disabled="busy || draft.title.trim() === ''"
            data-testid="document-save"
          >
            {{ t('document.save') }}
          </button>
          <button type="button" class="et-btn et-btn--secondary" @click="showOpened">
            {{ t('document.cancel') }}
          </button>
        </div>
      </form>
    </template>

    <template v-else-if="view === 'document' && reading !== null">
      <div class="stack-tight">
        <div>
          <button type="button" class="et-btn et-btn--quiet et-btn--sm" @click="showOpened">
            {{ t('vault.backTo', { name: vault.name }) }}
          </button>
        </div>
        <h1 class="title-1" data-testid="document-heading">{{ reading.title }}</h1>
      </div>

      <article class="card">
        <p class="document-body" data-testid="document-body">{{ reading.body }}</p>
      </article>

      <div>
        <button
          type="button"
          class="et-btn et-btn--primary"
          data-testid="document-done"
          @click="showOpened"
        >
          {{ t('document.done') }}
        </button>
      </div>
    </template>

    <DestroyDialog
      v-if="destroying"
      :vault="vault"
      :documents="view === 'prompt' ? undefined : documents?.length"
      @destroyed="emit('destroyed', vault.id)"
      @cancel="destroying = false"
      @signed-out="emit('signed-out')"
    />
  </div>
</template>
