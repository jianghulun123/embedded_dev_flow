<#
.SYNOPSIS
  embedded_dev_flow 的 Windows 环境配置: 环境变量 + PATH + 目录约定。
  幂等: 重复运行不重复加 PATH, 已设对的变量不改。
  只写用户级环境变量, 不需要管理员权限; 不装软件(安装见 INSTALL_windows.md)。
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\setup_windows.ps1
  powershell -ExecutionPolicy Bypass -File scripts\setup_windows.ps1 -DryRun
#>
param([switch]$DryRun)

$ErrorActionPreference = "Stop"

function Set-UserEnv($Name, $Value) {
    $current = [Environment]::GetEnvironmentVariable($Name, "User")
    if ($current -eq $Value) {
        Write-Host "[OK]   $Name = $Value"
        return
    }
    if ($DryRun) {
        Write-Host "[DRY]  $Name : '$current' -> '$Value'"
        return
    }
    [Environment]::SetEnvironmentVariable($Name, $Value, "User")
    Set-Item "Env:$Name" $Value
    Write-Host "[SET]  $Name = $Value"
}

function Add-UserPath($Dir) {
    if (-not (Test-Path $Dir)) {
        Write-Host "[MISS] PATH 目标不存在, 跳过: $Dir"
        return
    }
    $path = [Environment]::GetEnvironmentVariable("Path", "User")
    $parts = $path -split ";" | Where-Object { $_ -ne "" }
    if ($parts -contains $Dir) {
        Write-Host "[OK]   PATH 已含 $Dir"
        return
    }
    if ($DryRun) {
        Write-Host "[DRY]  PATH += $Dir"
        return
    }
    [Environment]::SetEnvironmentVariable("Path", ($parts + $Dir) -join ";", "User")
    $env:Path = "$env:Path;$Dir"
    Write-Host "[SET]  PATH += $Dir"
}

# --- 1. 定位 KiCad 10(钉版本; 装了 11 也优先找 10) ---
$kicadRoot = $null
foreach ($base in @($env:ProgramFiles, ${env:ProgramFiles(x86)})) {
    if (-not $base) { continue }
    $cand = Join-Path $base "KiCad\10.0"
    if (Test-Path (Join-Path $cand "bin\kicad-cli.exe")) { $kicadRoot = $cand; break }
}
if ($kicadRoot) {
    Write-Host "[OK]   KiCad 10: $kicadRoot"
    Add-UserPath (Join-Path $kicadRoot "bin")
    Set-UserEnv "KICAD10_SYMBOL_DIR"    (Join-Path $kicadRoot "share\kicad\symbols")
    Set-UserEnv "KICAD10_FOOTPRINT_DIR" (Join-Path $kicadRoot "share\kicad\footprints")
    Set-UserEnv "KICAD_PYTHON"          (Join-Path $kicadRoot "bin\python.exe")
} else {
    Write-Host "[MISS] 没找到 KiCad 10.0, 先按 INSTALL_windows.md 装, 再重跑本脚本"
}

# --- 2. 编码与 PlatformIO 短路径 ---
Set-UserEnv "PYTHONUTF8" "1"
Set-UserEnv "PLATFORMIO_CORE_DIR" "C:\pio"

# --- 3. 目录约定: 短 ASCII 路径, 避中文/空格/OneDrive ---
foreach ($dir in @("C:\dev", "C:\pio")) {
    if (Test-Path $dir) {
        Write-Host "[OK]   目录存在: $dir"
    } elseif ($DryRun) {
        Write-Host "[DRY]  创建目录: $dir"
    } else {
        New-Item -ItemType Directory -Path $dir | Out-Null
        Write-Host "[SET]  创建目录: $dir"
    }
}

# --- 4. 只报告不代设的项 ---
if ([Environment]::GetEnvironmentVariable("WOKWI_CLI_TOKEN", "User")) {
    Write-Host "[OK]   WOKWI_CLI_TOKEN 已设(不显示值)"
} else {
    Write-Host "[MISS] WOKWI_CLI_TOKEN 未设: 到 wokwi.com/dashboard/ci 建 token 后, 用 setx WOKWI_CLI_TOKEN <token> 设置; 绝不写进仓库"
}
$longPaths = (Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -ErrorAction SilentlyContinue).LongPathsEnabled
if ($longPaths -eq 1) {
    Write-Host "[OK]   Windows 长路径支持已开启"
} else {
    Write-Host "[WARN] 长路径支持未开启(需管理员改注册表 LongPathsEnabled=1 后重启); 已用 C:\pio 短路径兜底"
}

Write-Host ""
Write-Host "完成。新开一个终端使环境变量生效, 然后跑: python scripts\check_toolchain.py"
