<script setup lang="ts">
import { computed, ref } from 'vue'
import { LocalFavoriteComic } from '../bindings.ts'
import ComicCard from '../components/ComicCard.vue'
import FloatLabelInput from '../components/FloatLabelInput.vue'
import { useStore } from '../store.ts'
import { useLocalFavorites } from '../useLocalFavorites.ts'
import { PhArrowClockwise } from '@phosphor-icons/vue'

const store = useStore()
const { loadLocalFavoriteComics } = useLocalFavorites()

const keyword = ref<string>('')
const loading = ref<boolean>(false)

const filteredComics = computed(() => {
  const normalizedKeyword = keyword.value.trim().toLowerCase()
  if (normalizedKeyword === '') {
    return store.localFavoriteComics
  }

  return store.localFavoriteComics.filter((comic) => {
    const text = [comic.id, comic.name, comic.author, comic.categoryTitle, comic.categorySubTitle]
      .join(' ')
      .toLowerCase()
    return text.includes(normalizedKeyword)
  })
})

async function refreshLocalFavorites() {
  if (loading.value) {
    return
  }

  loading.value = true
  await loadLocalFavoriteComics()
  loading.value = false
}

function categoryOf(comic: LocalFavoriteComic) {
  return {
    id: '',
    title: comic.categoryTitle || '本地收藏',
  }
}

function categorySubOf(comic: LocalFavoriteComic) {
  return {
    id: '',
    title: comic.categorySubTitle || '',
  }
}
</script>

<template>
  <div class="h-full flex flex-col gap-2">
    <div class="flex flex-shrink-0 items-center gap-2 box-border px-2 pt-2">
      <FloatLabelInput v-model:value="keyword" class="min-w-0 flex-1" label="筛选本地收藏" size="small" clearable />
      <n-button size="small" secondary :loading="loading" @click="refreshLocalFavorites">
        <template #icon>
          <n-icon>
            <PhArrowClockwise />
          </n-icon>
        </template>
        刷新
      </n-button>
    </div>

    <div class="flex flex-shrink-0 items-center px-2 text-xs text-gray-5">
      共 {{ store.localFavoriteComics.length }} 部，当前显示 {{ filteredComics.length }} 部
    </div>

    <div v-if="filteredComics.length > 0" class="min-h-0 flex-1 flex flex-col gap-row-2 overflow-auto box-border px-2">
      <ComicCard
        v-for="comic in filteredComics"
        :key="comic.id"
        :comic-id="comic.id"
        :comic-image="comic.image"
        :comic-title="comic.name"
        :comic-author="comic.author"
        :comic-category="categoryOf(comic)"
        :comic-category-sub="categorySubOf(comic)"
        :comic-downloaded="comic.isDownloaded"
        :comic-download-dir="comic.comicDownloadDir ?? ''" />
    </div>

    <n-empty v-else class="m-auto" description="暂无本地收藏"></n-empty>
  </div>
</template>
