# 示例: ESP32-S3 状态灯 + 按键（验证生成器, 非完整板子）

```powershell
..\..\tools\target\release\gen-pins.exe pinmap.json --check
..\..\tools\target\release\gen-pins.exe pinmap.json --pins-h firmware\include\pins.h --diagram sim\diagram.json
```

`pins.h` 与 `diagram.json` 是生成物，禁止手改；改引脚改 `pinmap.json` 后重跑。
完整板子在此基础上补：circuit.py（SKiDL）、firmware 工程、sim/scenarios、pcb 与 gates.json。
