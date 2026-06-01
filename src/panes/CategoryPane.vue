<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { CategoryTimeRange, commands, SearchResult, SearchSort } from '../bindings.ts'
import ComicCard from '../components/ComicCard.vue'
import { PhArrowClockwise } from '@phosphor-icons/vue'
import { SelectProps, useMessage } from 'naive-ui'
import { comicCategoryOptions, findComicCategoryOption } from '../categoryOptions.ts'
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

const selectedCategory = ref<string>(comicCategoryOptions[0].key)
const selectedSort = ref<SearchSort>('Latest')
const selectedTimeRange = ref<CategoryTimeRange>('All')
const currentPage = ref<number>(1)
const loading = ref<boolean>(false)
const result = ref<SearchResult>()

const activeCategory = computed(
  () => comicCategoryOptions.find((category) => category.key === selectedCategory.value) ?? comicCategoryOptions[0],
)
const pageCount = computed(() => {
  if (result.value === undefined) {
    return 0
  }

  return Math.ceil(result.value.total / PAGE_SIZE)
})

watch(
  () => store.categoryRequest,
  (request) => {
    if (request === undefined) {
      return
    }

    const category = findComicCategoryOption(request.category)
    if (category === undefined) {
      return
    }

    selectedCategory.value = category.key
    void loadCategory(1)
  },
)

onMounted(() => {
  void loadCategory(1)
})

async function selectCategory(category: string) {
  if (selectedCategory.value === category && result.value !== undefined) {
    return
  }

  selectedCategory.value = category
  await loadCategory(1)
}

async function loadCategory(page: number) {
  if (loading.value) {
    message.warning('分类内容正在加载，请稍后再试')
    return
  }

  loading.value = true
  currentPage.value = page

  const response = await commands.getCategoryComics(
    selectedCategory.value,
    page,
    selectedSort.value,
    selectedTimeRange.value,
  )
  loading.value = false

  if (response.status === 'error') {
    console.error(response.error)
    message.error(response.error.err_message)
    return
  }

  result.value = response.data
}
</script>

<template>
  <div class="h-full min-h-0 flex flex-col overflow-hidden">
    <div class="flex flex-shrink-0 flex-col gap-2 border-b border-gray-2 p-3">
      <div class="category-strip flex gap-1 overflow-x-auto pb-1">
        <n-button
          v-for="category in comicCategoryOptions"
          :key="category.key"
          class="flex-shrink-0"
          size="small"
          :type="selectedCategory === category.key ? 'primary' : 'default'"
          :secondary="selectedCategory !== category.key"
          @click="selectCategory(category.key)">
          {{ category.label }}
        </n-button>
      </div>

      <div class="category-controls">
        <div class="min-w-0">
          <div class="truncate text-sm font-medium">{{ activeCategory.label }}</div>
          <div v-if="result !== undefined" class="truncate text-xs text-gray-5">
            当前页 {{ result.content.length }} / 总计 {{ result.total }}
          </div>
        </div>

        <n-select
          v-model:value="selectedSort"
          class="min-w-0"
          :options="sortOptions"
          :show-checkmark="false"
          size="small"
          @update-value="loadCategory(1)" />
        <n-select
          v-model:value="selectedTimeRange"
          class="min-w-0"
          :options="timeRangeOptions"
          :show-checkmark="false"
          size="small"
          @update-value="loadCategory(1)" />
        <n-button size="small" secondary :loading="loading" @click="loadCategory(currentPage)">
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
      <div v-if="result !== undefined" class="category-results min-h-0 flex flex-col gap-row-2 overflow-auto px-3 py-2">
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
        <n-empty v-if="result.content.length === 0" class="m-auto" description="当前分类暂无内容"></n-empty>
      </div>
      <n-empty v-else-if="!loading" class="m-auto" description="请选择分类"></n-empty>
    </n-spin>

    <n-pagination
      v-if="pageCount > 0"
      class="box-border flex-shrink-0 border-t border-gray-2 p-2"
      :page-count="pageCount"
      :page="currentPage"
      @update:page="loadCategory" />
  </div>
</template>

<style scoped>
.category-strip {
  scrollbar-width: thin;
}

.category-controls {
  display: grid;
  grid-template-columns: minmax(160px, 1fr) 8rem 8rem auto;
  gap: 0.375rem;
  align-items: center;
}

:deep(.n-spin-content) {
  @apply h-full min-h-0 flex flex-col;
}

@media (max-width: 760px) {
  .category-controls {
    grid-template-columns: minmax(0, 1fr) 7rem 7rem;
  }

  .category-controls > :first-child,
  .category-controls > :last-child {
    grid-column: 1 / -1;
  }
}

@media (max-width: 480px) {
  .category-controls {
    grid-template-columns: minmax(0, 1fr);
  }

  .category-controls > * {
    grid-column: 1 / -1;
  }
}
</style>
