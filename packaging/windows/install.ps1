$ErrorActionPreference = 'Stop'

$SourceDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ExeSource = Join-Path $SourceDir 'NotebookX.exe'
$IconSource = Join-Path $SourceDir 'NotebookX.ico'
$PythonSetupSource = Join-Path $SourceDir 'setup-python.ps1'
if (-not (Test-Path -LiteralPath $ExeSource -PathType Leaf)) {
    throw 'NotebookX.exe was not found beside install.ps1. Extract the complete Windows archive first.'
}
if (-not (Test-Path -LiteralPath $IconSource -PathType Leaf)) {
    throw 'NotebookX.ico is missing from the package. Re-download the complete Windows archive.'
}
if (-not (Test-Path -LiteralPath $PythonSetupSource -PathType Leaf)) {
    throw 'setup-python.ps1 is missing from the package. Re-download the complete Windows archive.'
}

$InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\NotebookX'
$StartMenuDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\NotebookX'
$DesktopDir = [Environment]::GetFolderPath('Desktop')
New-Item -ItemType Directory -Force -Path $InstallDir, $StartMenuDir | Out-Null

$Existing = Get-Process -Name 'NotebookX' -ErrorAction SilentlyContinue
if ($Existing) {
    throw 'NotebookX is currently running. Close it and run install.ps1 again.'
}

Copy-Item -LiteralPath $ExeSource -Destination (Join-Path $InstallDir 'NotebookX.exe') -Force
Copy-Item -LiteralPath $IconSource -Destination (Join-Path $InstallDir 'NotebookX.ico') -Force
Copy-Item -LiteralPath $PythonSetupSource -Destination (Join-Path $InstallDir 'setup-python.ps1') -Force
$ReadmeSource = Join-Path $SourceDir 'README.md'
if (Test-Path -LiteralPath $ReadmeSource) {
    Copy-Item -LiteralPath $ReadmeSource -Destination (Join-Path $InstallDir 'README.md') -Force
}
$UninstallSource = Join-Path $SourceDir 'uninstall.ps1'
if (-not (Test-Path -LiteralPath $UninstallSource -PathType Leaf)) {
    throw 'uninstall.ps1 is missing from the package.'
}
Copy-Item -LiteralPath $UninstallSource -Destination (Join-Path $InstallDir 'uninstall.ps1') -Force

$ExePath = Join-Path $InstallDir 'NotebookX.exe'
$IconPath = Join-Path $InstallDir 'NotebookX.ico'
$UninstallPath = Join-Path $InstallDir 'uninstall.ps1'
$WshShell = New-Object -ComObject WScript.Shell

$StartShortcut = $WshShell.CreateShortcut((Join-Path $StartMenuDir 'NotebookX.lnk'))
$StartShortcut.TargetPath = $ExePath
$StartShortcut.WorkingDirectory = $InstallDir
$StartShortcut.IconLocation = "$IconPath,0"
$StartShortcut.Description = 'Native desktop application for Jupyter notebooks'
$StartShortcut.Save()

$PowerShellExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$PythonSetupShortcut = $WshShell.CreateShortcut((Join-Path $StartMenuDir 'Set up Python for NotebookX.lnk'))
$PythonSetupShortcut.TargetPath = $PowerShellExe
$PythonSetupShortcut.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$(Join-Path $InstallDir 'setup-python.ps1')`""
$PythonSetupShortcut.WorkingDirectory = $InstallDir
$PythonSetupShortcut.IconLocation = "$IconPath,0"
$PythonSetupShortcut.Description = 'Create a Python environment and install Jupyter dependencies for NotebookX'
$PythonSetupShortcut.Save()

if ($DesktopDir -and (Test-Path -LiteralPath $DesktopDir)) {
    $DesktopShortcut = $WshShell.CreateShortcut((Join-Path $DesktopDir 'NotebookX.lnk'))
    $DesktopShortcut.TargetPath = $ExePath
    $DesktopShortcut.WorkingDirectory = $InstallDir
    $DesktopShortcut.IconLocation = "$IconPath,0"
    $DesktopShortcut.Description = 'Native desktop application for Jupyter notebooks'
    $DesktopShortcut.Save()
}

$UninstallShortcut = $WshShell.CreateShortcut((Join-Path $StartMenuDir 'Uninstall NotebookX.lnk'))
$UninstallShortcut.TargetPath = (Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe')
$UninstallShortcut.Arguments = "-NoProfile -ExecutionPolicy Bypass -File `"$UninstallPath`""
$UninstallShortcut.WorkingDirectory = $InstallDir
$UninstallShortcut.IconLocation = "$IconPath,0"
$UninstallShortcut.Description = 'Uninstall NotebookX'
$UninstallShortcut.Save()

# Add an explicit "Open with NotebookX" option without changing the user's
# current default application for .ipynb files.
$Classes = 'HKCU:\Software\Classes'
$ProgId = Join-Path $Classes 'NotebookX.ipynb'
$OpenCommand = Join-Path $ProgId 'shell\open\command'
New-Item -Path (Join-Path $ProgId 'DefaultIcon') -Force | Out-Null
New-Item -Path $OpenCommand -Force | Out-Null
Set-Item -LiteralPath $ProgId -Value 'Jupyter Notebook (NotebookX)'
Set-Item -LiteralPath (Join-Path $ProgId 'DefaultIcon') -Value "`"$IconPath`",0"
Set-Item -LiteralPath $OpenCommand -Value "`"$ExePath`" `"%1`""
$OpenWith = Join-Path $Classes '.ipynb\OpenWithProgids'
New-Item -Path $OpenWith -Force | Out-Null
New-ItemProperty -Path $OpenWith -Name 'NotebookX.ipynb' -PropertyType String -Value '' -Force | Out-Null

$UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\NotebookX'
New-Item -Path $UninstallKey -Force | Out-Null
New-ItemProperty -Path $UninstallKey -Name 'DisplayName' -Value 'NotebookX' -PropertyType String -Force | Out-Null
New-ItemProperty -Path $UninstallKey -Name 'DisplayVersion' -Value '0.3.0' -PropertyType String -Force | Out-Null
New-ItemProperty -Path $UninstallKey -Name 'Publisher' -Value 'NotebookX Contributors' -PropertyType String -Force | Out-Null
New-ItemProperty -Path $UninstallKey -Name 'InstallLocation' -Value $InstallDir -PropertyType String -Force | Out-Null
New-ItemProperty -Path $UninstallKey -Name 'UninstallString' -Value "`"$(Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe')`" -NoProfile -ExecutionPolicy Bypass -File `"$UninstallPath`"" -PropertyType String -Force | Out-Null
New-ItemProperty -Path $UninstallKey -Name 'NoModify' -Value 1 -PropertyType DWord -Force | Out-Null
New-ItemProperty -Path $UninstallKey -Name 'NoRepair' -Value 1 -PropertyType DWord -Force | Out-Null

Write-Host ''
Write-Host 'NotebookX 0.3.0 was installed for the current Windows user.' -ForegroundColor Green
Write-Host "Start Menu: $StartMenuDir"
Write-Host "Application: $ExePath"
Write-Host ''
Write-Host 'Run Start Menu > NotebookX > Set up Python for NotebookX once, then open NotebookX > Settings > Python environment > Auto-detect > Test & Apply.'
Write-Host 'The selected Python interpreter is saved. You do not need to activate its virtual environment each time.'
Write-Host 'NotebookX was added to the .ipynb Open with menu; your existing default application was not changed.'
