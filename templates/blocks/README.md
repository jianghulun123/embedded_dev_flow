# 电路块库格式（复用成熟拓扑，不重趟坑）

每个块一个目录：`blocks/<name>/`，含：
- `block.md`：拓扑说明、适用条件、已知坑、来源（datasheet/参考设计链接）、验证状态（draft/ready/verified + 验证板与日期）
- `netlist.golden`：黄金网表（Protel2 片段），实例化后逐脚对账
- `ports.json`：对外端口（电源/地/信号），复用时只重绑端口，内部拓扑不动

规则：内部拓扑是死的，改内部等于新建块并重新验证；verified 必须有真板证据，
没有真板证据最高 ready。候选块：CH340 USB 串口、ESP32 自动下载电路、
USB-C 供电+CC 电阻、AMS1117/LDO 降压、按键去抖、I2C 上拉、晶振负载电容。
