<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { CategoryTimeRange, commands, SearchResult, SearchSort } from '../bindings.ts'
import ComicCard from '../components/ComicCard.vue'
import { PhArrowClockwise, PhHash } from '@phosphor-icons/vue'
import { SelectProps, useMessage } from 'naive-ui'
import { useStore } from '../store.ts'

const PAGE_SIZE = 80

const store = useStore()
const message = useMessage()

const sortOptions: SelectProps['options'] = [
  { label: '最新', value: 'Latest' },
  { label: '最多点击', value: 'View' },
  { label: '最多图片', value: 'Picture' },
  { label: '最多喜欢', value: 'Like' },
]
const timeRangeOptions: SelectProps['options'] = [
  { label: '全部时间', value: 'All' },
  { label: '今日', value: 'Today' },
  { label: '本周', value: 'Week' },
  { label: '本月', value: 'Month' },
]

const selectedTags = ref<string[]>([])
const selectedSort = ref<SearchSort>('Latest')
const selectedTimeRange = ref<CategoryTimeRange>('All')
const currentPage = ref<number>(1)
const loading = ref<boolean>(false)
const result = ref<SearchResult>()

const normalizedSelectedTags = computed(() => normalizeTags(selectedTags.value))
const selectedTagQuery = computed(() => normalizedSelectedTags.value.join(' '))
const tagOptions = computed<SelectProps['options']>(() =>
  normalizedSelectedTags.value.map((tag) => ({
    label: tag,
    value: tag,
  })),
)
const selectedTagTitle = computed(() => {
  if (normalizedSelectedTags.value.length === 0) {
    return '同标签漫画'
  }

  return normalizedSelectedTags.value.map((tag) => `#${tag}`).join(' + ')
})
const pageCount = computed(() => {
  if (result.value === undefined) {
    return 0
  }

  return Math.ceil(result.value.total / PAGE_SIZE)
})

watch(
  () => store.tagRequest,
  (request) => {
    if (request === undefined) {
      return
    }

    const tag = request.tag.trim()
    if (tag === '') {
      return
    }

    selectedTags.value = request.replace === false ? normalizeTags([...selectedTags.value, tag]) : normalizeTags([tag])
    void loadTags(1)
  },
)

async function handleTagsUpdate(tags: string[]) {
  selectedTags.value = normalizeTags(tags)
  if (selectedTags.value.length === 0) {
    result.value = undefined
    return
  }

  await loadTags(1)
}

async function loadTags(page: number) {
  const query = selectedTagQuery.value
  if (query === '') {
    return
  }

  if (loading.value) {
    message.warning('标签内容正在加载，请稍后再试')
    return
  }

  loading.value = true
  currentPage.value = page

  const response = await commands.getTagComics(query, page, selectedSort.value, selectedTimeRange.value)
  loading.value = false

  if (response.status === 'error') {
    console.error(response.error)
    message.error(response.error.err_message)
    return
  }

  result.value = response.data
}

function normalizeTags(tags: string[]) {
  return [...new Set(tags.map((tag) => tag.trim()).filter((tag) => tag !== ''))]
}
</script>

<template>
  <div class="h-full min-h-0 flex flex-col overflow-hidden">
    <div class="flex flex-shrink-0 flex-col gap-2 border-b border-gray-2 p-3">
      <div class="tag-controls">
        <div class="min-w-0">
          <div class="flex min-w-0 items-center gap-1 text-sm font-medium">
            <n-icon class="flex-shrink-0">
              <PhHash />
            </n-icon>
            <span class="truncate">{{ selectedTagTitle }}</span>
          </div>
          <div v-if="result !== undefined" class="truncate text-xs text-gray-5">
            当前页 {{ result.content.length }} / 总计 {{ result.total }}
          </div>
          <div v-else class="truncate text-xs text-gray-5">点击标签，或输入多个标签后按回车同时搜索</div>
        </div>

        <n-select
          :value="selectedTags"
          class="min-w-0"
          :options="tagOptions"
          multiple
          filterable
          tag
          clearable
          :show-checkmark="false"
          size="small"
          placeholder="输入标签后回车"
          @update-value="handleTagsUpdate" />
        <n-select
          v-model:value="selectedSort"
          class="min-w-0"
          :options="sortOptions"
          :show-checkmark="false"
          size="small"
          @update-value="loadTags(1)" />
        <n-select
          v-model:value="selectedTimeRange"
          class="min-w-0"
          :options="timeRangeOptions"
          :show-checkmark="false"
          size="small"
          @update-value="loadTags(1)" />
        <n-button
          size="small"
          secondary
          :loading="loading"
          :disabled="normalizedSelectedTags.length === 0"
          @click="loadTags(currentPage)">
          <template #icon>
            <n-icon>
              <PhArrowClockwise />
            </n-icon>
          </template>
          刷新
        </n-button>
      </div>
    </div>

    <n-spin :show="loading" class="min-h-0 flex-1 overflow-hidden">
      <div v-if="result !== undefined" class="tag-results min-h-0 flex flex-col gap-row-2 overflow-auto px-3 py-2">
        <ComicCard
          v-for="comic in result.content"
          :key="comic.id"
          :comic-id="comic.id"
          :comic-image="comic.image"
          :comic-title="comic.name"
          :comic-author="comic.author"
          :comic-category="comic.category"
          :comic-category-sub="comic.categorySub"
          :comic-downloaded="comic.isDownloaded"
          :comic-download-dir="comic.comicDownloadDir" />
        <n-empty v-if="result.content.length === 0" class="m-auto" description="当前标签暂无内容"></n-empty>
      </div>
      <n-empty v-else-if="!loading" class="m-auto" description="请先从漫画详情页点击标签"></n-empty>
    </n-spin>

    <n-pagination
      v-if="pageCount > 0"
      class="box-border flex-shrink-0 border-t border-gray-2 p-2"
      :page-count="pageCount"
      :page="currentPage"
      @update:page="loadTags" />
  </div>
</template>

<style scoped>
.tag-controls {
  display: grid;
  grid-template-columns: minmax(160px, 1fr) minmax(160px, 1.2fr) 8rem 8rem auto;
  gap: 0.375rem;
  align-items: center;
}

:deep(.n-spin-content) {
  @apply h-full min-h-0 flex flex-col;
}

@media (max-width: 760px) {
  .tag-controls {
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  }

  .tag-controls > :first-child,
  .tag-controls > :last-child {
    grid-column: 1 / -1;
  }
}

@media (max-width: 480px) {
  .tag-controls {
    grid-template-columns: minmax(0, 1fr);
  }

  .tag-controls > * {
    grid-column: 1 / -1;
  }
}
</style>
