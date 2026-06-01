# jmcomic-downloader

一个基于 Tauri 2、Vue 3 和 Rust 的 JM 漫画桌面客户端，支持漫画搜索、在线预览、下载管理、本地库存、收藏和导出。

> 本项目仅用于学习、研究和个人数据管理。请遵守所在地法律法规和目标站点规则，使用者自行承担使用风险。

## 功能特性

- 漫画搜索：支持关键词、JM ID、排序和多标签过滤。
- 首页浏览：聚合最新、最多点击、最多图片、最多爱心和周榜入口。
- 分类与标签：支持分类浏览；点击标签可查看同标签漫画，多标签搜索按“同时包含全部标签”过滤。
- 在线预览：集成 `@hymbz/comic-read-script@12.3.5`，按需加载章节图片，不创建下载任务。
- 章节详情：展示漫画信息、分类、标签、作品来源、首章图廊和章节列表。
- 下载管理：支持章节下载、暂停/继续、进度查看、下载速度显示和本地库存更新。
- 本地库存：扫描已下载漫画，支持本地预览、打开目录、导出 CBZ/PDF。
- 收藏功能：支持远程收藏夹和本地收藏漫画。
- 响应式界面：小窗口下保留滚动条和可用布局。

## 技术栈

- 前端：Vue 3、TypeScript、Vite、Naive UI、UnoCSS、Pinia
- 桌面端：Tauri 2
- 后端：Rust、Tokio、Reqwest、Image、Specta/Tauri Specta
- 漫画阅读器：`@hymbz/comic-read-script@12.3.5`

## 开发环境

需要先安装：

- [Rust](https://www.rust-lang.org/tools/install)
- [Node.js](https://nodejs.org/)
- [pnpm](https://pnpm.io/installation)
- Windows 构建 Tauri 安装包时需要 WebView2 和对应构建工具链
- Android 构建需要 Android Studio/SDK、NDK 和 Java 17，详见 [andriod/docs/build-and-sign.md](andriod/docs/build-and-sign.md)

## 本地运行

```powershell
pnpm install
pnpm tauri dev
```

## 构建

```powershell
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

构建完成后，Windows 产物通常位于：

- `src-tauri/target/release/jmcomic-downloader.exe`
- `src-tauri/target/release/bundle/nsis/`
- `src-tauri/target/release/bundle/msi/`

这些构建产物不应提交到 Git。

## Android

Android 专属工程模板、APK 产物和教程统一放在 [andriod/](andriod/)。

```powershell
pnpm android:build:apk
```

当前可安装 APK 位于 [andriod/releases/](andriod/releases/)。`src-tauri/gen/` 是 Tauri 本地生成目录，已被忽略，不直接提交，避免和 Windows 桌面端源码混淆。

## 项目结构

```text
src/                         Vue 前端源码
src/components/              通用组件
src/panes/                   主要页面
src/useComicPreview.ts       在线预览服务
src/useLocalFavorites.ts     本地收藏逻辑
src-tauri/src/               Rust/Tauri 后端源码
src-tauri/src/commands.rs    Tauri 命令入口
src-tauri/src/jm_client.rs   JM 接口客户端
src-tauri/src/download_manager.rs 下载与图片处理
src-tauri/src/types/         后端业务类型
```

## 隐私与提交范围

请只提交项目源代码和必要配置，不要提交以下内容：

- 账号、密码、Cookie、Token、代理凭据、`.env` 文件
- 下载的漫画、封面缓存、导出的 CBZ/PDF
- 本地日志、临时目录、测试截图
- `node_modules`、`dist`、`src-tauri/target` 等构建产物
- `src-tauri/gen`、Android Gradle 缓存和签名密钥

应用运行时的账号信息、下载目录、本地收藏等用户数据应保存在本机应用数据目录，不应放入仓库。

## 常用脚本

```powershell
pnpm install      # 安装依赖
pnpm build        # 前端 TypeScript 和 Vite 构建检查
pnpm tauri dev    # 启动桌面开发环境
pnpm tauri build  # 构建桌面程序和安装包
```

## 免责声明

本项目不提供任何内容资源。项目代码仅用于技术学习和个人管理工具开发。使用者应自行确认访问、预览、下载、导出等行为的合法性，并承担由此产生的全部责任。
