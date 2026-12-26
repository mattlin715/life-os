import { reviewText } from "./v15/reviewText";
import { PrivateTools } from "./PrivateTools";
import React, { useState } from "react";
import { tones, fonts, type Prefs } from "../android-v15-a/Preferences";
type Page = "appearance" | "schedule" | "language";
export function Settings({
  value,
  reviewEnabled = false,
  apply,
  open,
  page,
  back,
  enabled,
  expandReferences,
  setExpandReferences,
  receipts,
}: {
  value: Prefs;
  reviewEnabled?: boolean;
  apply: (value: Prefs) => void;
  open: (p: Page) => void;
  page: Page | "settings";
  back: () => void;
  enabled: boolean;
  expandReferences: boolean;
  setExpandReferences: (open: boolean) => void;
  receipts: () => void;
}) {
  const [p, set] = useState(value);
  const review = reviewText(p.locale);
  const [mode, change] = useState(
    [7, 14, 30].includes(value.days) ? String(value.days) : "custom",
  );
  const [days, input] = useState(String(value.days));
  const range = mode === "custom" ? days : mode;
  const valid = /^[1-9][0-9]{0,2}$/.test(range) && Number(range) <= 365;
  if (page === "settings")
    return (
      <>
        <small>設定</small>
        <h1>讓這裡適合你</h1>
        <button className="wide" onClick={() => open("appearance")}>
          色調與字體 · {tones[value.tone]}
        </button>
        <button className="wide" onClick={() => open("schedule")}>
          回看與提醒
        </button>
        <button className="wide" onClick={() => open("language")}>
          語言與日期
        </button>
        <section className="panel">
          <h2>本機資料</h2>
          <p>僅限合成資料。設定、暫放與提醒只留在這部裝置。沒有背景通知。</p>
          <button onClick={receipts}>確認保存結果</button>
        </section>
        <section className="panel">
          <h2>AI 參考</h2>
          <label>
            <input
              type="checkbox"
              disabled={!enabled}
              checked={expandReferences}
              onChange={(e) => setExpandReferences(e.currentTarget.checked)}
            />
            寫理解時展開保留選項
          </label>
          <small>
            這項顯示偏好會存在這部裝置。每一則都要由你勾選，不會自動保存或分享。
          </small>
        </section>
        <PrivateTools />
      </>
    );
  return (
    <>
      {page === "appearance" && (
        <>
          <h1>色調與字體</h1>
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
            字體
            <select
              value={p.font}
              onChange={(e) => set({ ...p, font: +e.target.value })}
            >
              {fonts.map((f, i) => (
                <option key={f} value={i}>
                  {f}
                </option>
              ))}
            </select>
          </label>
          <section
            className="panel preview"
            data-tone={p.tone}
            data-font={p.font}
          >
            <small>預覽 · {tones[p.tone]}</small>
            <h2>不必急著想清楚。</h2>
            <p>從今天的一個片刻開始。</p>
            <p lang="en">One moment at a time.</p>
            <p lang="ja">今日のひとこまから。</p>
          </section>
        </>
      )}
      {page === "schedule" && (
        <>
          <small>回看設定</small>
          <h1>用適合自己的節奏</h1>
          <label>
            多久邀請我回看一次？
            <select
              value={p.frequency}
              onChange={(e) =>
                set({
                  ...p,
                  frequency: e.target.value as Prefs["frequency"],
                  invite: e.target.value !== "off",
                })
              }
            >
              <option value="week">每週</option>
              <option value="twoWeeks">每兩週</option>
              <option value="month">每月</option>
              <option value="off">先不要提醒</option>
            </select>
          </label>
          <label>
            每次預先整理多久的片刻？
            <select value={mode} onChange={(e) => change(e.target.value)}>
              {[7, 14, 30].map((n) => (
                <option key={n} value={n}>
                  最近 {n} 天
                </option>
              ))}
              <option value="custom">自訂天數</option>
            </select>
          </label>
          {mode === "custom" && (
            <label>
              天數
              <input
                inputMode="numeric"
                maxLength={3}
                value={days}
                onChange={(e) => input(e.target.value)}
              />
            </label>
          )}
          {!valid && <p role="alert">請填入 1–365 的整數天數。</p>}
          <p>關閉邀請後，仍然可以自己回看。</p>
        </>
      )}
      {page === "language" && (
        <>
          <h1>{reviewEnabled ? review.language : "日期格式"}</h1>
          <label>
            片刻與理解的日期格式{reviewEnabled ? "與回看說明語言" : ""}
            <select
              value={p.locale}
              onChange={(e) => set({ ...p, locale: e.target.value })}
            >
              <option value="zh-TW">繁體中文</option>
              <option value="en">English</option>
              <option value="ja">日本語</option>
            </select>
          </label>
          <p>
            {new Intl.DateTimeFormat(p.locale, { dateStyle: "long" }).format(
              new Date(),
            )}
          </p>
          <small>
            {reviewEnabled
              ? review.scope
              : "只改變日期格式，介面維持繁體中文。"}
          </small>
        </>
      )}
      <button
        className="primary"
        disabled={!valid}
        onClick={() => apply({ ...p, days: Number(range) })}
      >
        留下這個設定
      </button>
      <button className="wide" onClick={back}>
        先不改
      </button>
    </>
  );
}
