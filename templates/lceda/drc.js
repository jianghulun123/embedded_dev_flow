// 原理图 DRC(ERC 等价物) + PCB DRC, 结果以 JSON 返回供门禁判定。
// 前置: 目标文档已 openDocument 并 waitForDocumentReady。
// 签名以 `lceda-pro doc api --class-name SCH_Drc` / `PCB_Drc` 现查为准。
await eda.sch_Document.waitForAllDocsConsistent({ timeoutMs: 60000 });
const schPassed = await eda.sch_Drc.check(true, false, false);
const pcbPassed = await eda.pcb_Drc.check(true, false, false);
return { schDrcPassed: schPassed, pcbDrcPassed: pcbPassed };
