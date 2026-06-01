import { convertFileSrc, isTauri } from '@tauri-apps/api/core'

const COVER_BASE_URLS = [
  'https://cdn-msp2.jmapiproxy2.cc',
  'https://cdn-msp3.18comic.vip',
  'https://cdn-msp.18comic.vip',
]

type ComicCoverSource = {
  comicId: number
  image?: string | null
  comicDownloadDir?: string | null
  preferLocal?: boolean
}

export function comicCoverSrc({
  comicId,
  image,
  comicDownloadDir,
  preferLocal = false,
}: ComicCoverSource): string {
  return comicCoverCandidates({ comicId, image, comicDownloadDir, preferLocal })[0] ?? ''
}

export function comicCoverCandidates({
  comicId,
  image,
  comicDownloadDir,
  preferLocal = false,
}: ComicCoverSource): string[] {
  const localCover = localCoverSrc(comicDownloadDir)
  const remoteCovers = remoteCoverCandidates(image, comicId)
  const candidates = preferLocal ? [localCover, ...remoteCovers] : [...remoteCovers, localCover]

  return uniqueNonEmpty(candidates)
}

function remoteCoverCandidates(image: string | null | undefined, comicId: number): string[] {
  const normalizedImage = image?.trim() ?? ''

  if (/^[a-z][a-z0-9+.-]*:/i.test(normalizedImage) && !normalizedImage.startsWith('http://') && !normalizedImage.startsWith('https://')) {
    return [normalizedImage, ...defaultCoverCandidates(comicId)]
  }

  if (normalizedImage.startsWith('https://') || normalizedImage.startsWith('http://')) {
    return withCoverDomainFallbacks(normalizedImage, comicId)
  }

  if (normalizedImage.startsWith('//')) {
    return withCoverDomainFallbacks(`https:${normalizedImage}`, comicId)
  }

  if (normalizedImage.startsWith('/')) {
    return withBaseUrls(normalizedImage, comicId)
  }

  if (normalizedImage !== '') {
    const path = normalizedImage.includes('/') ? normalizedImage : `/media/albums/${normalizedImage}`
    return withBaseUrls(path.startsWith('/') ? path : `/${path}`, comicId)
  }

  return defaultCoverCandidates(comicId)
}

function withCoverDomainFallbacks(url: string, comicId: number): string[] {
  const candidates = [url]

  try {
    const parsedUrl = new URL(url)
    candidates.push(...withBaseUrls(`${parsedUrl.pathname}${parsedUrl.search}`, comicId))
  } catch {
    candidates.push(...defaultCoverCandidates(comicId))
  }

  return uniqueNonEmpty(candidates)
}

function withBaseUrls(path: string, comicId: number): string[] {
  const normalizedPath = path.startsWith('/') ? path : `/${path}`
  const candidates = COVER_BASE_URLS.map((baseUrl) => `${baseUrl}${normalizedPath}`)

  if (!normalizedPath.includes(`/${comicId}`)) {
    candidates.push(...defaultCoverCandidates(comicId))
  }

  return candidates
}

function defaultCoverCandidates(comicId: number): string[] {
  return COVER_BASE_URLS.flatMap((baseUrl) => [
    `${baseUrl}/media/albums/${comicId}_3x4.jpg`,
    `${baseUrl}/media/albums/${comicId}.jpg`,
  ])
}

function localCoverSrc(comicDownloadDir: string | null | undefined): string {
  if (!isTauri() || comicDownloadDir === undefined || comicDownloadDir === null || comicDownloadDir.trim() === '') {
    return ''
  }

  const normalizedDir = comicDownloadDir.trim().replace(/\\/g, '/').replace(/\/+$/, '')
  return convertFileSrc(`${normalizedDir}/cover.jpg`)
}

function uniqueNonEmpty(values: string[]): string[] {
  return [...new Set(values.filter((value) => value.trim() !== ''))]
}
