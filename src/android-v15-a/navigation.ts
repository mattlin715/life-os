// UI history position only. This does not persist or restore a draft.
export function rootHistory(route: object) {
  return { ...route, __lifeosADepth: 0 };
}

export function pushHistory(route: object, current: unknown) {
  const depth = current && typeof current === "object" && "__lifeosADepth" in current
    ? current.__lifeosADepth : null;
  return {
    ...route,
    __lifeosADepth: typeof depth === "number" && Number.isSafeInteger(depth)
      && depth >= 0 && depth < Number.MAX_SAFE_INTEGER ? depth + 1 : 1,
  };
}
