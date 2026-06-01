# Android 构建、安装与签名教程

## 环境准备

需要安装：

- Rust stable
- Node.js 和 pnpm
- Android Studio 或 Android SDK
- Android NDK
- Java 17

建议设置环境变量：

```powershell
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
```

## 构建 APK

项目根目录执行：

```powershell
pnpm install
pnpm android:build:apk
```

构建产物默认在：

```text
src-tauri/gen/android/app/build/outputs/apk/
```

本仓库发布用的 APK 会复制到：

```text
andriod/releases/
```

## 安装到设备

优先安装 `arm64` 包：

```powershell
adb install -r andriod/releases/jmcomic-downloader_0.17.1_android-arm64.apk
```

如果是模拟器：

```powershell
adb install -r andriod/releases/jmcomic-downloader_0.17.1_android-x86_64.apk
```

如果不确定设备架构：

```powershell
adb shell getprop ro.product.cpu.abi
```

## 校验 APK

```powershell
Get-FileHash -Algorithm SHA256 andriod/releases/*.apk
Get-Content andriod/releases/SHA256SUMS.txt
```

## 正式签名

当前 `andriod/releases/` 中的 APK 使用 Android debug 证书签名，适合测试安装。正式发布时，请使用自己的 keystore 重新签名，并不要把 keystore、密码、`.env`、`.p12`、`.jks` 等隐私文件提交到仓库。

生成 keystore 示例：

```powershell
keytool -genkeypair `
  -v `
  -keystore jmcomic-release.jks `
  -alias jmcomic `
  -keyalg RSA `
  -keysize 2048 `
  -validity 10000
```

签名示例：

```powershell
$apksigner = "$env:ANDROID_HOME\build-tools\35.0.1\apksigner.bat"
& $apksigner sign `
  --ks jmcomic-release.jks `
  --ks-key-alias jmcomic `
  --out jmcomic-downloader_0.17.1_android-arm64-signed.apk `
  andriod/releases/jmcomic-downloader_0.17.1_android-arm64.apk
```

验证签名：

```powershell
& $apksigner verify --print-certs jmcomic-downloader_0.17.1_android-arm64-signed.apk
```

## 同步 Android 工程模板

当 Tauri 重新生成 Android 工程后，只同步可维护文件：

- `src-tauri/gen/android/*.gradle*`
- `src-tauri/gen/android/gradle/`
- `src-tauri/gen/android/buildSrc/`
- `src-tauri/gen/android/app/*.gradle*`
- `src-tauri/gen/android/app/src/`

不要提交：

- `src-tauri/gen/android/.gradle/`
- `src-tauri/gen/android/**/build/`
- `src-tauri/gen/android/app/src/main/jniLibs/`
- debug APK、大型临时产物、签名密钥
