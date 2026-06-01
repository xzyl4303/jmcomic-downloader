<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ComicInSearch, commands, SearchSort } from '../bindings.ts'
import { useMessage } from 'naive-ui'
import ComicCard from '../components/ComicCard.vue'
import FloatLabelInput from '../components/FloatLabelInput.vue'
import { PhBroom, PhFunnelSimple, PhMagnifyingGlass } from '@phosphor-icons/vue'
import { SelectProps } from 'naive-ui'
import { useStore } from '../store.ts'
import { comicCoverSrc } from '../comicCover.ts'

const store = useStore()

const message = useMessage()

const sortOptions: SelectProps['options'] = [
  { label: '最新', value: 'Latest' },
  { label: '最多点击', value: 'View' },
  { label: '最多图片', value: 'Picture' },
  { label: '最多爱心', value: 'Like' },
]
const filterMatchModeOptions: SelectProps['options'] = [
  { label: '全部', value: 'all' },
  { label: '任一', value: 'any' },
]

const searchInput = ref<string>('')
const searching = ref<boolean>(false)
const sortSelected = ref<SearchSort>('Latest')
const searchPage = ref<number>(1)
const filterTags = ref<string[]>([])
const filterMatchMode = ref<'all' | 'any'>('all')
const tagFiltering = ref<boolean>(false)
const detailFilterComicIds = ref<Set<number>>()
const detailSearchFieldsCache = ref<Record<number, string[]>>({})

const searchPageCount = computed(() => {
  const PAGE_SIZE = 80
  if (store.searchResult === undefined) {
    return 0
  }
  const total = store.searchResult.total
  return Math.ceil(total / PAGE_SIZE)
})
const normalizedFilterTags = computed(() => [
  ...new Set(filterTags.value.map(normalizeSearchText).filter((tag) => tag !== '')),
])
const filteredSearchContent = computed(() => {
  const content = store.searchResult?.content ?? []
  if (normalizedFilterTags.value.length === 0) {
    return content
  }

  if (detailFilterComicIds.value !== undefined) {
    return content.filter((comic) => detailFilterComicIds.value?.has(comic.id))
  }

  return content.filter((comic) =>
    matchesFilterTags(getCardSearchFields(comic), normalizedFilterTags.value, filterMatchMode.value),
  )
})
const filterTagOptions = computed<SelectProps['options']>(() => {
  const tags = new Set<string>()

  store.searchResult?.content.forEach((comic) => {
    getCardSearchFields(comic).forEach((field) => {
      const value = field.trim()
      if (value !== '') {
        tags.add(value)
      }
    })
    detailSearchFieldsCache.value[comic.id]?.forEach((field) => {
      const value = field.trim()
      if (value !== '') {
        tags.add(value)
      }
    })
  })

  return [...tags].sort((a, b) => a.localeCompare(b, 'zh-Hans-CN')).map((tag) => ({ label: tag, value: tag }))
})

watch(
  [filterTags, filterMatchMode],
  () => {
    detailFilterComicIds.value = undefined
  },
  { deep: true },
)

watch(
  () => store.searchRequest,
  (request) => {
    if (request === undefined) {
      return
    }

    void searchFromRequest(request.keyword)
  },
)

async function search(keyword: string, page: number, sort: SearchSort) {
  if (searching.value) {
    message.warning('有搜索正在进行，请稍后再试')
    return
  }

  searching.value = true
  detailFilterComicIds.value = undefined
  console.log(keyword, page, sort)
  searchPage.value = page

  const result = await commands.search(keyword, page, sort)
  if (result.status === 'error') {
    console.error(result.error)
    searching.value = false
    return
  }
  const searchResultVariant = result.data
  if ('SearchResult' in searchResultVariant) {
    const respData = searchResultVariant.SearchResult
    if (respData.content.length === 0) {
      message.warning('什么都没有搜到，请尝试其他关键词')
      searching.value = false
      return
    }
    store.searchResult = respData
    if (normalizedFilterTags.value.length > 0) {
      await applyTagFilters()
    }
    console.log(respData)
  } else if ('Comic' in searchResultVariant) {
    const comic = searchResultVariant.Comic
    store.pickedComic = comic
    store.pickedComicCoverUrl = comicCoverSrc({
      comicId: comic.id,
    })
    console.log(comic)
    store.currentTabName = 'chapter'
  }

  searching.value = false
}

async function searchFromRequest(keyword: string) {
  searchInput.value = keyword
  filterTags.value = []
  detailFilterComicIds.value = undefined
  await search(keyword, 1, sortSelected.value)
}

async function applyTagFilters() {
  if (store.searchResult === undefined || normalizedFilterTags.value.length === 0 || tagFiltering.value) {
    return
  }

  tagFiltering.value = true
  try {
    const result = await mapWithConcurrency(store.searchResult.content, 6, async (comic) => {
      const fields = await getDetailSearchFields(comic)
      return {
        id: comic.id,
        matched: matchesFilterTags(fields, normalizedFilterTags.value, filterMatchMode.value),
      }
    })

    detailFilterComicIds.value = new Set(result.filter(({ matched }) => matched).map(({ id }) => id))
  } finally {
    tagFiltering.value = false
  }
}

function clearTagFilters() {
  filterTags.value = []
  detailFilterComicIds.value = undefined
}

function getCardSearchFields(comic: ComicInSearch): string[] {
  return [
    String(comic.id),
    comic.name,
    comic.author,
    comic.category.title,
    comic.categorySub.title,
    comic.isDownloaded ? '已下载' : '未下载',
  ].filter((field): field is string => typeof field === 'string' && field.trim() !== '')
}

async function getDetailSearchFields(comic: ComicInSearch): Promise<string[]> {
  const cachedFields = detailSearchFieldsCache.value[comic.id]
  if (cachedFields !== undefined) {
    return [...getCardSearchFields(comic), ...cachedFields]
  }

  const result = await commands.getComic(comic.id)
  if (result.status === 'error') {
    console.error(result.error)
    return getCardSearchFields(comic)
  }

  const detailFields = [
    result.data.description,
    ...result.data.tags,
    ...result.data.works,
    ...result.data.actors,
    ...result.data.author,
  ].filter((field): field is string => typeof field === 'string' && field.trim() !== '')

  detailSearchFieldsCache.value = {
    ...detailSearchFieldsCache.value,
    [comic.id]: detailFields,
  }

  return [...getCardSearchFields(comic), ...detailFields]
}

function matchesFilterTags(fields: string[], tags: string[], mode: 'all' | 'any') {
  const normalizedFields = fields.map(normalizeSearchText)
  const matcher = (tag: string) => normalizedFields.some((field) => field.includes(tag))

  return mode === 'all' ? tags.every(matcher) : tags.some(matcher)
}

function normalizeSearchText(value: string) {
  return value.trim().toLowerCase()
}

async function mapWithConcurrency<T, R>(
  items: T[],
  concurrency: number,
  worker: (item: T) => Promise<R>,
): Promise<R[]> {
  const results: R[] = []
  let cursor = 0
  const workers = Array.from({ length: Math.min(concurrency, items.length) }, async () => {
    while (cursor < items.length) {
      const currentIndex = cursor
      cursor += 1
      results[currentIndex] = await worker(items[currentIndex])
    }
  })

  await Promise.all(workers)
  return results
}
</script>

<template>
  <div class="h-full flex flex-col overflow-hidden">
    <div class="flex flex-shrink-0 flex-col gap-2 border-b border-gray-2 p-3">
      <div class="search-row">
        <FloatLabelInput
          class="min-w-0 flex-1"
          label="关键词(jm号也可以)"
          size="small"
          v-model:value="searchInput"
          clearable
          @keydown.enter="search(searchInput.trim(), 1, sortSelected)" />
        <n-select
          class="w-34"
          v-model:value="sortSelected"
          :options="sortOptions"
          :show-checkmark="false"
          size="small"
          @update-value="search(searchInput.trim(), 1, $event)" />
        <n-button
          :loading="searching"
          type="primary"
          size="small"
          class="w-10"
          @click="search(searchInput.trim(), 1, sortSelected)">
          <template #icon>
            <n-icon size="22">
              <PhMagnifyingGlass />
            </n-icon>
          </template>
        </n-button>
      </div>

      <div v-if="store.searchResult !== undefined" class="filter-row">
        <n-select
          v-model:value="filterTags"
          class="min-w-0 flex-1"
          multiple
          filterable
          tag
          clearable
          max-tag-count="responsive"
          size="small"
          placeholder="过滤标签"
          :options="filterTagOptions" />
        <n-select
          v-model:value="filterMatchMode"
          class="w-20 flex-shrink-0"
          size="small"
          :show-checkmark="false"
          :options="filterMatchModeOptions" />
        <n-button
          size="small"
          secondary
          :loading="tagFiltering"
          :disabled="normalizedFilterTags.length === 0"
          @click="applyTagFilters">
          <template #icon>
            <n-icon>
              <PhFunnelSimple />
            </n-icon>
          </template>
        </n-button>
        <n-button size="small" secondary :disabled="normalizedFilterTags.length === 0" @click="clearTagFilters">
          <template #icon>
            <n-icon>
              <PhBroom />
            </n-icon>
          </template>
        </n-button>
      </div>

      <div v-if="store.searchResult !== undefined" class="text-xs text-gray-5">
        当前页 {{ filteredSearchContent.length }} / {{ store.searchResult.content.length }}，总计
        {{ store.searchResult.total }}
      </div>
    </div>

    <div
      v-if="store.searchResult !== undefined"
      class="min-h-0 flex-1 flex flex-col gap-row-2 overflow-auto box-border px-3 py-2">
      <ComicCard
        v-for="comicInSearch in filteredSearchContent"
        :key="comicInSearch.id"
        :comic-id="comicInSearch.id"
        :comic-image="comicInSearch.image"
        :comic-title="comicInSearch.name"
        :comic-author="comicInSearch.author"
        :comic-category="comicInSearch.category"
        :comic-category-sub="comicInSearch.categorySub"
        :comic-downloaded="comicInSearch.isDownloaded"
        :comic-download-dir="comicInSearch.comicDownloadDir" />
      <n-empty v-if="filteredSearchContent.length === 0" class="m-auto" description="当前页没有匹配结果"></n-empty>
    </div>

    <n-pagination
      v-if="searchPageCount > 0"
      class="box-border flex-shrink-0 border-t border-gray-2 p-2"
      :page-count="searchPageCount"
      :page="searchPage"
      @update:page="search(searchInput.trim(), $event, sortSelected)" />
  </div>
</template>

<style scoped>
.search-row {
  display: grid;
  grid-template-columns: minmax(180px, 1fr) 8.5rem 2.5rem;
  gap: 0.25rem;
}

.filter-row {
  display: grid;
  grid-template-columns: minmax(180px, 1fr) 5rem 2.25rem 2.25rem;
  gap: 0.25rem;
}

@media (max-width: 640px) {
  .search-row {
    grid-template-columns: minmax(0, 1fr) 7.5rem 2.5rem;
  }

  .search-row > :first-child,
  .filter-row > :first-child {
    grid-column: 1 / -1;
  }

  .filter-row {
    grid-template-columns: minmax(0, 1fr) 2.25rem 2.25rem;
  }
}
</style>
