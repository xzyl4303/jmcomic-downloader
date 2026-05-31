export type ComicCategoryOption = {
  key: string
  label: string
  description: string
  aliases: string[]
}

export const comicCategoryOptions: ComicCategoryOption[] = [
  {
    key: '0',
    label: '全部',
    description: '所有分类',
    aliases: ['0', '全部', 'all'],
  },
  {
    key: 'doujin',
    label: '同人',
    description: '同人作品',
    aliases: ['doujin', '同人'],
  },
  {
    key: 'single',
    label: '单本',
    description: '单本漫画',
    aliases: ['single', '单本', '单行本'],
  },
  {
    key: 'short',
    label: '短篇',
    description: '短篇漫画',
    aliases: ['short', '短篇'],
  },
  {
    key: 'another',
    label: '其他',
    description: '其他类型',
    aliases: ['another', '其他', '其他类'],
  },
  {
    key: 'hanman',
    label: '韩漫',
    description: '韩漫作品',
    aliases: ['hanman', '韩漫', '韓漫'],
  },
  {
    key: 'meiman',
    label: '美漫',
    description: '美漫作品',
    aliases: ['meiman', '美漫'],
  },
  {
    key: 'doujin_cosplay',
    label: 'Cosplay',
    description: 'Cosplay 图集',
    aliases: ['doujin_cosplay', 'cosplay', 'cos'],
  },
  {
    key: '3D',
    label: '3D',
    description: '3D 作品',
    aliases: ['3d', '3D'],
  },
  {
    key: 'english_site',
    label: '英文',
    description: '英文作品',
    aliases: ['english_site', 'english', '英文'],
  },
]

export function findComicCategoryOption(value: string | null | undefined): ComicCategoryOption | undefined {
  const normalizedValue = normalizeCategoryValue(value)
  if (normalizedValue === '') {
    return undefined
  }

  return comicCategoryOptions.find((option) =>
    option.aliases.some((alias) => normalizeCategoryValue(alias) === normalizedValue),
  )
}

function normalizeCategoryValue(value: string | null | undefined) {
  return (value ?? '').trim().toLowerCase()
}
