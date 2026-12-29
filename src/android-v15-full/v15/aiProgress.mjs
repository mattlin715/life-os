// Keep the status outside the inert phone. Only report the stage we know.
// No polling, extra bridge call, timeout or automatic retry.
export async function withAiProgress(root, stage, run) {
  const node = document.createElement("div");
  node.dataset.aiProgress = stage;
  const status = document.createElement("span");
  status.setAttribute("role", "status");
  const elapsed = document.createElement("small");
  elapsed.setAttribute("aria-hidden", "true");
  const start = performance.now();
  const label = stage === "preview"
    ? "正在核對這次要分享的內容…"
    : "等待 AI 回覆與核對中，請勿重送。";
  node.append(status, elapsed);
  root.append(node);
  status.textContent = label;
  function update() {
    elapsed.textContent = Math.floor((performance.now() - start) / 1000) + " 秒";
  }
  update();
  const timer = setInterval(update, 1000);
  try {
    return await run();
  } finally {
    clearInterval(timer);
    node.remove();
  }
}
