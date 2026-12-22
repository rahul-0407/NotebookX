$ErrorActionPreference = 'Continue'
$InstallDir = Join-Path $env:LOCALAPPDATA 'Programs\NotebookX'
$StartMenuDir = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\NotebookX'
$DesktopDir = [Environment]::GetFolderPath('Desktop')

$OpenWith = 'HKCU:\Software\Classes\.ipynb\OpenWithProgids'
if (Test-Path -LiteralPath $OpenWith) {
    Remove-ItemProperty -LiteralPath $OpenWith -Name 'NotebookX.ipynb' -ErrorAction SilentlyContinue
}
Remove-Item -LiteralPath 'HKCU:\Software\Classes\NotebookX.ipynb' -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\NotebookX' -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $StartMenuDir -Recurse -Force -ErrorAction SilentlyContinue
if ($DesktopDir) {
    Remove-Item -LiteralPath (Join-Path $DesktopDir 'NotebookX.lnk') -Force -ErrorAction SilentlyContinue
}

# The user's AppData\Roaming\NotebookX settings and notebook files are kept.
$CleanupScript = Join-Path $env:TEMP ('NotebookX-cleanup-' + [Guid]::NewGuid().ToString('N') + '.cmd')
$BatchContent = @'
@echo off
for /l %%i in (1,1,20) do (
  if not exist "@INSTALLDIR@" goto done
  rmdir /s /q "@INSTALLDIR@" 2>nul
  timeout /t 1 /nobreak >nul
)
:done
del "%~f0"
'@
$BatchContent = $BatchContent.Replace('@INSTALLDIR@', $InstallDir)
Set-Content -LiteralPath $CleanupScript -Value $BatchContent -Encoding ASCII
Start-Process -FilePath $env:ComSpec -ArgumentList @('/c', "`"$CleanupScript`"") -WindowStyle Hidden
Write-Host 'NotebookX has been uninstalled. Your notebooks and saved settings were preserved.' -ForegroundColor Green
