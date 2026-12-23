# 嘉立创EDA专业版 CLI 双轨后端（lceda-pro）

官方内置 CLI（桌面客户端 V4.1.70+，在线/浏览器版不支持）：模型直接在嘉立创里画原理图与 PCB，导出网表/BOM/Gerber 后在外部做仿真与门禁。官方文档：https://prodocs.lceda.cn/cn/api/guide/cli.html ，面向 AI 的执行规范：https://prodocs.lceda.cn/docs/cli-for-ai.md —— 动手前先读后者，API 签名用 `lceda-pro doc api` 现查，**不要凭记忆猜**。

## 双轨定位

| | 轨 A：KiCad + SKiDL | 轨 B：嘉立创EDA专业版 CLI |
|---|---|---|
| 事实源 | circuit.py + pinmap.json | .eprj3 工程 + pinmap.json |
| 原理图 | SKiDL 代码生成 | invoke JS 调扩展 API 绘制（Source 类优先） |
| PCB | 脚本放置 + FreeRouting | API 放置 + 内置极速自动布线 |
| 检查 | ERC/DRC（kicad-cli） | SCH_Drc / PCB_Drc（API） |
| 器件库 | easyeda2kicad 拉 LCSC | 原生立创库，选型即库存 |
| 仿真 | 外部 Wokwi/ngspice | **同样外部**：导出网表/BOM 后走同一套仿真与 flow-check |

两轨共用：pinmap.json、固件、Wokwi/ngspice 仿真、flow-check 门禁、人工门禁。选轨标准：要嘉立创贴片一站式/立创库器件齐全选 B；要全离线/CI 无头/文件可 diff 选 A。同一块板只许一轨为事实源，另一轨只做导出核对，禁止双写。

## 会话纪律（官方规则，违反会泄漏窗口或毁用户工程）

```bash
lceda-pro doctor                                  # 探测端点/连接状态
lceda-pro open --path <工程.eprj3> --headless true # 返回 sessionId
lceda-pro invoke --session $S --code-file step.js --timeout 300000
lceda-pro session close --session $S --destroy     # 自己开的会话必须 destroy
```

- 每次调用查顶层 `ok`；invoke 的 `ok:true` 只表示 JS 跑完，业务结果看 `value`。
- 长代码用 `--code-file`（Windows 命令行约 32KB 上限），不用 `--code` 拼大段。
- 批量 open 每次都 `--destroy`，否则泄漏完整编辑器窗口；**绝不关闭用户自己打开的会话**（可能有未保存编辑）。
- PowerShell 捕获不到 lceda-pro 标准输出，用 bash/Git Bash 或 `| Out-String`。
- MCP 模式可选：`lceda-pro --mcp stdio`；http 模式必须设 token 且默认只绑 127.0.0.1。

## 绘制要点

- API 类名前缀：`DMT_` 工程/文档树、`SCH_` 原理图、`PCB_` PCB、`LIB_` 器件库、`SYS_` 系统；实例名把前缀小写（`PCB_Drc` → `eda.pcb_Drc`）。枚举用全局名（`EPCB_LayerId`）。
- 批量读写优先 **Source 类**（`SCH_Source*`/`PCB_Source*`，按 ID 操作工程数据、无需开文档、快）；文档层图元类依赖渲染，先 `openDocument` + `waitForDocumentReady`。
- 坐标单位：原理图 10mil、PCB mil；导线端点必须与引脚坐标完全一致，引脚坐标用 `getAllPinsByPrimitiveId()` 读，不许推算。
- 器件分批 invoke，每批 20–25 个；放置遵循 create → 读属性快照 → modify 一次成型。
- 异步写入要等：读磁盘文件前 `waitForPersistReady`，读网表/DRC/渲染前 `waitForAllDocsConsistent`，不用固定 sleep。
- 自动布线用极速引擎 `startAutoRouting({optimization: 2})`，轮询 `getAutoJobStatus`，只有 completed 才提交几何；模板 `templates/lceda/autoroute.js`。
- 不要直接读写 .eprj3 文件与编辑器并发（双向同步会冲突损坏工程）；要生成文件先用 API 建骨架。

## 外部仿真桥接（轨 B 的出口门禁）

绘制完成后导出三件套到项目目录（模板 `templates/lceda/export_bridge.js`），外部流程与轨 A 汇合：

1. **网表** `getNetlistFile(name, 'Protel2')` → `flow-check netlist board.net pinmap.json` 对账引脚分配；
2. **BOM** `getBomFile('BOM','csv')`（实际 TSV，Supplier Part 即 LCSC 编号）→ `flow-check bom bom.csv`；
3. **截图** `getPngFile` / 渲染区图像 → 人工门禁审查材料；Gerber/坐标/IPC-2581/ODB++ 由 `PCB_ManufactureData` 导出（签名 doc api 现查）。
4. 固件/Wokwi/ngspice 仿真照常：pinmap.json 仍是引脚事实源，diagram.json 由 gen-pins 生成，不依赖 EDA 轨。

## 降级

lceda-pro 缺失只关闭轨 B，不影响轨 A 的 route 判定；报告里写明用的是哪轨、哪轨未验。客户端版本 < V4.1.70 无 CLI，先升级再谈轨 B。
