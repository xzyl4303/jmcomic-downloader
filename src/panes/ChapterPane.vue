<script setup lang="ts">
import { SelectionArea, SelectionEvent } from '@viselect/vue'
import { computed, nextTick, ref, watch, watchEffect } from 'vue'
import { ChapterInfo, commands, DownloadTaskState } from '../bindings.ts'
import { useStore } from '../store.ts'
import { PhArrowClockwise, PhBookOpen, PhDownloadSimple, PhFolderOpen, PhImages, PhStar } from '@phosphor-icons/vue'
import IconButton from '../components/IconButton.vue'
import { openComicPreview } from '../useComicPreview.ts'
import { useLocalFavorites } from '../useLocalFavorites.ts'
import { comicCoverCandidates } from '../comicCover.ts'

const store = useStore()
const { createLocalFavoriteFromComic, isLocalFavorite, toggleLocalFavoriteComic } = useLocalFavorites()

const dropdownX = ref<number>(0)
const dropdownY = ref<number>(0)
const showDropdown = ref<boolean>(false)
const dropdownOptions = [
  {
    label: '勾选',
    key: 'check',
    props: {
      onClick: () => {
        // 只有未勾选的才会被勾选
        ;[...selectedIds.value]
          .filter((id) => !checkedIds.value.includes(id))
          .forEach((id) => checkedIds.value.push(id))
        showDropdown.value = false
      },
    },
  },
  {
    label: '取消勾选',
    key: 'uncheck',
    props: {
      onClick: () => {
        checkedIds.value = checkedIds.value.filter((id) => !selectedIds.value.has(id))
        showDropdown.value = false
      },
    },
  },
  {
    label: '全选',
    key: 'check all',
    props: {
      onClick: () => {
        // 只有未锁定的才会被勾选
        store.pickedComic?.chapterInfos
          ?.filter((c) => c.isDownloaded !== true && !checkedIds.value.includes(c.chapterId))
          .forEach((c) => checkedIds.value.push(c.chapterId))
        showDropdown.value = false
      },
    },
  },
  {
    label: '取消全选',
    key: 'uncheck all',
    props: {
      onClick: () => {
        checkedIds.value.length = 0
        showDropdown.value = false
      },
    },
  },
]
const checkedIds = ref<number[]>([])
const selectedIds = ref<Set<number>>(new Set())
const selectionAreaRef = ref<InstanceType<typeof SelectionArea>>()
const coverCandidateIndex = ref<number>(0)
const FIRST_CHAPTER_GALLERY_LIMIT = 15
const firstChapterGalleryImages = ref<string[]>([])
const firstChapterGalleryLoading = ref<boolean>(false)
const firstChapterGalleryError = ref<string>('')
const firstChapterGalleryTitle = ref<string>('')
const firstChapterGalleryPageCount = ref<number>(0)
let firstChapterGallerySessionId = 0

type State = DownloadTaskState | 'Idle'
const chapterInfos = computed<(ChapterInfo & { state: State })[]>(() => {
  const pickedComic = store.pickedComic

  if (pickedComic === undefined) {
    return []
  }

  return pickedComic.chapterInfos.map((chapterInfo) => {
    const progressData = store.progresses.get(chapterInfo.chapterId)
    if (progressData === undefined) {
      return {
        ...chapterInfo,
        state: 'Idle',
      }
    }
    return {
      ...chapterInfo,
      state: progressData.state,
    }
  })
})

const chapterCount = computed(() => chapterInfos.value.length)
const downloadedChapterCount = computed(() => chapterInfos.value.filter((c) => c.isDownloaded === true).length)
const downloadingChapterCount = computed(
  () => chapterInfos.value.filter((c) => c.isDownloaded !== true && isDownloading(c.state)).length,
)
const checkedCount = computed(() => checkedIds.value.length)
const comicAuthors = computed(() => store.pickedComic?.author.join('、') || '未知')
const comicWorks = computed(() => store.pickedComic?.works.join('、') || '暂无作品信息')
const comicDescription = computed(() => store.pickedComic?.description || '暂无简介')
const comicCoverCandidatesForPickedComic = computed(() => {
  if (store.pickedComic === undefined) {
    return []
  }

  const pickedComicCoverUrl = store.pickedComicCoverUrl.trim()
  const candidates = comicCoverCandidates({
    comicId: store.pickedComic.id,
    image: pickedComicCoverUrl === '' ? null : pickedComicCoverUrl,
    comicDownloadDir: store.pickedComic.comicDownloadDir ?? null,
    preferLocal: store.pickedComic.isDownloaded === true,
  })

  return candidates
})
const comicCoverUrl = computed(() => comicCoverCandidatesForPickedComic.value[coverCandidateIndex.value] ?? '')
const firstChapterId = computed(() => chapterInfos.value[0]?.chapterId)
const isPickedComicLocalFavorite = computed(() => {
  if (store.pickedComic === undefined) {
    return false
  }

  return isLocalFavorite(store.pickedComic.id)
})

watch(
  () => store.pickedComic,
  () => {
    checkedIds.value = []
    selectedIds.value.clear()
    selectionAreaRef.value?.selection?.clearSelection()
    coverCandidateIndex.value = 0
  },
)

watch(
  () => [store.pickedComic?.id, firstChapterId.value],
  () => {
    void loadFirstChapterGallery()
  },
  { immediate: true },
)

watchEffect(() => {
  if (store.pickedComic === undefined) {
    return
  }
  // 只保留未下载的章节
  // TODO: 改用set效率更高
  const notDownloadedChapterIds = chapterInfos.value
    .filter((c) => c.isDownloaded !== true && !isDownloading(c.state))
    .map((c) => c.chapterId)
  checkedIds.value = checkedIds.value.filter((id) => notDownloadedChapterIds.includes(id))
})

function extractIds(elements: Element[]): number[] {
  return elements
    .map((element) => element.getAttribute('data-key'))
    .filter(Boolean)
    .map(Number)
    .filter((id) => {
      const chapterInfo = store.pickedComic?.chapterInfos.find((c) => c.chapterId === id)
      if (chapterInfo === undefined) {
        return false
      }
      return chapterInfo.isDownloaded !== true
    })
}

function unselectAll({ event, selection }: SelectionEvent) {
  if (!event?.ctrlKey && !event?.metaKey) {
    selection.clearSelection()
    selectedIds.value.clear()
  }
}

function updateSelectedIds({
  store: {
    changed: { added, removed },
  },
}: SelectionEvent) {
  extractIds(added).forEach((id) => selectedIds.value.add(id))
  extractIds(removed).forEach((id) => selectedIds.value.delete(id))
}

async function onContextMenu(e: MouseEvent) {
  showDropdown.value = false
  await nextTick()
  showDropdown.value = true
  dropdownX.value = e.clientX
  dropdownY.value = e.clientY
}

async function downloadChapters() {
  if (store.pickedComic === undefined) {
    return
  }
  // 下载勾选的章节
  const chapterIdsToDownload = store.pickedComic.chapterInfos
    .filter((c) => c.isDownloaded !== true && checkedIds.value.includes(c.chapterId))
    .map((c) => c.chapterId)
  for (const chapterId of chapterIdsToDownload) {
    // 创建下载任务
    const result = await commands.createDownloadTask(store.pickedComic, chapterId)
    if (result.status === 'error') {
      console.error(result.error)
    }
  }
}

async function refreshChapters() {
  if (store.pickedComic === undefined) {
    return
  }
  const previousCoverUrl = store.pickedComicCoverUrl
  const result = await commands.getComic(store.pickedComic.id)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  store.pickedComic = result.data
  store.pickedComicCoverUrl = previousCoverUrl
  // TODO: 如果pickedComic已下载，则更新元数据
}

async function previewChapter(chapterId: number) {
  if (store.pickedComic === undefined) {
    return
  }

  await openComicPreview(store.pickedComic, chapterId)
}

async function previewFirstChapter() {
  if (firstChapterId.value === undefined) {
    return
  }

  await previewChapter(firstChapterId.value)
}

async function loadFirstChapterGallery() {
  const comic = store.pickedComic
  const chapterId = firstChapterId.value
  const currentSessionId = ++firstChapterGallerySessionId

  firstChapterGalleryImages.value = []
  firstChapterGalleryError.value = ''
  firstChapterGalleryTitle.value = ''
  firstChapterGalleryPageCount.value = 0

  if (comic === undefined || chapterId === undefined) {
    firstChapterGalleryLoading.value = false
    return
  }

  firstChapterGalleryLoading.value = true

  const manifestResult = await commands.getChapterPreviewManifest(comic, chapterId)
  if (currentSessionId !== firstChapterGallerySessionId) {
    return
  }

  if (manifestResult.status === 'error') {
    console.error(manifestResult.error)
    firstChapterGalleryError.value = manifestResult.error.err_message
    firstChapterGalleryLoading.value = false
    return
  }

  const manifest = manifestResult.data
  const imageRefs = manifest.imageRefs.slice(0, FIRST_CHAPTER_GALLERY_LIMIT)
  firstChapterGalleryTitle.value = manifest.chapterTitle
  firstChapterGalleryPageCount.value = manifest.imageRefs.length
  firstChapterGalleryImages.value = Array.from({ length: imageRefs.length }, () => '')

  await mapWithConcurrency(imageRefs, 4, async (imageRef, index) => {
    const imageResult = await commands.loadChapterPreviewImage(imageRef)
    if (currentSessionId !== firstChapterGallerySessionId) {
      return
    }

    if (imageResult.status === 'error') {
      console.error(imageResult.error)
      return
    }

    const nextImages = [...firstChapterGalleryImages.value]
    nextImages[index] = imageResult.data.dataUrl
    firstChapterGalleryImages.value = nextImages
  })

  if (currentSessionId === firstChapterGallerySessionId) {
    firstChapterGalleryLoading.value = false
  }
}

async function togglePickedComicLocalFavorite() {
  if (store.pickedComic === undefined) {
    return
  }

  await toggleLocalFavoriteComic(createLocalFavoriteFromComic(store.pickedComic))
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

async function showComicDownloadDirInFileManager() {
  if (store.pickedComic === undefined) {
    return
  }

  const comicDownloadDir = store.pickedComic.comicDownloadDir
  if (comicDownloadDir === undefined || comicDownloadDir === null) {
    console.error('comicDownloadDir的值为undefined或null')
    return
  }

  const result = await commands.showPathInFileManager(comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

function isDownloading(state: State) {
  return state === 'Pending' || state === 'Downloading' || state === 'Paused'
}

function handleCoverError() {
  if (coverCandidateIndex.value < comicCoverCandidatesForPickedComic.value.length - 1) {
    coverCandidateIndex.value += 1
  }
}

async function mapWithConcurrency<T>(
  items: T[],
  concurrency: number,
  worker: (item: T, index: number) => Promise<void>,
) {
  let cursor = 0
  const workers = Array.from({ length: Math.min(concurrency, items.length) }, async () => {
    while (cursor < items.length) {
      const currentIndex = cursor
      cursor += 1
      await worker(items[currentIndex], currentIndex)
    }
  })

  await Promise.all(workers)
}
</script>

<template>
  <div class="h-full box-border flex flex-col overflow-hidden">
    <n-empty v-if="store.pickedComic === undefined" class="m-auto" description="请先进行漫画搜索"></n-empty>

    <div v-else class="chapter-detail-layout min-h-0 flex-1 flex flex-col overflow-hidden">
      <section class="comic-summary flex flex-shrink-0 gap-3 border-b border-gray-2 p-3">
        <img
          class="comic-summary-cover flex-shrink-0 rounded object-cover"
          :src="comicCoverUrl"
          alt=""
          referrerpolicy="no-referrer"
          @error="handleCoverError" />

        <div class="min-w-0 flex-1 flex flex-col gap-2">
          <div class="flex items-start gap-2">
            <div class="min-w-0 flex-1">
              <div class="flex items-center gap-1 text-xs text-gray-5">
                <PhImages :size="16" />
                <span>漫画图廊 #{{ store.pickedComic.id }}</span>
              </div>
              <h2 class="m-0 line-clamp-2 text-lg font-bold leading-tight">{{ store.pickedComic.name }}</h2>
            </div>

            <div class="comic-actions flex flex-shrink-0 items-center gap-1">
              <IconButton
                :class="{ 'text-orange': isPickedComicLocalFavorite }"
                :title="isPickedComicLocalFavorite ? '取消本地收藏' : '加入本地收藏'"
                @click="togglePickedComicLocalFavorite">
                <PhStar :size="22" :weight="isPickedComicLocalFavorite ? 'fill' : 'regular'" />
              </IconButton>
              <n-button size="small" secondary @click="refreshChapters">
                <template #icon>
                  <n-icon>
                    <PhArrowClockwise />
                  </n-icon>
                </template>
                刷新
              </n-button>
              <n-button size="small" type="primary" :disabled="checkedCount === 0" @click="downloadChapters">
                <template #icon>
                  <n-icon>
                    <PhDownloadSimple />
                  </n-icon>
                </template>
                下载 {{ checkedCount }}
              </n-button>
              <IconButton
                v-if="store.pickedComic.isDownloaded"
                class="flex-shrink-0"
                title="打开下载目录"
                @click="showComicDownloadDirInFileManager">
                <PhFolderOpen :size="22" />
              </IconButton>
            </div>
          </div>

          <div class="flex flex-wrap gap-1.5 text-xs">
            <span class="rounded bg-gray-1 px-2 py-1 text-gray-6">章节 {{ chapterCount }}</span>
            <span class="rounded bg-[rgba(24,160,88,0.12)] px-2 py-1 text-green-7">
              已下载 {{ downloadedChapterCount }}
            </span>
            <span class="rounded bg-[rgba(114,46,209,0.12)] px-2 py-1 text-purple-7">
              下载中 {{ downloadingChapterCount }}
            </span>
          </div>

          <div class="min-w-0 text-xs leading-5">
            <div class="truncate">
              <span class="text-red">作者：</span>
              {{ comicAuthors }}
            </div>
            <div class="flex min-w-0 items-start gap-1">
              <span class="flex-shrink-0 text-gray-5">标签：</span>
              <div v-if="store.pickedComic.tags.length > 0" class="min-w-0 flex flex-wrap gap-1">
                <n-tag
                  v-for="tag in store.pickedComic.tags"
                  :key="tag"
                  class="cursor-pointer"
                  size="small"
                  round
                  :bordered="false"
                  @click="openTag(tag)">
                  {{ tag }}
                </n-tag>
              </div>
              <span v-else>暂无标签</span>
            </div>
            <div class="truncate">
              <span class="text-gray-5">作品：</span>
              {{ comicWorks }}
            </div>
          </div>

          <p class="m-0 line-clamp-2 text-xs text-gray-6">{{ comicDescription }}</p>
        </div>
      </section>

      <section class="flex flex-shrink-0 flex-col gap-2 border-b border-gray-2 px-3 py-2">
        <div class="flex items-center gap-2">
          <div class="min-w-0 flex-1">
            <div class="text-sm font-medium">章节图廊</div>
            <div class="truncate text-xs text-gray-5">
              {{ firstChapterGalleryTitle || '第一章' }} 前
              {{ Math.min(FIRST_CHAPTER_GALLERY_LIMIT, firstChapterGalleryPageCount) }} 页
              <span v-if="firstChapterGalleryPageCount > 0">/ 共 {{ firstChapterGalleryPageCount }} 页</span>
            </div>
          </div>
          <n-button size="small" secondary :disabled="firstChapterId === undefined" @click="previewFirstChapter">
            <template #icon>
              <n-icon>
                <PhBookOpen />
              </n-icon>
            </template>
            预览
          </n-button>
        </div>

        <n-spin :show="firstChapterGalleryLoading">
          <div v-if="firstChapterGalleryImages.length > 0" class="first-chapter-strip flex gap-2 overflow-x-auto pb-1">
            <button
              v-for="(imageDataUrl, index) in firstChapterGalleryImages"
              :key="index"
              class="relative h-30 w-22 flex-shrink-0 overflow-hidden rounded border border-solid border-gray-2 bg-gray-1 p-0"
              type="button"
              @click="previewFirstChapter">
              <img
                v-if="imageDataUrl !== ''"
                class="h-full w-full object-cover"
                :src="imageDataUrl"
                alt=""
                :draggable="false" />
              <div v-else class="h-full flex items-center justify-center text-xs text-gray-5">加载中</div>
              <span class="absolute left-1 top-1 rounded bg-black/55 px-1 text-xs text-white">{{ index + 1 }}</span>
            </button>
          </div>
          <div v-else-if="firstChapterGalleryError !== ''" class="rounded bg-red-1 px-2 py-3 text-xs text-red">
            {{ firstChapterGalleryError }}
          </div>
          <n-empty v-else description="暂无首章预览"></n-empty>
        </n-spin>
      </section>

      <div class="flex flex-shrink-0 items-center gap-2 px-3 py-2">
        <div class="min-w-0 flex-1">
          <div class="text-sm font-medium">章节列表</div>
          <div class="truncate text-xs text-gray-5">左键拖动进行框选，右键打开菜单</div>
        </div>
      </div>

      <SelectionArea
        ref="selectionAreaRef"
        class="selection-container min-h-0 flex-1 px-3 pb-3 pt-0"
        :options="{ selectables: '.selectable', features: { deselectOnBlur: true } }"
        @contextmenu="onContextMenu"
        @move="updateSelectedIds"
        @start="unselectAll">
        <n-checkbox-group v-model:value="checkedIds" class="chapter-list-grid grid gap-1.5">
          <div
            v-for="{ chapterId, chapterTitle, isDownloaded, state } in chapterInfos"
            :key="chapterId"
            :data-key="chapterId"
            class="selectable flex min-w-0 items-center rounded-sm hover:bg-gray-200!"
            :class="{
              selected: selectedIds.has(chapterId),
              downloaded: isDownloaded,
              downloading: !isDownloaded && isDownloading(state),
            }">
            <n-checkbox
              class="min-w-0 flex-1"
              :value="chapterId"
              :label="chapterTitle"
              :disabled="isDownloaded === true || isDownloading(state)" />
            <IconButton class="flex-shrink-0" title="预览章节" @click.stop="previewChapter(chapterId)">
              <PhBookOpen :size="20" />
            </IconButton>
          </div>
        </n-checkbox-group>
      </SelectionArea>
    </div>

    <n-dropdown
      placement="bottom-start"
      trigger="manual"
      :x="dropdownX"
      :y="dropdownY"
      :options="dropdownOptions"
      :show="showDropdown"
      :on-clickoutside="() => (showDropdown = false)" />
  </div>
</template>

<style scoped>
.selection-container {
  @apply select-none overflow-auto;
}

.chapter-detail-layout {
  scrollbar-gutter: stable;
}

.first-chapter-strip {
  scrollbar-width: thin;
}

.chapter-list-grid {
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
}

.comic-summary-cover {
  width: 8rem;
  aspect-ratio: 3 / 4;
}

@media (max-width: 1100px), (max-height: 720px) {
  .chapter-detail-layout {
    @apply overflow-y-auto;
  }

  .selection-container {
    @apply flex-none overflow-visible;
  }
}

@media (max-width: 760px) {
  .comic-summary {
    @apply flex-col;
  }

  .comic-summary > img {
    width: 7rem;
  }

  .comic-actions {
    @apply flex-wrap justify-end;
  }

  .first-chapter-strip button {
    @apply h-26 w-19;
  }

  .chapter-list-grid {
    grid-template-columns: repeat(auto-fill, minmax(128px, 1fr));
  }
}

@media (max-width: 520px) {
  .comic-summary {
    @apply p-2;
  }

  .comic-summary > img {
    width: 6rem;
  }

  .first-chapter-strip button {
    @apply h-22 w-16;
  }

  .chapter-list-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}

.selection-container .selected {
  @apply bg-[rgb(204,232,255)];
}

.selection-container .downloaded {
  @apply bg-[rgba(24,160,88,0.16)];
}

.selection-container .downloading {
  @apply bg-[rgba(114,46,209,0.16)];
}

:deep(.n-checkbox__label) {
  @apply min-w-0 overflow-hidden whitespace-nowrap text-ellipsis;
}

:global(.selection-area) {
  @apply bg-[rgba(46,115,252,0.5)];
}
</style>
