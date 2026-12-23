"""SKiDL 电路描述模板 —— 唯一事实源之一。

用法(系统 Python): python circuit.py
产出: board.net(网表) + board.kicad_sch(可编辑原理图) + ERC 报告。
改电路只改这里; 引脚分配与 pinmap.json 对账(gen_pins.py --check)。
"""
from skidl import ERC, KICAD10, Net, Part, generate_netlist, generate_schematic, set_default_tool

set_default_tool(KICAD10)

# --- 电源网络 ---
vbus = Net("VBUS_5V")
vcc = Net("VCC_3V3")
gnd = Net("GND")

# --- 器件(示例: 按实际选型替换, footprint 与 LCSC 编号必填) ---
# mcu = Part("RF_Module", "ESP32-S3-WROOM-1", footprint="RF_Module:ESP32-S3-WROOM-1",
#            fields={"LCSC": "C2913202"})
# ldo = Part("Regulator_Linear", "AMS1117-3.3", footprint="Package_TO_SOT_SMD:SOT-223-3_TabPin2",
#            fields={"LCSC": "C6186"})
# 去耦: 每个电源引脚一只, 贴引脚放置(PCB 段约束)
# c_dec = Part("Device", "C", value="100n", footprint="Capacitor_SMD:C_0603_1608Metric")

# --- 连接(示例) ---
# vbus += ldo["VI"]; vcc += ldo["VO"]; gnd += ldo["GND"]
# vcc += mcu["3V3"]; gnd += mcu["GND"]

if __name__ == "__main__":
    ERC()
    generate_netlist(file_="board.net")
    generate_schematic()
    print("netlist + schematic generated; next gate: kicad-cli sch erc")
