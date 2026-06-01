<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { commands, SearchResult, SearchSort } from '../bindings.ts'
import ComicCard from '../components/ComicCard.vue'
import WeeklyPane from './WeeklyPane.vue'

type HomeSection = {
  key: SearchSort | 'Weekly'
  label: string
}

const sections: HomeSection[] = [
  { key: 'Latest', label: '最新' },
  { key: 'View', label: '最多点击' },
  { key: 'Picture', label: '最多图片' },
  { key: 'Like', label: '最多爱心' },
  { key: 'Weekly', label: '周榜' },
]

const activeSection = ref<HomeSection['key']>('Latest')
const loadingSections = ref<Set<SearchSort>>(new Set())
const results = ref<Partial<Record<SearchSort, SearchResult>>>({})

const activeResult = computed(() => {
  if (activeSection.value === 'Weekly') {
    return undefined
  }

  return results.value[activeSection.value]
})
const activeLoading = computed(() => activeSection.value !== 'Weekly' && loadingSections.value.has(activeSection.value))

onMounted(() => {
  if (activeSection.value !== 'Weekly') {
    void loadSection(activeSection.value)
  }
})

async function handleSectionUpdate(section: HomeSection['key']) {
  activeSection.value = section
  if (section === 'Weekly') {
    return
  }

  await loadSection(section)
}

async function loadSection(sort: SearchSort) {
  if (results.value[sort] !== undefined || loadingSections.value.has(sort)) {
    return
  }

  loadingSections.value = new Set([...loadingSections.value, sort])
  const result = await commands.search('', 1, sort)
  const nextLoadingSections = new Set(loadingSections.value)
  nextLoadingSections.delete(sort)
  loadingSections.value = nextLoadingSections

  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  if ('SearchResult' in result.data) {
    results.value = {
      ...results.value,
      [sort]: result.data.SearchResult,
    }
  }
}
</script>

<template>
  <div class="h-full flex flex-col overflow-hidden">
    <n-tabs
      class="home-tabs h-full overflow-hidden"
      v-model:value="activeSection"
      type="line"
      size="small"
      animated
      @update:value="handleSectionUpdate">
      <n-tab-pane
        v-for="section in sections"
        :key="section.key"
        :name="section.key"
        :tab="section.label"
        display-directive="show"
        class="h-full overflow-auto p-0!">
        <WeeklyPane v-if="section.key === 'Weekly'" />
        <n-spin v-else :show="activeLoading">
          <div v-if="activeResult !== undefined" class="flex flex-col gap-row-2 overflow-auto box-border px-3 pb-3">
            <ComicCard
              v-for="comic in activeResult.content"
              :key="comic.id"
              :comic-id="comic.id"
              :comic-image="comic.image"
              :comic-title="comic.name"
              :comic-author="comic.author"
              :comic-category="comic.category"
              :comic-category-sub="comic.categorySub"
              :comic-downloaded="comic.isDownloaded"
              :comic-download-dir="comic.comicDownloadDir" />
          </div>
          <n-empty v-else-if="!activeLoading" description="暂无首页内容"></n-empty>
        </n-spin>
      </n-tab-pane>
    </n-tabs>
  </div>
</template>

<style scoped>
:deep(.home-tabs .n-tabs-nav) {
  @apply px-3;
}
</style>
