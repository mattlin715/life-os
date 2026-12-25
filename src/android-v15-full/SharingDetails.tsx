import React from "react";

export function SharingDetails({
  revision,
  versionLabel = "片刻版本",
  prompt,
}: {
  revision: string;
  versionLabel?: string;
  prompt: string;
}) {
  return (
    <details className="sharing-details">
      <summary>費用、資料使用與版本</summary>
      <div className="stack">
        <p>
          只可使用已核准額度與合成內容。資料將傳給
          Google，免費服務可能用於改善產品及人工審閱。請依帳戶條款核對費用與處理方式。送出後無法撤回。
        </p>
        <small>
          {versionLabel} {revision} · {prompt}
        </small>
      </div>
    </details>
  );
}
