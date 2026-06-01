# THIS FILE IS AUTO-GENERATED. DO NOT MODIFY!!

# Copyright 2020-2023 Tauri Programme within The Commons Conservancy
# SPDX-License-Identifier: Apache-2.0
# SPDX-License-Identifier: MIT

-keep class com.lanyeeee.jmcomic_downloader.* {
  native <methods>;
}

-keep class com.lanyeeee.jmcomic_downloader.WryActivity {
  public <init>(...);

  void setWebView(com.lanyeeee.jmcomic_downloader.RustWebView);
  java.lang.Class getAppClass(...);
  java.lang.String getVersion();
}

-keep class com.lanyeeee.jmcomic_downloader.Ipc {
  public <init>(...);

  @android.webkit.JavascriptInterface public <methods>;
}

-keep class com.lanyeeee.jmcomic_downloader.RustWebView {
  public <init>(...);

  void loadUrlMainThread(...);
  void loadHTMLMainThread(...);
  void evalScript(...);
}

-keep class com.lanyeeee.jmcomic_downloader.RustWebChromeClient,com.lanyeeee.jmcomic_downloader.RustWebViewClient {
  public <init>(...);
}
