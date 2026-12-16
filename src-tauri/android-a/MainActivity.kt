package com.lifeos.review.v15.a

import android.os.Bundle
import androidx.activity.enableEdgeToEdge

/** A-only navigation bridge; Wry handles WebView history and root fallback. */
class MainActivity : TauriActivity() {
  override val handleBackNavigation: Boolean = true

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }
}
