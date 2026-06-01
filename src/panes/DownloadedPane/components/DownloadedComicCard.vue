<script setup lang="ts">
import { Comic, commands } from '../../../bindings.ts'
import { useStore } from '../../../store.ts'
import { PhBookOpen, PhFilePdf, PhFileZip, PhFolderOpen, PhStar } from '@phosphor-icons/vue'
import IconButton from '../../../components/IconButton.vue'
import { openComicPreview } from '../../../useComicPreview.ts'
import { computed, ref, watch } from 'vue'
import { useLocalFavorites } from '../../../useLocalFavorites.ts'
import { comicCoverCandidates, comicCoverSrc } from '../../../comicCover.ts'

const TAG_LIMIT = 6

const store = useStore()
const { createLocalFavoriteFromComic, isLocalFavorite, toggleLocalFavoriteComic } = useLocalFavorites()
const tagsExpanded = ref<boolean>(false)
const coverCandidateIndex = ref<number>(0)

const props = defineProps<{
  comic: Comic
  checkboxChecked: (comic: Comic) => boolean
  handleCheckboxClick: (comic: Comic) => void
  handleContextMenu: (comic: Comic) => void
}>()

const isLocalFavoriteComic = computed(() => isLocalFavorite(props.comic.id))
const fallbackCoverSrc = computed(() => comicCoverSrc({ comicId: props.comic.id }))
const coverCandidates = computed(() =>
  comicCoverCandidates({
    comicId: props.comic.id,
    comicDownloadDir: props.comic.comicDownloadDir ?? null,
    preferLocal: true,
  }),
)
const coverSrc = computed(() => coverCandidates.value[coverCandidateIndex.value] ?? '')
const normalizedTags = computed(() => normalizeTags(props.comic.tags))
const normalizedWorks = computed(() => normalizeTags(props.comic.works))
const worksText = computed(() => normalizedWorks.value.join('、'))
const visibleTags = computed(() => {
  if (tagsExpanded.value) {
    return normalizedTags.value
  }

  return normalizedTags.value.slice(0, TAG_LIMIT)
})
const hiddenTagCount = computed(() => {
  if (tagsExpanded.value) {
    return 0
  }

  return Math.max(normalizedTags.value.length - visibleTags.value.length, 0)
})

watch(
  () => props.comic.id,
  () => {
    tagsExpanded.value = false
    coverCandidateIndex.value = 0
  },
)

function pickComic() {
  store.pickedComic = props.comic
  store.pickedComicCoverUrl = fallbackCoverSrc.value
  store.currentTabName = 'chapter'
}

async function previewComic() {
  await openComicPreview(props.comic)
}

async function toggleLocalFavorite() {
  await toggleLocalFavoriteComic(createLocalFavoriteFromComic(props.comic))
}

function openTag(tag: string) {
  const normalizedTag = tag.trim()
  if (normalizedTag === '') {
    return
  }

  store.tagRequest = {
    tag: normalizedTag,
    nonce: Date.now(),
    replace: true,
  }
  store.currentTabName = 'tag'
}

function expandTags() {
  tagsExpanded.value = true
}

function normalizeTags(tags: string[]) {
  return [...new Set(tags.map((tag) => tag.trim()).filter((tag) => tag !== ''))]
}

function handleCoverError() {
  if (coverCandidateIndex.value < coverCandidates.value.length - 1) {
    coverCandidateIndex.value += 1
  }
}

async function exportCbz() {
  store.progressesPaneTabName = 'export'
  const result = await commands.exportCbz(props.comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
}

async function exportPdf() {
  store.progressesPaneTabName = 'export'
  const result = await commands.exportPdf(props.comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
}

async function showComicDownloadDirInFileManager() {
  if (store.config === undefined) {
    return
  }

  const comicDownloadDir = props.comic.comicDownloadDir

  if (comicDownloadDir === undefined || comicDownloadDir === null) {
    console.error('comicDownloadDir的值为undefined或null')
    return
  }

  const result = await commands.showPathInFileManager(comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}
</script>

<template>
  <div
    class="downloaded-card flex relative border border-solid rounded-md border-gray-2 p-1"
    @contextmenu="handleContextMenu(comic)">
    <n-checkbox
      size="large"
      class="absolute top-3 left-3 z-1"
      :checked="checkboxChecked(comic)"
      @click="handleCheckboxClick(comic)" />
    <img
      class="downloaded-card-cover object-cover mr-4"
      :src="coverSrc"
      alt=""
      :draggable="false"
      referrerpolicy="no-referrer"
      @error="handleCoverError" />
    <div class="flex flex-col w-full">
      <span
        class="font-bold text-lg line-clamp-2 cursor-pointer transition-colors duration-200 hover:text-blue-5"
        @click="pickComic">
        {{ comic.name }}
      </span>
      <span class="text-red">作者：{{ comic.author }}</span>
      <div class="downloaded-card-meta min-w-0">
        <span class="flex-shrink-0 text-gray-5">作品：</span>
        <span v-if="normalizedWorks.length > 0" class="min-w-0 truncate" :title="worksText">{{ worksText }}</span>
        <span v-else class="text-xs text-gray-4">暂无</span>
      </div>
      <div class="downloaded-card-tags min-w-0">
        <span class="flex-shrink-0 text-gray-5">标签：</span>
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
        <span v-else class="text-xs text-gray-4">暂无</span>
      </div>
      <div class="flex mt-auto gap-col-2">
        <IconButton
          :class="{ 'text-orange': isLocalFavoriteComic }"
          :title="isLocalFavoriteComic ? '取消本地收藏' : '加入本地收藏'"
          @click="toggleLocalFavorite">
          <PhStar :size="24" :weight="isLocalFavoriteComic ? 'fill' : 'regular'" />
        </IconButton>

        <IconButton title="预览漫画" @click="previewComic">
          <PhBookOpen :size="24" />
        </IconButton>

        <IconButton title="打开下载目录" @click="showComicDownloadDirInFileManager">
          <PhFolderOpen :size="24" />
        </IconButton>

        <IconButton class="ml-auto" title="导出cbz" @click="exportCbz">
          <PhFileZip :size="24" />
        </IconButton>

        <IconButton title="导出pdf" @click="exportPdf">
          <PhFilePdf :size="24" />
        </IconButton>
      </div>
    </div>
  </div>
</template>

<style scoped>
.downloaded-card-cover {
  width: 8rem;
  aspect-ratio: 3 / 4;
  flex-shrink: 0;
}

.downloaded-card-tags {
  @apply flex items-start gap-1 text-xs text-gray-6;
}

.downloaded-card-meta {
  @apply flex items-center gap-1 text-xs text-gray-6;
}

.tag-list {
  @apply flex flex-wrap gap-1;
}

.tag-chip,
.more-tags {
  @apply inline-flex max-w-full items-center rounded px-1.5 py-0.5 text-xs leading-4;
}

.tag-chip {
  @apply border-0 bg-[rgba(24,160,88,0.12)] text-green-7 cursor-pointer;
}

.tag-chip:hover {
  @apply underline;
}

.more-tags {
  @apply border-0 bg-gray-1 cursor-pointer text-gray-5;
}

.more-tags:hover {
  @apply underline;
}

@media (max-width: 520px) {
  .downloaded-card-cover {
    width: 5.5rem;
    @apply mr-2;
  }
}
</style>
