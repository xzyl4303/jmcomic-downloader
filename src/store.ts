import { defineStore } from 'pinia'
import { CurrentTabName, ProgressData } from './types.ts'
import {
  Comic,
  Config,
  GetFavoriteResult,
  GetUserProfileRespData,
  GetWeeklyResult,
  LocalFavoriteComic,
  SearchResult,
} from './bindings.ts'
import { ref } from 'vue'
import { ProgressesPaneTabName } from './panes/ProgressesPane/ProgressesPane.vue'

export const useStore = defineStore('store', () => {
  const config = ref<Config>()
  const userProfile = ref<GetUserProfileRespData>()
  const pickedComic = ref<Comic>()
  const pickedComicCoverUrl = ref<string>('')
  const currentTabName = ref<CurrentTabName>('home')
  const progresses = ref<Map<number, ProgressData>>(new Map())
  const getFavoriteResult = ref<GetFavoriteResult>()
  const localFavoriteComics = ref<LocalFavoriteComic[]>([])
  const searchResult = ref<SearchResult>()
  const searchRequest = ref<{ keyword: string; nonce: number }>()
  const categoryRequest = ref<{ category: string; nonce: number }>()
  const tagRequest = ref<{ tag: string; nonce: number; replace?: boolean }>()
  const progressesPaneTabName = ref<ProgressesPaneTabName>('uncompleted')
  const getWeeklyResult = ref<GetWeeklyResult>()

  return {
    config,
    userProfile,
    pickedComic,
    pickedComicCoverUrl,
    currentTabName,
    progresses,
    getFavoriteResult,
    localFavoriteComics,
    searchResult,
    searchRequest,
    categoryRequest,
    tagRequest,
    progressesPaneTabName,
    getWeeklyResult,
  }
})
