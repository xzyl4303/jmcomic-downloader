import { DownloadTaskEvent } from './bindings.ts'

export type CurrentTabName =
  | 'home'
  | 'category'
  | 'tag'
  | 'search'
  | 'favorite'
  | 'localFavorite'
  | 'downloaded'
  | 'chapter'

export type ProgressData = Extract<DownloadTaskEvent, { event: 'Create' }>['data'] & {
  percentage: number
  indicator: string
}
