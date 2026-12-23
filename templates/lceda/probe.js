// 探针: 确认客户端环境/版本/工程。用法:
//   S=$(lceda-pro open --headless true | 解析 value.sessionId)
//   lceda-pro invoke --session $S --code-file templates/lceda/probe.js
// 注意: API 签名以 `lceda-pro doc api --class-name <类>` 现查为准, 不要凭记忆猜。
return {
  isClient: eda.sys_Environment.isClient(),
  halfOffline: eda.sys_Environment.isHalfOfflineMode(),
  version: eda.sys_Environment.getEditorCurrentVersion(),
  project: await eda.dmt_Project.getCurrentProjectInfo(),
};
