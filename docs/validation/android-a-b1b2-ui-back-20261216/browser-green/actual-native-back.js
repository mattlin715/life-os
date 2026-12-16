(() => {
  const s = window.history.state;
  const d = s && s.__lifeosADepth;
  if (!Number.isSafeInteger(d) || d < 0) return 'unavailable';
  if (d === 0) return 'root';
  window.history.back();
  return 'handled';
})()
