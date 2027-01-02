import { reviewText } from "./reviewText";
import { dialogue } from "./dialogue.jsx";
import { compareMoments, history as comparisons } from "./compare.jsx";
import { mountPhone } from "./phone.mjs";
import { client } from "../../android-v15-a/client";
import { AFlow, snapshot } from "../../android-v15-a/flow";
import { atStart, changes } from "../../android-v15-a/sourceChanges";
import { day } from "../../android-v15-a/library";
import { defaults } from "../../android-v15-a/Preferences";
import { due } from "../selection";
import { toSettings } from "../local";
import {
  call,
  preferences,
  readRecords,
  stamp,
  themes,
  fonts,
  answers,
} from "./records";
import * as panels from "./panels.jsx";
import { conversation } from "./conversation.jsx";
import "./native.css";
import "./fonts.css";

// Only assertions about the demonstration that would be false on a device differ.
const copy = {
  font: "字體保存在這部裝置，不傳送你寫下的文字。",
  days: "天數（1–365 天，包含今天）",
  schedule: "回看邀請只在首頁顯示，不建立排程或系統通知。",
  invite: "邀請一次。",
  settings: "管理 Gemini 服務與 API Key。",
  language: "只改變片刻與理解的日期格式，介面維持繁體中文。",
  ai: "AI 服務：Google Gemini，確認後才會送出。",
  selection: "下一步先核對選好的內容，不會自動送出。",
  share: "查看這次選好的內容。",
  deleteMoment:
    "已留下的理解會保留。這個片刻的問答、AI 參考、標籤及決策摘要會清除。",
  deleteNote: "已匯出的副本不會跟著移除。",
  draft: "AI 起草的寫法",
};
const empty = () => ({ title: "", text: "", linked: null });

const stale = () => {
  throw Error("stale");
};
function button(parent, act, text, cls = "quiet") {
  const el = document.createElement("button");
  el.type = "button";
  el.dataset.act = act;
  el.textContent = text;
  el.className = cls + " cursor-interaction";
  parent.append(el);
  return el;
}
function note(parent, text) {
  const el = document.createElement("p");
  el.className = "setting-note";
  el.textContent = text;
  parent.append(el);
  return el;
}
function revisionDraft(u, selected) {
  return {
    kind: "understanding",
    target: u,
    sources:
      selected?.map((m, index) =>
        m.ordinal !== undefined
          ? { action: "keep", ordinal: m.ordinal }
          : {
              action: "add",
              source: m.id,
              revision: m.revision,
              role: m.role ?? (index === 0 ? "start" : "later"),
            },
      ) ?? u.refs.map((r) => ({ action: "keep", ordinal: r.ordinal })),
  };
}
export async function start(root) {
  const flow = new AFlow(client);
  const ready = await client.ready();
  const isCore =
    ready.application_id === "com.lifeos.review.v15.core" &&
    ready.contract_id === "life-os/android-v15-core/schema-3";
  const isLab =
    ready.application_id === "com.lifeos.review.v15.lab" &&
    ready.contract_id === "life-os/android-v15-lab/schema-3";
  if (
    ready.schema_version !== 15004 ||
    !ready.synthetic_only ||
    (!isCore && !isLab)
  )
    throw Error("core_identity");
  // Direct writing has no durable answer link. Remember only the exact IDs
  // for this session, never infer a relationship from timestamps or text.
  const sessionAnswers = new Map();
  let records = await readRecords(sessionAnswers);
  const prefs = preferences(records.local);
  const st = {
    page: "home",
    trail: [],
    moments: records.moments,
    insights: records.insights,
    explorations: [],
    composer: empty(),
    entryReturn: { page: "library" },
    insightReturn: { page: "insights" },
    selected: [],
    selectedInsights: [],
    notice: "",
    clock: Date.now(),
    actionDraft: "",
    relationPaths: {},
  };
  let prepared = null,
    unknown = null,
    working = false,
    api,
    historyKey = 0;
  const ai = conversation(
    root,
    () => api,
    () => records,
  );
  // This schema stores exact moment revisions only. During a live review keep
  // the IDs of chosen understanding revisions, never a second copy of their text.
  const reviewInputs = new Map();
  function hydrateInputs() {
    const versions = new Map();
    for (const idea of records.insights)
      for (const origin of idea.origins)
        versions.set(origin.key, { idea, origin });
    for (const [key, inputs] of reviewInputs) {
      const target = versions.get(key);
      if (!target) {
        reviewInputs.delete(key);
        continue;
      }
      target.origin.bases = inputs.map(({ id, revision }) => {
        const row = versions.get(revision);
        if (!row || row.idea.id !== id) return { id, deleted: true };
        return {
          id,
          revision,
          title: row.origin.understandingTitle,
          text: row.origin.understanding,
        };
      });
    }
  }
  const nativeMoment = (id) => records.data.moments.find((m) => m.id === id);
  const nativeIdea = (id) => records.data.thoughts.find((i) => i.id === id);
  const expand = () => records.local.preferences?.expand_references ?? true;
  const localPrefs = () => ({
    ...defaults,
    font: 1,
    ...records.local.preferences,
  });
  const notice = (text) => {
    st.notice = text;
    api.renderNotice();
    root.querySelector("#v15-notice")?.scrollIntoView({ block: "nearest" });
  };
  const target = () => nativeMoment(st.entryId);
  const locked = () => !!unknown || !!records.pending;
  async function reload() {
    const updated = await readRecords(sessionAnswers);
    const liveAnswers = new Set(
      updated.insights.flatMap((i) =>
        i.origins.filter((o) => o.answerId).map((o) => o.key),
      ),
    );
    for (const key of sessionAnswers.keys())
      if (!liveAnswers.has(key)) sessionAnswers.delete(key);
    const ops = await client.operations();
    updated.pending = ops.some((o) =>
      ["in_progress", "unknown"].includes(o.view.state),
    );
    records = updated;
    hydrateInputs();
    Object.assign(st, { moments: records.moments, insights: records.insights });
    Object.assign(prefs, preferences(records.local));
    st.match = null;
    st.libraryMatch = null;
  }
  async function readings() {
    const m = target();
    if (!m) return;
    const rows = await answers(m);
    const found = [];
    for (const row of rows) {
      const source = row.current ? m : await client.moment(m.id, row.revision);
      if (source.revision !== row.revision || source.id !== m.id) stale();
      const text = source.content;
      found.push({
        key: row.id,
        order: Date.parse(row.at),
        answered: true,
        origin: {
          key: row.id,
          date: stamp(new Date(row.at), prefs.locale),
          sources: [
            {
              id: m.id,
              title: source.name || text.slice(0, 16),
              text,
              date: stamp(new Date(m.created_at), prefs.locale),
            },
          ],
          bases: [],
          keepAi: true,
          answer: row.answer,
          question: row.question,
        },
      });
    }
    api.M(m.id).answers = found;
  }
  async function results() {
    const view = await panels.receipts(root, flow, unknown);
    await reload();
    if (!view) {
      api.render();
      return;
    }
    if (nativeMoment(view.result_id)) {
      st.entryReturn = api.routeSnapshot();
      st.entryId = view.result_id;
      await readings();
      api.nav("entry");
    } else if (nativeIdea(view.result_id)) api.openInsight(view.result_id);
    else api.nav("home");
  }
  function block(req) {
    unknown = snapshot(req);
    api.render();
    notice("保存結果待確認。請核對已存內容，不要重送這份草稿。");
  }
  async function commit(req, edit = null) {
    if (locked()) {
      await results();
      return null;
    }
    flow.beginNewIntent();
    let r;
    try {
      r = edit ? await flow.confirm(edit) : await flow.save(req);
    } catch (err) {
      if (flow.business.state === "unknown") {
        block(req);
        return null;
      }
      throw err;
    }
    if (r.state === "not_applied") {
      notice("這次沒有保存。請重新查看，再決定是否提交。");
      return null;
    }
    if (r.state !== "committed_current" && r.state !== "committed_deleted") {
      block(req);
      return null;
    }
    try {
      await reload();
    } catch {
      block(req);
      return null;
    }
    await client.acknowledge(r.op_id).catch(() => {});
    return r;
  }
  const local = (change) => commit({ kind: "local", change });
  async function savePrefs(values, last, expanded) {
    const pref = { ...localPrefs(), ...values };
    return local(toSettings(pref, records.local.preferences, last, expanded));
  }
  function baseline(i) {
    const u = nativeIdea(i.id);
    return atStart(revisionDraft(u), records.data);
  }
  function plannedSources(e, u) {
    if (!u || e.customSources) return e.sources;
    const prior = st.insights
      .find((row) => row.id === u.id)
      .origins.at(-1)
      .sources.map((m, n) => ({
        ...m,
        ordinal: u.refs[n].ordinal,
        role: u.refs[n].role,
      }));
    // Never replace an earlier citation with a later revision of the same moment.
    const additions = e.sources
      .filter((m) => !prior.some((p) => p.id === m.id))
      .map((m) => ({ ...m, role: "later" }));
    return [...prior, ...additions];
  }
  // Personal clarification only. No AI output, prior packet or consent survives.
  let clarification = "";
  function forgetClarification() {
    clarification = "";
    root.querySelector("[data-recovery-note]")?.remove();
  }
  function decorate(s, screen) {
    if (s.page !== "review-select" || document.hidden) forgetClarification();
    if (clarification && s.page === "review-select") {
      const block = document.createElement("label");
      block.dataset.recoveryNote = "";
      block.textContent = "剛才的補充仍在這裡。可先複製或修改，不會自動送出。離開或切到背景會清除。";
      const field = document.createElement("textarea");
      field.rows = 4;
      field.value = clarification;
      field.oninput = () => {clarification = field.value};
      block.append(field);
      screen.querySelector('[data-act="observe-selected"]')?.before(block);
    }
    const e = s.explorations.find((x) => x.id === s.explorationId);
    if (s.page === "library" && records.local.comparisonCount) {
      const entry = button(
        screen,
        "comparisons",
        reviewText(prefs.locale).history,
        "entry-row",
      );
      screen.querySelector('[data-act="start-review"]')?.after(entry);
    }
    if (s.page === "settings-hub") {
      const [service, language] = screen.querySelectorAll(
        ".settings-placeholder",
      );
      const versions = button(
        screen,
        "versions",
        "查看版本與匯出",
        "entry-row",
      );
      service.before(versions);
      language.querySelector("h2").textContent = "日期格式";
      if (records.local.comparisonEnabled) {
        const labels = reviewText(prefs.locale);
        language.querySelector("h2").textContent = labels.language;
        language.querySelector(".setting-note").textContent = labels.scope;
      }
      for (const [box, act] of [
        [service, "private"],
        [language, "language"],
      ]) {
        const link = button(box, act, box.querySelector("h2").textContent);
        box.querySelector("h2").replaceChildren(link);
      }
    }
    if (s.page === "entry") {
      const title = screen.querySelector("h1");
      const heading = document.createElement("div");
      heading.className = "moment-heading";
      title.replaceWith(heading);
      heading.append(title);
      button(heading, "terms", "為片刻分類", "classify-moment");
      if (api.M(s.entryId)?.answers?.length)
        button(
          screen.querySelector("[data-thought-records]"),
          "answers",
          "已留的問答",
        );
    }
    if (s.page === "review-select" || s.page === "library") {
      const review = s.page === "review-select";
      const finder = screen.querySelector(
        review ? ".find-tools" : ".list-find-tools",
      );
      const filter = review ? s.match : s.libraryMatch;
      if (finder) {
        const group = document.createElement("div");
        group.className = "classify-search";
        finder.querySelector(".search-row").after(group);
        button(group, "find-terms", "按分類找片刻", "classify-moment");
        if (filter) {
          finder
            .querySelector("summary")
            .append(" · 已選 " + filter.terms.length + " 個標籤");
          note(group, filter.reasons.join(" 或 "));
          button(group, "clear-terms", "清除標籤篩選");
          const { outside, unmatched, skipped } = api.tagScope(review);
          const hidden = [];
          if (outside) hidden.push(outside + " 個在日期範圍外");
          if (unmatched) hidden.push(unmatched + " 個不符合關鍵字");
          if (skipped) hidden.push(skipped + " 個已設為略過");
          if (hidden.length) {
            const area = document.createElement("div");
            area.className = "stack";
            finder.after(area);
            const status = note(
              area,
              "符合標籤的片刻中，" + hidden.join("，") + "。",
            );
            status.setAttribute("role", "status");
            if (outside || unmatched) {
              const query = review
                ? s.momentSearch
                : s.listFilters.moments.query;
              const range = review ? s.reviewRange : s.listFilters.moments;
              const label = [
                range.from || range.to ? "查看所有日期" : "",
                query?.trim() ? "清除關鍵字" : "",
              ]
                .filter(Boolean)
                .join("並");
              button(area, "expand-tag-scope", label);
            }
          }
        }
      }
    }
    if (s.page === "review-select") {
      for (const card of screen.querySelectorAll("[data-choice-moment]")) {
        const text = api.M(card.dataset.choiceMoment)?.text.trim();
        if (!text) continue;
        const sentence =
          text.match(/^[^。！？!?\r\n]*[。！？!?]?/u)[0].trim() || text;
        const chars = Array.from(sentence);
        const preview = document.createElement("span");
        preview.className = "moment-preview";
        preview.textContent =
          " · " + chars.slice(0, 32).join("") + (chars.length > 32 ? "…" : "");
        card.querySelector(".choice-body summary").append(preview);
      }
      // The next action now opens the complete preview, not the editor.
      screen.querySelector(".sharing").remove();
      screen.querySelector('[data-act="observe-selected"]').disabled =
        !s.selected.length && !s.selectedInsights.length;
    }
    if (s.page === "meaning" && e) {
      if (e.type === "review" && (ai.active(e) || e.adoption)) {
        const mode = screen.querySelector("#v15-save-mode");
        if (mode) mode.disabled = true;
        if (e.adoption && !ai.active(e)) {
          const save = screen.querySelector('[data-act="save-understanding"]');
          save.disabled = true;
          save.before(note(screen, reviewText(prefs.locale).lostDraft));
        }
      }
      if (!ai.active(e) || e.type === "review") {
        const u = nativeIdea(e.targetId),
          sources = plannedSources(e, u);
        const menu = document.createElement("details");
        const head = document.createElement("summary");
        const editableSources = !ai.active(e) && !e.adoption;
        head.textContent =
          (editableSources ? "查看與調整片刻出處" : "查看片刻出處") +
          "（" +
          sources.length +
          "）";
        menu.append(head);
        menu.insertAdjacentHTML(
          "beforeend",
          api.currentPacket({ sources, bases: [] }),
        );
        if (editableSources) button(menu, "sources", "調整片刻出處");
        const save = screen.querySelector('[data-act="save-understanding"]');
        if (e.type === "review") {
          if (u) {
            if (!e.modeDrafts.new?.sources.length)
              screen
                .querySelector('#v15-save-mode option[value="new"]')
                ?.remove();
            const additions = sources.filter(
              (m) => m.ordinal === undefined,
            ).length;
            const detail = e.customSources
              ? "這次會使用你調整的 " + sources.length + " 個片刻出處。"
              : additions
                ? "保留原出處，另加入這次選的 " + additions + " 個新片刻。"
                : "保留這份理解原來的片刻出處。";
            save.before(note(screen, detail));
          }
          if (e.bases.length) {
            const bases = document.createElement("details"),
              title = document.createElement("summary");
            title.textContent = "一起看的理解（" + e.bases.length + "）";
            bases.append(title);
            bases.insertAdjacentHTML(
              "beforeend",
              api.currentPacket({ sources: [], bases: e.bases }),
            );
            save.before(bases);
          }
        }
        save.before(menu);
      }
      if (
        e.type === "review" &&
        e.previewDraft &&
        ai.active(e) &&
        ai.reviewingDraft()
      ) {
        const preview = screen.querySelector(".draft-preview");
        if (preview)
          button(preview, "reject-draft", reviewText(prefs.locale).reject);
      }
      const multi =
        e.type === "review" &&
        (records.local.comparisonEnabled || records.local.dialogueEnabled) &&
        e.sources.length > 0 &&
        e.sources.length + e.bases.length >= 2 &&
        e.sources.length + e.bases.length <= 32 &&
        !e.sources.some(
          (m) =>
            m.removed ||
            m.skipReview ||
            api.M(m.id)?.revision !== m.revision ||
            api.M(m.id)?.skipReview,
        ) &&
        e.bases.every((i) => {
          const row = nativeIdea(i.id);
          return (
            row?.revision === i.revision &&
            row.author === "user" &&
            !row.references?.length &&
            !records.insights.find((x) => x.id === i.id)?.paused &&
            row.refs.every(
              (r) =>
                r.state === "bound" &&
                api.M(r.source)?.revision === r.revision &&
                !api.M(r.source)?.skipReview,
            )
          );
        });
      if (
        e.adoption ||
        e.previewDraft ||
        (!multi &&
          (e.type === "review" || e.targetId || e.sources.length !== 1))
      )
        screen.querySelector('[data-act="draft-example"]')?.remove();
      if (
        e.type === "review" &&
        (records.local.comparisonEnabled || records.local.dialogueEnabled) &&
        prefs.locale !== "zh-TW"
      ) {
        const t = reviewText(prefs.locale);
        const label = (act, text) => {
          const node = screen.querySelector('[data-act="' + act + '"]');
          if (!node) return;
          node.lang = prefs.locale;
          if (act !== "dismiss-draft") node.textContent = text;
          if (node.hasAttribute("aria-label"))
            node.setAttribute("aria-label", text);
        };
        label("draft-example", t.draftHelp);
        label("undo-draft", t.undoDraft);
        if (e.adoption)
          label("save-understanding", e.targetId ? t.updateDraft : t.saveDraft);
        const preview = screen.querySelector(".draft-preview");
        if (preview && ai.reviewingDraft()) {
          preview.lang = prefs.locale;
          preview.setAttribute("aria-label", t.draftHeading);
          preview.querySelector(".eyebrow").textContent = t.draftHeading;
          preview.querySelector(".setting-note").textContent = t.noEdit;
          label("dismiss-draft", t.dismissDraft);
          label(
            "apply-draft",
            e.meaningDraft.trim() ? t.replaceDraft : t.useDraft,
          );
        }
      }
      if (!expand()) {
        const box = screen.querySelector("#v15-keep-ai")?.closest("label");
        if (box) {
          const detail = document.createElement("details");
          const summary = document.createElement("summary");
          const checkbox = box.querySelector("input");
          const describe = () => {
            summary.textContent = checkbox.checked
              ? "一併保留 AI 的觀察與回應"
              : "不保留 AI 的觀察與回應";
          };
          describe();
          checkbox.addEventListener("change", describe);
          detail.append(summary);
          box.replaceWith(detail);
          detail.append(box);
        }
      }
    }
    if (s.page === "edit-moment" || s.page === "compose") {
      if (s.page === "compose" && s.composer.linked)
        button(screen, "unlink", "改為單獨保存片刻");
    }
    if (s.page.startsWith("delete-") && prepared?.impact) {
      const i = prepared.impact;
      const el = note(
        screen,
        i.revisions +
          " 個版本 · " +
          i.source_references +
          " 筆出處 · " +
          i.followups +
          " 個後來片刻連結 · " +
          i.receipts +
          " 筆保存結果 · " +
          i.artifacts +
          " 份相關產物 · " +
          i.historical_dependencies +
          " 筆歷史關聯",
      );
      screen.querySelector('[data-act="cancel-delete-item"]').before(el);
    }
    ai.decorate(s, screen, e);
    if (locked()) {
      for (const node of screen.querySelectorAll(
        "textarea,input,select,[data-act^=save-],[data-act^=discard-],[data-act^=confirm-],[data-act^=delete-],[data-act^=toggle-],[data-act^=angle-],[data-act^=try-],[data-act=unlink],[data-act=sources],[data-act=undo-discard],[data-act=draft-example],[data-act=reject-draft],[data-act=dismiss-draft],[data-act=apply-draft],[data-act=undo-draft],[data-act=insert-own-words],[data-act=skip-meaning],[data-act=terms]",
      ))
        node.disabled = true;
      screen.prepend(button(screen, "receipts", "保存結果待確認"));
    }
  }
  async function confirmImpact(id) {
    const count = records.local.comparisonImpact?.[id];
    return (
      !count ||
      (await panels.ask(
        root,
        "一起回看的看法也會變動",
        count +
          " 份已接受的看法會失效。只保留最後接受的文字與紀錄，清除舊版、AI 原件和分享副本。",
        "了解，繼續",
      ))
    );
  }
  async function saveMoment(edit) {
    const draft = edit ? st.momentEdit : st.composer;
    if (!draft.text.trim()) return;
    const link = draft.linked;
    const req = {
      kind: edit
        ? "moment_correct"
        : link
          ? "moment_create_linked"
          : "moment_create",
      content: draft.text,
      name: draft.title.trim() || null,
    };
    if (edit && !(await confirmImpact(st.entryId))) return;
    if (edit) Object.assign(req, { id: st.entryId, expected: draft.revision });
    if (link)
      Object.assign(req, { understanding: link, expected: draft.expected });
    const result = await commit(req);
    if (!result) return;
    st.entryId = result.result_id;
    st.entryOriginKey = null;
    if (edit) {
      st.momentEdit = null;
      ai.invalidate(st.entryId);
      await readings();
      api.nav("entry", "修改已留下，仍是同一個片刻。");
      return;
    }
    st.entryReturn = draft.returnTo || { page: "library" };
    st.composer = empty();
    st.trail = [];
    st.page = "entry";
    api.render();
    if (link)
      api.startReview([st.entryId], [link], "新片刻已留下 · 想繼續再一起看");
    else {
      api.makeExploration("single", [st.entryId]);
      api.nav("recorded");
    }
  }
  async function saveMeaning(e) {
    if (!e?.meaningDraft.trim() || e.savedInsight) return;
    const u = nativeIdea(e.targetId);
    if (e.targetId && (!u || u.revision !== e.targetRevision)) stale();
    // The editor already shows the plan and offers explicit edits. Saving
    // accepts that visible plan; only actual drift requires another decision.
    const draft = u ? revisionDraft(u, plannedSources(e, u)) : null;
    if (u) {
      const drift = changes(draft, records.data, e.baseline);
      for (const ch of drift) {
        if (!(await panels.review(root, ch))) return;
        e.baseline[ch.ref.ordinal] = ch.stamp;
      }
    }
    const body = e.meaningDraft,
      title = api.finalTitle(e);
    const sources = u
      ? draft.sources
      : e.sources.map((m, index) => ({
          action: "add",
          source: m.id,
          revision: m.revision,
          role: m.role ?? (index === 0 ? "start" : "later"),
        }));
    if (new TextEncoder().encode(body).length > 32768) {
      notice("這份理解超過目前版本能完整保存的長度。草稿仍在，請先複製或調整文字。");
      return;
    }
    if (sources.length > 32) {
      notice("這個版本的理解最多能保存 32 個片刻出處。請在「查看與調整片刻出處」調整，草稿和選取仍在。一起回看不受此限制。");
      return;
    }
    if (!sources.length) {
      notice("請先選一個片刻。");
      return;
    }
    const req = u
      ? {
          kind: "u_revise",
          id: u.id,
          expected: u.revision,
          body,
          title,
          sources,
        }
      : { kind: "u_create", body, title, sources };
    let id;
    if (e.type === "review" && e.adoption) {
      if (!ai.active(e) || !ai.reviewingDraft()) stale();
      try {
        const receipt = await ai.saveDraft(e, req);
        if (receipt.state !== "committed_current") {
          block(req);
          return;
        }
        id = receipt.result_id;
        await reload();
        if (nativeIdea(id)?.revision !== receipt.revision) {
          block(req);
          return;
        }
      } catch {
        block(req);
        return;
      }
    } else if (e.adoption || e.keepAi) {
      if (u || sources.length !== 1 || !ai.active(e)) stale();
      const before = new Set(records.insights.map((i) => i.id));
      try {
        await ai.retain(e, title, body);
        await reload();
      } catch (error) {
        if (String(error).includes("core_storage_format")) {
          notice("這則 AI 觀察超過目前版本能完整保存的長度。草稿仍在，可取消保留觀察後只保存自己的理解。");
          return;
        }
        block(req);
        return;
      }
      const fresh = records.insights.filter(
        (i) =>
          !before.has(i.id) &&
          i.text === body &&
          i.origins[0].sources[0].id === sources[0].source,
      );
      if (fresh.length !== 1) {
        block(req);
        return;
      }
      id = fresh[0].id;
    } else {
      const r = await commit(req);
      if (!r) return;
      id = r.result_id;
    }
    ai.clear(e);
    const saved = nativeIdea(id);
    if (!saved) {
      block(req);
      return;
    }
    if (e.type === "single" && e.answerId && e.answer) {
      const origin = records.insights.find((i) => i.id === id)?.origins.at(-1);
      if (
        origin &&
        !origin.keepAi &&
        origin.key === saved.revision &&
        origin.sources.length === 1 &&
        origin.sources[0].id === e.answerSource?.id &&
        origin.sources[0].revision === e.answerSource?.revision
      ) {
        sessionAnswers.set(saved.revision, e.answerId);
        Object.assign(origin, {
          answerId: e.answerId,
          question: e.question,
          answer: e.answer,
        });
      }
    }
    if (e.type === "review" && e.bases.length) {
      reviewInputs.set(
        saved.revision,
        e.bases.map(({ id, revision }) => ({ id, revision })),
      );
      hydrateInputs();
    }
    e.savedInsight = id;
    e.targetId = id;
    st.insightId = id;
    st.originFocus = saved.revision;
    if (e.type !== "edit") {
      e.id = saved.revision;
      st.explorationId = e.id;
      if (e.type === "single" && e.sources.length === 1) {
        st.entryId = e.sources[0].id;
        st.entryOriginKey = e.id;
        st.insightReturn = {
          page: "entry",
          entryId: st.entryId,
          entryOriginKey: e.id,
        };
      } else st.insightReturn = { page: "review-reading", explorationId: e.id };
    }
    api.nav("insight", "這份理解已留下，也可以在「我的理解」找到。");
    st.trail = [];
  }
  async function remove(act) {
    const moment = act === "delete-moment",
      item = moment ? api.M(st.entryId) : api.I();
    const req = {
      kind: moment ? "moment_delete" : "u_delete",
      id: item.id,
      expected: item.revision,
    };
    if (moment && !(await confirmImpact(item.id))) return;
    prepared = await flow.prepare(req);
    st.deleteTarget = item.id;
    st.deleteReturn = api.routeSnapshot();
    api.nav(act);
  }
  async function cancelRemoval() {
    const edit = prepared;
    prepared = null;
    if (edit) await flow.cancel(edit);
    st.trail.pop();
    api.restoreRoute(st.deleteReturn || { page: "library" });
    st.deleteTarget = null;
  }
  async function finishRemoval() {
    if (!prepared) return;
    const edit = prepared;
    prepared = null;
    const { id, kind } = edit.request;
    const m = kind === "moment_delete";
    const uses = (e) =>
      e.sources?.some((x) => x.id === id) ||
      e.bases?.some((x) => x.id === id) ||
      e.targetId === id ||
      e.savedInsight === id;
    let r;
    try {
      r = await commit(edit.request, edit);
    } catch (error) {
      api.nav("home");
      st.trail = [];
      throw error;
    }
    if (!r) {
      if (!unknown) api.nav("home", "請重新查看刪除範圍。");
      return;
    }
    ai.invalidate(id);
    st.explorations = st.explorations.filter((x) => !uses(x));
    if (
      st.discarded &&
      (uses(st.discarded.value) || st.discarded.value.linked === id)
    )
      st.discarded = null;
    if (st.composer.linked === id) st.composer.returnTo = { page: "library" };
    if (st.undoAction?.insightId === id) st.undoAction = null;
    if (st.actionTargetId === id) {
      st.actionTargetId = null;
      st.actionDraft = "";
    }
    st.momentEdit = null;
    api.clearSelectionItem(m ? "moment" : "insight", id);
    Object.assign(st, {
      entryId: null,
      entryOriginKey: null,
      explorationId: null,
      insightId: null,
      deleteTarget: null,
      deleteReturn: null,
      originFocus: null,
      trail: [],
      reviewSourceMomentId: null,
      entryReturn: { page: "library" },
      insightReturn: { page: "insights" },
    });
    api.nav(
      m ? "library" : "insights",
      m
        ? "片刻與保存的原文已刪除。"
        : "理解與專屬思考紀錄已刪除，原本的片刻仍在。",
    );
    st.trail = [];
  }
  async function discard(b) {
    const composer = b.dataset.act === "discard-composer";
    const selected = composer
      ? st.composer
      : st.explorations.find(
          (e) => e.id === b.dataset.id && !e.savedInsight && !e.closed,
        );
    if (!selected || locked()) return;
    const key = JSON.stringify(selected);
    if (
      !(await panels.ask(
        root,
        "放棄這份未保存的草稿？",
        "已存內容不會刪除。",
        "確認放棄",
      )) ||
      !b.isConnected ||
      JSON.stringify(selected) !== key
    )
      return;
    const index = st.explorations.indexOf(selected);
    if (!composer && index < 0) return;
    if (!composer) ai.clear(selected);
    st.discarded = {
      kind: composer ? "composer" : "thought",
      value: structuredClone(selected),
      index,
    };
    if (composer) st.composer = empty();
    else {
      st.explorations.splice(index, 1);
      if (st.explorationId === selected.id) st.explorationId = null;
      if (st.entryOriginKey === selected.id) st.entryOriginKey = null;
    }
    st.notice = "";
    st.trail = [];
    if (!["home", "entry"].includes(st.page)) {
      api.nav("home");
      st.trail = [];
    } else api.render();
  }
  async function flags(act) {
    const m = act === "toggle-moment-skip";
    const item = m ? api.M(st.entryId) : api.I();
    const before = (m ? records.local.moments : records.local.views)[item.id];
    const base = {
      id: item.id,
      expected: item.revision,
      generation: before?.generation ?? 0,
    };
    if (m) {
      if (!item.skipReview && !(await confirmImpact(item.id))) return;
      if (
        !(await local({
          ...base,
          kind: "set_moment_flags",
          skipped: !item.skipReview,
        }))
      )
        return;
      if (!item.skipReview) api.clearSelectionItem("moment", item.id);
      st.notice = item.skipReview
        ? "已恢復列入回看。"
        : "已設定回看時先略過。過去的理解與思考紀錄不變。";
      await readings();
      api.render();
      return;
    }
    const toggle = act === "toggle-insight",
      save = act === "save-action",
      undo = act === "undo-action";
    if (
      save &&
      (st.actionRevision !== item.revision ||
        st.actionTargetId !== item.id ||
        !st.actionDraft.trim())
    )
      stale();
    if (undo && (st.undoAction?.insightId !== item.id || item.action)) return;
    const reminder = toggle
      ? item.action
      : save
        ? st.actionDraft.trim()
        : undo
          ? st.undoAction.text
          : null;
    if (
      !(await local({
        ...base,
        kind: "set_view_flags",
        paused: toggle ? !item.paused : item.paused,
        reminder: reminder || null,
      }))
    )
      return;
    if (save) {
      st.actionTargetId = null;
      st.undoAction = null;
      api.nav("insight", "小提醒已留下，想做的時候再試試。");
      return;
    }
    if (toggle) {
      if (!item.paused) api.clearSelectionItem("insight", item.id);
      st.notice = item.paused
        ? "已重新拿出來，回看時可以選到了。"
        : "已先放一放。理解仍在，平常回看時先隱藏。";
    } else {
      st.undoAction = undo ? null : { insightId: item.id, text: item.action };
      st.notice = undo ? "小提醒已復原。" : "小提醒已拿掉，理解和片刻都還在。";
    }
    api.render();
  }
  async function settings(act) {
    if (act === "private") {
      const next = await panels.settings(root, localPrefs(), expand(), isLab);
      if (next === "receipts") return results();
      if (next) await savePrefs({}, undefined, next.expand);
      return;
    }
    if (act === "language") {
      const p = await panels.language(
        root,
        localPrefs(),
        records.local.comparisonEnabled,
      );
      if (p) await savePrefs(p);
      return;
    }
    const appearance = act === "save-appearance";
    if (!appearance && !api.validSettings()) return;
    const next = appearance
      ? {
          tone: themes.indexOf(st.appearanceDraft.theme),
          font: fonts.indexOf(st.appearanceDraft.font),
        }
      : { frequency: st.settingsDraft.frequency, days: api.settingsDays() };
    if (!(await savePrefs(next))) return;
    st.appearanceDraft = null;
    st.trail.pop();
    st.page = "settings-hub";
    st.notice = appearance ? "色調與字體已留下。" : "回看設定已留下。";
    api.render();
  }
  async function handle(b) {
    const act = b.dataset.act,
      e = api.E();
    if (
      locked() &&
      !/^(back|nav-.*|pause|open-.*|settings|private|versions|receipts|toggle-record|resume.*|list-.*|dismiss-notice)$/.test(
        act,
      )
    )
      return results();
    if (prepared)
      return act === "confirm-delete" || act === "confirm-delete-moment"
        ? finishRemoval()
        : cancelRemoval();
    switch (act) {
      case "comparisons":
        try {
          await comparisons(
            root,
            panels.panel,
            panels.ask,
            records.local.comparisonEnabled,
            prefs.locale,
          );
        } finally {
          await reload();
          api.render();
        }
        return;
      case "receipts":
        return results();
      case "versions":
        return panels.versions(root);
      case "private":
      case "language":
      case "save-appearance":
      case "save-settings":
        return settings(act);
      case "discard-composer":
      case "discard-thought":
        return discard(b);
      case "save-moment":
        return saveMoment(false);
      case "save-moment-edit":
        return saveMoment(true);
      case "unlink":
        st.composer.linked = null;
        delete st.composer.expected;
        api.render();
        return;
      case "save-understanding":
        return saveMeaning(e);
      case "toggle-insight":
      case "toggle-moment-skip":
      case "save-action":
      case "remove-action":
      case "undo-action":
        return flags(act);
      case "delete-moment":
      case "delete-insight":
        return remove(act);
      case "terms": {
        const change = await panels.terms(root, target());
        if (change && (await local(change))) {
          await readings();
          api.render();
          notice("已更新這一版的標籤。");
        }
        return;
      }
      case "expand-tag-scope":
        return api.expandTagScope();
      case "find-terms":
      case "clear-terms": {
        const library = st.page === "library";
        const key = library ? "libraryMatch" : "match";
        const result =
          act === "find-terms"
            ? await panels.findTerms(root, st[key])
            : { match: null };
        if (result) {
          st[key] = result.match;
          if (library) st.listFilters.moments.limit = 10;
          else st.momentLimit = 10;
          api.rerenderSelection();
          const finder = root.querySelector(
            library
              ? '[data-fold="list-find-moments"]'
              : '[data-fold="find-moments"]',
          );
          if (finder) {
            finder.open = false;
            finder
              .querySelector("summary")
              .scrollIntoView({ block: "nearest" });
          }
        }
        return;
      }
      case "answers": {
        await panels.historyPanel(root, target(), !locked(), async () => {
          ai.invalidate(st.entryId);
          await reload();
        });
        await reload();
        await readings();
        api.render();
        return;
      }
      case "sources": {
        const i = nativeIdea(e.targetId);
        const selected = plannedSources(e, i);
        const next = await panels.sources(root, st, { sources: selected }, !!i);
        if (next) {
          if (
            e.answerId &&
            (next.length !== 1 ||
              next[0].id !== e.answerSource.id ||
              next[0].revision !== e.answerSource.revision)
          ) {
            // An answer belongs to the original moment, even if the author
            // chooses a different source for this understanding.
            ai.clear(e);
            Object.assign(e, {
              answerId: null,
              answerSource: null,
              question: "",
              answer: "",
              answerDraft: "",
              response: "",
              keepAi: false,
            });
          }
          e.sources = next;
          e.customSources = true;
          api.render();
        }
        return;
      }
      case "start-review":
        if (records.local.preferences?.last_review_day !== day(new Date())) {
          try {
            if (!(await savePrefs({}, day(new Date())))) return;
          } catch (err) {
            if (!String(err).includes("a_receipt_capacity")) throw err;
            notice(
              "先前的操作收據已達 64 筆上限。請點「全部已核對，一次清除已完成的紀錄」清出空間，已存內容不會改變。",
            );
            await results();
            if (locked()) return;
            try {
              if (!(await savePrefs({}, day(new Date())))) return;
            } catch (retryErr) {
              if (!String(retryErr).includes("a_receipt_capacity"))
                throw retryErr;
              return;
            }
          }
        }
        return api.startTimeReview();
      case "observe-selected": {
        // Only the native gate can offer a comparison. Local reading stays independent.
        const ids = st.selected,
          ideas = st.selectedInsights.map((id) =>
            st.insights.find((i) => i.id === id),
          );
        if (!ids.length && !ideas.length) return;
        const moments = ids.map(api.M);
        if (moments.some((m) => !m) || ideas.some((i) => !i)) stale();
        const eligible =
          (records.local.comparisonEnabled || records.local.dialogueEnabled) &&
          (ideas.length > 0 || moments.length >= 2) &&
          !moments.some((m) => m.skipReview) &&
          ideas.every((i) => {
            const u = nativeIdea(i.id);
            return (
              !i.paused &&
              u?.author === "user" &&
              !u.references?.length &&
              u.refs.length > 0 &&
              u.refs.every(
                (r) =>
                  r.state === "bound" &&
                  api.M(r.source)?.revision === r.revision &&
                  !api.M(r.source)?.skipReview,
              )
            );
          });
        const canAsk = eligible && records.local.comparisonEnabled;
        const canDialogue = eligible && records.local.dialogueEnabled &&
          moments.length + ideas.length >= 2;
        const canCompare = canAsk && moments.length === 2 && !ideas.length;
        let choice = await panels.previewReview(
          root,
          moments,
          ideas,
          canCompare,
          canAsk,
          records.local.comparisonEnabled || records.local.dialogueEnabled,
          prefs.locale,
          canDialogue,
        );
        if (choice?.externalChat) {
          await panels.externalChat(root, moments, ideas, []);
          return;
        }
        if (choice?.dialogue && canDialogue) {
          choice = await dialogue(root,panels.panel,moments,ideas, note=>{
            if (!document.hidden && st.page==="review-select") {
              clarification=note;
              api.render();
            }
          });
          if (document.hidden) return;
          if (choice?.saveMomentNote) {
            const noteText = (choice.notes || [])
              .map((n) => n.trim())
              .filter(Boolean)
              .join("\n\n");
            if (!noteText) return;
            if (
              (st.composer.text.trim() || st.composer.title.trim()) &&
              !(await panels.ask(
                root,
                "用剛才的補充取代目前的片刻草稿？",
                "你原本有一份尚未保存的片刻草稿。只有你親自按「留下這個片刻」才會保存，不會包含 AI 回覆。",
                "取代並前往編輯",
              ))
            )
              return;
            st.composer = { ...empty(), text: noteText };
            st.reviewPending = false;
            api.nav(
              "compose",
              "已帶入剛才你自己的補充，可先修改再手動保存；保存後可去「回看」換組合一起看。",
            );
            return;
          }
          if (!choice?.write) return;
        }
        if (
          (choice?.compare && canCompare) ||
          (choice?.perspective && canAsk) ||
          (choice?.timeline && canAsk && moments.length >= 3 && !ideas.length)
        ) {
          let result;
          try {
            result = await compareMoments(
              root,
              panels.panel,
              moments,
              ideas,
              !!choice.perspective,
              choice.timeline,
              st.reviewRange,
              prefs.locale,
            );
          } finally {
            await reload();
            api.render();
          }
          if (!result?.write) {
            if (result) notice(result);
            return;
          }
          choice = { target: result.target };
        }
        if (!choice) return;
        if (choice.question) {
          if (moments.length !== 1 || ideas.length) return;
          const prior = st.explorationId;
          const backToSelection = api.routeSnapshot();
          const x = api.makeExploration("single", ids);
          try {
            await ai.act("daily-question", x, block);
          } finally {
            if (st.page !== "question") {
              st.explorations = st.explorations.filter((item) => item !== x);
              st.explorationId = prior;
            } else {
              st.entryId = ids[0];
              st.entryOriginKey = null;
              st.entryReturn = backToSelection;
              st.reviewPending = false;
            }
          }
          return;
        }
        const x = api.makeExploration("review", ids);
        x.bases = ideas.map(({ id, title, text, revision, assisted }) => ({
          id,
          title,
          text,
          revision,
          assisted,
        }));
        x.baselines = Object.fromEntries(ideas.map((i) => [i.id, baseline(i)]));
        st.reviewPending = false;
        if (choice.reference) ai.reference(x,choice.reference);
        api.nav("meaning");
        if (choice.target) api.changeSaveMode(choice.target);
        return;
      }
      case "insert-own-words": {
        if (!e || e.type === "edit") return;
        const notes = ai.ownNotes(e);
        const own = notes.length ? notes.join("\n\n") : e.answer?.trim() || "";
        if (!own) return;
        if (
          e.meaningDraft.trim() &&
          e.meaningDraft.trim() !== own &&
          !(await panels.ask(
            root,
            "用你剛才寫的內容取代目前文字？",
            "只會帶入你自己輸入過的文字，不會呼叫 AI，也不會標記為 AI 起草。",
            "帶入起筆",
          ))
        )
          return;
        if (e.adoption || e.previewDraft) ai.clearSessionOnly();
        e.meaningDraft = own;
        e.assisted = false;
        e.adoption = false;
        e.previewDraft = "";
        e.beforeAiDraft = null;
        api.render();
        notice("已帶入你自己剛才寫的內容，可直接修改再決定要不要留下。");
        root.querySelector("#v15-meaning-text")?.focus();
        return;
      }
      case "skip-meaning": {
        if (!e || e.type === "edit") return;
        if (
          e.meaningDraft.trim() &&
          !(await panels.ask(
            root,
            "放棄未保存的理解草稿？",
            "離開後這段未保存的理解草稿不會保留，原有的片刻與紀錄都會完整保留。若想稍後再寫，請改按上方「先到這裡」。",
            "確認放棄並離開",
          ))
        )
          return;
        ai.clear(e);
        e.closed = true;
        st.explorationId = null;
        if (st.entryId && api.M(st.entryId))
          api.nav("entry", "這次先不留下理解，原有的片刻與紀錄都完整保留。");
        else api.nav("home", "這次先不留下理解，原有的片刻與紀錄都完整保留。");
        return;
      }
      case "single-start":
      case "daily-question":
      case "save-answer":
      case "return-response":
      case "followup":
      case "draft-example":
      case "apply-draft":
      case "undo-draft":
      case "reject-draft":
      case "dismiss-draft":
      case "skip":
      case "reject":
      case "end-ai":
      case "supplement":
        await ai.act(act, e, block);
        if (
          st.page === "entry" &&
          e?.answerId &&
          ["reject", "end-ai"].includes(act)
        ) {
          await readings();
          api.render();
        }
        return;
      default:
        api.dispatch(b);
        if (
          st.page === "entry" &&
          target() &&
          ["open-source", "open-moment", "back"].includes(act)
        ) {
          await readings();
          const route = api.routeSnapshot();
          api.restoreRoute(route);
        }
    }
  }
  function route() {
    if (st.page === "home") return;
    if (!history.state?.__lifeosADepth)
      history.pushState({ __lifeosADepth: 1 }, "");
  }
  async function trialStatus() {
    const {state} = await call("credential", {action:"readiness"}).catch(() => ({}));
    const pending = state === "pending";
    const reasons = isLab
      ? {
          expired: "測試已停用。",
          exhausted: "已達安全上限，請查看傳送紀錄與用量。",
          denied: "無法驗證此安裝的簽章或環境資格。請先停止使用 AI。",
          enabled: "Life OS Lab 測試已開啟。請重新查看這次要分享的內容。",
          disabled: "Life OS Lab 測試尚未開啟。不必先重填金鑰。",
          pending: "上次結果待核對。不必重設金鑰。先查看傳送紀錄與 Google AI Studio 用量，再到「設定 → AI 服務與金鑰 → 查看測試狀態與累計送出次數」確認繼續。請勿重送上次請求。",
        }
      : {
          expired: "查核期限已到，不能再使用 AI。",
          exhausted: "本次查核的 48 次額度已用完，請查看傳送紀錄與用量。",
          denied: "無法驗證原裝置或查核資格。請先停止使用 AI。",
          enabled: "查核仍已開啟。請重新查看這次要分享的內容。",
          disabled: "本次查核尚未開啟。不必先重填金鑰。",
          pending: "上次結果待核對。不必重設金鑰。先查看傳送紀錄與服務用量，再到「設定 → AI 服務與金鑰 → 查看剩餘額度與查核狀態」繼續查核。請勿重送上次請求。",
        };
    const reason = reasons[state];
    if (!pending && state !== "disabled") return reason;
    const open = await panels.ask(root,"這次沒有送出",reason,
      isLab
        ? (pending ? "查看測試狀態與累計送出次數" : "確認並開啟測試")
        : (pending ? "查看用量與查核狀態" : "確認資格並開啟查核"),
      "先到這裡");
    if (!open || document.hidden) return reason;
    const result = await call("credential",{action:"trial"}).catch(()=>({}));
    if (result.state === "enabled")
      return isLab
        ? "已開啟測試。請重新查看並確認要分享的內容，沒有自動重送。"
        : "已開啟查核。請重新查看並確認要分享的內容，沒有自動重送。";
    return result.state === "denied" ? reasons.denied : reason;
  }

  async function activate(button) {
    if (working) return;
    working = true;
    const phone = root.querySelector(".phone");
    phone.inert = true;
    phone.setAttribute("aria-busy", "true");
    try {
      await handle(button);
      route();
    } catch (error) {
      const msg = String(error);
      const messages = reviewText(
        records.local.comparisonEnabled ? prefs.locale : "zh-TW",
      );
      const code = Object.keys(messages).find(
        (key) => key.startsWith("core_") && msg.includes(key),
      );
      if (code) {
        notice(messages[code]);
        return;
      }
      const rejected = {
        core_reply_envelope: "未取得可核對的單一回覆",
        core_reply_format: "回覆格式不符",
        core_reply_citation: "回覆缺少必要引文，或引文無法對上原文",
      };
      const issue = Object.keys(rejected).find((key) => msg.includes(key));
      if (issue) {
        const saved = button.dataset.act === "followup" && st.page === "answer-saved";
        notice(
          (saved ? "你的回答已留下。" : "") +
            rejected[issue] + "，這次未採用。請勿重送，請先核對用量。" +
            (saved ? "你可以直接寫下理解。" : ""),
        );
        return;
      }
      const savedFollowup = button.dataset.act === "followup" && st.page === "answer-saved";
      const trialError = {
        core_provider_capacity: "Gemini 無法一次接收這麼多內容。請返回調整選取，再決定是否送出。沒有自動重送。",
        core_provider_request: "Gemini 拒絕了這次請求，未確認具體原因。請先核對傳送紀錄與用量，沒有自動重送。",
        core_device_capacity: "裝置暫時無法容納完整回覆。請先查看傳送紀錄和用量，沒有自動重送。",
        core_storage_format: "這個版本無法完整保存這份內容和出處。請保留草稿，調整後再試。",
        core_preview_unverified: "這次沒有送出。請重新查看片刻版本和已留的問答。",
        core_inactive: "這次查核已中斷。請先查看傳送紀錄與用量，請勿重送。",
        core_reply_inactive: "這次畫面已失效。請查看傳送紀錄與用量，請勿重送。",
        core_trial_closed: isLab
          ? "這次沒有送出。請到「設定 → AI 服務與金鑰 → 查看測試狀態與累計送出次數」。不必先重填金鑰。"
          : "這次沒有送出。請到「設定 → AI 服務與金鑰 → 查看剩餘額度與查核狀態」。不必先重填金鑰。",
        core_quota: "Gemini 額度或速率受限。請停止並查核用量，沒有自動重送。",
        core_access_refused: "Gemini 拒絕存取。請核對測試專案與金鑰，不要提供金鑰給他人。",
        core_service_unavailable: "服務無法完成這次請求。請先查看傳送紀錄。",
        core_transmission_unknown: "送出結果未知，請勿重送。請先核對傳送紀錄與服務用量。",
        core_invalid_reflection: "這次未能完成核對。請先查看「審閱與傳送紀錄」和用量，請勿重送。",
      };
      const reason = Object.keys(trialError).find((key) => msg.includes(key));
      if (reason) {
        const status = reason === "core_trial_closed" ? await trialStatus() : null;
        notice((savedFollowup ? "你的回答已留下。" : "") +
          (status ? "這次沒有送出。" + status : trialError[reason]));
        return;
      }
      if (msg.includes("a_receipt_capacity")) {
        notice(
          "先前的操作收據已達 64 筆上限。請點「全部已核對，一次清除已完成的紀錄」清出空間，已存內容不會改變。",
        );
        await results();
        return;
      }
      notice(
        msg.includes("core_no_credential")
          ? "請先到設定輸入合成測試專用的 Gemini 金鑰。這次沒有送出。"
          : button.dataset.act === "followup" && st.page === "answer-saved"
            ? "你的回答已留下。這次沒有取得 AI 回應，沒有自動重送。你可以直接寫下理解。"
            : msg.includes("stale")
              ? "原來的內容已改變，請重新查看。"
              : "這次無法完成。請核對內容與保存結果，沒有自動重送。",
      );
    } finally {
      working = false;
      phone.inert = false;
      phone.removeAttribute("aria-busy");
    }
  }
  function back() {
    const d = [...root.querySelectorAll("dialog")].at(-1);
    if (d) {
      d.close();
      return;
    }
    if (working) {
      route();
      return;
    }
    if (st.page !== "home") activate(root.querySelector("#v15-back"));
  }
  history.replaceState({ __lifeosADepth: 0 }, "");
  window.addEventListener("popstate", back);
  const resume = () => {
    if (document.hidden) forgetClarification();
    if (!document.hidden)
      client
        .ready()
        .catch(() => notice("暫時無法核對保存和清理狀態。請先查回結果。"));
  };
  document.addEventListener("visibilitychange", resume);
  window.addEventListener(
    "pagehide",
    () => {
      window.removeEventListener("popstate", back);
      document.removeEventListener("visibilitychange", resume);
      forgetClarification();
      ai.destroy();
    },
    { once: true },
  );
  records.pending = (await client.operations()).some((o) =>
    ["in_progress", "unknown"].includes(o.view.state),
  );
  api = mountPhone(root, st, prefs, {
    get today() {
      return day(new Date());
    },
    stamp: () => stamp(new Date(), prefs.locale),
    copy,
    activate,
    decorate,
    baseline,
    route,
    due: () =>
      due(
        prefs.frequency,
        localPrefs().last_review_day
          ? new Date(localPrefs().last_review_day + "T12:00:00")
          : null,
      ),
    canRetain: ai.canRetain,
    writingReply: ai.writingReply,
    ownNotes: ai.ownNotes,
  });
}
