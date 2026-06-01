# Android 构建与发布

> 目录名按项目约定使用 `andriod/`。这里集中放置 Android 专属源码模板、教程和 APK 产物，避免和 Windows 桌面端代码混在一起。

## 目录结构

```text
andriod/
  source/      Tauri 生成的 Android Gradle 工程模板，不包含 Gradle 缓存、build 目录和 jniLibs 生成库
  releases/    当前版本可安装 APK 和 SHA256SUMS
  docs/        Android 构建、安装、签名教程
  qa/          Android 手测截图和 UI dump
```

## APK 选择

`andriod/releases/` 中包含 4 个按 CPU 架构拆分的 APK：

- `jmcomic-downloader_0.17.0_android-arm64.apk`：现代 Android 手机优先使用。
- `jmcomic-downloader_0.17.0_android-armv7.apk`：旧款 32 位 ARM 设备。
- `jmcomic-downloader_0.17.0_android-x86.apk`：x86 模拟器。
- `jmcomic-downloader_0.17.0_android-x86_64.apk`：x86_64 模拟器。

这些 APK 由 Tauri Android release 构建生成，并使用 Android debug 证书签名，适合个人安装和测试；正式分发前请按 `docs/build-and-sign.md` 使用自己的 release keystore 重新签名。

## 与 Windows 代码的隔离

- Windows/Tauri 桌面端源码仍在 `src/` 和 `src-tauri/`。
- Android 原生工程模板集中放在 `andriod/source/`。
- `src-tauri/gen/` 是 Tauri 本地生成目录，已加入 `.gitignore`，不直接提交。
- Android 原生差异优先放到 `andriod/source/`；共享 Rust/Vue 逻辑仍留在主源码中，并通过 `#[cfg(target_os = "android")]` 做最小条件分支。
