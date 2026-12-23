# 社区开源 PCB Skill 精华提炼（2026-12-22 调研）

调研对象（均为公开仓库，方法论吸收、代码不复制；许可证以各仓库为准，多为 MIT）：

| Skill | 定位 | 取其精华 | 去其糟粕 |
|---|---|---|---|
| aklofas/kicad-happy（11 技能，2k★） | KiCad 设计审查套件 | datasheet 结构化提取+置信度标签、EMC 44 规则分类、子电路自动 SPICE testbench+Monte Carlo、电源树分析 | 11 技能全家桶与分销商 API 依赖过重，只吸收审查方法 |
| zhoushoujianwork/easyeda-agent | 嘉立创 typed actions | 电路块库（验证过的拓扑复用+网表对账）、Sheet→Zone→Group 三层布局、黄金网表逐脚比对、机械门禁五关 | 四件套同版本耦合（CLI+连接器+skill+客户端），我们用官方 lceda-pro CLI 替代 |
| daishuge/pcb-skill | 想法→可下单板 | 对抗性审查（重推数字不读数字）、先验工具再验结果、等待条件崩溃测试、性价比/好装配/免费打样三原则、价格 VERIFIED/ESTIMATE 标注 | 浏览器登录购物、自动批准 watcher——不碰账号与支付 |
| v0id-byte/easyeda-pro-claude-skill + lceda-pcb-automation | 网表验证纪律层 | netlist-first：改完必导出网表断言，不信画布；plan off-board→pre-check→commit→另一条路径验证；DRC 规则不动、原理图==PCB 网表 diff、独立 Gerber 检查 | computer-use GUI 兜底、第三方 MCP 桥（官方 CLI 已覆盖） |
| Asher0830/kicad-hybrid-designer | 确定性闭环引擎 | No-Guess Pin Rule、Spec Review Gate、4 铁律（ERC=0/连通100%/DRC=0/SI-EMC）、失败给带坐标 repair_suggestions、只读保护已有原理图 | 自研 A* 布线器与 6 层/BGA 宣称超出可验证范围，不吸收 |
| C29999/pcb-jlc-design | 嘉立创全流程（中文） | 引脚/电源预算先行、关键歧义先澄清不猜封装脚序、保存重开读回核对、交付缺项清单 | HTML 交互原理图生成器与本 skill 事实源重复 |
| ChengminLi/AI-PCB-layout | 功率电子布局 | 每步人工审批门、证据分级（CAD 检查/估算/仿真/实测）、换流环路与栅极环路先行、铜宽由最坏 RMS+温升推导 | 功率板专用流程不泛化到普通 MCU 板，只吸收证据分级 |
| claynicholson/copper kicad-design | MCP 驱动 KiCad | 整图一批次编辑再修 ERC 的循环、fab profile 概念（板厂能力档案） | 强依赖其 MCP 工具集 |
| IxTechCrypto/kicad-skills | KiCad 10 工作流 | 视觉反馈环：永不盲放盲布，渲染图必看；DRC 盲区意识（跨层通孔碰撞、天线 keepout） | 「零摩擦自动布线不许问用户」的指令与人工门禁冲突，拒绝 |
| easyeda 官方 api/format skill | 官方 API/格式 | doc api 现查签名、格式规范查询 | WebSocket 桥已被官方 CLI 取代 |
| Seahan1/hardware-agency-agents（64 技能） | 硬件角色库 | 按责任选审查视角（电源/EMC/验证/高速） | 角色扮演式技能堆叠，稀释门禁 |
| andre17-hsx kicad-scripted-pcb / fidelodok design_pcb | 脚本生成 KiCad | 一份器件表生成原理图+PCB、IPC-2221 线宽、泪滴、octilinear 布线意识；未连接网络按名报告 | 与 SKiDL 事实源重复、容器依赖 |

## 融入本 skill 的十条（已写入 SKILL.md 精华原则）

1. **Netlist-first**：任何原理图修改后导出网表断言，不信画布、不信 API 返回的 ok。
2. **No-Guess Pin**：引脚/封装/脚序只能来自 datasheet 或库读回，查不到就停下问，禁止凭记忆填。
3. **Spec Review Gate**：动手前硬约束/软约束分开列，凡「两个答案给出两块不同的板」的问题必须先问清（模板 `templates/design-brief.md`）。
4. **对抗性审查**：每段结束只读复核一遍，重推关键数字（电源预算、线宽、阻值）而不是读报告；终止条件先写明防死循环。
5. **先验工具**：几何/坐标变换先用已知不对称对象校准；检查器可能在测上一版文件——产物带时间戳/哈希核对。
6. **视觉反馈环**：放置布线后必渲染必看图，模型不维护千级坐标的心智模型。
7. **电路块复用**：成熟拓扑（CH340、ESP32 自动下载、降压、按键去抖）沉淀为块，复用时只重绑对外端口并网表对账（格式见 `templates/blocks/README.md`）。
8. **证据与置信度标注**：结论标 datasheet-backed / 计算 / 估算 / 实测；价格标 VERIFIED / ESTIMATE；审查发现带置信度与证据来源。
9. **三原则前置**：性价比（BOM 扣已有库存）、好装配（手焊可达、无底部端子封装困局）、免费打样包络（尺寸/层数从第一张草图就进包络）。
10. **独立验证路径**：Gerber 用独立解析核对（不只信导出工具自报）、原理图网表 == PCB 网表 diff、DRC 规则全程不动（放宽即 waiver）。

## 明确拒绝

自动下单/支付/购物车、自动批准权限卡、GUI computer-use 兜底画板、凭记忆猜 API 签名与引脚、放宽 DRC/ERC 过关、宣称 EMC/安规合规、单厂商锁死、把别人的整仓代码 vendoring 进来。

## 第二轮深挖（2026-12-22，三路并行，star/活跃已核实）

### 高 star 梯队
- earthtojake/text-to-cad 29k★（CAD 为主，PCB 是其一）：kicode 把 headless KiCad 打成包免装本体；skill 瘦、重活下沉 CLI。star 按领域归一化看，别被大仓数字误导。
- mixelpixx/KiCAD-MCP-Server 4,055★：JLCPCB 库带价库存、视觉快照；后继 Konnect 转闭源、21 个 on-demand toolset 解决工具注入烧 context。选型把「后继是否闭源」当风险项；SWIG pcbnew 是淘汰项（KiCad 11 移除）。
- atopile 4.2k★ / tscircuit 3.2k★：代码化设计路线，只借「编译器检查电路」思想不换事实源；tscircuit 有代表设计过不了 DRC/LVS 的实测。
- zhinkgit/embeddedskills 857★：台架闭环（构建×烧录调试正交组合）、统一 JSON 信封带 next_actions、配置解析顺序写死。补 P1 台架项的参照。
- salitronic/eda-agent 513★：design-lint 31 项工程常识审计、电路块参数契约、datasheet-first 纪律注入、Sch↔PCB 网表 crossref、SPICE readiness 分区（永不编造模型文件）。
- BackplaneWorks/kistack 457★：真人手写的 11 个短 skill，layout-placement 诚实标 experimental 未签核；Gerber 逐层渲染目检单列一步。
- hyl64/jlcmcp ~297★：设计健康评分 READY/NEEDS_WORK/POOR、逐网 IPC-2221 载流报告。
- Seeed-Studio/kicad-mcp-server 255★：定位克制（GUI 设计、MCP 分析验证）、锁文件拒绝写入、原理图生成设备树与硬件测试；无 LICENSE 只借方法。
- biosshot/easyeda-copilot 241★：checkpoint 事务体系最完整——改前全文档快照、失败自动回滚、已有铜默认保留为障碍显式 clear 才动、部分成功保留可检视修复。

### 新锐小而精（方法独有）
- sardonic-labs/fiducial 3★：**intent.csv 意图审计**——画图前从 datasheet 写 ref,pin,expected_net，ERC 全绿但晶振电容悬空被秒抓。「ERC/DRC 查规则，不查意图」→ 已做成 `flow-check intent`。
- staystrongluo-eng/lceda-layout-skill 164★（12 天新作）：渐进式加载省 token、7 条布线红线、**DRC 2 次熔断**（违规数连续两次不降即回滚上报防死循环）、几何评分补 DRC 盲区。
- easyeda/easyeda-cli-skill 官方 123★：每会话先跑只读 detector（发行版/版本/PATH 永不假设）、运行时命令发现、版本功能分级表（CLI v4.1.70+/Source v4.1.83+/等待接口 v4.1.106+/118+）。
- oaslananka/easyeda-mcp-pro ~100★：读/写/导出权限分级，写需 confirmWrite+工程作用域，导出证据≠合格证明；许可证混乱（PolyForm/AGPL 冲突）只借方法。
- VLab easyeda_mcp+HEA 77★：程序化电路断言（上拉/去耦/USB-C CC 5.1k 做成可执行检查）、MCU 启动脚安全技能。
- bitranox/kicad-skill 0★ 但工程化极高：guarded writes（锁文件/git 未提交拒绝/.bak/写后报告）、skipped≠pass 统一信封、不信布线器退出码 DRC 不过不写盘、review/apply 两段式。
- dsh-easyeda-official 0★：阶段状态机+几何 hash 写前门禁、25 项几何硬门、能严格推导才做硬门启发式只 advisory。
- wedsamuel1230 37★：证据六级（build/sim/upload/hardware/system/deployment）没跑写 unverified；每个数字带公式每个结论带失效边界。
- diodeinc/pcb spice-sim 警告：ngspice 退出码 0 不代表 meas 成功——仿真门禁断言测量值。
- kicad-forge：事前 hook 拦截已知错误 + 状态机 next 告诉 agent 当前阶段。
- hohoanganh：kicad-cli DRC 计数不稳定，门禁比对违规集合不比计数。
- 避坑：lamaalrajih/kicad-mcp 544★ 已 stale（2025-10 停更）；高 star 低活跃与闭源后继都要查。

### 第二轮融入（增量）
intent 意图审计（已实现 flow-check intent + gates 可选门禁）；仿真断言纪律（断言 meas 不看退出码）；checkpoint/回滚/guarded writes 纪律；DRC 熔断；阶段状态机与几何 hash 写前复检；design-lint 工程常识清单（references/design-lint.md）；读/写/导出权限分级；detector 与版本功能分级探测；证据六级标注；DRC 比集合不比计数。
