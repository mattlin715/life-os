from pathlib import Path
import json,hashlib,subprocess,os,datetime,re,shutil
ROOT=Path('/workspace/r3-governance-source'); OUT=Path('/workspace/a-android-stage-20261202'); W=ROOT/'.ai/workflow'
assert not (OUT/'linux-milestone-originals').exists(), 'Do not overwrite original evidence'
now=datetime.datetime.now(datetime.timezone.utc).isoformat()
state=json.loads((W/'WORKFLOW_STATE.json').read_bytes());assert (state['status'],state['state_revision'])==('validation',9)
old=OUT/'linux-milestone-originals';old.mkdir()
for p in W.iterdir():
 if p.is_file():shutil.copyfile(p,old/p.name)
manifest={str(p.relative_to(old)):hashlib.sha256(p.read_bytes()).hexdigest() for p in old.iterdir() if p.is_file()}
(OUT/'LINUX_ORIGINAL_HASHES.json').write_text(json.dumps(manifest,indent=2)+'\n')
old_all=json.loads(Path('/workspace/a-f1-linux-host-acceptance-20261201/steps/enter-validation/after/ALL_HASHES.json').read_bytes())
assert all((ROOT/p).is_file() and hashlib.sha256((ROOT/p).read_bytes()).hexdigest()==h for p,h in old_all.items())
(OUT/'PREEXISTING_HASHES.json').write_text(json.dumps(old_all,indent=2)+'\n')
AUTH='''# Founder authorization — exact chat text supplied in this session

## Execution authorization, before the two verbatim corrections were supplied

我核定「Android A 階段草案 r1」，並納入 reviewer 本次提供的兩段 terminal 結案修正文句；以下流程登記、實作／環境、候選發布及條件式裝置操作授權，均以此修正版為準。P0 在既有信任模型內通過後，可依計畫續作；停止條件成立時僅停止受影響路徑，不自行擴張權限。

下一輪 prompt：
將 reviewer 的兩段結案修正文句納入 r1，其他產品範圍及官方操作順序維持。正式文件須補齊既有模板必填欄位，保存舊 Linux milestone 原件。
收到 Founder 對修正版及執行範圍的明確核定後，依授權完成官方登記並執行 P0 起的工程工作；在既有模型內通過各階段後自行續作，不新增例行批准。遇到明定停止條件，保全證據並集中回報。
尚未取得核定前維持只讀、validation／sequence 9。裝置或 APK 上傳目的地未具體成立時，不執行相應操作；不把它們描述為全部 native／UI 工作的前置。

## Missing corrections supplied verbatim, and continuation instruction

以下是 reviewer 提供的兩段**修正原文**，請直接納入已獲授權的修正版計畫：

> **terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。

> **結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。

**給工程 session 的下一輪 prompt：**

> 補件即為以上兩段 reviewer 原文。請納入正式文件，依已取得的修正版執行授權續作，先完成必要官方登記，再從 P0 開始。P0 通過前不得假定重啟准入成立；通過後依授權計畫續行，不新增例行批准。保留原停止條件、證據與交付界線。
'''
(OUT/'AUTHORIZATION.md').write_text(AUTH)
T1='**terminal 結案：**僅對已核對的 terminal receipt，經使用者明確確認後結案。結案後查詢可為 not_found；不得以該 op_id 重送原 mutation，但不禁止使用新 handle 發起合法的新操作。'
T2='**結案失敗／回覆遺失：**區分結案刪除尚未提交、已提交但回覆遺失，以及結果不明。確證未提交時保留 receipt；已提交時允許查得 not_found，但不能據此推定原業務未保存、重建 receipt 或重送業務。結果不明時顯示「結案待確認」並依契約查回，不先宣稱結案成功。產品保存結果與 receipt 結案結果分開呈現。'
COMMON='沿用 A1–A4、Exact02、限定 R1；不重開產品設計。候選基準 82e8b46765042856818f84db20437b0c6af8460d；正式 HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f。'
HISTORY='已接受 Linux milestone 原件逐檔保存於本輪 linux-milestone-originals/，hashes 見 LINUX_ORIGINAL_HASHES.json；固定接受／操作證據 20580b827c5a71fcd118ec6ac656de6eeeeb7b67。R3 disposition 證據 5df116fc8327c184bed057ba0ac54c45d7a5d751；archive／治理 receipts／歷史驗證不改。證據 branch 的 R3 控制面不是正式活動狀態，不重做 start／取消／archive。'
LIMITS='Windows canonical、Android OS/VFS／裝置、跨平台斷電耐久性未驗；原 unknown-journal recovery not_run 與新 journal 結果分列；A 專屬問答 adapter 欠項保留。Linux PASS 不抵算 Android 或 Windows。'
PRIMARY='docs/00_Constitution.md（We Build Mirrors, Not Oracles）；docs/03_Principles.md（agency／明確操作）；docs/06_Memory.md（本人紀錄與系統產物分界）；docs/Reflection.md（理解可修訂而非身份定論）；docs/09_AI.md；docs/10_Privacy.md。定義路由 docs/00_Index.md，不修改 primary definitions。'
ADR='ADR-0007／ADR-0011 的 provenance／lifecycle 邊界、ADR-0012 的 Android 私有儲存身分；ADR-0013 仍 Proposed，ANDROID-M3-GEMINI-R3-TYPED-MODEL-SCHEMA 仍未解；不接受 ADR 或帶入受限 R3 能力。'
NON='不含真實資料／遷移／production、真實模型或金鑰、B/C、跨理解來源、匯出／同步、搜尋／提醒擴充、M2-D／036、治理工具修改、ADR 接受、merge／release。APK 上傳目的地及具名裝置尚未成立，相應操作不執行；不阻擋其他已授權 native／UI 工作。'
STOP='只停止受影響路徑並保全：來源／sequence／hash 漂移、pending／preparing／單 writer 衝突；需要新增信任 sidecar／第二 DB、放寬信任模型或 R1、手工 journal 修復；無法維持同 connection 唯一 Tx E／完整 verifier／鎖及關閉順序；指定工具不可得或需更新基礎依賴／lockfiles／CI／verifier；產品語意、能力或上位決策變更。其他不依賴阻擋的範圍可續作，不自行擴權。'
AC='''1. 固定獨立 Android A 身分 com.lifeos.review.v15.a、feature android-v15-understanding-a、capability v15-understanding-a、schema 15001；只建 fresh synthetic。
2. 可操作片刻 → 自寫理解 → 修訂 → 後來片刻 → 正常重開讀回。理解 author=user；follow-up 原子建立片刻及連結，不暗改 head／refs。
3. 首版有效 start、後續無 start／全 removed 可修訂；1–32 精確來源，removed 計入總數；0／33 拒絕、ordinal 完整。CAS／handle／op_id 拒絕沿用。
4. 刪除影響預覽及 stale 再確認；刪來源清系統指標而保留本人理解；刪理解所有版本／links／結果識別，不刪片刻。
5. Tx P 僅非正文 pending；單一 Tx E 全業務原子；查回一致才顯示已存；unknown 不 replay，not_found 不推定未保存。
6. receipt 最多64未結案、最多1 pending；滿額拒絕新 metadata／業務，明確結清已知 terminal 後才恢復容量；無 TTL 或自動覆蓋。
7. P0 先證重啟准入；P1 native ARM64 非 test 編譯後再接 IPC／UI。每平台有自己的實際證據，不以編譯代實機。
8. '''+T1+'\n9. '+T2
P0='''P0 重啟准入：先寫跨新程序回歸，不沿用初始化程序 RAM 的 SyntheticProfile／identities。原生固定 app 身分／私有信任根、bounded 非 SQLite receipt/header/檔案檢查、既有 OS 鎖與重驗、完整 S3；同 UID 任意／root／非合作替換仍在既有信任模型外，不宣稱抗該威脅。不以 renderer path、可複製 receipt 或新增 marker 作信任來源。先證 clean restart，再依限定 R1 證 journal 分流；無法成立則保全該路徑，不假定 P0 pass。Android 平台特有根／SELinux／VFS 證據未有裝置時仍 not_run。'''
STAGES=P0+'''

P1 Android native：最小擴展 test-only cfg／私有 VerifiedCore 接線、固定 A feature 與 Android entry；Tokio 現為 dev dependency，評估既有 runtime 或接線已鎖定 Tokio，無升版／lock 更新。ARM64 cargo check/build 必須是真正 non-test target，無 default desktop／Pilot/online 混入。

P2 IPC：A 專用 typed DTO／固定 commands／native 時鐘亂數及 app_data_dir。沒有通用 SQL／路徑／provider/key API。保留 F1 每次開庫前檢查、F2 exact effect 查回與 RAM proof、不 replay、F3 及 source count。測試 hook 不發布進正式 handler。

P3 UI：A 專用 Vite/React entry、片刻／理解列表／編輯、精確來源、follow-up、刪除預覽／stale、保存結果；不載入 desktop 或 Pilot 的 storage/provider 表面。草稿僅程序內，不做 durable recovery。前端與 native 重複驗輸入，各自保留正式拒絕語意。

P4 receipt／生命週期：依兩段 reviewer 原文獨立呈現業務保存與結案結果；pending 只在排他、舊 writer／在途交易排除與 S3 後按契約 resolve，不是純 status 偷寫。64/65及一 pending、ACK失敗/遺失、terminal後新handle合法新操作；背景／返回／Activity重建／程序終止／async cancel／SQLx close與OS鎖涵蓋所有連線。

P5 APK：A 專用 config/capability/package/JNI/離線 assets，隔離生成／建包；不覆寫M2C/Pilot。檢查真實合併manifest/handler、app ID、ARM64 library、embedded assets、簽章與不預期能力。允許隔離review簽章，不用production keys；私鑰不進Git。目的地未指定只保存本地APK，不上傳。

P6 裝置：具名遠端ARM64實體裝置及ADB／畫面／logs／安裝授權實際成立後才操作；完整旅程、刪除、receipt、正常重開及受控中斷。Pixel7／Zenfone10分台，先一台不代宣兩台，無裝置明列not_run。'''
TEST='''P0先增加能暴露新程序無profile capability的回歸及S0零開庫／保全負例；P1 native ARM64 compile與feature互斥。P2/P3/P4映射 A-X01～10；W-01～04保留唯一Tx E／v5等價及交叉拒絕；R-01～07平台分列。A-X04：同一有效 handle、相同輸入的並發提交共享進度／結果，僅產生一次 effect；同 handle 異輸入、失效或舊程序 handle、以 op_id 重送 mutation，以及 stale CAS，分別按契約拒絕。W-04：建立 A 前，先通過 v5 抽取等價性及適用 caller 回歸；建立 A 契約後，再完成 A／v5 交叉拒絕，才能宣稱完整 W-04 通過。
只重跑差異影響的A host／v5 caller／IPC／UI，不重跑已結案治理／原型走讀／整輪基線來充數。每次保存完整argv/cwd/env/版本、命中、exit、raw logs/hash及前後source hashes；零命中不算PASS、重複執行不算獨立案例。
receipt必要案例：64可保留、65拒絕且無新增metadata/業務、結清一terminal才可新操作；pending/unknown/in_progress不可結案；確證未提交與已提交ACK遺失分流、not_found不推未存；新handle合法新操作不可誤禁。'''
ENV='''Linux x86_64既有native環境優先；Rust/Cargo1.96.1、Node24.18.0、pnpm11.10.0；既有lockfiles。Android ARM64 target；完整固定JDK21、SDK36、build-tools36.0.0、NDK30.0.16248370、Gradle8.14.3、AGP8.11.0、Kotlin1.9.25為既有建包依據；實際發行版／版本先核對保存，不浮動stable或更換基礎框架。指定版本不可得或需超範圍則停該路徑。現有runtime不是完整JDK，SDK/NDK/裝置可用性尚未證實。'''
def doc(template,status,sections,role):
 text=(ROOT/'.ai/templates'/template).read_text();header=text.split('\n## ',1)[0]
 header=re.sub(r'^Status:.*$',f'Status: {status}',header,flags=re.M)
 header=header.replace('- Sprint ID: required',f'- Sprint ID: {state["sprint_id"]}')
 for field in ['Repository HEAD reviewed','Repository HEAD implemented']:header=header.replace(f'- {field}: required',f'- {field}: {state["repository_head"]}')
 for field in ['Working-tree digest reviewed','Working-tree digest implemented']:header=header.replace(f'- {field}: required',f'- {field}: {state["working_tree_digest"]} (pre-Android source; mutable workflow files excluded)')
 header=header.replace('- Created at: required',f'- Created at: {now}').replace('- Updated at: required',f'- Updated at: {now}')
 headings=re.findall(r'^## (.+)$',text,re.M);assert set(headings)==set(sections),(set(headings)-set(sections),set(sections)-set(headings))
 return header.rstrip()+'\n\n'+'\n\n'.join('## '+h+'\n\n'+sections[h] for h in headings)+'\n'
pr={
'Mission Interpretation':COMMON+' 同一mission新增Android階段，完成獨立離線合成候選，不宣稱全A／v15完成。',
'Problem Statement':'Linux test-only host目前無正式Android/UI/IPC/重啟入口；不是可在裝置操作的App。',
'User Value':'本人可記片刻、自寫理解、修訂、建立後來片刻並重開讀回；保存與刪除及結案的真實結果可理解。',
'Relevant Primary Definitions':PRIMARY,'Relevant ADRs':ADR,
'Current Implementation Context':COMMON+' 既有Linux已接受、F1–F3與數量缺口已關閉；Android r1已由Founder核定並補齊reviewer兩段原文，尚未實作或平台驗證。',
'In Scope':AC,'Out Of Scope':NON,'Product Constraints':COMMON+' '+T1+'\n\n'+T2,
'Evidence And Provenance Constraints':'author=user、精確source/revision，不將理解當事實／Evidence；每平台分列。'+LIMITS,
'Historical Context Constraints':HISTORY,
'Consent Constraints':'僅合成、無網路／真實模型／資料；保存／刪除／terminal結案皆明確操作，未操作不當同意。',
'AI-Role Constraints':'不呼叫模型、不新增AI artifacts或身份判斷；本人理解不依賴AI。',
'Privacy Constraints':'receipt不含正文、正文digest、來源集合或replay input；刪除同交易scrub。無backup/restore/transfer，不留下可復原來源內容。',
'User-Agency Constraints':T1+'\n\n'+T2+'\n\n草稿僅程序內；stale重新確認，不自動重送／重綁／改為別種保存。',
'Acceptance Criteria':AC,
'Risks':'重啟信任、Android paths/locks/VFS/SQLx取消與關閉、真實APK權限均需獨立證明；P0不預設成立。'+LIMITS,
'Open Questions':'產品方向無新增待決。執行條件：具名裝置與APK上傳目的地尚缺，相應操作不執行；P0技術結論待測。',
'Human Decision Required':'範圍修訂決策 A-ANDROID-SCOPE-20261202 已由Founder明確核定；本次先以官方human_decision_required/resolve-decision登記真實回覆。未新增產品設計決策。',
'Recommendation':'依已核定r1及兩段修正通過限定產品邊界；P0至P6順序，按停止條件保全，不將本產品邊界核准當成果接受。',
'Review Status':'pending；本版依Founder直接核定及reviewer原文補件完成，正式登記approved另依既定官方順序；不冒稱另一session已審程式。'}
ep={
'Approved Product Boundary':COMMON+' Android產品範圍由Founder核定；新PRODUCT_REVIEW先pending再按實際核准登記approved，舊host approved不能沿用。\n\n'+AC,
'Existing Implementation Understanding':'a_f1_host.rs為migration私有Linux test模組；VerifiedCore橋亦test-only；Tokio dev dependency；SyntheticProfile identities為RAM，無重啟入口。Tx/receipts/schema可沿用，必須保持完整獨立驗證。',
'Affected Modules':'src-tauri/src/a_f1_host.rs、a_f1_transactions.rs、a_f1_host_tests.rs；schema_v5_migration.rs／schema_v5_experience_write.rs私有接線；lib.rs、擬新增android_v15_a.rs；Cargo.toml必要feature/runtime接線；src/main.tsx、vite.config.ts、擬新增src/android-v15-a/；A專用Tauri/capability/隔離Android建包設定、scripts/及必要測試/文件。schema_a_f1.sql契約不變，CI/verifier/lockfiles/工具鏈檔不改。',
'Proposed Design':STAGES+'\n\n'+ENV,
'Alternatives Considered':'拒絕僅移除cfg、沿用M2C writer後補link、renderer路徑／receipt自授權、新信任sidecar、純Web模擬當Android證據、等待Windows才做所有Android工作。採native窄化接線、同Tx、先P0/P1再UI。',
'Data Lifecycle Impact':'fresh synthetic限定；理解版本鏈、exact refs、removed與followup、刪除清理不變；草稿程序內。\n\n'+T1+'\n\n'+T2,
'SQLite Or Migration Impact':'無遷移；v5/15001交叉拒絕。Tx P非正文、唯一Tx E；R1只限既有信任模型/S0-S3，engine可能改原件後拒絕，保存實際bytes。無pragma放寬、sidecar/第二DB/手清journal。',
'Provenance Impact':'不改author/source/revision/CAS/link語意；receipt無正文/digest/input，F2 exact proof僅RAM，不持久化replay。',
'Historical Context Impact':HISTORY,
'Consent Impact':'無新同意政策；合成操作明確確認，terminal結案與業務保存分開呈現。',
'Provider Transmission Impact':'none：A離線feature無provider/key/network命令，不載入Pilot online；實際APK與handler另驗。',
'Import And Export Impact':'none：無import、backup/restore/transfer或理解export，無真實資料。',
'Test Strategy':TEST,
'Repository Verification Strategy':'正式canonical仍為 powershell -NoProfile -ExecutionPolicy Bypass -File .\\scripts\\verify.ps1；Windows未可用保持not_run，不作Android技術前置，不記Linux/Android為repository_verify passed。新差異各平台證據獨立，未來理論審閱/completed gate不變。',
'Manual UI Verification':'Owner=Founder指定的裝置操作者／工程實際觀察者，證據明分代報與直接操作。無具名可用裝置則Android not_run；瀏覽器UI不替代APK操作。不得套用Windows專用scoped manual登記為Android。',
'Rollback Or Recovery Strategy':'只用新合成fixtures，拒絕/未知保全原件；不手改state/events、不重跑結果不明命令、不重放業務、刪journal、pm clear或拷回舊DB求PASS。官方操作逐步保存before/after/argv/exits/hashes；環境及build局部隔離。'+STOP,
'Documentation Impact':'本輪正式mission/Product Review/Engineering Plan/Report、範圍決策、必要Android架構/runbook/測例映射與證據索引；immutable originals、舊logs/報告/接受原文不覆寫。',
'ADR Impact':'無新ADR是本方案判斷，因沿用既定契約與語意；若實際需改信任/高位決策則停止提案，不接受ADR。'+ADR,
'Risk Level':'high：持久資料准入、交易/結案及Android程序中斷具未知；fresh synthetic與分段證據限制影響，不宣稱production安全。',
'Escalation Decision':STOP+'\n\n本版Status pending直到按Founder修正版核准正式登記；本次執行授權已明確取得，非缺裝置即停全部工程。'}
report={h:'Android階段尚未開始，待官方登記及P0；Linux已接受原件與證據保留。' for h in re.findall(r'^## (.+)$',(ROOT/'.ai/templates/engineering-report.template.md').read_text(),re.M)}
report.update({'Implementation Summary':COMMON+' Android新增階段尚未實作；Linux milestone獨立保留。','Existing System Areas Inspected':ep['Affected Modules'],'Files Added':'none（Android產品尚未開始；本輪正式workflow artifacts另記實際差異）。','Files Modified':'僅本輪scope/正式artifacts按官方入口登記；產品尚未改。','Files Deleted':'none。','Tests Added':'none。','Tests Executed':'none（本階段尚未執行）。','Verification Results':LIMITS+' repository_verify/manual_ui均not_run。','Manual Verification Required':ep['Manual UI Verification'],'Documentation Updates':'本輪scope/正式文件及操作證據；舊原件保存。','ADR Impact':ADR,'Deviations From Plan':'none；按官方順序先登記再P0。','Known Limitations':LIMITS,'Remaining Risks':STOP,'Git State':'正式checkout HEAD 0e8e464c2a6057ec557f315571f3e9e0c80f550f，branch codex/r3-gov-01-governance-candidate；保留既有dirty delta/index，發布用獨立checkout。','Engineer Completion Status':'pending；Android尚未交付；不改寫已接受Linux里程碑。'})
dec={h:'本次同mission增列Android階段之限定範圍決策，不改資料契約或R3 gate。' for h in re.findall(r'^## (.+)$',(ROOT/'.ai/templates/decision-required.template.md').read_text(),re.M)}
dec.update({'Decision ID':'A-ANDROID-SCOPE-20261202','Sprint ID':state['sprint_id'],'Decision Summary':COMMON+' 同mission保留Linux milestone並增列Android P0-P6。','Why Automation Stopped':'舊approved僅host範圍；現有phase validation9不能直接寫Android產品，必須正式登記已取得的Founder新範圍授權。','Relevant Constitution Clauses':PRIMARY,'Relevant Primary Definitions':PRIMARY,'Relevant ADRs':ADR,'Available Options':'A：同mission修訂範圍，經human decision回product_review/engineering_planning；B：維持host validation待Windows及收尾後另開mission。Founder已選A，保留原gate。','Benefits':'A可先進Android工程而不偽造Windows PASS；B有獨立mission但須等正式idle。','Risks':'A須明確撤下新範圍不適用的舊approved；B延後Android工程。P0技術前提均需證明。','Reversibility':'保留所有原件與事件前綴，未執行Android業務；若受阻保全，不取消或idle reset。','Data And Privacy Impact':NON,'Orchestrator Recommendation':'A，依Founder已明確核定，兩段reviewer原文一併納入。','Default Safe Action':'未能核對來源/授權/sequence時保全停止，不手改控制面。','Blocked Files Or Phases':'舊host scope之後的Android產品修改，直到新Product Review/Plan正式核准及implementation。','Exact Founder Response Needed':'本輪AUTHORIZATION.md已保存Founder實際核定及兩段補件；不需重複例行批准。','Resolution Status':'open','Exact Founder Response':'Required after resolution; populated by official resolve-decision from exact Founder message.','Selected Option And Authorized Scope':'Required after resolution; official selected option A and scope only.','Decided At And Evidence Reference':'Required after resolution; record actual registration time and local AUTHORIZATION.md evidence.','Resume Phase':'product_review'})
# The four resolution placeholders use the exact contract-permitted open-decision prefix.
for k in ['Exact Founder Response','Selected Option And Authorized Scope','Decided At And Evidence Reference']:
 dec[k]='Required after resolution; official resolve-decision will populate this section.'
prepared=OUT/'prepared';prepared.mkdir()
(prepared/'PRODUCT_REVIEW.md').write_text(doc('product-review.template.md','pending',pr,'chief_product_theorist'))
(prepared/'ENGINEERING_PLAN.md').write_text(doc('engineering-plan.template.md','pending',ep,'senior_product_engineer'))
(prepared/'ENGINEERING_REPORT.md').write_text(doc('engineering-report.template.md','pending',report,'senior_product_engineer'))
(prepared/'DECISION_REQUIRED.md').write_text(doc('decision-required.template.md','open',dec,'orchestrator'))
mission=f'''# Current Mission\n\nStatus: ready\n\n- Sprint ID: {state['sprint_id']}\n- Mission title: A-F1｜已接受Linux host里程碑與Android A合成候選\n- Origin: founder_request\n- Base branch: develop (metadata only)\n- Starting commit: 0e8e464c2a6057ec557f315571f3e9e0c80f550f\n- Accepted Linux source milestone: 82e8b46765042856818f84db20437b0c6af8460d\n- Background: {HISTORY}\n- Problem: Linux test-only host尚非Android App；新階段先證重啟准入及native編譯。\n- Intended outcome: 獨立離線合成Android A候選，片刻→自寫理解→修訂→後來片刻→重開讀回，含刪除預覽與receipt。\n- Initial scope: {COMMON} P0-P6依ENGINEERING_PLAN；兩段terminal修正原文如下。\n- Explicit non-scope: {NON}\n- Relevant Book Zero definitions: {PRIMARY}\n- Relevant ADRs: {ADR}\n- Relevant architecture documents: docs/architecture/01_Local_Evidence_Store.md; docs/architecture/24_Android_M2C_Offline_Synthetic_Daily_Reflection.md; docs/handoffs/v15-cloud-20261126/02_DECISION_LEDGER.md; originals/exact-design-02/01_CANDIDATE_AND_SCHEMA.md; 02_TRANSACTIONS_AND_RECOVERY.md; 03_VERIFICATION_AND_STOP.md; 04_SQLITE_RECOVERY_ADMISSION.md; 05_WRITER_EXTRACTION_PLAN.md.\n- Relevant code areas: {ep['Affected Modules']}\n- Constraints: {STOP}\n- Current owner: orchestrator; phase is authoritative in WORKFLOW_STATE.json, not this historical metadata.\n- Created at: {state['created_at']}\n- Updated at: {now}\n\n## Accepted milestone and current authority\n\n{HISTORY}\n\nFounder授權原文及補件保存於本輪 AUTHORIZATION.md；本ready僅表示mission記錄完整。新Product Review/Plan必須依官方順序重新登記，不沿用舊approved。\n\n## Reviewer corrections (verbatim)\n\n{T1}\n\n{T2}\n\n## Platform and remaining items\n\n{LIMITS}\n'''
(prepared/'CURRENT_MISSION.md').write_text(mission)
for p in prepared.iterdir():
 t=p.read_text();assert '[required]' not in t.lower()
 if p.name!='DECISION_REQUIRED.md':assert not re.search(r'^Required(?:[\s.,;:]|$)',t,re.M),p
print(json.dumps({'prepared':str(prepared),'original_files':len(manifest),'control_plane_mutations':0,'founder_authorization':str(OUT/'AUTHORIZATION.md')},ensure_ascii=False))
