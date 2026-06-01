<script setup lang="ts">
import { CategoryRespData, CategorySubRespData, Comic, commands } from '../bindings.ts'
import { useStore } from '../store.ts'
import IconButton from './IconButton.vue'
import { PhBookOpen, PhDownloadSimple, PhFolderOpen, PhStar } from '@phosphor-icons/vue'
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { openComicPreview } from '../useComicPreview.ts'
import { useLocalFavorites } from '../useLocalFavorites.ts'
import { findComicCategoryOption } from '../categoryOptions.ts'
import { comicCoverCandidates } from '../comicCover.ts'

const TAG_LIMIT = 5

const store = useStore()
const { createLocalFavoriteFromCard, isLocalFavorite, toggleLocalFavoriteComic } = useLocalFavorites()
const previewing = ref<boolean>(false)
const cardRef = ref<HTMLElement>()
const loadingDetails = ref<boolean>(false)
const loadedDetails = ref<boolean>(false)
const comicDetail = ref<Comic>()
const detailTags = ref<string[]>([])
const detailWorks = ref<string[]>([])
const tagsExpanded = ref<boolean>(false)
const coverCandidateIndex = ref<number>(0)
let visibilityObserver: IntersectionObserver | undefined

const props = defineProps<{
  comicId: number
  comicImage?: string | null
  comicTitle: string
  comicAuthor: string
  comicCategory: CategoryRespData
  comicCategorySub: CategorySubRespData
  comicDownloaded: boolean
  comicDownloadDir: string
  comicTags?: string[]
  comicWorks?: string[]
}>()

const isLocalFavoriteComic = computed(() => isLocalFavorite(props.comicId))
const categoryEntry = computed(() => findComicCategoryOption(props.comicCategory.id ?? props.comicCategory.title))
const coverCandidates = computed(() => comicCoverCandidates({ comicId: props.comicId, image: props.comicImage ?? null }))
const coverSrc = computed(() => coverCandidates.value[coverCandidateIndex.value] ?? '')
const normalizedProvidedTags = computed(() => normalizeTags(props.comicTags ?? []))
const normalizedProvidedWorks = computed(() => normalizeTags(props.comicWorks ?? []))
const hasProvidedDetails = computed(
  () => normalizedProvidedTags.value.length > 0 && normalizedProvidedWorks.value.length > 0,
)
const displayedTags = computed(() => {
  if (normalizedProvidedTags.value.length > 0) {
    return normalizedProvidedTags.value
  }

  return detailTags.value
})
const displayedWorks = computed(() => {
  if (normalizedProvidedWorks.value.length > 0) {
    return normalizedProvidedWorks.value
  }

  return detailWorks.value
})
const worksText = computed(() => displayedWorks.value.join('、'))
const visibleTags = computed(() => {
  if (tagsExpanded.value) {
    return displayedTags.value
  }

  return displayedTags.value.slice(0, TAG_LIMIT)
})
const hiddenTagCount = computed(() => {
  if (tagsExpanded.value) {
    return 0
  }

  return Math.max(displayedTags.value.length - visibleTags.value.length, 0)
})

onMounted(() => {
  if (hasProvidedDetails.value) {
    loadedDetails.value = true
    return
  }

  if (cardRef.value === undefined || !('IntersectionObserver' in window)) {
    void loadDetails()
    return
  }

  visibilityObserver = new IntersectionObserver(
    ([entry]) => {
      if (entry.isIntersecting) {
        visibilityObserver?.disconnect()
        void loadDetails()
      }
    },
    { rootMargin: '120px' },
  )
  visibilityObserver.observe(cardRef.value)
})

onBeforeUnmount(() => {
  visibilityObserver?.disconnect()
})

watch(
  () => props.comicId,
  () => {
    loadedDetails.value = hasProvidedDetails.value
    loadingDetails.value = false
    comicDetail.value = undefined
    detailTags.value = []
    detailWorks.value = []
    tagsExpanded.value = false
    coverCandidateIndex.value = 0
  },
)

watch(
  () => props.comicImage,
  () => {
    coverCandidateIndex.value = 0
  },
)

async function pickComic() {
  const comic = await getComicDetail()
  if (comic === undefined) {
    return
  }

  store.pickedComic = comic
  store.pickedComicCoverUrl = coverSrc.value
  store.currentTabName = 'chapter'
}

async function downloadComic() {
  const result = await commands.downloadComic(props.comicId)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
}

async function previewComic() {
  if (previewing.value) {
    return
  }

  previewing.value = true
  const comic = await getComicDetail()
  previewing.value = false

  if (comic === undefined) {
    return
  }

  await openComicPreview(comic)
}

async function toggleLocalFavorite() {
  await toggleLocalFavoriteComic(createLocalFavoriteFromCard(props))
}

function openCategory() {
  if (categoryEntry.value === undefined) {
    return
  }

  store.categoryRequest = {
    category: categoryEntry.value.key,
    nonce: Date.now(),
  }
  store.currentTabName = 'category'
}

function openTag(tag: string) {
  const normalizedTag = tag.trim()
  if (normalizedTag === '') {
    return
  }

  store.tagRequest = {
    tag: normalizedTag,
    nonce: Date.now(),
    replace: store.currentTabName !== 'tag',
  }
  store.currentTabName = 'tag'
}

function expandTags() {
  tagsExpanded.value = true
}

async function loadDetails() {
  if (loadedDetails.value || loadingDetails.value || hasProvidedDetails.value) {
    return
  }

  loadingDetails.value = true
  await getComicDetail()
  loadingDetails.value = false
  loadedDetails.value = true
}

async function getComicDetail() {
  if (comicDetail.value?.id === props.comicId) {
    return comicDetail.value
  }

  const result = await commands.getComic(props.comicId)
  if (result.status === 'error') {
    console.error(result.error)
    return undefined
  }

  comicDetail.value = result.data
  detailTags.value = normalizeTags(result.data.tags)
  detailWorks.value = normalizeTags(result.data.works)
  return result.data
}

function normalizeTags(tags: string[]) {
  return [...new Set(tags.map((tag) => tag.trim()).filter((tag) => tag !== ''))]
}

function handleCoverError() {
  if (coverCandidateIndex.value < coverCandidates.value.length - 1) {
    coverCandidateIndex.value += 1
  }
}

async function showComicDownloadDirInFileManager() {
  if (store.config === undefined) {
    return
  }
  const result = await commands.showPathInFileManager(props.comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}
</script>

<template>
  <n-card content-style="padding: 0.25rem;" hoverable>
    <div ref="cardRef" class="comic-card-content flex">
      <img
        class="comic-card-cover object-cover mr-4 cursor-pointer transition-transform duration-200 hover:scale-106"
        :src="coverSrc"
        alt=""
        referrerpolicy="no-referrer"
        @error="handleCoverError"
        @click="pickComic" />
      <div class="flex flex-col w-full justify-between">
        <div class="flex flex-col">
          <span
            class="font-bold text-lg line-clamp-2 cursor-pointer transition-colors duration-200 hover:text-blue-5"
            @click="pickComic">
            {{ comicTitle }}
          </span>
          <span class="text-red">作者：{{ comicAuthor }}</span>
          <div class="card-meta-row min-w-0">
            <span class="card-meta-label">分类：</span>
            <button
              v-if="categoryEntry !== undefined"
              class="category-chip"
              type="button"
              :title="`查看${categoryEntry.label}分类`"
              @click.stop="openCategory">
              {{ comicCategory.title }}
            </button>
            <span v-else class="category-chip static">{{ comicCategory.title || '未分类' }}</span>
            <span v-if="comicCategorySub.title" class="category-sub-chip">{{ comicCategorySub.title }}</span>
          </div>
          <div class="card-meta-row min-w-0">
            <span class="card-meta-label">作品：</span>
            <span v-if="displayedWorks.length > 0" class="card-works truncate" :title="worksText">
              {{ worksText }}
            </span>
            <span v-else class="text-xs text-gray-4">{{ loadingDetails ? '加载中' : '暂无' }}</span>
          </div>
          <div class="card-meta-row min-w-0">
            <span class="card-meta-label">标签：</span>
            <div v-if="visibleTags.length > 0" class="tag-list min-w-0">
              <button
                v-for="tag in visibleTags"
                :key="tag"
                class="tag-chip"
                type="button"
                :title="`查看${tag}标签`"
                @click.stop="openTag(tag)">
                {{ tag }}
              </button>
              <button
                v-if="hiddenTagCount > 0"
                class="more-tags"
                type="button"
                title="展开全部标签"
                @click.stop="expandTags">
                +{{ hiddenTagCount }}
              </button>
            </div>
            <span v-else class="text-xs text-gray-4">{{ loadingDetails ? '加载中' : '暂无' }}</span>
          </div>
        </div>
        <div class="flex flex-wrap gap-0.5">
          <IconButton
            :class="{ 'text-orange': isLocalFavoriteComic }"
            :title="isLocalFavoriteComic ? '取消本地收藏' : '加入本地收藏'"
            @click="toggleLocalFavorite">
            <PhStar :size="24" :weight="isLocalFavoriteComic ? 'fill' : 'regular'" />
          </IconButton>
          <IconButton title="预览漫画" @click="previewComic">
            <PhBookOpen :size="24" />
          </IconButton>
          <IconButton v-if="comicDownloaded" title="打开下载目录" @click="showComicDownloadDirInFileManager">
            <PhFolderOpen :size="24" />
          </IconButton>
          <IconButton class="ml-auto" title="一键下载所有章节" @click="downloadComic">
            <PhDownloadSimple :size="24" />
          </IconButton>
        </div>
      </div>
    </div>
  </n-card>
</template>

<style scoped>
.comic-card-cover {
  width: 8rem;
  aspect-ratio: 3 / 4;
  flex-shrink: 0;
}

.card-meta-row {
  @apply flex items-center gap-1 text-xs text-gray-6;
}

.card-meta-label {
  @apply flex-shrink-0 text-gray-5;
}

.category-chip,
.category-sub-chip,
.tag-chip,
.more-tags {
  @apply inline-flex max-w-full items-center rounded bg-gray-1 px-1.5 py-0.5 text-xs leading-4;
}

.category-chip {
  @apply border-0 text-blue-5 cursor-pointer;
}

.category-chip:not(.static):hover,
.tag-chip:hover {
  @apply underline;
}

.category-chip.static {
  @apply text-gray-6 cursor-default;
}

.category-sub-chip {
  @apply text-gray-5;
}

.card-works {
  @apply min-w-0 text-gray-6;
}

.tag-list {
  @apply flex flex-wrap gap-1;
}

.tag-chip {
  @apply border-0 bg-[rgba(24,160,88,0.12)] text-green-7 cursor-pointer;
}

.more-tags {
  @apply border-0 cursor-pointer text-gray-5;
}

.more-tags:hover {
  @apply underline;
}

@media (max-width: 520px) {
  .comic-card-cover {
    width: 5.5rem;
    @apply mr-2;
  }
}
</style>
