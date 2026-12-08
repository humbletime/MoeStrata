# MoeStrata one-click installer (Windows)
#   irm https://raw.githubusercontent.com/<repo>/main/scripts/install.ps1 | iex
$ErrorActionPreference = 'Stop'
$Repo = if ($env:MOESTRATA_REPO) { $env:MOESTRATA_REPO } else { 'humbletime/MoeStrata' }
$Api = "https://api.github.com/repos/$Repo/releases/latest"
$Dest = Join-Path $env:LOCALAPPDATA 'MoeStrata'
Write-Host "==> 获取最新发行版" -ForegroundColor Magenta
$rel = Invoke-RestMethod -Uri $Api -Headers @{ 'User-Agent' = 'MoeStrata' }
$asset = $rel.assets | Where-Object { $_.name -match 'win.*(\.exe|\.zip)$' } | Select-Object -First 1
if (-not $asset) { throw "没有找到 Windows 安装包" }
$tmp = Join-Path $env:TEMP $asset.name
Write-Host "==> 下载 $($asset.name)"
Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tmp
New-Item -ItemType Directory -Force -Path $Dest | Out-Null
if ($asset.name -like '*.exe') {
  Write-Host "==> 运行安装程序"
  Start-Process -FilePath $tmp -Wait
} else {
  Expand-Archive -Path $tmp -DestinationPath $Dest -Force
  $exe = Get-ChildItem $Dest -Recurse -Filter 'MoeStrata.exe' | Select-Object -First 1
  if ($exe) {
    $ws = New-Object -ComObject WScript.Shell
    $lnk = $ws.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'MoeStrata.lnk'))
    $lnk.TargetPath = $exe.FullName
    $lnk.WorkingDirectory = $exe.DirectoryName
    $lnk.Save()
  }
}
Write-Host "完成：$Dest" -ForegroundColor Green
