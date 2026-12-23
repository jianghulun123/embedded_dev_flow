# Design-Lint 工程常识清单（DRC 之外，逐项可执行断言优先）

来源：salitronic 31 项审计、VLab 程序化断言、kicad-happy 审查深度、jlcmcp 载流报告的方法提炼。

## 原理图侧
- [ ] 每个 IC 电源脚有去耦（容值/距离按 datasheet），电源树反算每轨电压与裕量
- [ ] 上拉/下拉齐全：I2C、复位、启动脚（strapping）电平安全、未用引脚处理
- [ ] USB-C CC 各 5.1k 下拉；晶振负载电容按 CL 公式算并标注
- [ ] 浮空端口、多输出冲突、无驱动网络、重复位号（ERC 之外再扫一遍）
- [ ] 降额：陶瓷电容耐压 ≥2× 工作电压、电解 ≥1.25×；器件生命周期非 EOL
- [ ] intent.csv 逐引脚意图审计通过（flow-check intent）

## PCB 侧
- [ ] 信号过孔有邻近回流地孔；过孔天线（stub）检查；板外器件/焊盘距板边
- [ ] 逐网载流：IPC-2221 估算标记偏低网络，电源网线宽由最坏电流+温升推导
- [ ] 开关节点铺铜面积最小化；敏感连接（晶振/反馈）远离噪声源
- [ ] 丝印不压焊盘；盘中孔/悬空死端/T 型分叉/碎线段几何评分
- [ ] Gerber 逐层渲染目检 + 独立解析核对；原理图网表 == PCB 网表 diff

## 结论标注
每项标证据等级：build/sim/upload/hardware/system/deployment，没跑写 unverified；
总评 READY / NEEDS_WORK / POOR，导出文件只是审查证据不是合格证明。
