import { wrapProse } from "./longText.mjs";
// View and interaction layer ported from design-review-02 (91eb8d73).
// No sample store. Native commands own persistence, AI and all irreversible transitions.
export function mountPhone(root, state, preferences, host) {
  root.innerHTML = `  <section class="phone" aria-label="Life OS 手機體驗">
    <header><button id="v15-back" type="button" data-act="back" class="quiet cursor-interaction" hidden>上一頁</button><span class="brand">Life OS</span><div class="header-actions"><button id="v15-pause" type="button" data-act="pause" class="quiet cursor-interaction" hidden>先到這裡</button><button id="v15-settings" type="button" data-act="settings" class="quiet gear cursor-interaction" aria-label="設定"><span aria-hidden="true">⚙</span></button></div></header>
    <section id="v15-map" class="journey-map" aria-label="這次的路線" hidden></section>
    <div id="v15-notice" hidden><span id="v15-notice-text" role="status" aria-live="polite"></span><button type="button" data-act="dismiss-notice" class="quiet cursor-interaction" aria-label="關閉提示">×</button></div>
    <main id="v15-screen" aria-live="polite"></main>
    <nav id="v15-nav" aria-label="主要導覽">
      <button type="button" data-act="nav-home" class="cursor-interaction">今天</button>
      <button type="button" data-act="nav-library" class="cursor-interaction">回看</button>
      <button type="button" data-act="nav-insights" class="cursor-interaction">我的理解</button>
    </nav>
  </section>
`;
  const screen = root.querySelector("#v15-screen");
  const S = () => state;
  let counter = 0;
  let storyToday = host.today;
  const storyStamp = host.stamp;
  const remember = () => host.route?.(state);
  const copy = host.copy;
  const escape = (v) =>
    String(v ?? "").replace(
      /[&<>"']/g,
      (c) =>
        ({
          "&": "&amp;",
          "<": "&lt;",
          ">": "&gt;",
          '"': "&quot;",
          "'": "&#39;",
        })[c],
    );
  const clone = (v) => JSON.parse(JSON.stringify(v));
  const palettes = {
    dawn: {
      name: "晨光杏橙",
      paper: "#fff9f1",
      surface: "#ffffff",
      ink: "#46372e",
      muted: "#786453",
      rule: "#ddcdbb",
      soft: "#ffedda",
      action: "#a44c25",
      on: "#ffffff",
      scheme: "light",
    },
    peach: {
      name: "蜜桃暖白",
      paper: "#fff5f1",
      surface: "#fffdfb",
      ink: "#4f3339",
      muted: "#7c5b61",
      rule: "#dfc7c6",
      soft: "#ffe5e4",
      action: "#a74555",
      on: "#ffffff",
      scheme: "light",
    },
    sky: {
      name: "奶油晴藍",
      paper: "#fffbf0",
      surface: "#ffffff",
      ink: "#33464e",
      muted: "#596f79",
      rule: "#c6d6dc",
      soft: "#e6f3fb",
      action: "#356d8b",
      on: "#ffffff",
      scheme: "light",
    },
    white: {
      name: "柔白",
      paper: "#ffffff",
      surface: "#fafafa",
      ink: "#30353c",
      muted: "#606773",
      rule: "#d6d9dd",
      soft: "#edf2fa",
      action: "#425d80",
      on: "#ffffff",
      scheme: "light",
    },
    black: {
      name: "柔黑 · 夜間",
      paper: "#191c22",
      surface: "#252931",
      ink: "#e4e6eb",
      muted: "#b1b7c2",
      rule: "#535b68",
      soft: "#303b4d",
      action: "#b2c9e9",
      on: "#1d2b40",
      scheme: "dark",
    },
    gray: {
      name: "霧灰",
      paper: "#e9e8e5",
      surface: "#f5f4f1",
      ink: "#383b3f",
      muted: "#62656b",
      rule: "#bbbdbf",
      soft: "#d9dfe5",
      action: "#4c6075",
      on: "#ffffff",
      scheme: "light",
    },
  };
  const fonts = {
    huninn: {
      name: "柔和圓體",
      family: "Huninn",
      description: "Huninn · 親切、柔軟",
    },
    noto: {
      name: "清朗黑體",
      family: "Noto Sans TC",
      description: "Noto Sans TC · 清楚、俐落",
    },
    wenkai: {
      name: "手寫書感",
      family: "LXGW WenKai TC",
      description: "霞鶩文楷 TC · 有手寫的溫度",
    },
  };
  const fontStates = {};
  function appearance() {
    return S().page === "appearance" && S().appearanceDraft
      ? S().appearanceDraft
      : preferences;
  }
  function applyAppearance() {
    const a = appearance(),
      p = palettes[a.theme] || palettes.sky,
      f = fonts[a.font] || fonts.huninn;
    Object.entries({
      paper: p.paper,
      surface: p.surface,
      ink: p.ink,
      "muted-ink": p.muted,
      rule: p.rule,
      soft: p.soft,
      action: p.action,
      "on-action": p.on,
      thread: p.rule,
      tint: p.soft,
      "reading-font": '"' + f.family + '"',
    }).forEach(([k, v]) => root.style.setProperty("--" + k, v));
    root.style.setProperty(
      "--rest-surface",
      p.scheme === "dark" ? "#303237" : "#eeece7",
    );
    root.style.setProperty(
      "--rest-rule",
      p.scheme === "dark" ? "#73767f" : "#b8b5ae",
    );
    root.style.colorScheme = p.scheme;
    root.dataset.theme = a.theme;
    root.dataset.font = a.font;
    if (!fontStates[a.font]) {
      fontStates[a.font] = "loading";
      document.fonts
        .load('16px "' + f.family + '"', "留下片刻理解自己的心情")
        .then((faces) => {
          fontStates[a.font] = faces.length ? "ready" : "fallback";
          updateFontStatus();
        })
        .catch(() => {
          fontStates[a.font] = "fallback";
          updateFontStatus();
        });
    }
  }
  function updateFontStatus() {
    const node = root.querySelector("#v15-font-status");
    if (node) {
      const a = appearance();
      node.textContent =
        fontStates[a.font] === "ready"
          ? "字體已載入。"
          : fontStates[a.font] === "fallback"
            ? "字體暫時無法載入，先使用備用字體。"
            : "正在載入字體…";
    }
  }
  function appearancePage() {
    const a = S().appearanceDraft;
    return (
      H("色調與字體", "找到看起來舒服的樣子") +
      `<fieldset><legend>色調</legend><div class="theme-options">${Object.entries(
        palettes,
      )
        .map(
          ([key, p]) =>
            `<label class="theme-option"><input type="radio" name="v15-theme" value="${key}" ${a.theme === key ? "checked" : ""}><span class="swatch" style="background:${p.paper}"></span><span>${p.name}</span></label>`,
        )
        .join(
          "",
        )}</div></fieldset><p class="setting-note">柔黑降低畫面亮度，不代表保證護眼；依環境選擇自己舒服的色調。</p><fieldset><legend>字體</legend>${Object.entries(
        fonts,
      )
        .map(
          ([key, f]) =>
            `<div class="font-choice"><label><input type="radio" name="v15-font" value="${key}" ${a.font === key ? "checked" : ""}><span>${f.name} · ${f.description}</span></label><p style="--reading-font:'${f.family}'">慢慢理解自己，也是一種前進。</p></div>`,
        )
        .join(
          "",
        )}</fieldset><section class="appearance-sample"><p class="eyebrow">預覽</p><h2>不必急著想清楚。</h2><p>從今天的一個片刻開始，聽聽自己真正的感受。</p><p class="setting-note">11/28 09:18 · 我目前的理解</p></section><p id="v15-font-status" class="setting-note" role="status"></p><p class="setting-note">${escape(copy.font)}</p>` +
      B("save-appearance", "使用這個樣子", true) +
      B("cancel-appearance", "先不改")
    );
  }
  const id = (prefix) => prefix + ++counter;
  const E = () => S().explorations.find((x) => x.id === S().explorationId);
  const I = () => S().insights.find((x) => x.id === S().insightId);
  const M = (key) => S().moments.find((x) => x.id === key);
  const B = (act, label, primary = false, disabled = false) =>
    `<button type="button" data-act="${act}" class="cursor-interaction ${primary ? "primary" : ""}" ${disabled ? "disabled" : ""}>${label}</button>`;
  const actions = (...x) => `<div class="actions">${x.join("")}</div>`;
  const Q = (t) => `<blockquote>${escape(t)}</blockquote>`;
  const H = (label, title) =>
    `<div class="stack"><p class="eyebrow">${label}</p><h1>${title}</h1></div>`;
  const D = (title, body, key = "") =>
    `<details ${key ? `data-fold="${escape(key)}"` : ""}><summary class="cursor-interaction">${title}</summary><div class="stack">${body}</div></details>`;
  const field = (key, label, value, large = true, placeholder = "") =>
    `<div class="stack"><label for="v15-${key}">${label}</label>${large ? `<textarea id="v15-${key}"${placeholder ? ` placeholder="${escape(placeholder)}"` : ""}>${escape(value)}</textarea>` : `<input id="v15-${key}" type="text" maxlength="90" value="${escape(value)}"${placeholder ? ` placeholder="${escape(placeholder)}"` : ""}>`}</div>`;
  const flowPages = [
    "recorded",
    "observation",
    "question",
    "answer-saved",
    "response",
    "meaning",
  ];
  function viewRef() {
    const st = S();
    return {
      page: st.page,
      entryId: st.entryId,
      entryOriginKey: st.entryOriginKey,
      explorationId: st.explorationId,
      insightId: st.insightId,
    };
  }
  function routeSnapshot() {
    return {
      ...viewRef(),
      entryReturn: clone(S().entryReturn),
      insightReturn: clone(S().insightReturn),
      originFocus: S().originFocus,
      detailsOpen: [...screen.querySelectorAll("details")]
        .map((d, i) => (d.open ? i : -1))
        .filter((i) => i >= 0),
      returnY: window.scrollY,
    };
  }
  function restoreRoute(route) {
    Object.assign(S(), clone(route));
    S().notice = "";
    render();
    const all = screen.querySelectorAll("details");
    if (route.detailsOpen)
      all.forEach((d, i) => (d.open = route.detailsOpen.includes(i)));
    S().renderedRoute = routeSnapshot();
    remember();
    if (route.returnAnchor) {
      const button = root.querySelector('[id="' + route.returnAnchor + '"]');
      button?.scrollIntoView({ block: "center" });
      button?.focus({ preventScroll: true });
    } else window.scrollTo(0, route.returnY || 0);
  }
  function openInsight(key, originKey = null) {
    S().insightReturn = routeSnapshot();
    S().insightId = key;
    S().originFocus = originKey;
    nav("insight");
  }
  function nav(page, notice = "") {
    const st = S();
    if (page !== st.page)
      st.trail.push(clone(st.renderedRoute || routeSnapshot()));
    st.page = page;
    st.notice = notice;
    if (flowPages.includes(page) && E()) {
      E().step = page;
      E().touched = ++st.clock;
    }
    render();
    remember();
    root.querySelector("header").scrollIntoView({ block: "start" });
  }
  function makeExploration(type, sourceIds, target = null) {
    const sources = sourceIds.map(M).filter(Boolean).map(clone);
    const e = {
      id: id("e"),
      date: storyStamp(),
      type,
      sources,
      targetId: type === "edit" ? target?.id || null : null,
      base: target
        ? { title: target.title, text: target.text, paused: target.paused }
        : null,
      bases: [],
      modeDrafts: {},
      title:
        type === "review"
          ? sources
              .map((m) => m.title)
              .slice(0, 2)
              .join("、") || "帶著理解回看"
          : sources[0]?.title || target?.title || "我的理解",
      step: "recorded",
      answerDraft: "",
      answer: "",
      question: "",
      observation: "",
      response: "",
      corrected: false,
      meaningDraft: "",
      titleDraft: target?.title || "",
      assisted: target?.assisted || false,
      keepAi: false,
      savedInsight: null,
      closed: false,
      touched: ++S().clock,
    };
    S().explorations.push(e);
    S().explorationId = e.id;
    return e;
  }
  function sourceView(m) {
    if (m.deleted)
      return '<p class="muted">原片刻已刪除，這裡不再保留原文。</p>';
    return `<div class="source"><h3>${escape(m.date)} · ${escape(m.title)}</h3><p>${escape(m.text)}</p></div>`;
  }
  function referenceView(i, key) {
    if (i.deleted)
      return '<p class="muted">先前參考的理解已刪除，這裡不再保留它的原文。</p>';
    const found = S().insights.some((x) => x.id === i.id),
      self = S().page === "insight" && S().insightId === i.id,
      canJump = found && !self,
      fold = "ref-" + key + "-" + i.id;
    const note = self
      ? '<p class="muted">這是本頁理解以前的寫法。</p>'
      : !found
        ? '<p class="muted">這份理解目前已不在目錄中；當時的參考文字仍在。</p>'
        : "";
    return `<div class="source-fold ${canJump ? "has-jump" : ""}"><details data-fold="${escape(fold)}"><summary class="cursor-interaction">理解 · ${escape(i.title)}</summary><div class="stack"><p class="setting-note">當時參考的文字</p>${Q(i.text)}${note}</div></details>${canJump ? jumpLink("open-reference", i.id, fold, "查看這份理解：" + i.title) : ""}</div>`;
  }
  function discardButton(kind, key = "") {
    return `<button type="button" class="quiet discard-x cursor-interaction" data-act="discard-${kind}" data-id="${key}" aria-label="${kind === "composer" ? "放棄這份片刻草稿" : "移除這次未完成的思考"}">×</button>`;
  }
  function undoDiscard() {
    const st = S(),
      u = st.discarded;
    if (!u) return;
    if (u.kind === "composer") {
      if (st.composer.text || st.composer.title) {
        st.notice = "目前有另一份片刻草稿，先保留這份草稿後再復原，避免覆蓋。";
        render();
        return;
      }
      st.composer = clone(u.value);
    } else if (!st.explorations.some((e) => e.id === u.value.id)) {
      st.explorations.splice(
        Math.min(u.index, st.explorations.length),
        0,
        clone(u.value),
      );
    }
    st.discarded = null;
    st.notice = "剛才移除的內容已復原。";
    render();
  }
  function understandingView(i) {
    return `<div class="source"><p class="eyebrow">我目前的看法 · 不是另一個生活事件</p><h3>${escape(i.title)}</h3>${Q(i.text)}</div>`;
  }
  function originKey(o) {
    return o.explorationId || o.key;
  }
  function deletePlan(kind, key) {
    const st = S(),
      field = kind === "moment" ? "sources" : "bases",
      pending = st.explorations.filter(
        (e) =>
          !e.savedInsight &&
          ((e[field] || []).some((x) => x.id === key) ||
            (kind === "insight" && e.targetId === key)),
      );
    const target =
        kind === "insight" ? st.insights.find((i) => i.id === key) : null,
      others = st.insights.filter((i) => i.id !== key),
      shared = target
        ? target.origins.filter((o) =>
            others.some((i) =>
              i.origins.some((x) => originKey(x) === originKey(o)),
            ),
          )
        : [];
    const related = st.insights.filter(
      (i) =>
        i.id !== key &&
        i.origins.some((o) => (o[field] || []).some((x) => x.id === key)),
    );
    return {
      pending: pending.map((e) => e.id),
      shared: shared.length,
      exclusive: target ? target.origins.length - shared.length : 0,
      related,
    };
  }
  function deletePage(kind) {
    const st = S(),
      target =
        kind === "moment"
          ? M(st.deleteTarget)
          : st.insights.find((i) => i.id === st.deleteTarget);
    if (!target)
      return H("已不在這裡", "這個項目已移除。") + B("nav-home", "回到今天");
    const plan = deletePlan(kind, target.id),
      name = kind === "moment" ? "片刻" : "理解";
    const scope =
      kind === "moment"
        ? `<p>會刪除這個片刻，以及思考紀錄裡另外保存的片刻原文。</p><p><strong>${escape(copy.deleteMoment)}</strong>原片刻的位置會標示「已刪除」。</p>`
        : `<p>這份理解與只屬於它的思考紀錄會一起刪除，<strong>原本的片刻會保留。</strong></p><p class="muted">包含以前的寫法、小提醒，以及 ${plan.exclusive} 筆專屬思考紀錄。${plan.shared ? `另有 ${plan.shared} 筆共同思考紀錄，仍保留在其他理解裡。` : ""}</p><p class="muted">其他理解不會一起刪除；其中保存的這份理解原文會改為「已刪除」。</p>`;
    const pending = plan.pending.length
      ? `<p class="reading-context">另有 ${plan.pending.length} 段使用這個${name}的未完成思考會一起移除；其他片刻與已完成的理解不受影響。</p>`
      : "";
    const references = plan.related.length
      ? D(
          `會保留的相關理解（${plan.related.length} 份）`,
          plan.related.map((i) => `<p>${escape(i.title)}</p>`).join(""),
        )
      : "";
    return (
      H(
        "刪除" + name,
        kind === "moment" ? "確定刪除這個片刻？" : "確定刪除這份理解？",
      ) +
      `<p>${escape(target.title)}</p>` +
      scope +
      pending +
      references +
      `<p class="setting-note">${escape(copy.deleteNote)}</p>` +
      B("cancel-delete-item", "先保留", true) +
      B(
        kind === "moment" ? "confirm-delete-moment" : "confirm-delete",
        kind === "moment" ? "確認刪除這個片刻" : "確認刪除這份理解",
      )
    );
  }
  function clearSelectionItem(kind, key) {
    const st = S();
    if (kind === "moment") {
      st.temporarySkipped = (st.temporarySkipped || []).filter(
        (k) => k !== key,
      );
      st.manualMoments = (st.manualMoments || []).filter((k) => k !== key);
      Object.values(st.relatedGroups || {}).forEach(
        (g) => (g.m = g.m.filter((k) => k !== key)),
      );
    } else {
      st.manualIdeas = (st.manualIdeas || []).filter((k) => k !== key);
      st.temporaryHidden = (st.temporaryHidden || []).filter((k) => k !== key);
      st.reviewRoots = (st.reviewRoots || []).filter((k) => k !== key);
      delete (st.relatedGroups || {})[key];
      Object.values(st.relatedGroups || {}).forEach(
        (g) => (g.i = g.i.filter((k) => k !== key)),
      );
    }
    syncSelection();
  }
  function defaultRange() {
    const date = new Date(storyToday + "T00:00:00Z");
    date.setUTCDate(date.getUTCDate() - preferences.days + 1);
    return { from: date.toISOString().slice(0, 10), to: storyToday };
  }
  function dateOf(m) {
    return m.iso || storyToday;
  }
  function inRange(m, range) {
    const day = dateOf(m);
    return day >= range.from && day <= range.to;
  }
  function rangeLabel(range) {
    return (
      range.from.replaceAll("-", "/") + " — " + range.to.replaceAll("-", "/")
    );
  }
  function validDate(s) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(s || "")) return false;
    const date = new Date(s + "T00:00:00Z");
    return !Number.isNaN(+date) && date.toISOString().slice(0, 10) === s;
  }
  function validRange(r) {
    return (
      r &&
      validDate(r.from) &&
      validDate(r.to) &&
      r.from <= r.to &&
      r.to <= storyToday
    );
  }
  function startReview(
    momentIds,
    insightIds,
    context,
    notice = "",
    range = null,
  ) {
    const st = S();
    st.match = null;
    st.relationPaths = {};
    st.manualMoments = [...new Set(momentIds)];
    st.temporarySkipped = momentIds.filter((k) => M(k)?.skipReview);
    st.showSkipped = st.temporarySkipped.length > 0;
    st.momentSearch = "";
    st.momentLimit = 10;
    st.momentsOpen = true;
    st.onlySelected = false;
    st.manualIdeas = [...new Set(insightIds)];
    st.temporaryHidden = insightIds.filter((k) =>
      st.insights.some((i) => i.id === k && i.paused),
    );
    st.showHidden = st.temporaryHidden.length > 0;
    st.reviewRoots = [...new Set(insightIds)];
    st.relatedGroups = {};
    syncSelection();
    st.reviewContext = context;
    st.preselectionNotice = notice;
    st.reviewSourceMomentId = st.page === "entry" ? st.entryId : null;
    st.reviewPending = true;
    st.reviewRange = range || defaultRange();
    st.reviewBaseRange = clone(st.reviewRange);
    st.rangeDraft = clone(st.reviewRange);
    nav("review-select");
  }
  function selectableMoment(m) {
    return !m.skipReview || (S().temporarySkipped || []).includes(m.id);
  }
  function selectableIdea(i) {
    return !i.paused || (S().temporaryHidden || []).includes(i.id);
  }
  function hiddenControl() {
    return `<div class="list-option"><label><input id="v15-show-hidden" type="checkbox" ${S().showHidden ? "checked" : ""}><span>顯示先放一放的理解</span></label><p>平常隱藏的理解，也列出來看看。</p></div>`;
  }
  function insightManagement(i) {
    return D(
      "調整這份理解",
      B("edit-understanding", "修改這份理解") +
        B("toggle-insight", i.paused ? "重新拿出來" : "先放一放") +
        `<p class="setting-note">${i.paused ? "平常在「一起看看」中隱藏，仍保留在「我的理解」。也可以只帶進這一次回看。" : "在「一起看看」選擇內容時先隱藏，仍可在「我的理解」找到。"}</p>` +
        B("delete-insight", "刪除這份理解"),
    );
  }
  function directRelated(key) {
    const i = S().insights.find((x) => x.id === key),
      o = i?.origins.slice().sort((a, b) => (b.order || 0) - (a.order || 0))[0];
    return {
      m: [
        ...new Set(
          (o?.sources || [])
            .filter(
              (x) =>
                !x.deleted && x.revision && M(x.id)?.revision === x.revision,
            )
            .map((x) => x.id),
        ),
      ].filter((k) => M(k) && !M(k).skipReview),
      i: [
        ...new Set(
          (o?.bases || [])
            .filter(
              (x) =>
                !x.deleted &&
                x.revision &&
                S().insights.some(
                  (i) => i.id === x.id && i.revision === x.revision,
                ),
            )
            .map((x) => x.id),
        ),
      ].filter(
        (k) => k !== key && S().insights.some((i) => i.id === k && !i.paused),
      ),
    };
  }
  function syncSelection() {
    const st = S(),
      groups = Object.values(st.relatedGroups || {});
    st.selected = [
      ...new Set([...(st.manualMoments || []), ...groups.flatMap((g) => g.m)]),
    ].filter((k) => M(k) && selectableMoment(M(k)));
    st.selectedInsights = [
      ...new Set([...(st.manualIdeas || []), ...groups.flatMap((g) => g.i)]),
    ].filter((k) => st.insights.some((i) => i.id === k && selectableIdea(i)));
  }
  function chooseOne(kind, key, checked) {
    const st = S(),
      manual = kind === "m" ? "manualMoments" : "manualIdeas";
    if (kind === "m" && M(key)?.skipReview) {
      st.temporarySkipped = checked
        ? [...new Set([...(st.temporarySkipped || []), key])]
        : (st.temporarySkipped || []).filter((k) => k !== key);
    }
    if (kind === "i" && st.insights.some((i) => i.id === key && i.paused)) {
      st.temporaryHidden = checked
        ? [...new Set([...(st.temporaryHidden || []), key])]
        : (st.temporaryHidden || []).filter((k) => k !== key);
    }
    st[manual] = checked
      ? [...new Set([...st[manual], key])]
      : st[manual].filter((k) => k !== key);
    if (!checked)
      Object.values(st.relatedGroups).forEach(
        (g) => (g[kind] = g[kind].filter((k) => k !== key)),
      );
    if (kind === "i") {
      if (checked) st.reviewRoots = [...new Set([...st.reviewRoots, key])];
      else {
        st.reviewRoots = st.reviewRoots.filter((k) => k !== key);
        delete st.relatedGroups[key];
      }
    }
    syncSelection();
  }
  function relatedLabel(kind, key) {
    return (S().reviewRoots || []).some((root) =>
      directRelated(root)[kind].includes(key),
    );
  }
  function bulkChoices() {
    const st = S();
    return (st.reviewRoots || [])
      .filter((k) => st.selectedInsights.includes(k))
      .map((k) => {
        const i = st.insights.find((x) => x.id === k),
          g = directRelated(k),
          n = g.m.length + g.i.length;
        return `<label class="check"><input type="checkbox" data-bulk="${k}" data-instance="bulk-${k}" ${!n ? "disabled" : ""}><span>一併選取「${escape(i.title)}」的相關內容<small>最近一次直接參考的 ${g.m.length} 個片刻、${g.i.length} 份理解 · <span data-bulk-status="${k}"></span></small></span></label>`;
      })
      .join("");
  }
  function updateBulkStates() {
    const st = S();
    root.querySelectorAll("[data-bulk]").forEach((box) => {
      const g = directRelated(box.dataset.bulk),
        total = g.m.length + g.i.length,
        count =
          g.m.filter((k) => st.selected.includes(k)).length +
          g.i.filter((k) => st.selectedInsights.includes(k)).length,
        active = !!st.relatedGroups[box.dataset.bulk];
      box.checked = active && total > 0 && count === total;
      box.indeterminate = count > 0 && !box.checked;
      box.setAttribute(
        "aria-checked",
        box.indeterminate ? "mixed" : String(box.checked),
      );
      root.querySelector(
        '[data-bulk-status="' + box.dataset.bulk + '"]',
      ).textContent =
        count === total && total
          ? "已選齊"
          : count
            ? "已選 " + count + " 項"
            : "尚未選取";
    });
  }
  function bulkSection() {
    const choices = bulkChoices();
    return choices
      ? `<div class="bulk-choices">${choices}<p class="setting-note">只選最近一次直接參考的內容，不會繼續展開。取消整組時，原本自行勾選的項目會保留。</p></div>`
      : "";
  }
  function startTimeReview() {
    const range = defaultRange();
    startReview(
      S()
        .moments.filter((m) => inRange(m, range) && !m.skipReview)
        .map((m) => m.id),
      [],
      "回看這段日子",
      "",
      range,
    );
  }
  function sortMoments(list) {
    return list
      .slice()
      .sort(
        (a, b) =>
          (b.iso || "").localeCompare(a.iso || "") ||
          (b.date.match(/\d{2}:\d{2}/)?.[0] || "").localeCompare(
            a.date.match(/\d{2}:\d{2}/)?.[0] || "",
          ),
      );
  }
  function listFilter(kind) {
    const st = S();
    st.listFilters ??= {};
    return (st.listFilters[kind] ??= {
      query: "",
      from: "",
      to: "",
      draftFrom: "",
      draftTo: "",
      basis: "created",
      limit: 10,
      open: false,
    });
  }
  function displayListDate(date) {
    return validDate(date) ? date.replaceAll("-", "/") : "日期未記錄";
  }
  function validListRange(f) {
    return (
      (!f.draftFrom || (validDate(f.draftFrom) && f.draftFrom <= storyToday)) &&
      (!f.draftTo || (validDate(f.draftTo) && f.draftTo <= storyToday)) &&
      (!f.draftFrom || !f.draftTo || f.draftFrom <= f.draftTo)
    );
  }
  function listMatches(kind) {
    const f = listFilter(kind),
      query = f.query.normalize("NFKC").toLocaleLowerCase().trim(),
      all =
        kind === "moments"
          ? sortMoments(S().moments)
          : S()
              .insights.slice()
              .sort((a, b) => b.sequence - a.sequence);
    return all.filter((item) => {
      if (
        kind === "moments" &&
        S().libraryMatch &&
        !S().libraryMatch.ids.includes(item.revision)
      )
        return false;
      const date =
        kind === "moments"
          ? item.iso
          : item[f.basis === "created" ? "createdIso" : "updatedIso"];
      return (
        (!query ||
          (item.title + " " + item.text)
            .normalize("NFKC")
            .toLocaleLowerCase()
            .includes(query)) &&
        (!(f.from || f.to) ||
          (validDate(date) &&
            (!f.from || date >= f.from) &&
            (!f.to || date <= f.to)))
      );
    });
  }
  function listFinder(kind) {
    const f = listFilter(kind),
      noun = kind === "moments" ? "片刻" : "理解",
      basis =
        kind === "moments"
          ? "記錄日期"
          : f.basis === "created"
            ? "建立日期"
            : "最近更新日期",
      hasDates = !!(f.from || f.to),
      active = !!f.query.trim() || hasDates;
    const parts = [
      f.query.trim() ? "「" + escape(f.query.trim()) + "」" : "",
      hasDates
        ? basis +
          " · " +
          (f.from ? displayListDate(f.from) : "不限起日") +
          " — " +
          (f.to ? displayListDate(f.to) : "不限迄日")
        : "",
    ].filter(Boolean);
    const body = `<div class="search-row"><label for="v15-${kind}-query">搜尋名字或${kind === "moments" ? "內文" : "目前的理解內容"}</label><input id="v15-${kind}-query" type="search" data-list-query="${kind}" data-instance="list-${kind}-query" value="${escape(f.query)}" placeholder="輸入關鍵字"></div>${kind === "insights" ? `<div class="stack"><label for="v15-${kind}-basis">依哪個日期查找？</label><select id="v15-${kind}-basis" data-list-basis="${kind}" data-instance="list-${kind}-basis"><option value="created" ${f.basis === "created" ? "selected" : ""}>建立日期</option><option value="updated" ${f.basis === "updated" ? "selected" : ""}>最近更新日期</option></select></div>` : '<p class="setting-note">日期依片刻的記錄時間，修改文字不會改動記錄日期。</p>'}<div class="range-fields"><div class="stack"><label for="v15-${kind}-from">從哪一天（可留白）</label><input type="date" id="v15-${kind}-from" max="${storyToday}" value="${f.draftFrom}" data-list-date="${kind}" data-date-side="draftFrom"></div><div class="stack"><label for="v15-${kind}-to">到哪一天（可留白）</label><input type="date" id="v15-${kind}-to" max="${storyToday}" value="${f.draftTo}" data-list-date="${kind}" data-date-side="draftTo"></div></div><p class="setting-note">日期包含當天；留白不限範圍。${kind === "insights" ? "只搜尋目前保存的理解，不搜尋 AI 回覆或舊版本。" : ""}</p><p id="v15-${kind}-error" role="alert">${validListRange(f) ? "" : "請選擇有效日期，起日不晚於迄日，且不超過今天。"}</p><button type="button" data-act="list-apply" data-kind="${kind}" class="cursor-interaction" ${validListRange(f) ? "" : "disabled"}>套用日期範圍</button>`;
    return `<div class="list-find-tools"><details class="list-find" data-fold="list-find-${kind}" ${f.open ? "open" : ""}><summary class="cursor-interaction">找${noun} · ${active ? parts.join(" · ") : kind === "moments" ? "搜尋、分類與日期" : "搜尋與日期"}</summary><div class="stack">${body}</div></details>${active ? `<button type="button" data-act="list-clear" data-kind="${kind}" class="quiet cursor-interaction">清除查找條件</button>` : ""}</div>`;
  }
  function collectionPage(kind) {
    const f = listFilter(kind),
      rows = listMatches(kind),
      shown = rows.slice(0, f.limit),
      all = kind === "moments" ? S().moments : S().insights,
      noun = kind === "moments" ? "個片刻" : "份理解";
    const head =
      kind === "moments"
        ? H("回看", "留下的片刻，都在這裡") +
          B("start-review", "選幾個片刻，一起看看", true)
        : H("我的理解", "不同的事情，<br>可以有不同的理解");
    const description =
      kind === "moments"
        ? "依記錄時間由近到遠；回看時略過的片刻也在這裡。"
        : "依最近更新排列；先放一放的理解也在這裡。";
    const empty = all.length
      ? kind === "moments" && S().libraryMatch
        ? "目前的查找範圍內沒有符合的片刻。"
        : "沒有符合的內容。可以換個關鍵字，或清除日期條件。"
      : kind === "moments"
        ? "這裡還沒有片刻。想留下時，再慢慢寫。"
        : "這裡還沒有理解，不必急著填滿。";
    return (
      head +
      `<p class="setting-note">${description}</p>` +
      listFinder(kind) +
      `<p class="setting-note" role="status">找到 ${rows.length} ${noun}${rows.length > shown.length ? " · 目前顯示 " + shown.length + " " + noun : ""}</p><div class="list-results" data-list-results="${kind}">${shown.map((x) => (kind === "moments" ? momentRow(x) : insightRow(x))).join("") || '<p class="muted">' + empty + "</p>"}</div>${rows.length > shown.length ? `<button type="button" data-act="list-more" data-kind="${kind}" class="cursor-interaction">顯示更多（還有 ${rows.length - shown.length} ${noun}）</button>` : ""}`
    );
  }
  function filteredMoments() {
    const st = S(),
      q = (st.momentSearch || "").normalize("NFKC").toLocaleLowerCase().trim();
    return sortMoments(
      st.moments.filter((m) =>
        st.onlySelected
          ? st.selected.includes(m.id)
          : (!st.match || st.match.ids.includes(m.revision)) &&
            inRange(m, st.reviewRange) &&
            (!m.skipReview || st.showSkipped) &&
            (!q ||
              (m.title + " " + m.text)
                .normalize("NFKC")
                .toLocaleLowerCase()
                .includes(q)),
      ),
    );
  }
  // Count exclusions before pagination. Keep skipped moments opt-in.
  function tagScope(review) {
    const st = S();
    const ids = new Set((review ? st.match : st.libraryMatch).ids);
    const hits = st.moments.filter((m) => ids.has(m.revision));
    const skipped =
      review && !st.showSkipped ? hits.filter((m) => m.skipReview).length : 0;
    const listed = review
      ? filteredMoments().length
      : listMatches("moments").length;
    const filter = review ? st.reviewRange : listFilter("moments");
    const outside = hits.filter(
      (m) =>
        !(review && !st.showSkipped && m.skipReview) &&
        ((filter.from && m.iso < filter.from) ||
          (filter.to && m.iso > filter.to)),
    ).length;
    return {
      skipped,
      outside,
      unmatched: hits.length - skipped - listed - outside,
    };
  }
  function expandTagScope() {
    const st = S();
    if (st.page === "library") {
      Object.assign(listFilter("moments"), {
        query: "",
        from: "",
        to: "",
        draftFrom: "",
        draftTo: "",
        limit: 10,
      });
    } else {
      const from = st.moments.reduce(
        (day, m) => (m.iso && m.iso < day ? m.iso : day),
        storyToday,
      );
      st.reviewRange = { from, to: storyToday };
      st.rangeDraft = clone(st.reviewRange);
      st.momentSearch = "";
      st.momentLimit = 10;
    }
    rerenderSelection();
  }
  function selectionPage() {
    const st = S(),
      selected = st.selected.map(M).filter(Boolean),
      ideas = st.insights.filter(
        (i) => st.selectedInsights.includes(i.id) && selectableIdea(i),
      ),
      matches = filteredMoments(),
      shown = matches.slice(0, st.momentLimit || 10),
      outside = selected.filter(
        (m) => !matches.some((x) => x.id === m.id),
      ).length;
    const rangeForm = `<p class="setting-note">目前列出：${rangeLabel(st.reviewRange)}</p><div class="range-fields"><div class="stack"><label for="v15-range-from">從哪一天</label><input id="v15-range-from" type="date" max="${storyToday}" value="${st.rangeDraft.from}"></div><div class="stack"><label for="v15-range-to">到哪一天</label><input id="v15-range-to" type="date" max="${storyToday}" value="${st.rangeDraft.to}"></div></div><p class="setting-note">只縮小清單，不更動已選內容。</p><p id="v15-range-error" role="alert">${validRange(st.rangeDraft) ? "" : "請選擇有效日期，起日不晚於迄日，且不超過今天。"}</p>${B("apply-range", "查看這段時間", false, !validRange(st.rangeDraft))}`;
    const baseRange = st.reviewBaseRange || defaultRange(),
      rangeChanged =
        st.reviewRange.from !== baseRange.from ||
        st.reviewRange.to !== baseRange.to,
      query = (st.momentSearch || "").trim(),
      active = !!query || rangeChanged;
    const filterLabel =
      "找片刻 · " +
      (active
        ? [
            query ? "「" + escape(query) + "」" : "",
            rangeChanged ? rangeLabel(st.reviewRange) : "",
          ]
            .filter(Boolean)
            .join(" · ")
        : "搜尋、分類與日期");
    const findBody = `<div class="search-row"><label for="v15-moment-search">搜尋片刻</label><input type="search" id="v15-moment-search" data-instance="moment-search" placeholder="搜尋名字或內文" value="${escape(st.momentSearch || "")}"></div>${rangeForm}`;
    const filter = st.onlySelected
      ? '<p class="setting-note">目前只列出已選片刻；原本的' +
        (st.match ? "篩選條件" : "搜尋與日期條件") +
        "保留。</p>"
      : `<div class="find-tools">${D(filterLabel, findBody, "find-moments")}${active ? '<button type="button" class="quiet clear-find cursor-interaction" data-act="clear-find">清除查找條件</button>' : ""}</div><div class="list-option"><label><input id="v15-show-skipped" type="checkbox" ${st.showSkipped ? "checked" : ""}><span>顯示回看時略過的片刻</span></label><p>手動勾選，才會加入這一次。</p></div>`;
    const cards = shown
      .map((m) =>
        momentChoice(
          m,
          "main",
          m.skipReview ? "回看時先略過 · 只在手動勾選後加入這一次" : "",
        ),
      )
      .join("");
    const moments = `<details class="select-group" data-fold="moments" ${st.momentsOpen ? "open" : ""}><summary class="cursor-interaction">片刻 · 記下的經驗（已選 ${selected.length} 個）</summary><div class="stack">${bulkSection()}${filter}<p class="setting-note">${st.onlySelected ? "已選" : "找到"} ${matches.length} 個 · 目前顯示 ${shown.length} 個</p>${cards || '<p class="muted">這裡沒有符合的片刻。可以換個' + (st.match ? "標籤、關鍵字或日期" : "關鍵字或日期") + "，已選內容不會改變。</p>"}${matches.length > shown.length ? B("more-moments", `顯示更多（還有 ${matches.length - shown.length} 個）`) : ""}</div></details>`;
    const ideaChoices = st.insights
      .filter((i) => !i.paused || st.showHidden)
      .map((i) => ideaChoice(i, "main"))
      .join("");
    const understanding = `<details class="select-group" data-fold="ideas"><summary class="cursor-interaction">我的理解 · 目前的看法（已選 ${ideas.length} 份）</summary><div class="stack">${hiddenControl()}${ideaChoices || '<p class="muted">這裡暫時沒有理解。</p>'}</div></details>`;
    return (
      H(escape(st.reviewContext), "這次，想把哪些放在一起？") +
      `<div class="stack"><p>已選 ${selected.length} 個片刻、${ideas.length} 份理解。</p>${outside ? `<p class="setting-note">其中 ${outside} 個片刻不在目前${st.match ? "篩選" : "搜尋／日期"}結果中，仍保留選取。</p>` : ""}${selected.length || st.onlySelected ? B("view-selected", st.onlySelected ? "返回查找片刻" : "查看已選片刻") : ""}</div>` +
      moments +
      understanding +
      `<p class="setting-note">${escape(copy.selection)}</p>` +
      sharing(
        escape(copy.share),
        selected.map(sourceView).join("") +
          ideas.map(understandingView).join(""),
      ) +
      B("observe-selected", "一起看看", true, !selected.length && !ideas.length)
    );
  }
  function autoTitle(text) {
    const line =
      text
        .trim()
        .split(/\r?\n/)
        .find((s) => s.trim())
        ?.trim() || "";
    const chars = Array.from(line);
    return chars.slice(0, 22).join("") + (chars.length > 22 ? "…" : "");
  }
  function finalTitle(e) {
    return e.titleDraft.trim() || autoTitle(e.meaningDraft);
  }
  function titleField(e) {
    return (
      field(
        "meaning-title",
        "給這份理解一個名字（可留白）",
        e.titleDraft,
        false,
        "可留白，預設使用內文首句前 22 字",
      ) +
      `<p class="name-hint" id="v15-title-hint" aria-live="polite">${titleHint(e)}</p>`
    );
  }
  function titleHint(e) {
    return e.titleDraft.trim()
      ? "這個名字之後仍可以修改。"
      : e.meaningDraft.trim()
        ? "留白時，會用：「" + escape(autoTitle(e.meaningDraft)) + "」"
        : "留白時，會用內容開頭作為標題。";
  }
  function sourceDisclosure(m, key = "source") {
    if (m.deleted) return sourceView(m);
    const exists = !!M(m.id),
      fold = escape("source-" + key + "-" + m.id);
    return `<div class="source-fold ${exists ? "has-jump" : ""}"><details data-fold="${fold}"><summary class="cursor-interaction">片刻 · ${escape(m.title)}</summary><div class="stack"><p class="setting-note">${escape(m.date)} · 當時一起看的文字</p>${Q(m.text)}</div></details>${exists ? jumpLink("open-source", m.id, "source-" + key + "-" + m.id, "查看這個片刻：" + m.title) : ""}</div>`;
  }
  function jumpLink(action, id, anchor, label) {
    return `<button type="button" id="${escape(anchor)}" data-act="${action}" data-id="${escape(id)}" class="source-jump cursor-interaction" aria-label="${escape(label)}"><i data-lucide="arrow-right" aria-hidden="true"></i><span class="jump-fallback" aria-hidden="true">→</span></button>`;
  }
  function momentManagement(m) {
    return D(
      "管理這個片刻",
      B("toggle-moment-skip", m.skipReview ? "恢復列入回看" : "回看時先略過") +
        '<p class="setting-note">仍可在全部片刻找到、閱讀及修改；略過後，平常回看與相關內容整組選取不會自動納入。</p>' +
        B("delete-moment", "刪除這個片刻"),
    );
  }
  function openSettings() {
    const st = S();
    st.settingsReturn = routeSnapshot();
    st.settingsTrail = clone(st.trail);
    nav("settings-hub");
  }
  function openReviewSettings() {
    S().settingsDraft = {
      frequency: preferences.frequency,
      mode: [7, 14, 30].includes(preferences.days)
        ? String(preferences.days)
        : "custom",
      days: String(preferences.days),
    };
    nav("settings");
  }
  function closeSettings() {
    const st = S();
    st.trail = clone(st.settingsTrail || []);
    restoreRoute(st.settingsReturn || { page: "home" });
  }
  function renderNotice() {
    root.querySelector("#v15-notice-text").textContent = S().notice;
    root.querySelector("#v15-notice").hidden = !S().notice;
  }
  function writingReference(e) {
    if (e.type === "edit" || (!e.sources.length && !e.bases.length)) return "";
    const ai = host.writingReply?.(e);
    const pair = e.answerId && e.sources.length === 1 &&
      e.answerSource?.id === e.sources[0].id &&
      e.answerSource?.revision === e.sources[0].revision;
    const panel = (label, content) =>
      `<details name="writing-reference"><summary class="cursor-interaction">${label}</summary><div class="stack" tabindex="0">${content}</div></details>`;
    const sourcesBody = pair
      ? `<article class="ref-card ref-user" data-ref-author="user"><div class="ref-badge">本人 · 片刻</div>${Q(e.sources[0].text)}</article>` +
        (e.question
          ? `<article class="ref-card ref-ai" data-ref-author="ai"><div class="ref-badge">AI · 提問</div>${Q(e.question)}</article>`
          : "") +
        `<article class="ref-card ref-user" data-ref-author="user"><div class="ref-badge">本人 · 我的回答</div>${Q(e.answer)}</article>`
      : currentPacket(e, pair);
    const sources = panel(pair ? "對照片刻與問答" : "查看這次的出處", sourcesBody);
    const response = ai ? panel("對照 AI 的觀察與回應", `<article class="ref-card ref-ai" data-ref-author="ai"><div class="ref-badge">AI · 觀察與回應</div>` + [
      Q(ai.text),
      ai.interpretation ? "<div class=\"ref-section-label\">暫時解釋</div>" + Q(ai.interpretation) : "",
      "<div class=\"ref-section-label\">還不確定的地方</div>", Q(ai.uncertainty),
      ...ai.citations.map(({ field, quote }) =>
        "<div class=\"ref-section-label\">引自" + ({moment:"本人片刻",answer:"本人回答",supplement:"本人補充"}[field] || "原文") + "</div>" + Q(quote)),
    ].join("") + `</article>`) : "";
    return `<div class="stack" data-writing-reference>${sources}${response}</div>`;
  }
  function meaningField(e) {
    const help =
      e.type === "edit"
        ? ""
        : `<button type="button" data-act="draft-example" class="draft-assist-btn cursor-interaction" aria-label="請 AI 協助起草一份初稿">請 AI 協助起草一份初稿</button>`;
    const ownNotes = e.type === "edit" ? [] : (host.ownNotes?.(e) || []);
    const ownLabel = e.type === "edit"
      ? ""
      : ownNotes.length
        ? "帶入我剛才寫的補充當起筆"
        : e.answer?.trim()
          ? "帶入我剛才寫的回答當起筆"
          : "";
    const ownButton = ownLabel
      ? `<button type="button" data-act="insert-own-words" class="draft-assist-btn cursor-interaction">${ownLabel}</button>`
      : "";
    const quickActions = help || ownButton
      ? `<div class="meaning-quick-actions">${ownButton}${help}</div>`
      : "";
    const preview = e.previewDraft
      ? `<section class="draft-preview" aria-label="AI 起草的寫法"><div class="reminder-heading"><p class="eyebrow">${escape(copy.draft)}</p><button type="button" data-act="dismiss-draft" class="quiet cursor-interaction" aria-label="先不用這個寫法">×</button></div>${Q(e.previewDraft)}<p class="setting-note">只是一個起點，還沒有改動你的文字。</p>${B("apply-draft", e.meaningDraft.trim() ? "用這個寫法取代，再修改" : "放入輸入欄，再修改")}</section>`
      : "";
    const authorNote = e.assisted
      ? "AI 協助起草，由你修改與決定。"
      : "由你撰寫，之後仍可以改變。寫短短一句或「還沒想清楚」都可以，這次不想寫也可以先離開。";
    return `<div class="stack"><div class="field-heading"><label for="v15-meaning-text">我目前的理解</label></div>${quickActions}<textarea id="v15-meaning-text" placeholder="寫一句話，或記下「還沒想清楚」都可以，之後隨時能改。">${escape(e.meaningDraft)}</textarea><p class="muted">${authorNote}</p>${e.beforeAiDraft ? `<button type="button" data-act="undo-draft" class="quiet cursor-interaction">復原起草前的文字</button>` : ""}${preview}</div>`;
  }
  function settingsDays() {
    const s = S().settingsDraft;
    return Number(s.mode === "custom" ? s.days : s.mode);
  }
  function validSettings() {
    const n = settingsDays();
    return Number.isInteger(n) && n >= 1 && n <= 365;
  }
  function rerenderSelection(focus = "") {
    const states = Object.fromEntries(
        [...screen.querySelectorAll("details[data-fold]")].map((d) => [
          d.dataset.fold,
          d.open,
        ]),
      ),
      y = window.scrollY,
      active = document.activeElement,
      selection =
        active?.tagName === "INPUT" && active.type === "search"
          ? [active.selectionStart, active.selectionEnd]
          : null;
    render();
    screen.querySelectorAll("details[data-fold]").forEach((d) => {
      if (d.dataset.fold in states) d.open = states[d.dataset.fold];
    });
    if (focus) {
      const node = [...screen.querySelectorAll("[data-instance]")].find(
        (n) => n.dataset.instance === focus,
      );
      node?.focus({ preventScroll: true });
      if (selection && node?.type === "search")
        node.setSelectionRange(...selection);
    }
    S().renderedRoute = routeSnapshot();
    window.scrollTo(0, y);
  }
  function momentChoice(m, where, note = "") {
    const related = relatedLabel("m", m.id),
      selected = S().selected.includes(m.id);
    return `<div class="choice ${related && selected ? "is-related-selected" : ""}" data-choice-moment="${m.id}"><label class="check"><input type="checkbox" data-select="${m.id}" data-instance="${escape(where + "-" + m.id)}" ${selected ? "checked" : ""}><span>${escape(m.date)} · ${escape(m.title)}${note ? `<small>${escape(note)}</small>` : ""}${related ? '<small class="relation-tag">與帶來的理解相關</small>' : ""}</span></label><div class="choice-body">${D("讀這個片刻", `<p>${escape(m.text)}</p>`, where + "-m-" + m.id)}</div></div>`;
  }
  function ideaChoice(i, where, note = "") {
    const related = relatedLabel("i", i.id),
      selected = S().selectedInsights.includes(i.id);
    return `<div class="choice ${related && selected ? "is-related-selected" : ""}" data-choice-insight="${i.id}"><label class="check"><input type="checkbox" data-select-insight="${i.id}" data-instance="${escape(where + "-" + i.id)}" ${selected ? "checked" : ""}><span>${escape(i.title)}${note ? `<small>${escape(note)}</small>` : ""}${related ? '<small class="relation-tag">與帶來的理解相關</small>' : ""}${i.paused ? `<small>先放一放 · ${selected ? "只加入這一次，平常仍隱藏" : "勾選才加入這一次"}</small>` : ""}</span></label><div class="choice-body">${D("讀這份理解", Q(i.text), where + "-i-" + i.id)}</div></div>`;
  }
  function relationPanel(rootIdea) {
    const st = S(),
      path = st.relationPaths?.[rootIdea.id] || [rootIdea.id],
      current = st.insights.find((i) => i.id === path.at(-1)) || rootIdea;
    const origins = current.origins
        .slice()
        .sort((a, b) => (b.order || 0) - (a.order || 0)),
      rows = [],
      seen = new Set();
    origins.forEach((o, index) => {
      o.sources.forEach((source) => {
        const key = "m:" + source.id;
        if (seen.has(key)) return;
        seen.add(key);
        const m = M(source.id),
          note =
            (index === 0 ? "最近一次一起看過" : "較早的思考紀錄用過") +
            (m && !inRange(m, st.reviewRange)
              ? " · 日期範圍外，可另外加入"
              : "");
        rows.push(
          m
            ? momentChoice(m, "rel-" + rootIdea.id + "-" + current.id, note)
            : `<p class="muted">${escape(source.title)} · 原片刻已不在，未加入分享。</p>`,
        );
      });
      (o.bases || []).forEach((source) => {
        const key = "i:" + source.id;
        if (seen.has(key)) return;
        seen.add(key);
        const i = st.insights.find((x) => x.id === source.id);
        rows.push(
          i
            ? ideaChoice(
                i,
                "rel-" + rootIdea.id + "-" + current.id,
                index === 0 ? "當時參考的理解" : "較早參考的理解",
              ) +
                `<button type="button" class="quiet cursor-interaction" data-act="relation-next" data-root="${rootIdea.id}" data-id="${i.id}">看這份理解曾參考什麼</button>`
            : `<p class="muted">${escape(source.title)} · 這份理解已不在，未加入分享。</p>`,
        );
      });
    });
    const head =
      path.length > 1
        ? `<p class="muted">正在看「${escape(current.title)}」曾參考的內容。</p><button type="button" class="quiet cursor-interaction" data-act="relation-back" data-root="${rootIdea.id}">回到上一層參考內容</button>`
        : "";
    return `<details class="relation-panel" data-fold="rel-root-${rootIdea.id}"><summary class="cursor-interaction">「${escape(rootIdea.title)}」曾參考的內容</summary><div class="stack">${head}<p class="setting-note">只列出關聯，不會自動勾選。勾選的是目前保存的文字。</p>${rows.join("") || '<p class="muted">這份理解沒有另外參考的內容。</p>'}</div></details>`;
  }
  function sourceIds(insight) {
    return [
      ...new Set(insight.origins.flatMap((o) => o.sources.map((x) => x.id))),
    ];
  }
  function stageText(e) {
    if (e.savedInsight) return "已留下理解";
    if (e.step === "question")
      return e.answerDraft.trim() ? "回答到一半" : "等待回答";
    return (
      {
        recorded: "尚未開始思考",
        observation: "已看到觀察",
        "answer-saved": "已留下回答",
        response: "已看到回應",
        meaning: "正在寫理解",
      }[e.step] || "尚未完成"
    );
  }
  function resumeLabel(e) {
    return e.step === "question"
      ? "繼續寫回答"
      : e.step === "meaning"
        ? "繼續寫理解"
        : "繼續這次思考";
  }
  function scopeLabel(o) {
    const count = o.sources.length,
      bases = (o.bases || []).length;
    return (
      (count === 1
        ? "只看這個片刻"
        : count
          ? `一起看了 ${count} 個片刻`
          : "沒有加入片刻") + (bases ? `、${bases} 份先前的理解` : "")
    );
  }
  function momentRow(m) {
    const related = S().explorations.filter(
      (e) =>
        !e.savedInsight && !e.closed && e.sources.some((x) => x.id === m.id),
    );
    return `<button type="button" class="entry-row cursor-interaction ${m.skipReview ? "is-resting" : ""}" data-act="open-moment" data-id="${m.id}"><span class="row-title"><span class="row-label"><span>${escape(m.title)}</span>${m.skipReview ? '<span class="rest-mark">回看時略過</span>' : ""}</span><span aria-hidden="true">›</span></span><span class="excerpt">${escape(m.text.slice(0, 46))}${m.text.length > 46 ? "…" : ""}</span><small>${escape(m.date)}${related.length ? " · 可接續上次的探索" : ""}</small></button>`;
  }
  function insightRow(insight, select = false) {
    return `<button type="button" class="entry-row cursor-interaction ${insight.paused ? "is-resting" : ""}" data-act="${select ? "choose-insight" : "open-insight"}" data-id="${insight.id}"><span class="row-title"><span class="row-label"><span>${escape(insight.title)}</span>${insight.paused ? '<span class="rest-mark">先放一放</span>' : ""}</span><span aria-hidden="true">›</span></span><span class="excerpt">${escape(insight.text.slice(0, 52))}${insight.text.length > 52 ? "…" : ""}</span><small>建立 ${displayListDate(insight.createdIso)} · 更新 ${displayListDate(insight.updatedIso)}</small><small>來自 ${sourceIds(insight).length} 個片刻</small></button>`;
  }
  function resumeRow(e) {
    return `<div class="discard-row"><button type="button" class="entry-row cursor-interaction" data-act="resume" data-id="${e.id}"><span class="row-title"><span>${escape(e.title)}</span><span aria-hidden="true">›</span></span><small>${escape(stageText(e))} · ${escape(resumeLabel(e))}</small></button>${discardButton("thought", e.id)}</div>`;
  }
  function sharing(label, content) {
    return `<div class="sharing"><p>${label}</p><p>${escape(copy.ai)}</p>${D("查看這次與 AI 分享的內容", content, "share-preview")}</div>`;
  }
  function currentPacket(e, followup = false) {
    return (
      e.sources.map(sourceView).join("") +
      (e.bases || []).map(understandingView).join("") +
      (followup
        ? `${e.observation ? `<h3>剛才的 AI 觀察</h3>${Q(e.observation)}` : ""}${e.question ? `<h3>剛才的問題</h3>${Q(e.question)}` : ""}${e.answer ? `<h3>我的回答</h3>${Q(e.answer)}` : ""}`
        : "")
    );
  }
  function renderMap() {
    const st = S(),
      e = E(),
      map = root.querySelector("#v15-map");
    const active = [
      "compose",
      "review-select",
      ...flowPages,
      "action-edit",
    ].includes(st.page);
    map.hidden = !active;
    root.querySelector("#v15-pause").hidden = !active;
    root.querySelector("#v15-back").hidden = st.page === "home";
    root.querySelector("#v15-back").textContent =
      st.page === "insight"
        ? {
            entry: "回到這個片刻",
            insight: "回到剛才的理解",
            "review-reading": "回到這次回看",
          }[st.insightReturn?.page] || "回到我的理解"
        : st.page === "entry"
          ? st.entryReturn?.page === "insight"
            ? "回到這份理解"
            : st.entryReturn?.page === "home"
              ? "回到今天"
              : "回到片刻列表"
          : "上一頁";

    let stage = [
      "observation",
      "question",
      "answer-saved",
      "response",
    ].includes(st.page)
      ? 2
      : st.page === "meaning"
        ? 3
        : ["compare-ready", "comparison", "action-edit"].includes(st.page)
          ? 4
          : 1;
    if (!active) return;
    const labels = [
      st.page === "review-select" ||
      (st.page !== "compose" && e?.type === "review")
        ? "選好內容"
        : "記下片刻",
      "一起看看",
      "留下理解",
      "帶回生活",
    ];
    const desc = {
      compose: "寫下這個片刻",
      "review-select": "選好內容後，就可以一起看了",
      recorded: "片刻已留下，想繼續再往下走",
      observation: "看看這個觀察像不像你的經驗",
      question: e?.corrected ? "先聽聽你的補充" : "正在想一個問題",
      "answer-saved": "你的回答已留下",
      response: "接著可以寫下自己的理解",
      meaning: e?.targetId
        ? "重新寫下這份理解"
        : e?.adoption
          ? "留下一份理解"
          : "用自己的話留下一份理解",
      "compare-ready": "你選擇把新片刻與這份理解一起看",
      comparison: "新經驗會支持、細化，也可能改變理解",
      "action-edit": "選一個想試試的小步驟",
    }[st.page];
    map.dataset.stage = stage;
    map.innerHTML = `<ol>${labels.map((t, i) => `<li ${i + 1 === stage ? 'aria-current="step"' : ""}><span>${i + 1}</span><span>${t}</span></li>`).join("")}</ol><p>現在：${desc}</p>`;
  }
  function originLabel(o) {
    return `${o.date || "先前"} · ${
      o.sources.length === 1
        ? o.sources[0].title
        : o.sources.length
          ? o.sources
              .map((m) => m.title)
              .slice(0, 2)
              .join("、") + (o.sources.length > 2 ? "等片刻" : "")
          : "帶著理解回看"
    }`;
  }
  function originsView(insight) {
    const moments = new Set(
        insight.origins.flatMap((o) => o.sources.map((m) => m.id)),
      ),
      bases = new Set(
        insight.origins.flatMap((o) => (o.bases || []).map((i) => i.id)),
      );
    const count = `來自 ${moments.size} 個片刻${bases.size ? `與 ${bases.size} 份先前的理解` : ""}`;
    const ordered = insight.origins
      .slice()
      .reverse()
      .sort(
        (a, b) =>
          Number((b.key || b.explorationId) === S().originFocus) -
          Number((a.key || a.explorationId) === S().originFocus),
      );
    const bodies = ordered
      .map((o) => {
        const inputs =
          o.sources
            .map((m) => sourceDisclosure(m, o.key || o.explorationId))
            .join("") +
          (o.bases || [])
            .map((i) => referenceView(i, o.key || o.explorationId))
            .join("");
        const thoughts =
          (o.keepAi && o.observation ? D("AI 的觀察", Q(o.observation)) : "") +
          (o.question ? D("AI 問的問題", Q(o.question)) : "") +
          (o.answer ? D("我的回答", Q(o.answer)) : "") +
          (o.keepAi && o.response ? D("AI 後來的回應", Q(o.response)) : "");
        const body = `<div class="origin-content" data-origin="${escape(o.key || o.explorationId)}"><h3>當時一起看的內容</h3>${inputs || '<p class="muted">沒有另外選取內容。</p>'}${thoughts ? "<h3>當時怎麼想的</h3>" + thoughts : ""}</div>`;
        return ordered.length === 1
          ? body
          : D(`${escape(o.date || "先前")} · ${escape(scopeLabel(o))}`, body);
      })
      .join("");
    return `<details class="origin-overview"><summary class="cursor-interaction">這份理解是怎麼來的？<small>${count}</small></summary><div class="stack">${bodies}</div></details>`;
  }
  function entryReadings(moment) {
    const saved = S().insights.flatMap((i) =>
      i.origins
        .filter(
          (o) =>
            o.sources.some((m) => m.id === moment.id) &&
            (o.answer ||
              o.question ||
              o.keepAi ||
              o.bases?.length ||
              o.sources.length > 1),
        )
        .map((o) => ({
          key: o.key || o.explorationId,
          origin: o,
          insight: i,
          order: o.order || 0,
          pending: null,
        })),
    );
    const pending = S()
      .explorations.filter(
        (e) =>
          !e.savedInsight &&
          !e.closed &&
          e.type !== "edit" &&
          e.sources.some((m) => m.id === moment.id),
      )
      .map((e) => ({
        key: e.id,
        origin: { ...e, keepAi: true, understanding: "", order: e.touched },
        insight: null,
        order: e.touched,
        pending: e,
      }));
    // The same saved Q&A can already belong to a draft or a completed
    // understanding. Pure writing is available under related understandings.
    const represented = new Set(
      [...saved, ...pending].map((row) => row.origin.answerId).filter(Boolean),
    );
    const standalone = (moment.answers || []).filter(
      (row) => !represented.has(row.key),
    );
    return [...saved, ...pending, ...standalone].sort(
      (a, b) => b.order - a.order,
    );
  }
  function readingBody(record, momentId = null) {
    const o = record.origin,
      i = record.insight;
    const context = D(
      "當時一起看的內容",
      o.sources
        .map((m) => sourceDisclosure(m, o.key || o.explorationId || o.id))
        .join("") +
        (o.bases || [])
          .map((b) => referenceView(b, o.key || o.explorationId || o.id))
          .join(""),
    );
    const oldMoment = o.sources.find((m) => m.id === momentId),
      changed = oldMoment && M(momentId) && oldMoment.text !== M(momentId).text;
    const observation =
      o.keepAi && o.observation ? "<h4>AI 的觀察</h4>" + Q(o.observation) : "";
    const answer =
      (o.question ? `<h4>當時的問題</h4>${Q(o.question)}` : "") +
      (o.answer ? `<h4>我的回答</h4>${Q(o.answer)}` : "") +
      (o.keepAi && o.response ? D("當時 AI 怎麼回應", Q(o.response)) : "");
    const jump =
      i && momentId
        ? `<button type="button" data-act="locate-insight" data-id="${i.id}" class="cursor-interaction">前往相關的理解 ↓</button>`
        : "";
    return `<section class="stack" data-reading-process>${context}${changed ? D("當時看的片刻文字（修改前）", sourceView(oldMoment)) : ""}${observation}${answer}${!observation && !answer ? '<p class="muted">這裡還沒有問答內容。</p>' : ""}${jump}</section>`;
  }
  function thoughtRecord(record, moment) {
    const o = record.origin,
      e = record.pending,
      open = S().entryOriginKey === record.key;
    const status = record.answered
      ? "已留下回答"
      : e
        ? stageText(e)
        : "已留下理解";
    return `<section class="record" data-record="${escape(record.key)}"><div class="discard-row"><button type="button" class="entry-row cursor-interaction" data-act="toggle-record" data-id="${escape(record.key)}" aria-expanded="${open}" aria-controls="record-${escape(record.key)}"><span class="row-title"><span>${escape(o.date || "先前")} · ${escape(scopeLabel(o))}</span><span aria-hidden="true">${open ? "−" : "＋"}</span></span><span class="record-state">${escape(status)}</span><small>${open ? "收起紀錄" : "查看這次怎麼想"}</small></button>${e ? discardButton("thought", e.id) : ""}</div>${e ? `<button type="button" class="cursor-interaction" data-act="resume" data-id="${e.id}">${escape(resumeLabel(e))}</button>` : ""}<div id="record-${escape(record.key)}" class="record-body" ${open ? "" : "hidden"}>${open ? readingBody(record, moment.id) : ""}</div></section>`;
  }
  function render() {
    storyToday = host.today;
    if (flowPages.includes(S().page) && !E()) {
      S().page = "home";
      S().trail = [];
    }
    const st = S(),
      e = E(),
      insight = I();
    applyAppearance();
    renderNotice();
    renderMap();
    root.querySelector("#v15-settings").hidden = [
      "settings",
      "settings-hub",
      "appearance",
    ].includes(st.page);
    const topPages = [
      "home",
      "library",
      "entry",
      "insights",
      "insight",
      "review-reading",
    ];
    root.querySelector("#v15-nav").hidden = !topPages.includes(st.page);
    const activeTab =
      st.page === "insight" && st.insightReturn?.page === "entry"
        ? "nav-library"
        : ["insights", "insight"].includes(st.page)
          ? "nav-insights"
          : ["library", "entry", "review-reading"].includes(st.page)
            ? "nav-library"
            : "nav-home";
    root.querySelectorAll("#v15-nav button").forEach((b) => {
      b.removeAttribute("aria-current");
      if (b.dataset.act === activeTab) b.setAttribute("aria-current", "page");
    });
    let html = "";
    switch (st.page) {
      case "home": {
        const pending = st.explorations
          .filter((x) => !x.savedInsight && !x.closed)
          .sort((a, b) => b.touched - a.touched);
        html =
          H("今天", "有什麼片刻，<br>你想留下來？") +
          B("new-moment", "寫下片刻", true);
        if (st.composer.text || st.composer.title)
          html += `<section class="box"><div class="discard-row"><h2>還有一段正在寫的片刻</h2>${discardButton("composer")}</div>${B("resume-composer", "繼續寫")}</section>`;
        if (pending.length)
          html += `<section class="stack"><h2>從上次繼續</h2>${resumeRow(pending[0])}${pending.length > 1 ? D("其他可以接續的探索", pending.slice(1).map(resumeRow).join("")) : ""}</section>`;
        if (st.reviewPending)
          html += B("resume-selection", "接續上次選好的內容");
        if (st.actionTargetId) html += B("resume-action", "接著寫小提醒");
        const range = defaultRange(),
          frequency = { week: "每週", twoWeeks: "每兩週", month: "每月" }[
            preferences.frequency
          ];
        html +=
          preferences.frequency !== "off" && host.due()
            ? `<section class="box"><h2>要回看這段時間嗎？</h2><p>最近 ${preferences.days} 天 · ${rangeLabel(range)}</p><p class="setting-note">${frequency}${escape(copy.invite)}${pending.length ? "不用先完成上次的思考。" : ""}</p>${B("start-review", "看看這些片刻")}</section>`
            : `<section class="stack"><p class="setting-note">${preferences.frequency === "off" ? "回看邀請已關閉，仍可隨時自己回看。" : "仍可隨時自己回看。"}</p>${B("start-review", "自己選一段時間回看")}</section>`;
        html +=
          `<div class="stack"><h2>最近留下的</h2>${sortMoments(st.moments).slice(0, 3).map(momentRow).join("")}</div>` +
          B("nav-library", "查看所有片刻");
        break;
      }
      case "library":
        html = collectionPage("moments");
        break;
      case "settings-hub":
        html =
          H("設定", "讓這裡適合你") +
          B("appearance", "色調與字體 · " + palettes[preferences.theme].name) +
          `<button type="button" data-act="review-settings" class="entry-row cursor-interaction"><span class="row-title"><span>回看與提醒</span><span aria-hidden="true">›</span></span><small>${{ week: "每週", twoWeeks: "每兩週", month: "每月", off: "不主動提醒" }[preferences.frequency]} · 預先整理最近 ${preferences.days} 天</small></button><section class="settings-placeholder"><h2>AI 服務與金鑰</h2><p class="setting-note">${escape(copy.settings)}</p></section><section class="settings-placeholder"><h2>語言</h2><p class="setting-note">${escape(copy.language)}</p></section>`;
        break;
      case "appearance":
        html = appearancePage();
        break;
      case "settings": {
        const draft = st.settingsDraft;
        html =
          H("回看設定", "用適合自己的節奏") +
          `<div class="stack"><label for="v15-frequency">多久邀請我回看一次？</label><select id="v15-frequency">${[
            ["week", "每週"],
            ["twoWeeks", "每兩週"],
            ["month", "每月"],
            ["off", "先不要提醒"],
          ]
            .map(
              ([v, t]) =>
                `<option value="${v}" ${draft.frequency === v ? "selected" : ""}>${t}</option>`,
            )
            .join(
              "",
            )}</select></div><div class="stack"><label for="v15-window">每次預先整理多久的片刻？</label><select id="v15-window">${[
            ["7", "最近 7 天"],
            ["14", "最近 14 天"],
            ["30", "最近 30 天"],
            ["custom", "自訂天數"],
          ]
            .map(
              ([v, t]) =>
                `<option value="${v}" ${draft.mode === v ? "selected" : ""}>${t}</option>`,
            )
            .join(
              "",
            )}</select>${draft.mode === "custom" ? `<label for="v15-custom-days">${escape(copy.days)}</label><input id="v15-custom-days" type="number" min="1" max="365" step="1" value="${escape(draft.days)}">` : ""}</div><p class="setting-note">例如每週邀請一次，每次回看最近 30 天。關閉邀請後，仍能自己回看。</p><p class="setting-note">${escape(copy.schedule)}</p><p id="v15-setting-error" role="alert">${validSettings() ? "" : "請填入 1–365 的整數天數。"}</p>` +
          B("save-settings", "留下這個設定", true, !validSettings()) +
          B("cancel-settings", "先不改");
        break;
      }
      case "entry": {
        const m = M(st.entryId);
        if (!m) {
          nav("library");
          return;
        }
        const readings = entryReadings(m);
        if (!readings.some((r) => r.key === st.entryOriginKey))
          st.entryOriginKey = null;
        const linked = st.insights.find((i) => i.id === m.linkedInsightId),
          pending = readings.filter((r) => r.pending);
        const related = st.insights.filter(
          (i) => sourceIds(i).includes(m.id) || i.id === m.linkedInsightId,
        );
        html =
          H(escape(m.date), escape(m.title)) +
          (m.skipReview
            ? '<p class="setting-note">回看時先略過 · 仍可閱讀與修改</p>'
            : "") +
          (m.linkedInsightId
            ? `<div class="reading-context"><p>接著「${escape(linked?.title || m.linkedInsightTitle || "先前的理解")}」記下的事</p><p class="muted">新的片刻已留下。是否一起回看，仍由你決定。</p></div>`
            : "") +
          `<section class="stack" data-reading-moment><h2>這個片刻</h2>${Q(m.text)}${B("edit-moment", "修改這個片刻")}</section>`;
        html += `<section class="reading-part" data-thought-records><h2>這個片刻的思考紀錄</h2><p class="muted">每一筆，是一次思考的過程。</p><div class="section-items">${readings.length ? readings.map((r) => thoughtRecord(r, m)).join("") : '<p class="muted">還沒有思考紀錄。只記下片刻，也很好。</p>'}</div></section>`;
        html += `<section class="reading-part" data-related-insights><h2>相關的理解</h2><p class="muted">已留下、之後仍可以改變的看法。</p><div class="section-items">${related.length ? related.map((i) => `<div class="stack" id="related-${i.id}"><p class="eyebrow">${i.id === m.linkedInsightId ? "記下這個片刻時接續的理解" : "由這個片刻留下的理解"}</p>${insightRow(i)}</div>`).join("") : '<p class="muted">還沒有留下理解，不用急著填滿。</p>'}</div></section>`;
        html += `<section class="reading-part"><h2>想從這裡開始新的思考？</h2>${linked ? B("continue-linked-review", "和這份理解一起看看", !pending.length) : ""}${sharing("只用這個片刻重新開始；原有的思考紀錄會保留。", sourceView(m))}${B("single-start", readings.length ? "重新想想這個片刻" : "陪我想一想", !pending.length && (!linked || linked.paused))}${B("entry-write", "直接寫下我的理解")}${B("link-insight", "和其他片刻一起看看")}</section>`;
        break;
      }
      case "edit-moment": {
        const m = M(st.entryId);
        html =
          H("修改這個片刻", escape(m.title)) +
          (m.linkedInsightId
            ? `<p class="muted">仍連到「${escape(st.insights.find((i) => i.id === m.linkedInsightId)?.title || m.linkedInsightTitle || "先前的理解")}」。</p>`
            : "") +
          field("edit-moment-title", "片刻的名字", st.momentEdit.title, false) +
          field("edit-moment-text", "片刻內容", st.momentEdit.text) +
          '<p class="muted">以前一起看過的文字會保留在當時的紀錄裡，不會被改寫。</p>' +
          B("save-moment-edit", "儲存修改", true, !st.momentEdit.text.trim()) +
          B("cancel-moment-edit", "取消修改");
        break;
      }
      case "compose":
        html =
          H(
            st.composer.linked ? "記下後來發生的事" : "留下片刻",
            "不必先想清楚",
          ) +
          (st.composer.linked
            ? `<p class="muted">這是新的片刻，也會出現在「回看」。這次連到：${escape(st.insights.find((x) => x.id === st.composer.linked)?.title || "之前的理解")}。留下後，你可以再決定要不要一起看。</p>`
            : "") +
          field(
            "moment-title",
            "給這個片刻一個名字（可以留白）",
            st.composer.title,
            false,
          ) +
          field("moment-text", "這次想留下什麼？", st.composer.text) +
          B("save-moment", "留下這個片刻", true, !st.composer.text.trim());
        break;
      case "recorded":
        html =
          H("我的片刻", "已留在這裡。") +
          Q(e.sources[0].text) +
          sharing(
            "只用剛才這個片刻，讓 AI 陪你想一個問題。",
            currentPacket(e),
          ) +
          B("daily-question", "陪我想一想", true);
        break;
      case "review-select":
        html = selectionPage();
        break;
      case "observation":
        html =
          H(
            "AI 的觀察",
            e.insufficient ? "現在還不用替它命名" : "有沒有一點像你的經驗？",
          ) +
          Q(e.observation) +
          D(
            e.bases.length ? "這次一起看的片刻與理解" : "這次一起看的片刻",
            currentPacket(e),
          ) +
          actions(
            B(
              "explore",
              e.insufficient ? "我想補充一點" : "有點像，繼續想想",
              true,
            ),
            ...(e.insufficient ? [] : [B("disagree", "不太像，我想補充")]),
          );
        break;
      case "question":
        html =
          H(
            e.corrected ? "AI 想先聽聽你的經驗" : "AI 想問你",
            escape(e.question),
          ) +
          field("answer", "我的想法", e.answerDraft) +
          B("save-answer", "留下我的回答", true, !e.answerDraft.trim());
        break;
      case "answer-saved":
        html =
          H("我的回答", "你的話已經留下") +
          Q(e.answer) +
          (host.writingReply?.(e)
            ? B("return-response", "回到這次 AI 的觀察", true)
            : sharing(
                `一起看這次選好的內容、${e.observation ? "剛才的觀察、" : ""}問題與回答。不包含小提醒。`,
                currentPacket(e, true),
              ) + B("followup", "帶著回答，再一起看看", true)) +
          B("write-understanding", "直接寫下我的理解");
        break;
      case "response":
        html =
          H(
            "AI 的回應",
            e.corrected ? "這個補充，讓理解不同了" : "把答案留在可以改變的地方",
          ) +
          Q(e.response) +
          D("再看看我剛才的回答", Q(e.answer)) +
          B("write-understanding", "接著，寫下我的理解", true);
        break;
      case "meaning": {
        const hasAi = host.canRetain(e);
        const choices = e.bases.filter((i) =>
          st.insights.some((x) => x.id === i.id),
        );
        const saveChoice =
          e.type !== "edit" && choices.length
            ? `<div class="stack"><label for="v15-save-mode">這次想怎麼留下？</label><select id="v15-save-mode"><option value="new" ${!e.targetId ? "selected" : ""}>留下一份新的理解</option>${choices.map((i) => `<option value="${i.id}" ${e.targetId === i.id ? "selected" : ""}>更新：${escape(i.title)}</option>`).join("")}</select><p class="muted">只更新你選的那一份，其他理解不會改動。</p></div>`
            : "";
        html =
          H(
            e.targetId ? "更新原本這份理解" : "留下一份新的理解",
            e.targetId ? "現在想怎麼改寫？" : "有哪一句，想留給自己？",
          ) +
          saveChoice +
          titleField(e) +
          writingReference(e) +
          meaningField(e) +
          (hasAi
            ? `<label class="check"><input id="v15-keep-ai" type="checkbox" ${e.keepAi ? "checked" : ""}><span>一併保留這次 AI 的觀察與回應，方便日後回看。<br><small>保留作為參考，不代表認同，也不會自動分享給 AI。</small></span></label>`
            : "") +
          B(
            "save-understanding",
            e.targetId ? "更新這份理解" : "留下這份理解",
            true,
            !e.meaningDraft.trim(),
          ) +
          (e.type === "edit"
            ? B("cancel-edit", "取消修改")
            : B("skip-meaning", "這次先不留下理解"));
        break;
      }
      case "insights":
        html = collectionPage("insights");
        break;
      case "insight": {
        if (!insight) {
          nav("insights");
          return;
        }
        html =
          H(
            insight.paused ? "先放一放" : "我目前的理解",
            escape(insight.title),
          ) +
          Q(insight.text) +
          `<p class="muted">${insight.assisted ? "AI 協助起草，由你修改與決定" : "由你撰寫"} · ${escape(insight.updated)}</p>` +
          originsView(insight) +
          (insight.versions.length
            ? D(
                "看看以前的寫法",
                insight.versions
                  .map(
                    (v) =>
                      `<div class="source"><h3>${escape(v.title)}</h3>${Q(v.text)}<p class="muted">${v.assisted ? "AI 協助起草" : "由你撰寫"}</p></div>`,
                  )
                  .join(""),
              )
            : "") +
          (insight.action
            ? `<section class="box"><div class="reminder-heading"><h3>也許下次可以試著…</h3><button type="button" data-act="remove-action" class="quiet cursor-interaction" aria-label="移除這個小提醒">×</button></div>${Q(insight.action)}<p class="muted">只留給自己的提醒，不會一起交給 AI。沒有完成期限。</p></section>`
            : st.undoAction?.insightId === insight.id
              ? B("undo-action", "復原剛才的小提醒")
              : "") +
          B(
            "later-moment",
            "記下後來發生的事<small>新增一個片刻，連到這份理解</small>",
            true,
          ) +
          `<p class="muted">記下新的事情，連到這份理解；留下後，再決定要不要一起看看。</p>` +
          B("review-insight", "帶著這份理解回看", false) +
          B("action-edit", insight.action ? "修改小提醒" : "給自己留個小提醒") +
          insightManagement(insight);
        break;
      }
      case "review-reading": {
        const i = st.insights.find((i) => i.id === e?.savedInsight),
          o = i?.origins.find((o) => o.explorationId === e?.id);
        if (!o) {
          nav("library");
          return;
        }
        html =
          H("這次回看 · 已留下", "回到當時一起想的事") +
          `<p class="muted">${escape(scopeLabel(o))}</p>` +
          readingBody({ origin: o, insight: i }, null) +
          `<section class="reading-part"><h2>相關的理解</h2>${insightRow(i)}</section>`;
        break;
      }
      case "action-edit":
        html =
          H("帶回生活 · 想做再做", "也許下次可以試著…") +
          '<p class="muted">這只是留給自己的提醒，不會一起交給 AI；隨時可以拿掉。</p>' +
          D(
            "看看幾個小嘗試",
            [
              "分開留意我預期的反應，與實際發生的事。",
              "下次先詢問優先順序，而不是直接答應全部。",
              "先評估表達的風險，想想合適的管道與可信任的支持。",
            ]
              .map((v, i) => B("try-" + i, escape(v)))
              .join(""),
          ) +
          field("action-text", "留一句話提醒自己", st.actionDraft) +
          B("save-action", "留下這個小提醒", true, !st.actionDraft.trim());
        break;
      case "delete-insight":
        html = deletePage("insight");
        break;
      case "delete-moment":
        html = deletePage("moment");
        break;
      default:
        st.page = "home";
        render();
        return;
    }
    if (st.page === "entry") html += momentManagement(M(st.entryId));
    if (st.page === "compose")
      html += `<div class="discard-row"><p class="muted">不想保留這份草稿？</p>${discardButton("composer")}</div>`;
    else if (flowPages.includes(st.page) && e && !e.savedInsight)
      html += `<div class="discard-row"><p class="muted">不保留這次未完成的思考？片刻仍會留下。</p>${discardButton("thought", e.id)}</div>`;
    if (st.discarded && !st.discarded.dismissed)
      html =
        `<section class="compact-notice" aria-label="移除提示"><div class="stack"><p role="status">${st.discarded.kind === "composer" ? "片刻草稿已移除。" : "未完成的思考已移除，原本的片刻與理解仍在。"}</p><button type="button" data-act="undo-discard" class="quiet cursor-interaction">復原</button></div><button type="button" data-act="dismiss-discard" class="quiet cursor-interaction" aria-label="關閉移除提示">×</button></section>` +
        html;
    screen.innerHTML = html;
    screen.dataset.page = st.page;
    updateFontStatus();
    if (st.page === "review-select") updateBulkStates();
    host.decorate?.(state, screen);
    wrapProse(screen);
    st.renderedRoute = routeSnapshot();
  }
  function insightDraft(e) {
    nav("meaning");
  }
  function changeSaveMode(value) {
    const e = E();
    if (!e || e.type === "edit") return;
    const target =
      value === "new"
        ? null
        : S().insights.find(
            (i) => i.id === value && e.bases.some((b) => b.id === i.id),
          );
    if (value !== "new" && !target) return;
    e.modeDrafts[e.targetId || "new"] = {
      sources: e.sources,
      customSources: e.customSources,
      meaningDraft: e.meaningDraft,
      titleDraft: e.titleDraft,
      assisted: e.assisted,
      previewDraft: e.previewDraft || "",
      beforeAiDraft: e.beforeAiDraft ? clone(e.beforeAiDraft) : null,
    };
    e.targetId = target?.id || null;
    e.targetRevision = e.bases.find((i) => i.id === e.targetId)?.revision;
    e.baseline = e.baselines?.[e.targetId];
    Object.assign(
      e,
      {
        previewDraft: "",
        beforeAiDraft: null,
        customSources: false,
        sources: e.modeDrafts.new.sources,
      },
      e.modeDrafts[value] ||
        (target
          ? {
              meaningDraft: target.text,
              titleDraft: target.title,
              assisted: target.assisted,
            }
          : { meaningDraft: "", titleDraft: "", assisted: false }),
    );
    render();
  }
  function resume(e) {
    if (!e) return;
    S().explorationId = e.id;
    if (e.savedInsight) {
      nav("review-reading");
    } else nav(e.step, "從上次停下的地方繼續；沒有重新產生回應。");
  }
  root.addEventListener(
    "toggle",
    (event) => {
      if (!event.target.isConnected || !screen.contains(event.target)) return;
      if (event.target.dataset.fold?.startsWith("list-find-"))
        listFilter(event.target.dataset.fold.slice(10)).open =
          event.target.open;
      if (event.target.dataset.fold === "moments")
        S().momentsOpen = event.target.open;
      S().renderedRoute = routeSnapshot();
    },
    true,
  );
  root.addEventListener("compositionend", (event) => {
    if (event.target.dataset.listQuery) {
      const kind = event.target.dataset.listQuery,
        f = listFilter(kind);
      f.query = event.target.value;
      f.limit = 10;
      rerenderSelection("list-" + kind + "-query");
      return;
    }
    if (event.target.id === "v15-moment-search") {
      S().momentSearch = event.target.value;
      S().momentLimit = 10;
      rerenderSelection("moment-search");
    }
  });
  root.addEventListener("input", (event) => {
    const st = S(),
      e = E(),
      key = event.target.id,
      value = event.target.value;
    if (key === "v15-moment-search") {
      st.momentSearch = value;
      st.momentLimit = 10;
      if (!event.isComposing) rerenderSelection("moment-search");
      return;
    }
    if (event.target.dataset.listQuery) {
      const kind = event.target.dataset.listQuery,
        f = listFilter(kind);
      f.query = value;
      f.limit = 10;
      if (!event.isComposing) rerenderSelection("list-" + kind + "-query");
      return;
    }
    if (event.target.type === "date") return syncDate(event);
    const map = {
      "v15-answer": "answerDraft",
      "v15-meaning-title": "titleDraft",
      "v15-meaning-text": "meaningDraft",
    };
    if (key === "v15-moment-title") st.composer.title = value;
    if (key === "v15-moment-text") st.composer.text = value;
    if (key === "v15-action-text") st.actionDraft = value;
    if (key === "v15-edit-moment-title") st.momentEdit.title = value;
    if (key === "v15-edit-moment-text") st.momentEdit.text = value;
    if (key === "v15-custom-days") {
      st.settingsDraft.days = value;
      root.querySelector("#v15-setting-error").textContent = validSettings()
        ? ""
        : "請填入 1–365 的整數天數。";
      root.querySelector('[data-act="save-settings"]').disabled =
        !validSettings();
    }
    if (map[key] && e) e[map[key]] = value;
    if (["v15-meaning-title", "v15-meaning-text"].includes(key) && e) {
      const hint = root.querySelector("#v15-title-hint");
      if (hint) hint.innerHTML = titleHint(e);
    }
    const valid = {
      "save-moment": st.composer.text.trim(),
      "save-answer": e?.answerDraft.trim(),
      "save-understanding": e?.meaningDraft.trim(),
      "save-action": st.actionDraft.trim(),
      "save-moment-edit": st.momentEdit?.text.trim(),
    };
    Object.entries(valid).forEach(([act, v]) => {
      const b = root.querySelector(`[data-act="${act}"]`);
      if (b) b.disabled = !v;
    });
  });
  function syncDate(event) {
    const { id: key, value } = event.target,
      st = S();
    screen.querySelector(".date-applied")?.remove();
    if (event.target.dataset.listDate) {
      const kind = event.target.dataset.listDate,
        f = listFilter(kind);
      f[event.target.dataset.dateSide] = value;
      root.querySelector("#v15-" + kind + "-error").textContent =
        validListRange(f)
          ? ""
          : "請選擇有效日期，起日不晚於迄日，且不超過今天。";
      root.querySelector(
        '[data-act="list-apply"][data-kind="' + kind + '"]',
      ).disabled = !validListRange(f);
      return;
    }
    if (key === "v15-range-from" || key === "v15-range-to") {
      st.rangeDraft[key.endsWith("from") ? "from" : "to"] = value;
      root.querySelector("#v15-range-error").textContent = validRange(
        st.rangeDraft,
      )
        ? ""
        : "請選擇有效日期，起日不晚於迄日，且不超過今天。";
      root.querySelector('[data-act="apply-range"]').disabled = !validRange(
        st.rangeDraft,
      );
    }
  }
  function showApplied(action, range, count, noun) {
    const apply = screen.querySelector('[data-act="' + action + '"]');
    const status = document.createElement("p");
    status.className = "date-applied setting-note";
    status.setAttribute("role", "status");
    status.textContent =
      "已套用「" + range + "」，找到 " + count + " " + noun + "。";
    apply.after(status);
    status.scrollIntoView({ block: "nearest" });
  }
  root.addEventListener("change", (event) => {
    if (event.target.type === "date") return syncDate(event);
    if (event.target.dataset.listBasis) {
      const kind = event.target.dataset.listBasis;
      listFilter(kind).basis = event.target.value;
      listFilter(kind).limit = 10;
      rerenderSelection("list-" + kind + "-basis");
      return;
    }
    if (event.target.dataset.select) {
      chooseOne("m", event.target.dataset.select, event.target.checked);
      rerenderSelection(event.target.dataset.instance);
    }
    if (event.target.dataset.selectInsight) {
      chooseOne("i", event.target.dataset.selectInsight, event.target.checked);
      rerenderSelection(event.target.dataset.instance);
    }
    if (event.target.dataset.bulk) {
      const k = event.target.dataset.bulk;
      if (event.target.checked) S().relatedGroups[k] = directRelated(k);
      else delete S().relatedGroups[k];
      syncSelection();
      rerenderSelection(event.target.dataset.instance);
    }
    if (event.target.id === "v15-show-hidden") {
      const st = S();
      st.showHidden = event.target.checked;
      if (!st.showHidden) {
        const keys = [...(st.temporaryHidden || [])];
        keys.forEach((k) => chooseOne("i", k, false));
        if (keys.length) st.notice = "已取消選取先放一放的理解，其他選取保留。";
      }
      rerenderSelection();
      root.querySelector("#v15-show-hidden")?.focus({ preventScroll: true });
    }
    if (event.target.id === "v15-show-skipped") {
      S().showSkipped = event.target.checked;
      S().momentLimit = 10;
      rerenderSelection();
      root.querySelector("#v15-show-skipped")?.focus({ preventScroll: true });
    }
    if (event.target.name === "v15-theme" || event.target.name === "v15-font") {
      S().appearanceDraft[
        event.target.name === "v15-theme" ? "theme" : "font"
      ] = event.target.value;
      applyAppearance();
      updateFontStatus();
    }
    if (event.target.id === "v15-frequency")
      S().settingsDraft.frequency = event.target.value;
    if (event.target.id === "v15-window") {
      S().settingsDraft.mode = event.target.value;
      if (event.target.value !== "custom")
        S().settingsDraft.days = event.target.value;
      render();
    }
    if (event.target.id === "v15-save-mode") changeSaveMode(event.target.value);
    if (event.target.id === "v15-keep-ai") E().keepAi = event.target.checked;
    if (event.target.id === "v15-entry-reading") {
      S().entryOriginKey = event.target.value;
      render();
    }
  });

  function dispatch(b) {
    const act = b.dataset.act,
      st = S(),
      e = E();
    if (act === "back") {
      if (["delete-insight", "delete-moment"].includes(st.page)) {
        st.trail.pop();
        restoreRoute(st.deleteReturn || { page: "library" });
        st.deleteTarget = null;
        return;
      }
      if (st.page === "settings-hub") {
        closeSettings();
        return;
      }
      if (["settings", "appearance"].includes(st.page)) {
        st.trail.pop();
        st.page = "settings-hub";
        st.appearanceDraft = null;
        st.notice = "";
        render();
        return;
      }
      if (st.page === "insight") {
        const route = clone(st.insightReturn || { page: "insights" });
        st.trail = [];
        restoreRoute(route);
        return;
      }
      if (st.page === "entry") {
        const route = clone(st.entryReturn || { page: "library" });
        st.trail = [];
        restoreRoute(route);
        return;
      }
      const previous = st.trail.pop();
      if (previous) {
        restoreRoute(previous);
      } else nav("home");
      return;
    }
    if (act.startsWith("nav-")) {
      nav(
        {
          "nav-home": "home",
          "nav-library": "library",
          "nav-insights": "insights",
        }[act],
      );
      return;
    }
    switch (act) {
      case "list-apply": {
        const kind = b.dataset.kind,
          f = listFilter(kind);
        f.draftFrom = screen.querySelector("#v15-" + kind + "-from").value;
        f.draftTo = screen.querySelector("#v15-" + kind + "-to").value;
        if (!validListRange(f)) return;
        f.from = f.draftFrom;
        f.to = f.draftTo;
        f.limit = 10;
        rerenderSelection();
        const range =
          f.from || f.to
            ? (f.from || "不限起日") + " — " + (f.to || "不限迄日")
            : "不限日期";
        showApplied(
          "list-apply",
          range,
          listMatches(kind).length,
          kind === "moments" ? "個片刻" : "份理解",
        );
        break;
      }
      case "list-clear": {
        if (b.dataset.kind === "moments") st.libraryMatch = null;
        const f = listFilter(b.dataset.kind);
        Object.assign(f, {
          query: "",
          from: "",
          to: "",
          draftFrom: "",
          draftTo: "",
          basis: "created",
          limit: 10,
        });
        rerenderSelection();
        root
          .querySelector(
            '[data-fold="list-find-' + b.dataset.kind + '"] > summary',
          )
          ?.focus({ preventScroll: true });
        break;
      }
      case "list-more":
        listFilter(b.dataset.kind).limit += 10;
        rerenderSelection();
        break;
      case "settings":
        openSettings();
        break;
      case "review-settings":
        openReviewSettings();
        break;
      case "appearance":
        st.appearanceDraft = {
          theme: preferences.theme,
          font: preferences.font,
        };
        nav("appearance");
        break;
      case "cancel-appearance":
        st.appearanceDraft = null;
        st.trail.pop();
        st.page = "settings-hub";
        st.notice = "";
        render();
        break;
      case "cancel-settings":
        st.trail.pop();
        st.page = "settings-hub";
        st.notice = "";
        render();
        break;
      case "dismiss-notice":
        st.notice = "";
        renderNotice();
        break;
      case "dismiss-discard":
        if (st.discarded) st.discarded.dismissed = true;
        root.querySelector(".compact-notice")?.remove();
        break;
      case "clear-find":
        st.match = null;
        st.momentSearch = "";
        st.reviewRange = clone(st.reviewBaseRange || defaultRange());
        st.rangeDraft = clone(st.reviewRange);
        st.momentLimit = 10;
        rerenderSelection();
        root
          .querySelector('[data-fold="find-moments"] > summary')
          ?.focus({ preventScroll: true });
        break;
      case "apply-range":
        st.rangeDraft = {
          from: screen.querySelector("#v15-range-from").value,
          to: screen.querySelector("#v15-range-to").value,
        };
        if (!validRange(st.rangeDraft)) return;
        st.reviewRange = clone(st.rangeDraft);
        st.momentLimit = 10;
        rerenderSelection();
        showApplied(
          "apply-range",
          rangeLabel(st.reviewRange),
          filteredMoments().length,
          "個片刻",
        );
        break;
      case "more-moments":
        st.momentLimit = (st.momentLimit || 10) + 10;
        rerenderSelection();
        break;
      case "view-selected":
        st.onlySelected = !st.onlySelected;
        st.momentLimit = 10;
        st.momentsOpen = true;
        rerenderSelection();
        root.querySelector('[data-fold="moments"]').open = true;
        break;
      case "open-source": {
        if (!M(b.dataset.id)) return;
        const route = routeSnapshot();
        route.returnAnchor = b.id;
        st.entryReturn = route;
        st.entryId = b.dataset.id;
        st.entryOriginKey = null;
        nav("entry");
        break;
      }
      case "relation-next": {
        const k = b.dataset.root,
          path = (st.relationPaths ??= {})[k] || [k],
          target = b.dataset.id;
        if (!st.insights.some((i) => i.id === target)) return;
        const index = path.indexOf(target);
        (st.relationPaths ??= {})[k] =
          index >= 0 ? path.slice(0, index + 1) : [...path, target];
        rerenderSelection();
        break;
      }
      case "relation-back": {
        const k = b.dataset.root,
          path = (st.relationPaths ??= {})[k] || [k];
        (st.relationPaths ??= {})[k] =
          path.length > 1 ? path.slice(0, -1) : path;
        rerenderSelection();
        break;
      }
      case "pause":
        nav("home", "先停在這裡。回到片刻或「從上次繼續」，就能接著想。");
        break;
      case "new-moment":
        if (!st.composer.text && !st.composer.title)
          st.composer = { title: "", text: "", linked: null };
        nav("compose");
        break;
      case "resume-composer":
        nav("compose");
        break;
      case "undo-discard":
        undoDiscard();
        break;
      case "open-moment":
        st.entryReturn = routeSnapshot();
        st.entryId = b.dataset.id;
        st.entryOriginKey = null;
        nav("entry");
        break;
      case "toggle-record":
        st.entryOriginKey =
          st.entryOriginKey === b.dataset.id ? null : b.dataset.id;
        render();
        break;
      case "edit-moment":
        st.momentEdit = {
          revision: M(st.entryId).revision,
          title: M(st.entryId).title,
          text: M(st.entryId).text,
        };
        nav("edit-moment");
        break;
      case "cancel-moment-edit":
        st.momentEdit = null;
        nav("entry", "沒有更動片刻。");
        break;
      case "resume":
        resume(st.explorations.find((x) => x.id === b.dataset.id));
        break;
      case "entry-write":
        insightDraft(makeExploration("single", [st.entryId]));
        break;
      case "resume-selection":
        nav("review-select");
        break;
      case "write-understanding":
        insightDraft(e);
        break;
      case "open-insight":
        openInsight(b.dataset.id);
        break;
      case "open-reference": {
        if (!st.insights.some((i) => i.id === b.dataset.id)) return;
        const route = routeSnapshot();
        route.returnAnchor = b.id;
        st.insightReturn = route;
        st.insightId = b.dataset.id;
        st.originFocus = null;
        nav("insight");
        break;
      }
      case "locate-insight": {
        const target = root.querySelector(
          '[id="related-' + b.dataset.id + '"]',
        );
        if (target) {
          root
            .querySelectorAll(".located")
            .forEach((n) => n.classList.remove("located"));
          target.classList.add("located");
          target.scrollIntoView({ block: "center" });
          target.querySelector("button")?.focus({ preventScroll: true });
        }
        break;
      }
      case "open-reading-insight":
        openInsight(b.dataset.id, b.dataset.origin);
        break;
      case "edit-understanding": {
        const i = I(),
          x = makeExploration("edit", [], i);
        x.targetRevision = i.revision;
        x.baseline = host.baseline?.(i);
        x.titleDraft = i.title;
        x.meaningDraft = i.text;
        x.assisted = i.assisted;
        nav("meaning");
        break;
      }
      case "cancel-edit":
        e.closed = true;
        st.insightId = e.targetId;
        nav("insight", "沒有更動原本的理解。");
        st.trail = [];
        break;
      case "later-moment":
        if (st.composer.text || st.composer.title) {
          nav("compose", "先接續正在寫的片刻；沒有替它更改關聯。");
          break;
        }
        st.composer = {
          title: "",
          text: "",
          linked: I().id,
          expected: I().revision,
          returnTo: routeSnapshot(),
        };
        nav("compose");
        break;
      case "link-insight":
        startReview([st.entryId], [], "從這個片刻回看");
        break;
      case "continue-linked-review":
        if (st.reviewPending && st.reviewSourceMomentId === st.entryId) {
          nav("review-select");
        } else {
          const m = M(st.entryId);
          const exact = st.insights.find(
            (i) =>
              i.id === m.linkedInsightId &&
              i.revision === m.linkedInsightRevision,
          );
          startReview(
            [st.entryId],
            exact ? [exact.id] : [],
            "接著這份理解，一起看看",
            exact
              ? ""
              : "當時連結的理解已有變動。這次只選了片刻，需要的話可另選目前的理解。",
          );
        }
        break;
      case "review-insight": {
        startReview(
          [],
          [I().id],
          "帶著這份理解回看",
          "只選了這份理解。想一起看的片刻，可以在下方勾選。",
        );
        break;
      }
      case "action-edit":
        if (st.actionTargetId && st.actionTargetId !== I().id) {
          st.insightId = st.actionTargetId;
          nav("action-edit", "先接續正在寫的小提醒。");
        } else {
          if (!st.actionTargetId) {
            st.actionDraft = I().action;
            st.actionRevision = I().revision;
          }
          st.actionTargetId = I().id;
          nav("action-edit");
        }
        break;
      case "resume-action":
        st.insightId = st.actionTargetId;
        nav("action-edit");
        break;
      default:
        if (act.startsWith("try-")) {
          st.actionDraft = [
            "分開留意我預期的反應，與實際發生的事。",
            "下次先詢問優先順序，而不是直接答應全部。",
            "先評估表達的風險，想想合適的管道與可信任的支持。",
          ][Number(act.slice(4))];
          render();
        }
    }
  }
  const api = {
    state,
    preferences,
    render,
    nav,
    renderNotice,
    routeSnapshot,
    restoreRoute,
    makeExploration,
    openInsight,
    rerenderSelection,
    tagScope,
    expandTagScope,
    defaultRange,
    startReview,
    startTimeReview,
    deletePlan,
    clearSelectionItem,
    syncSelection,
    settingsDays,
    validSettings,
    finalTitle,
    changeSaveMode,
    dispatch,
    E,
    I,
    M,
    screen,
    root,
    currentPacket,
  };
  root.addEventListener("click", (event) => {
    const button = event.target.closest("button[data-act]");
    if (!button || !root.contains(button) || button.disabled) return;
    host.activate(button, api);
  });
  render();
  return api;
}
