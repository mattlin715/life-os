// Long, uninterrupted runs of mixed scripts can stall WebView's line breaker.
// Change only layout. The same DOM text, edit value and frozen packet survive.
export function wrapProse(node) {
  if (!node) return;
  for (const el of node.querySelectorAll("blockquote, p, small")) {
    const text = el.textContent;
    if (text.length > 2048 && text.split(/[\r\n]/).some(line => line.length > 2048))
      el.classList.add("long-prose");
  }
}
