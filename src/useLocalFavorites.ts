import { computed } from 'vue'
import { Comic, commands, LocalFavoriteComic } from './bindings.ts'
import { useStore } from './store.ts'

type LocalFavoriteCardSource = {
  comicId: number
  comicTitle: string
  comicAuthor: string
  comicCategory?: { title?: string | null }
  comicCategorySub?: { title?: string | null }
  comicDownloaded: boolean
  comicDownloadDir?: string | null
}

function coverUrl(comicId: number) {
  return `https://cdn-msp3.18comic.vip/media/albums/${comicId}_3x4.jpg`
}

export function createLocalFavoriteFromComic(comic: Comic): LocalFavoriteComic {
  return {
    id: comic.id,
    name: comic.name,
    author: comic.author.join('、'),
    categoryTitle: '',
    categorySubTitle: '',
    description: comic.description,
    image: coverUrl(comic.id),
    isDownloaded: comic.isDownloaded === true,
    comicDownloadDir: comic.comicDownloadDir ?? null,
    addedAt: Date.now(),
  }
}

export function createLocalFavoriteFromCard(source: LocalFavoriteCardSource): LocalFavoriteComic {
  return {
    id: source.comicId,
    name: source.comicTitle,
    author: source.comicAuthor,
    categoryTitle: source.comicCategory?.title ?? '',
    categorySubTitle: source.comicCategorySub?.title ?? '',
    description: null,
    image: coverUrl(source.comicId),
    isDownloaded: source.comicDownloaded,
    comicDownloadDir: source.comicDownloadDir || null,
    addedAt: Date.now(),
  }
}

export function useLocalFavorites() {
  const store = useStore()
  const localFavoriteIds = computed(() => new Set(store.localFavoriteComics.map((comic) => comic.id)))

  function isLocalFavorite(comicId: number) {
    return localFavoriteIds.value.has(comicId)
  }

  async function loadLocalFavoriteComics() {
    const result = await commands.getLocalFavoriteComics()
    if (result.status === 'error') {
      console.error(result.error)
      return false
    }

    store.localFavoriteComics = result.data
    return true
  }

  async function addLocalFavoriteComic(comic: LocalFavoriteComic) {
    const result = await commands.addLocalFavoriteComic(comic)
    if (result.status === 'error') {
      console.error(result.error)
      return false
    }

    store.localFavoriteComics = result.data
    return true
  }

  async function removeLocalFavoriteComic(comicId: number) {
    const result = await commands.removeLocalFavoriteComic(comicId)
    if (result.status === 'error') {
      console.error(result.error)
      return false
    }

    store.localFavoriteComics = result.data
    return true
  }

  async function toggleLocalFavoriteComic(comic: LocalFavoriteComic) {
    if (isLocalFavorite(comic.id)) {
      return await removeLocalFavoriteComic(comic.id)
    }

    return await addLocalFavoriteComic(comic)
  }

  return {
    addLocalFavoriteComic,
    createLocalFavoriteFromCard,
    createLocalFavoriteFromComic,
    isLocalFavorite,
    loadLocalFavoriteComics,
    removeLocalFavoriteComic,
    toggleLocalFavoriteComic,
  }
}
