# Android 源码模板

这里保存 Android 端独有的 Gradle 工程模板和原生资源，用于隔离平台差异。

保留内容：

- Gradle wrapper 和 Gradle 配置
- `app/src/main/AndroidManifest.xml`
- `app/src/main/java/`
- `app/src/main/res/`
- `app/src/main/assets/tauri.conf.json`

不保留内容：

- `.gradle/`
- `build/`
- `app/src/main/jniLibs/`
- APK/AAB 产物
- keystore、证书、密码文件

`jniLibs` 中的 `.so` 是 Tauri/Rust 构建生成物，不是手写 Android 源码；需要重新生成时从项目根目录运行 `pnpm android:build:apk`。
