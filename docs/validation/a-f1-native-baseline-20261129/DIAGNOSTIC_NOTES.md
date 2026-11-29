# 診斷失敗及更正

1. `native-environment-preflight` exit 2：OS、工具及五項 pkg-config metadata 已輸出成功，但 dpkg-query 格式字串使用 double quotes，導致 shell 對 `${binary:Package}` 報 `sh: 1: Bad substitution`。完整原始 log／command JSON 保留，沒有覆寫。
2. `native-environment-preflight-corrected` 移除自訂 format，使用 dpkg-query 原有 `-W` 輸出；exit 0。這是盤點命令更正，不是來源或測試修正。
3. writer 完成後曾讀取已自動移除的臨時容器 `trusting_napier`：`docker top trusting_napier -o pid,etime,comm` 回 exit 1，工具輸出為 `Error response from daemon: No such container: trusting_napier`。此處轉錄既有工具回應；沒有為它補造一份原始 shell log。這不是 writer 失敗，也沒有重跑 writer。
4. 模型端工具顯示部分長輸出時有截斷；保存於 logs/ 的 subprocess stdout/stderr 原始檔未截斷。命中統計取完整 log，不取顯示尾段。
