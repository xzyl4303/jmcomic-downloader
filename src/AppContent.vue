<script setup lang="tsx">
import { onMounted, ref, watch } from 'vue'
import { commands } from './bindings.ts'
import { useMessage, useNotification } from 'naive-ui'
import LoginDialog from './dialogs/LoginDialog.vue'
import SearchPane from './panes/SearchPane.vue'
import ChapterPane from './panes/ChapterPane.vue'
import ProgressesPane from './panes/ProgressesPane/ProgressesPane.vue'
import FavoritePane from './panes/FavoritePane.vue'
import AboutDialog from './dialogs/AboutDialog.vue'
import { PhClockCounterClockwise, PhInfo, PhUser } from '@phosphor-icons/vue'
import DownloadedPane from './panes/DownloadedPane/DownloadedPane.vue'
import { useStore } from './store.ts'
import LogDialog from './dialogs/LogDialog.vue'
import HomePane from './panes/HomePane.vue'
import CategoryPane from './panes/CategoryPane.vue'
import TagPane from './panes/TagPane.vue'
import LocalFavoritePane from './panes/LocalFavoritePane.vue'
import { useLocalFavorites } from './useLocalFavorites.ts'

const store = useStore()
const { loadLocalFavoriteComics } = useLocalFavorites()

const message = useMessage()
const notification = useNotification()

const loginDialogShowing = ref<boolean>(false)
const aboutDialogShowing = ref<boolean>(false)
const logViewerShowing = ref<boolean>(false)

watch(
  () => store.config,
  async () => {
    if (store.config === undefined) {
      return
    }

    const result = await commands.saveConfig(store.config)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    message.success('保存配置成功')
  },
  { deep: true },
)

onMounted(async () => {
  // 屏蔽浏览器右键菜单
  document.oncontextmenu = (event) => {
    event.preventDefault()
  }
  // 获取配置
  store.config = await commands.getConfig()
  await loadLocalFavoriteComics()
  // 如果username和password不为空，尝试登录
  if (store.config.username !== '' && store.config.password !== '') {
    const result = await commands.login(store.config.username, store.config.password)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    store.userProfile = result.data
    message.success('自动登录成功')
  }
})

onMounted(async () => {
  // 检查日志目录大小
  const result = await commands.getLogsDirSize()
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  if (result.data > 50 * 1024 * 1024) {
    notification.warning({
      title: '日志目录大小超过50MB，请及时清理日志文件',
      description: () => (
        <>
          <div>
            点击右上角的 <span class="bg-gray-2 px-1">日志</span> 按钮
          </div>
          <div>
            里边有 <span class="bg-gray-2 px-1">打开日志目录</span> 按钮
          </div>
          <div>
            你也可以在里边取消勾选 <span class="bg-gray-2 px-1">输出文件日志</span>
          </div>
          <div>这样将不再产生文件日志</div>
        </>
      ),
    })
  }
})
</script>

<template>
  <div v-if="store.config !== undefined" class="h-screen flex flex-col overflow-hidden bg-gray-1">
    <div class="app-header flex min-h-10 flex-shrink-0 items-center gap-2 border-b border-gray-2 bg-white px-2">
      <n-tabs
        class="app-nav-tabs min-w-0 flex-1"
        v-model:value="store.currentTabName"
        type="line"
        size="small"
        animated>
        <n-tab name="home"><span title="首页">首页</span></n-tab>
        <n-tab name="category"><span title="分类浏览">分类</span></n-tab>
        <n-tab name="tag"><span title="同标签漫画">标签</span></n-tab>
        <n-tab name="search"><span title="搜索">搜索</span></n-tab>
        <n-tab name="favorite"><span title="远程收藏夹">收藏</span></n-tab>
        <n-tab name="localFavorite"><span title="本地收藏">本地</span></n-tab>
        <n-tab name="downloaded"><span title="本地库存">库存</span></n-tab>
        <n-tab name="chapter"><span title="章节详情">详情</span></n-tab>
      </n-tabs>

      <div class="app-actions flex flex-shrink-0 items-center gap-0.5 border-l border-gray-2 pl-1.5">
        <n-tooltip placement="bottom" trigger="hover">
          <template #trigger>
            <n-button circle size="small" type="primary" @click="loginDialogShowing = true">
              <template #icon>
                <n-icon>
                  <PhUser />
                </n-icon>
              </template>
            </n-button>
          </template>
          登录
        </n-tooltip>
        <n-tooltip placement="bottom" trigger="hover">
          <template #trigger>
            <n-button circle quaternary size="small" @click="logViewerShowing = true">
              <template #icon>
                <n-icon size="20">
                  <PhClockCounterClockwise />
                </n-icon>
              </template>
            </n-button>
          </template>
          日志
        </n-tooltip>
        <n-tooltip placement="bottom" trigger="hover">
          <template #trigger>
            <n-button circle quaternary size="small" @click="aboutDialogShowing = true">
              <template #icon>
                <n-icon size="20">
                  <PhInfo />
                </n-icon>
              </template>
            </n-button>
          </template>
          关于
        </n-tooltip>
        <div v-if="store.userProfile !== undefined" class="ml-1 flex max-w-32 items-center gap-1 overflow-hidden">
          <n-avatar
            class="flex-shrink-0"
            round
            :size="28"
            :src="store.userProfile.photo"
            fallback-src="https://cdn-msp.18comic.vip/templates/frontend/airav/img/title-png/more-ms-jm.webp?v=2" />
          <span class="overflow-hidden text-ellipsis whitespace-nowrap text-sm" :title="store.userProfile.username">
            {{ store.userProfile.username }}
          </span>
        </div>
      </div>
    </div>

    <div class="app-main min-h-0 flex-1 overflow-hidden p-2">
      <section class="app-pane min-w-0 overflow-hidden">
        <HomePane v-show="store.currentTabName === 'home'" />
        <CategoryPane v-show="store.currentTabName === 'category'" />
        <TagPane v-show="store.currentTabName === 'tag'" />
        <SearchPane v-show="store.currentTabName === 'search'" />
        <FavoritePane v-show="store.currentTabName === 'favorite'" />
        <LocalFavoritePane v-show="store.currentTabName === 'localFavorite'" />
        <DownloadedPane v-show="store.currentTabName === 'downloaded'" />
        <ChapterPane v-show="store.currentTabName === 'chapter'" />
      </section>

      <aside class="app-pane min-w-0 overflow-hidden">
        <ProgressesPane />
      </aside>
    </div>

    <LoginDialog v-model:showing="loginDialogShowing" />
    <AboutDialog v-model:showing="aboutDialogShowing" />
    <LogDialog v-model:showing="logViewerShowing" />
  </div>
</template>

<style scoped>
:global(.n-notification-main__header) {
  @apply break-words;
}

:deep(.app-nav-tabs .n-tabs-nav) {
  @apply min-w-0;
}

:deep(.app-nav-tabs .n-tabs-nav-scroll-content) {
  @apply gap-0.5;
}

:deep(.app-nav-tabs .n-tabs-tab) {
  @apply px-2;
}

.app-main {
  display: grid;
  grid-template-columns: minmax(560px, 1.35fr) minmax(360px, 0.85fr);
  grid-template-rows: minmax(0, 1fr);
  gap: 0.5rem;
}

.app-pane {
  @apply h-full rounded border border-solid border-gray-2 bg-white;
}

@media (max-width: 1100px) {
  .app-main {
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) clamp(210px, 30vh, 280px);
  }
}

@media (max-width: 720px) {
  .app-header {
    @apply h-auto flex-wrap py-1;
  }

  .app-actions {
    @apply ml-auto border-l-0 pl-0;
  }

  :deep(.app-nav-tabs .n-tabs-tab) {
    @apply px-1.5;
  }

  .app-main {
    @apply p-0;
    grid-template-rows: minmax(0, 1fr) clamp(180px, 28vh, 240px);
    gap: 0;
  }

  .app-pane {
    @apply rounded-none border-x-0;
  }
}

@media (max-height: 720px) and (max-width: 1100px) {
  .app-main {
    grid-template-rows: minmax(0, 1fr) clamp(150px, 24vh, 210px);
  }
}
</style>
