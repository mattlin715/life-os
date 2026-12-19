package com.lifeos.review.v15.a

import android.os.Bundle
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge

// Route only within the already loaded offline A UI. No native data command,
// JavaScript interface, permission grant, URL or fallback Activity.finish.
private val A_BACK_SCRIPT = """
(() => {
  const s = window.history.state;
  const d = s && s.__lifeosADepth;
  if (!Number.isSafeInteger(d) || d < 0) return 'unavailable';
  if (d === 0) return 'root';
  window.history.back();
  return 'handled';
})()
"""

/** A-only Back routing, including the locked AppPlugin's legacy fallback. */
class MainActivity : TauriActivity() {
  override val handleBackNavigation: Boolean = true
  private var backInFlight = false

  private fun findAWebView(view: View): WebView? {
    if (view is WebView) return view
    if (view is ViewGroup) {
      for (i in 0 until view.childCount) {
        findAWebView(view.getChildAt(i))?.let { return it }
      }
    }
    return null
  }

  @Suppress("DEPRECATION")
  override fun onBackPressed() {
    if (backInFlight || isFinishing || isDestroyed) return
    val webView = findAWebView(window.decorView) ?: return
    backInFlight = true
    try {
      webView.evaluateJavascript(A_BACK_SCRIPT) { response ->
        backInFlight = false
        if (!isFinishing && !isDestroyed) {
          when (response) {
            "\"root\"" -> moveTaskToBack(true)
            "\"handled\"" -> Unit
            else -> Log.w("LifeOsABack", "Back route unavailable; Activity preserved")
          }
        }
      }
    } catch (_: Exception) {
      backInFlight = false
      Log.w("LifeOsABack", "Back route unavailable; Activity preserved")
    }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }
}
