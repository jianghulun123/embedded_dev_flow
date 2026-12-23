# 代码质量层（P0 门禁依据）

## 类型检查/静态分析四层

1. **编译器警告**：`-Wall -Wextra -Wconversion -Wshadow -Wformat=2 -Wundef`，门禁构建加 `-Werror`。隐式截断、符号比较、格式串错误全靠这层。第三方/HAL 代码单独降级警告，不许为过门禁关掉自己代码的警告。
2. **静态分析**：PlatformIO 用 `pio check`（platformio.ini 配 `check_tool = cppcheck, clangtidy`）；ESP-IDF/CMake 用 compile_commands.json 喂 clang-tidy（模板 `templates/.clang-tidy`）+ cppcheck `--enable=warning,style,performance,portability`。查空指针、越界、未初始化、资源泄漏。
3. **编码规范**：cppcheck MISRA addon 查 MISRA C:2012 子集当纪律（规则文本自备）；只许宣称「MISRA 子集检查通过」，不许宣称合规——合规证据需 PC-lint Plus 等合格工具。
4. **脚本与格式**：circuit.py 过 ruff（+mypy 可选）；C/C++ 过 clang-format `--dry-run --Werror`；Rust 固件 clippy `-D warnings`。

## 主机单元测试

- 纯逻辑（协议、状态机、CRC、缓冲、配置迁移）必须有主机测试：Unity/CMock/Ceedling 或 CMake+CTest，骨架见 `templates/host-test/`。
- 硬件访问切在 HAL 接口后（链接期替换或函数指针注入）；直接读寄存器的代码不可测，本身就是设计异味。
- 主机测试构建带 `-fsanitize=address,undefined` 与生产相同的警告旗；协议解析器加模糊测试入口。
- 分工：主机测逻辑，Wokwi/Renode 测外设交互，真机/HIL 测时序电气。主机全绿不等于固件行为已验证，报告分开写。

## 内存与栈预算

- 编译加 `-fstack-usage`，`flow-check stack <build目录> --max-frame 512` 查单帧栈与动态栈帧。
- `arm-none-eabi-size`（或 idf.py size）输出存文件，`flow-check mem size.txt --flash-kb <芯片Flash> --ram-kb <芯片RAM>` 对账，默认 90% 上限，留 OTA/堆余量按项目调。
- map 文件人工抽查最大符号，异常膨胀（printf 浮点、异常表）要解释。

## ERC 豁免纪律

- 禁止用 `PWR_FLAG` / No-ERC 标记消警报。PWR_FLAG 只许用在电源确实来自连接器/电池等无驱动引脚处。
- 每处标记必须在项目 `waivers.md` 有一条 `- ` 开头的记录：位置、规则、理由、批准人。`flow-check waivers --waivers waivers.md circuit.py pcb/board.kicad_sch` 做数量对账；理由是否成立仍需人审。
- DRC 豁免同理：规则、位置、理由、批准人四要素，缺一不许豁免。
