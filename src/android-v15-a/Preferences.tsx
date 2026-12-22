import React, { useState } from "react";
export const tones = [
  "奶油晴藍",
  "晨光杏橙",
  "蜜桃暖白",
  "柔白",
  "柔黑",
  "霧灰",
];
export const fonts = ["清朗黑體", "柔和圓體", "書頁襯線"];
export const defaults = {
  tone: 0,
  font: 0,
  days: 30,
  invite: true,
  frequency: "week" as "week" | "twoWeeks" | "month" | "off",
  locale: "zh-TW",
};
export type Prefs = typeof defaults;
export function Preferences({
  value,
  apply,
  back,
  receipts,
}: {
  value: Prefs;
  apply: (p: Prefs) => void;
  back: () => void;
  receipts: () => void;
}) {
  const [p, set] = useState(value);
  return (
    <>
      <h1>設定</h1>
      <p>外觀、回看偏好、暫放和小提醒只在這次開啟期間有效。</p>
      <h2>回看邀請</h2>
      <label className="check">
        <input
          type="checkbox"
          checked={p.invite}
          onChange={(e) => set({ ...p, invite: e.target.checked })}
        />
        在今天顯示邀請
      </label>
      <label>
        回看多少天的片刻
        <select
          value={p.days}
          onChange={(e) => set({ ...p, days: +e.target.value })}
        >
          {[7, 14, 30, 90].map((n) => (
            <option key={n} value={n}>
              最近 {n} 天
            </option>
          ))}
        </select>
      </label>
      <h2>色調與字體</h2>
      <div className="swatches">
        {tones.map((name, tone) => (
          <button
            key={name}
            data-tone={tone}
            aria-pressed={tone === p.tone}
            onClick={() => set({ ...p, tone })}
          >
            {tone === p.tone ? "✓ " : ""}
            {name}
          </button>
        ))}
      </div>
      <label>
        字體（依裝置提供）
        <select
          value={p.font}
          onChange={(e) => set({ ...p, font: +e.target.value })}
        >
          {fonts.map((font, i) => (
            <option key={font} value={i}>
              {font}
            </option>
          ))}
        </select>
      </label>
      <section className="panel preview" data-tone={p.tone} data-font={p.font}>
        <small>預覽 · {tones[p.tone]}</small>
        <h2>不必急著想清楚。</h2>
        <p>從今天的一個片刻開始。</p>
      </section>
      <button className="primary" onClick={() => apply(p)}>
        套用設定
      </button>
      <button className="wide" onClick={back}>
        先不改
      </button>
      <h2>本機資料</h2>
      <p>
        離線合成體驗版，請只用虛構內容。已保存的片刻與理解只在這部裝置。沒有
        AI、雲端備份或系統通知。
      </p>
      <button onClick={receipts}>確認保存結果</button>
    </>
  );
}
export function Reminder({
  value,
  commit,
  back,
}: {
  value?: string;
  commit: (s: string) => void;
  back: () => void;
}) {
  const [text, set] = useState(value || "");
  return (
    <>
      <h1>給自己留個小提醒</h1>
      <p>
        只會在這份理解裡看到。
        {import.meta.env.VITE_LIFE_OS_FULL !== "1" && "這次開啟結束就會消失。"}
        不出現在搜尋結果，也不會發送通知。
      </p>
      <label>
        我的小提醒
        <textarea
          aria-label="我的小提醒"
          autoComplete="off"
          value={text}
          rows={4}
          maxLength={280}
          onChange={(e) => set(e.target.value)}
        />
      </label>
      <button
        className="primary"
        disabled={!text.trim()}
        onClick={() => commit(text.trim())}
      >
        留下小提醒
      </button>
      <button className="wide" onClick={back}>
        先不改
      </button>
      {value && (
        <button className="link danger" onClick={() => commit("")}>
          移除小提醒
        </button>
      )}
    </>
  );
}
