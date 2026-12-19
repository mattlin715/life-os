# Windows canonical 來源與計費邊界

本次從 `a-f1-host-feasibility-20261128` 的 validation／25 工作樹出發，依正式修訂順序核對 validation／30、34。依本輪授權進行。見 [正式 25 快照](https://github.com/mattlin715/life-os/blob/0526b2e7fc876c0dd0f5fd9ac09acb5d297b2467/docs/validation/android-a-closeout-harness-pilot/workflow/25/capture.json)、[1,246 份雜湊](https://github.com/mattlin715/life-os/blob/0526b2e7fc876c0dd0f5fd9ac09acb5d297b2467/docs/validation/android-a-closeout-harness-pilot/formal25.json)。本分支根目錄保留受審候選的歷史 R3／56，runner 不在該目錄執行產品驗證。Cloud 的 /workspace/r3-governance-source 保留唯一正式寫入權。

## 公開來源重建

|來源|份數|選取方式|
|---|---:|---|
|[Android A](https://github.com/mattlin715/life-os/commit/11cf43bbf6b0b44b0fba7f779ff979f84b681fbb)|1,212|正式清單同路徑 Git blobs|
|[R3 正式處置](https://github.com/mattlin715/life-os/commit/5df116fc8327c184bed057ba0ac54c45d7a5d751)|17|核對公開 tar.gz 雜湊，只讀指定 archive、兩份 receipt 與 disposition 成員，不展開整份 archive|
|[Pilot](https://github.com/mattlin715/life-os/commit/0526b2e7fc876c0dd0f5fd9ac09acb5d297b2467)|9|publication.json 指定的檔案|
|Android A 原正式快照|5|android-a-stage-20261202/official-final 中的 mission、decision、plan、product review、sprint report|
|Pilot 25|3|報告、state、events|

先核對完整清單 SHA-256 及每個 blob，再於新目錄建原分支、復原原 HEAD 及其 index tree，逐檔以獨立新檔寫入。Git 使用完整歷史，正式 HEAD 為 `0e8e464c2a6057ec557f315571f3e9e0c80f550f`。以 git fsck、157 個 commit 及 2,871 個可達 Git 物件的排序 ID 清單 SHA-256 `a87ec256d8350ad5a1070ddba7a04c83cde5350fff3cd4047dae5a12f64ed066` 核對公開來源與原正式 Git 歷史。未傳輸私有 base.bundle 或工作樹。

檢查 Git 完整性、檔案清單、未 staged、單連結、實體路徑、1,246 個不重複身分、逐檔 bytes、完整工作樹 JSON 與 gzip、正式 repositorySnapshot 的 HEAD／branch／digest，以及 state 與末事件雜湊。保留原始檔案換行。gzip 只在比較傳輸格式時將 OS header 位元組設為原 Linux 值，未壓縮 JSON 另核對 `253f53c3d845418dd6cfeb51832813eb90c2002d401f4f18bfacdb1f6f1a8a09`。原 gzip SHA-256 為 `be308f494cbc923c432fc885285e9c5e3390e292cb102b2631f2efac3294b631`。

## 執行及費用

- [倉庫資訊](repo.json) 與 Actions event 應為 public。GitHub 官方 [標準 Windows 2022 x64 runner 表](https://github.com/github/docs/blob/92b5c4d58ad626ce9babb7aef4e37f687f76f1ca/data/reusables/actions/supported-github-runners.md)、[免費條件](https://github.com/github/docs/blob/92b5c4d58ad626ce9babb7aef4e37f687f76f1ca/data/reusables/billing/compute-allowance-model.md)、[工作日誌與儲存計費](https://github.com/github/docs/blob/92b5c4d58ad626ce9babb7aef4e37f687f76f1ca/content/billing/concepts/product-billing/github-actions.md) 為依據。標準 runner 在公開倉庫免計算費，工作日誌不占 artifact 計費額度。無快取、無付費映像、無上傳 Actions artifact，無新增帳戶權限。未讀取個人帳單。
- 直接存取 docs.github.com 和 Actions permissions 管理端點均曾收到 HTTP 403。改讀官方 github/docs 原始文件及實際 run。未改變政策。原有 check.yml 僅處理 master／develop push 和 PR，未修改。
- [執行設定](../../../.github/workflows/windows-canonical-cloud.yml) 僅限指定 public 倉庫、專用分支、attempt.txt 變更、push、首次 attempt。75 分鐘上限，contents: read，不引用外部 Action 或 secret。工具與鏡像隔離。各次失敗獨立留存。原命令為 `powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\verify.ps1`。
- [移交工具](../../../windows-cloud) 以原始二進位串流捕捉 stdout、stderr，透過可逆 gzip/base64 及分段編號回傳 job log。檢查唯一執行記號、完整性、兩個串流大小及 SHA-256。job 成敗、canonical exit、結束後來源檢查分開判定。執行前即中止時沒有 canonical exit。Linux 僅測重建及移交，沒有抵算 Windows。

## 正式修訂的來源延伸

每次都重建並驗證原始 25 來源，再逐步套用固定 Git blob。每組差異須剛好四份，檔案清單相同，事件需保留完整前綴。每次均要求完整的原命令與驗證前後同樣的逐檔核對。原 25 的雜湊只適用於原版本。

|validation|新增的工程差異及其正式快照|工作樹 digest|
|---|---|---|
|25|[已接受 Pilot](https://github.com/mattlin715/life-os/commit/0526b2e7fc876c0dd0f5fd9ac09acb5d297b2467)|`a26cc26c04bbb894f2194e2aea4590608a36b17fce85373be2fb09900a10889d`|
|30|[合成程序終止測試、報告、state、events](https://github.com/mattlin715/life-os/commit/31a81aecf1df770a037eb8ee777ea3b961242889) · [清單](../../../windows-cloud/validation30.json)|`2be7278a2f4f91ddc4bd5d4d32ea592456664ee131fa2ba345f0dd2986fcc2e0`|
|34|[Tauri 生成能力清單、報告、state、events](https://github.com/mattlin715/life-os/commit/1fefb9d16b35f58cb885c2d9c854b1dea672d349) · [清單](../../../windows-cloud/validation34.json)|`a0d535f01c3cd201e604ad86c420ff29237cb0c49ae1201b89a8c1d9a0d27679`|

兩次修訂均使用既有 revision_required → implementation → record-artifact → validation。原 workflow 引擎、驗證腳本、產品、權限宣告、CI check.yml 及 lockfiles 維持既有內容。實際可執行程式的改動限合成測試與本次隔離移交工具。
