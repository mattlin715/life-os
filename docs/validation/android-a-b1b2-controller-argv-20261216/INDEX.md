# B1+B2 控制器修正版

[報告](REPORT.md) · [實際測試／版本綁定](RESULTS.json) · [裝置觀察轉錄與缺件](USER_OBSERVATION_TRANSCRIBED.md) · [保全](PRESERVATION.json) · [原始差異](SOURCE.diff) · [來源 hashes](SOURCE_HASHES.json)

[修正版控制器](../../../tests/android-a-platform/windows/Run-B1B2.ps1) SHA-256：`a66d21b8984dc7f180b4c0de214ee906de69b69f48aea853d2f2f42af5eb9060`。

- [Red原件](argv/red/)／[命令與exit1](red.command.json)：原本合法Windows路徑被錯拒，9/12。
- [Green原件](argv/green/)／[命令與exit0](green.command.json)：12/12，包含真正native argv echo逐參數比對與變更檔案拒絕。
- [完整控制器結果](full-controller-RESULTS.json)／[原始輸出](full-controller/)／[命令與exit0](full-controller.command.json)：9/9，包含一次模擬 install exit23後保全停止、不啟動instrumentation、不重試。
- 全部為沿用 Linux PowerShell7.4.13 的 inert echo／mock；Windows canonical及Android補證仍未驗。

本次沒有更新先前報告或重建APK。仍用先前已下載的 [Proof r5 + runner r7／hashes](../android-a-b1b2-20261216/APK_BINDING.json)，與 [原來源綁定](https://github.com/mattlin715/life-os/blob/517419d338a55f1a5847b3552ebf36f0535f60f9/docs/validation/android-a-b1b2-20261216/INDEX.md)。新控制器與回歸有自己的 hashes；舊 commit 的原始控制器與失敗紀錄保持可回溯。

續接僅適用本次已知 pre-dispatch 失敗；完整前置與停止條件見報告。舊ZIP原bytes尚未收取。收到裝置新結果後保留舊ZIP一起分析，不能將本次Cloud綠燈抵算裝置PASS。
