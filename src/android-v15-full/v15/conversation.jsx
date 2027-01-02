import { withAiProgress } from "./aiProgress.mjs";
import { reviewText } from "./reviewText";
import { comparison, disclose } from "./compare.jsx";
import React from "react";
import { call, answers } from "./records";
import { authorize, panel, ask } from "./panels.jsx";

// Native owns a single volatile capability. Never place it in a route,
// export, draft, DOM attribute, or retriable queue.
export function conversation(root, phone, records) {
  let current = null,
    epoch = 0,
    timer;
  // This reference is for reading only. Never set the adoption/retention
  // capability or attach generated content to an exploration.
  let reading, expiry;
  function forget() {
    clearTimeout(expiry);
    reading = null;
    root.querySelector("[data-dialogue-reference]")?.remove();
  }
  function reference(e, value) {
    forget();
    reading = {...value, id:e.id};
    expiry = setTimeout(forget, Math.max(0, value.until-performance.now()));
  }
  function ownNotes(e) {
    if (!reading || e?.id !== reading.id || document.hidden || performance.now() >= reading.until) {
      return [];
    }
    return reading.userNotes?.length ? [...reading.userNotes] : [...(reading.notes || [])];
  }
  function showReference(st,screen,e) {
    if (!reading) return;
    const {items,reply,notes,turns,id,until}=reading;
    const data=records();
    if (st.page!=="meaning" || e?.id!==id || document.hidden || performance.now()>=until ||
      items.some(pin=>![...data.moments,...data.insights].some(row=>
        row.id===pin.id && row.revision===pin.revision && !row.skipReview && !row.paused))) {
      forget();
      return;
    }
    const turnList = turns?.length
      ? turns
      : [{ round: 1, newNote: null, sentNotes: notes || [], reply }];
    const box=document.createElement("details");
    box.dataset.dialogueReference="";
    const head=document.createElement("summary");
    head.textContent=`參考這次的原文與對話脈絡（共 ${turnList.length} 輪）`;
    box.append(head);

    const body=document.createElement("div");
    body.className="stack";

    // Section 1: Collapsible selected sources with explicit kind badges
    const srcFold=document.createElement("details");
    srcFold.className="ref-sources";
    const srcHead=document.createElement("summary");
    srcHead.textContent=`本次選取的原文（${items.length} 筆）`;
    srcFold.append(srcHead);
    const srcStack=document.createElement("div");
    srcStack.className="stack";
    items.forEach((item, idx) => {
      const card=document.createElement("article");
      card.className="ref-card ref-user";
      card.dataset.refAuthor="user";
      const badge=document.createElement("div");
      badge.className="ref-badge";
      const isView = item.id?.startsWith("u_");
      badge.textContent=`本人 · ${isView ? "當時的理解" : "片刻"} ${idx + 1}${item.title ? " · " + item.title : ""}`;
      const p=document.createElement("p");
      p.dir="auto";
      p.textContent=item.text;
      card.append(badge, p);
      srcStack.append(card);
    });
    srcFold.append(srcStack);
    body.append(srcFold);

    // Section 2: Chronological round-by-round timeline separating User vs AI
    const timeline=document.createElement("div");
    timeline.className="ref-timeline";
    const addField=(parent, label, value)=>{
      if (!value) return;
      const lbl=document.createElement("div");
      lbl.className="ref-section-label";
      lbl.textContent=label;
      const p=document.createElement("p");
      p.dir="auto";
      p.textContent=value;
      parent.append(lbl, p);
    };
    let noteCount = 0;
    for (const turn of turnList) {
      const userNote = turn.newNote ?? (turn.round === 1 && turn.sentNotes?.length ? turn.sentNotes[0] : null);
      if (userNote) {
        noteCount += 1;
        const uCard=document.createElement("article");
        uCard.className="ref-card ref-user";
        uCard.dataset.refAuthor="user";
        uCard.dataset.refRound=String(turn.round);
        const uBadge=document.createElement("div");
        uBadge.className="ref-badge";
        uBadge.textContent=`本人 · 第 ${noteCount} 次補充（帶入第 ${turn.round} 輪）`;
        const up=document.createElement("p");
        up.dataset.dialogueNote="";
        up.dir="auto";
        up.textContent=userNote;
        uCard.append(uBadge, up);
        if (turn.sentNotes?.length > 1) {
          const carryNote=document.createElement("small");
          carryNote.textContent=`本輪同時附帶先前 ${turn.sentNotes.length - 1} 則補充。`;
          uCard.append(carryNote);
        }
        timeline.append(uCard);
      }
      const aCard=document.createElement("article");
      aCard.className="ref-card ref-ai";
      aCard.dataset.refAuthor="ai";
      aCard.dataset.refRound=String(turn.round);
      const aBadge=document.createElement("div");
      aBadge.className="ref-badge";
      aBadge.textContent=`AI 暫時觀察 · 第 ${turn.round} 輪`;
      aCard.append(aBadge);
      if (turn.reply?.result === "dialogue") {
        addField(aCard, "觀察", turn.reply.observation);
        addField(aCard, "可能讀法一", turn.reply.hypothesis);
        addField(aCard, "可能讀法二", turn.reply.alternative);
        addField(aCard, "依據與不確定", [turn.reply.basis, turn.reply.unknown].filter(Boolean).join(" "));
        addField(aCard, "AI 想問你的問題", turn.reply.question);
      } else {
        const p=document.createElement("p");
        p.textContent="這些內容還不足以支持觀察。";
        aCard.append(p);
      }
      timeline.append(aCard);
    }
    body.append(timeline);
    box.append(body);
    screen.querySelector("#v15-meaning-text")?.before(box);
  }
  function active(e) {
    return !!current && current.id === e?.id;
  }
  function clearSessionOnly() {
    epoch++;
    clearTimeout(timer);
    const previous = current;
    current = null;
    if (previous) {
      const prior = phone().state.explorations.find(
        (x) => x.id === previous.id,
      );
      if (prior) {
        prior.keepAi = false;
        prior.previewDraft = "";
      }
      if (previous.purpose === "view_draft") {
        if (
          prior?.adoption &&
          prior.beforeAiDraft &&
          prior.meaningDraft === previous.result?.text
        ) {
          prior.meaningDraft = prior.beforeAiDraft.text;
          prior.assisted = prior.beforeAiDraft.assisted;
          prior.beforeAiDraft = null;
          prior.adoption = false;
        }
        void comparison("cancel", { token: previous.token }).catch(() => {});
        return;
      }
      void call("ai_cancel", { token: previous.token }).catch(() => {});
    }
  }
  function clear(e) {
    if (!e || reading?.id===e.id) forget();
    if (e && !active(e)) return;
    clearSessionOnly();
  }
  function leave() {
    if (!document.hidden) return;
    clear();
    root.querySelector("dialog")?.close();
    if (phone()) phone().render();
  }
  document.addEventListener("visibilitychange", leave);
  function destroy() {
    document.removeEventListener("visibilitychange", leave);
    clear();
  }
  function invalidate(id) {
    if (reading) forget();
    if (current?.source === id || current?.pins?.some((p) => p.id === id))
      clear();
    for (const e of phone().state.explorations) {
      if (e.sources?.some((m) => m.id === id)) {
        e.response = "";
        e.question = "";
        e.answer = "";
        e.answerId = null;
        e.answerSource = null;
        e.keepAi = false;
        if (["question", "answer-saved", "response"].includes(e.step))
          e.closed = true;
      }
    }
  }
  function check(e) {
    const m = e?.sources?.[0];
    if (
      !m ||
      e.sources.length !== 1 ||
      !records().moments.some((x) => x.id === m.id && x.revision === m.revision)
    )
      throw Error("stale");
    return { id: m.id, revision: m.revision };
  }
  async function send(e, purpose, extra = {}) {
    const target = check(e),
      n = ++epoch;
    if (document.hidden) return;
    phone().state.notice = "";
    phone().renderNotice();
    let preview;
    try {
      preview = await withAiProgress(root, "preview", () =>
        call("ai_preview", { target, intent: { purpose, ...extra } }),
      );
    } catch (error) {
      if (String(error).includes("core_invalid_reflection"))
        throw Error("core_preview_unverified");
      throw error;
    }
    clearTimeout(timer);
    current = { id: e.id, token: preview.token, purpose, source: target.id };
    try {
      if (
        document.hidden ||
        n !== epoch ||
        !(await authorize(root, preview)) ||
        document.hidden ||
        n !== epoch
      ) {
        clear();
        return;
      }
      const result = await withAiProgress(root, "send", () =>
        call("ai_send", { token: preview.token, confirmed: true }),
      );
      if (n !== epoch || document.hidden) {
        clear();
        throw Error("core_reply_inactive");
      }
      current.result = result;
      timer = setTimeout(() => {
        clear();
        phone().render();
      }, 86400000);
      return result;
    } catch (err) {
      clear();
      throw err;
    }
  }

  const reviewingDraft = () => current?.purpose === "view_draft";
  // Back closes an open panel via the activity. Between panels, the phone
  // is inert while native work runs, so revoke only the pending draft step.
  async function draftStep(request) {
    const n = epoch;
    function cancelStep() {
      if (n !== epoch) return;
      clear();
      phone().render();
    }
    window.addEventListener("popstate", cancelStep);
    try {
      return await request();
    } finally {
      window.removeEventListener("popstate", cancelStep);
    }
  }
  async function offerDraft(e) {
    clearSessionOnly();
    const n = epoch,
      opened = performance.now();
    const pins = [...e.sources, ...e.bases].map(({ id, revision }) => ({
      id,
      revision,
    }));
    const target = e.targetId
      ? { id: e.targetId, revision: e.targetRevision }
      : null;
    const packet = await draftStep(() => comparison("draft", { pins, target }));
    const token = packet.token;
    if (document.hidden || n !== epoch) {
      await comparison("cancel", { token });
      return;
    }
    current = { id: e.id, token, purpose: "view_draft", pins };
    try {
      timer = setTimeout(
        () => {
          clear();
          root.querySelector("dialog")?.close();
        },
        Math.max(0, packet.expiresIn * 1000 - (performance.now() - opened)),
      );
      if (
        !(await disclose(root, panel, packet, pins, {
          draft: true,
          locale: records().local.preferences?.locale,
        })) ||
        document.hidden ||
        n !== epoch
      ) {
        if (document.hidden) clear();
        else clearSessionOnly();
        return;
      }
      const result = await draftStep(() =>
        withAiProgress(root, "send", () =>
          call("comparison_send", { token, confirmed: true }),
        ),
      );
      if (n !== epoch || document.hidden || result.result !== "draft") {
        if (n === epoch && !document.hidden) {
          phone().state.notice = reviewText(
            records().local.preferences?.locale,
          ).noDraft;
          phone().render();
        }
        if (document.hidden) clear();
        else clearSessionOnly();
        return;
      }
      clearTimeout(timer);
      current.result = result;
      timer = setTimeout(
        () => {
          clearSessionOnly();
          phone().render();
        },
        Math.max(0, 86400000 - (performance.now() - opened)),
      );
      return result;
    } catch (error) {
      if (document.hidden) clear();
      else clearSessionOnly();
      throw error;
    }
  }
  async function saveDraft(e, value) {
    if (!active(e) || !reviewingDraft() || !e.adoption) throw Error("stale");
    const { token } = current;
    current = null;
    clearTimeout(timer);
    return comparison("save_draft", { token, value, confirmed: true });
  }
  async function retain(e, title, body) {
    check(e);
    if (!active(e) || !!e.adoption !== (current.purpose === "draft"))
      throw Error("stale");
    const { token } = current;
    // Only an explicit, pre-write refusal may preserve this capability.
    try {
      await call("ai_retain", {
        token,
        title,
        body,
        category: e.adoption ? "adoption" : "reference",
        confirmed: true,
      });
    } catch (error) {
      if (!String(error).includes("core_storage_format")) current = null;
      throw error;
    }
    current = null;
  }
  function decorate(st, screen, e) {
    showReference(st,screen,e);
    if (reviewingDraft()) {
      if (st.page !== "meaning" || !active(e)) clear();
      return;
    }
    if (!active(e) || !current.result) return;
    const { purpose, result } = current;
    const question = st.page === "question" && purpose === "question";
    const reply =
      st.page === "response" &&
      ["feedback", "counterexample"].includes(purpose);
    if (!question && !reply && !(st.page === "meaning" && e.previewDraft))
      return;
    if (question && result.suggestions?.length) {
      const hints = document.createElement("details");
      hints.dataset.aiDirections = "";
      const head = document.createElement("summary");
      head.textContent = "還沒頭緒？看看 AI 提供的思考方向";
      const body = document.createElement("div");
      body.className = "stack";
      const note = document.createElement("p");
      note.textContent = "可以都不選。點選只會標記方向，回答由你自己寫。";
      body.append(note);
      for (const text of result.suggestions) {
        const b = document.createElement("button");
        b.type = "button";
        b.textContent = text;
        b.setAttribute("aria-pressed", "false");
        b.onclick = () => {
          const pressed = b.getAttribute("aria-pressed") === "true";
          b.setAttribute("aria-pressed", String(!pressed));
          screen.querySelector("#v15-answer").focus();
        };
        body.append(b);
      }
      hints.append(head, body);
      screen.querySelector('[data-act="save-answer"]').before(hints);
    }
    function option(act, text) {
      const b = document.createElement("button");
      b.className = "quiet cursor-interaction";
      b.type = "button";
      b.dataset.act = act;
      b.textContent = text;
      screen.append(b);
    }
    const d = document.createElement("details"),
      h = document.createElement("summary");
    h.textContent = "AI 的參考與出處";
    d.append(h);
    const parts = [
      result.interpretation,
      result.uncertainty,
      ...result.citations.map((row) => row.quote),
    ];
    for (const text of parts.filter(Boolean)) {
      const p = document.createElement("p");
      p.textContent = text;
      d.append(p);
    }
    screen.append(d);
    if (reply && purpose === "feedback")
      option("supplement", "不太像，我想補充");
    if (question || reply) {
      option("reject", "拒絕並清除這版 AI 內容");
      if (question) option("skip", "跳過這個問題");
      option("end-ai", "結束對話，清除未存內容");
    }
  }
  function writingReply(e) {
    return active(e) && ["feedback", "counterexample"].includes(current.purpose) &&
      e.answerId && e.sources.length === 1 && current.source === e.sources[0].id &&
      e.answerSource?.id === current.source && e.answerSource.revision === e.sources[0].revision
        ? current.result : null;
  }
  async function act(act, e, block) {
    const api = phone(),
      s = api.state;
    if (act === "daily-question" || act === "single-start") {
      if (act === "single-start")
        e = api.makeExploration("single", [s.entryId]);
      const question = await send(e, "question").finally(() => {
        if (act === "single-start" && !active(e)) e.closed = true;
      });
      if (!question) return;
      e.question = question.text;
      e.answerDraft = "";
      api.nav("question");
      return;
    }
    if (act === "save-answer") {
      if (
        !active(e) ||
        current.purpose !== "question" ||
        !e.answerDraft.trim() ||
        e.answerId
      )
        throw Error("stale");
      if ([e.answerDraft.trim(),e.question].some(value => new TextEncoder().encode(value).length > 32768))
        throw Error("core_storage_format");
      const target = check(e),
        answer = e.answerDraft.trim(),
        before = await answers(target);
      if (!active(e) || document.hidden) return;
      const { token } = current;
      current = null;
      try {
        await call("ai_save", { token, answer, confirmed: true });
        const fresh = (await answers(target)).filter(
          (x) =>
            x.current &&
            x.answer === answer &&
            x.question === e.question &&
            x.revision === target.revision &&
            !before.some((old) => old.id === x.id),
        );
        if (fresh.length !== 1) throw Error("unknown");
        e.answerId = fresh[0].id;
        e.answerSource = target;
        e.answer = answer;
        api.nav("answer-saved");
      } catch {
        block({ target, answer, question: e.question });
      }
      return;
    }
    if (act === "skip" || act === "reject" || act === "end-ai") {
      if (!active(e)) return;
      const { token, purpose } = current;
      if (act === "end-ai") clear();
      else current = null;
      if (purpose === "question") {
        e.question = "";
        e.answerDraft = "";
      }
      e.response = "";
      e.keepAi = false;
      e.closed = true;
      api.nav("entry");
      s.trail = [];
      if (act !== "end-ai") {
        try {
          await call("ai_decision", {
            token,
            skip: act === "skip",
            confirmed: true,
          });
        } catch {
          block({ action: act, source: e.sources[0].revision });
          return;
        }
        s.notice =
          act === "skip"
            ? "已記下跳過，沒有保留問題原文。"
            : "已記下拒絕，沒有保留這版 AI 原文。";
        api.renderNotice();
      }
      return;
    }
    if (act === "return-response" || (act === "followup" && writingReply(e))) {
      if (!writingReply(e)) throw Error("core_reply_inactive");
      api.nav("response");
      return;
    }
    if (act === "followup" || act === "supplement") {
      if (!e.answerId) throw Error("core_preview_unverified");
      let reply;
      if (act === "supplement") {
        if (!active(e) || current.purpose !== "feedback") return;
        const text = await panel(
          root,
          (done) => (
            <form
              onSubmit={(ev) => {
                ev.preventDefault();
                done(ev.currentTarget.elements.supplement.value);
              }}
            >
              <label>
                我的補充
                <textarea name="supplement" required />
              </label>
              <button>查看這次補充會分享的內容</button>
            </form>
          ),
          "取消",
        );
        if (!text?.trim() || !active(e)) return;
        reply = await send(e, "counterexample", {
          observation: current.token,
          supplement: text,
        });
      } else reply = await send(e, "feedback", { answer: e.answerId });
      if (reply) {
        e.corrected = act === "supplement";
        e.response = reply.text;
        // Initialize once per eligible reply. Editing and reopening the same
        // draft must respect a later opt-out.
        e.keepAi = true;
        api.nav("response");
      }
      return;
    }
    if (act === "draft-example") {
      if (e.adoption) return;
      if (e.type === "review") {
        if ((!records().local.comparisonEnabled && !records().local.dialogueEnabled) || active(e)) return;
        const draft = await offerDraft(e);
        if (draft) {
          e.previewDraft = draft.text;
          api.render();
          root
            .querySelector(".draft-preview")
            ?.scrollIntoView({ block: "nearest" });
        }
        return;
      }
      if (e.targetId) return;
      if (
        e.keepAi &&
        !(await ask(
          root,
          "先不保留這次 AI 的觀察與回應？",
          "起草會取代這次尚未保存的 AI 參考。",
          "先不保留",
        ))
      )
        return;
      const draft = await send(e, "draft");
      if (draft) {
        e.keepAi = false;
        e.previewDraft = draft.text;
        api.render();
        root
          .querySelector(".draft-preview")
          ?.scrollIntoView({ block: "nearest" });
      }
      return;
    }
    if (act === "dismiss-draft" || act === "reject-draft") {
      if (act === "reject-draft") {
        if (!reviewingDraft() || !active(e) || e.adoption || !e.previewDraft)
          return;
        await comparison("reject", { token: current.token, confirmed: true });
      }
      clearSessionOnly();
      e.previewDraft = "";
      api.render();
      return;
    }
    if (act === "apply-draft" || act === "undo-draft") {
      const selected = act === "apply-draft";
      if (
        selected &&
        (!e.previewDraft ||
          !active(e) ||
          !["draft", "view_draft"].includes(current.purpose))
      )
        return;
      if (!selected && !e.beforeAiDraft) return;
      if (active(e)) {
        if (reviewingDraft()) {
          if (selected) {
            const n = epoch;
            await draftStep(() =>
              comparison("select_draft", {
                token: current.token,
                confirmed: true,
              }),
            );
            if (n !== epoch || document.hidden) return;
          }
        } else await call("ai_adopt", { token: current.token, selected });
      }
      if (selected) {
        e.beforeAiDraft = { text: e.meaningDraft, assisted: e.assisted };
        e.meaningDraft = e.previewDraft;
        e.assisted = true;
      } else {
        e.meaningDraft = e.beforeAiDraft.text;
        e.assisted = e.beforeAiDraft.assisted;
        e.beforeAiDraft = null;
        clearSessionOnly();
      }
      e.adoption = selected;
      e.previewDraft = "";
      api.render();
      root.querySelector("#v15-meaning-text")?.focus();
    }
  }
  return {
    active,
    reviewingDraft,
    saveDraft,
    act,
    decorate,
    reference,
    ownNotes,
    clear,
    clearSessionOnly,
    destroy,
    retain,
    invalidate,
    writingReply,
    canRetain: (e) =>
      active(e) && ["feedback", "counterexample"].includes(current.purpose),
  };
}
