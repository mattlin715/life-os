import React, { useState } from "react";
import { comparison, disclose } from "./compare.jsx";
import { externalChat } from "./panels.jsx";
import { call } from "./records";
import { withAiProgress } from "./aiProgress.mjs";

function Reading({ reply, packet, moments, ideas, allUserNotes, openExport, done }) {
  const [note, edit] = useState("");
  const [previous, carry] = useState(false);
  const next = reply.result === "dialogue";
  const softPause = next && packet.round >= 3 && packet.round % 3 === 0;
  const hasNotesForMoment = allUserNotes.length > 0 || !!note.trim();
  const exportNotes = [
    ...allUserNotes,
    ...(note.trim() ? [note] : []),
  ];
  return <>
    <h2>一起回看 · 第 {packet.round} 輪</h2>
    {reply.result === "insufficient" ?
      <p>這些內容還不足以支持觀察。你可以先寫自己的理解。</p> :
      <>
        <small>AI 的暫時觀察 · 只在這次查看</small>
        <p>{reply.observation}</p>
        <details>
          <summary>核對原句與這次的補充</summary>
          {reply.citations.map(({kind,quote,alias},i) =>
            <article className="review-item" key={alias}>
              <strong>{kind === "view" ? "當時的理解" : "片刻"} · {i+1}</strong>
              <p>{quote}</p>
              <small>{packet.sources[i].body}</small>
            </article>)}
          {packet.notes.map((n,i)=>
            <article key={i} className="review-item">
              <strong>我的補充</strong>
              <p data-dialogue-note="" dir="auto">{n}</p>
            </article>)}
        </details>
        <p>{reply.hypothesis}</p>
        <p>{reply.alternative}</p>
        <small>{reply.basis} {reply.unknown}</small>
        <h3>{reply.question}</h3>
      </>}
    {softPause && (
      <section className="soft-pause" data-soft-pause="">
        <strong>已經一起看了 {packet.round} 輪</strong>
        <p>可以先停下來寫下自己目前的想法、把剛才的補充記成新片刻再換組合看，或是繼續下一輪補充。</p>
      </section>
    )}
    {next && <>
      <label>我的補充
        <textarea rows={4} value={note}
          placeholder="可以說說認同的部分、不準的地方，或另一個例子。"
          onChange={e=>edit(e.target.value)} />
      </label>
      {packet.round >= 2 && packet.notes.length > 0 && <label className="check">
        <input type="checkbox" checked={previous} onChange={e=>carry(e.target.checked)}/>
        <span>
          {packet.notes.length === 1
            ? <>也附上上次的補充「<span data-dialogue-note="" dir="auto">{packet.notes[0]}</span>」</>
            : <>也附上上一輪帶入的 {packet.notes.length} 則補充：{packet.notes.map((n, i) => <span key={i} data-dialogue-note="" dir="auto">「{n}」</span>)}</>}
        </span>
      </label>}
      <button className="primary" disabled={!note.trim()}
        onClick={()=>done({note,previous})}>查看下一輪分享內容</button>
      <small>只送出你確認的補充與原文，不會回送先前的 AI 回覆。未送出的文字不會保留。</small>
    </>}
    {!!moments.length && <button onClick={()=>done({write:true})}>直接寫下我的理解</button>}
    {ideas.map(i=><button key={i.id} onClick={()=>done({write:true,target:i.id})}>更新「{i.title}」</button>)}
    {hasNotesForMoment && (
      <button onClick={()=>done({saveMomentNote:true, draftNote:note})}>把我的補充記成新片刻</button>
    )}
    <button onClick={()=>openExport(exportNotes)}>整理成討論文字</button>
    {reply.result === "dialogue" && <button onClick={()=>done({reject:true})}>不符合，不留下</button>}
  </>;
}

// One foreground visit. No data is appended to routes, persisted drafts or
// previous messages. Native reconstructs the new request from live pins.
export async function dialogue(root,panel,moments,ideas,keepNote) {
  const items=[...moments,...ideas];
  const perspective=ideas.length>0 || moments.length>2;
  let token, timeout, stopped=false, draft="";
  const turns = [];
  const allUserNotes = [];
  const revoke=()=>token ? comparison("cancel",{token}).catch(()=>{}) : undefined;
  function stop(){
    stopped=true;
    root.querySelectorAll("dialog").forEach((d) => d.close());
    void revoke();
  }
  function hide(){ if(document.hidden) stop(); }
  document.addEventListener("visibilitychange",hide);
  window.addEventListener("pagehide",stop);
  window.addEventListener("popstate",stop);
  try {
    let command="dialogue", data={pins:items.map(({id,revision})=>({id,revision})),independent:!perspective};
    let notes=[];
    for(let round=1; !stopped && !document.hidden; round++){
      const opened=performance.now();
      const packet=await withAiProgress(root,"preview",()=>comparison(command,data));
      token=packet.token;
      if(stopped || document.hidden) return;
      const remaining=()=>performance.now()-opened;
      clearTimeout(timeout);
      timeout=setTimeout(stop,Math.max(0,120000-remaining()));
      const consent=await disclose(root,panel,packet,items,{perspective,dialogue:{round,notes}});
      clearTimeout(timeout);
      if(!consent || stopped || document.hidden || remaining()>=120000) return;
      timeout=setTimeout(stop,900000-remaining());
      const reply=await withAiProgress(root,"send",()=>call("comparison_send",{token,confirmed:true}));
      if(stopped || document.hidden) return;
      if(!["dialogue","insufficient"].includes(reply.result)) throw Error("core_comparison_reply_invalid");
      const submittedNote = round > 1 ? draft : null;
      if (submittedNote && submittedNote.trim()) allUserNotes.push(submittedNote);
      turns.push({
        round,
        newNote: submittedNote,
        sentNotes: [...packet.notes],
        reply,
      });
      const openExport = (exportNotes) => {
        if (stopped || document.hidden) return;
        void externalChat(root, moments, ideas, exportNotes);
      };
      const choice=await panel(root,done=><Reading {...{reply,packet,moments,ideas,allUserNotes,openExport,done}}/>,"先到這裡");
      if(!choice || stopped || document.hidden) return;
      if(choice.reject) {
        await comparison("reject",{token,confirmed:true});
        return;
      }
      if(choice.saveMomentNote) {
        const collected = [
          ...allUserNotes,
          ...(choice.draftNote?.trim() ? [choice.draftNote] : []),
        ];
        return { saveMomentNote: true, notes: collected };
      }
      if(choice.write) {
        if(reply.result==="insufficient") return choice;
        const check=await comparison("read_dialogue",{token});
        if(!check.current || stopped || document.hidden) return;
        return {
          ...choice,
          reference: {
            reply,
            items,
            notes: packet.notes,
            turns: [...turns],
            userNotes: [...allUserNotes],
            until: opened + 900000,
          },
        };
      }
      if(!choice.note?.trim() || !reply.question) return;
      draft=choice.note;
      notes=choice.previous ? [...packet.notes,choice.note] : [choice.note];
      command="clarify";
      data={token,note:choice.note,include_previous:choice.previous};
    }
  } catch(error) {
    if (!stopped && draft && !document.hidden) keepNote(draft);
    throw error;
  } finally {
    clearTimeout(timeout);
    document.removeEventListener("visibilitychange",hide);
    window.removeEventListener("pagehide",stop);
    window.removeEventListener("popstate",stop);
    await revoke();
  }
}
