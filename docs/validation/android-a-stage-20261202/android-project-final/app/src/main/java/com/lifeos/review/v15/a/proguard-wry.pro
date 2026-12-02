# THIS FILE IS AUTO-GENERATED. DO NOT MODIFY!!

# Copyright 2020-2023 Tauri Programme within The Commons Conservancy
# SPDX-License-Identifier: Apache-2.0
# SPDX-License-Identifier: MIT

-keep class com.lifeos.review.v15.a.* {
  native <methods>;
}

-keep class com.lifeos.review.v15.a.WryActivity {
  public <init>(...);

  void setWebView(com.lifeos.review.v15.a.RustWebView);
  java.lang.Class getAppClass(...);
  int getId();
  java.lang.String getVersion();
  int startActivity(...);
}

-keep class com.lifeos.review.v15.a.Ipc {
  public <init>(...);

  @android.webkit.JavascriptInterface public <methods>;
}

-keep class com.lifeos.review.v15.a.RustWebView {
  public <init>(...);

  void loadUrlMainThread(...);
  void loadHTMLMainThread(...);
  void evalScript(...);
}

-keep class com.lifeos.review.v15.a.RustWebChromeClient,com.lifeos.review.v15.a.RustWebViewClient {
  public <init>(...);
}
