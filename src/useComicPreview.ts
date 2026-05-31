import type { initComicReader } from '@hymbz/comic-read-script'
import { commands } from './bindings.ts'
import type { ChapterPreviewManifest, Comic } from './bindings.ts'

type ComicReader = ReturnType<typeof initComicReader>

let reader: ComicReader | undefined
let readerPromise: Promise<ComicReader> | undefined
let activeComic: Comic | undefined
let activeManifest: ChapterPreviewManifest | undefined
let activeImgList: string[] = []
let loadingIndexes = new Set<number>()
let loadedIndexes = new Set<number>()
let sessionId = 0
let previewShowing = false
let closingPreview = false
let escapeShortcutRegistered = false

async function getReader() {
  if (reader !== undefined) {
    return reader
  }

  readerPromise ??= createReader()
  reader = await readerPromise
  return reader
}

async function createReader() {
  const { defaultConfig, initComicReader } = await import('@hymbz/comic-read-script')
  const config = defaultConfig()
  ensureEscapeShortcut()

  return initComicReader({
    ...config,
    props: {
      ...config.props,
      onExit: () => closeComicPreview(),
      onPrev: () => openSiblingChapter(-1),
      onNext: () => openSiblingChapter(1),
      onWaitUrlImgs: (indexes) => {
        loadWaitUrlImgs(indexes)
      },
    },
  })
}

export async function openComicPreview(comic: Comic, chapterId?: number) {
  const targetChapterId = chapterId ?? comic.chapterInfos[0]?.chapterId
  if (targetChapterId === undefined) {
    console.error(`漫画\`${comic.name}\`没有章节，无法预览`)
    return
  }

  await openChapter(comic, targetChapterId)
}

export function closeComicPreview() {
  if (!previewShowing || closingPreview) {
    return
  }

  closingPreview = true
  const comicReader = reader
  previewShowing = false
  comicReader?.setProps('show', false)
  resetPreviewState()
  closingPreview = false
}

function ensureEscapeShortcut() {
  if (escapeShortcutRegistered) {
    return
  }

  const handleEscape = (event: KeyboardEvent) => {
    if (event.key !== 'Escape' || !previewShowing) {
      return
    }

    event.preventDefault()
    event.stopImmediatePropagation()
    closeComicPreview()
  }

  window.addEventListener('keydown', handleEscape, true)
  window.addEventListener('keyup', handleEscape, true)
  document.addEventListener('keydown', handleEscape, true)
  document.addEventListener('keyup', handleEscape, true)
  escapeShortcutRegistered = true
}

function resetPreviewState() {
  activeComic = undefined
  activeManifest = undefined
  activeImgList = []
  loadingIndexes = new Set()
  loadedIndexes = new Set()
  sessionId += 1
}

async function openSiblingChapter(offset: -1 | 1) {
  if (activeComic === undefined || activeManifest === undefined) {
    return
  }

  const currentIndex = activeComic.chapterInfos.findIndex(
    (chapterInfo) => chapterInfo.chapterId === activeManifest?.chapterId,
  )
  const targetChapterInfo = activeComic.chapterInfos[currentIndex + offset]
  if (targetChapterInfo === undefined) {
    return
  }

  await openChapter(activeComic, targetChapterInfo.chapterId)
}

async function openChapter(comic: Comic, chapterId: number) {
  const currentSessionId = ++sessionId
  const result = await commands.getChapterPreviewManifest(comic, chapterId)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  if (currentSessionId !== sessionId) {
    return
  }

  activeComic = comic
  activeManifest = result.data
  activeImgList = activeManifest.imageRefs.map(() => '')
  loadingIndexes = new Set()
  loadedIndexes = new Set()
  previewShowing = true

  const comicReader = await getReader()
  if (currentSessionId !== sessionId || activeManifest === undefined) {
    return
  }
  comicReader.open([...activeImgList], getPreviewTitle(activeManifest))
}

function loadWaitUrlImgs(indexes: Set<number>) {
  const currentSessionId = sessionId
  for (const index of indexes) {
    void loadImage(index, currentSessionId)
  }
}

async function loadImage(index: number, currentSessionId: number) {
  if (currentSessionId !== sessionId || activeManifest === undefined) {
    return
  }

  if (loadingIndexes.has(index) || loadedIndexes.has(index)) {
    return
  }

  const imageRef = activeManifest.imageRefs[index]
  if (imageRef === undefined) {
    return
  }

  loadingIndexes.add(index)
  const result = await commands.loadChapterPreviewImage(imageRef)
  loadingIndexes.delete(index)

  if (currentSessionId !== sessionId || activeManifest === undefined) {
    return
  }

  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  activeImgList[index] = result.data.dataUrl
  loadedIndexes.add(index)

  const comicReader = await getReader()
  if (currentSessionId !== sessionId || activeManifest === undefined) {
    return
  }
  comicReader.open([...activeImgList], getPreviewTitle(activeManifest))
}

function getPreviewTitle(manifest: ChapterPreviewManifest) {
  return `${manifest.comicTitle} - ${manifest.chapterTitle}`
}
