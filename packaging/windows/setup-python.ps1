$ErrorActionPreference = 'Stop'

$EnvironmentDir = Join-Path $env:USERPROFILE 'notebookx-python'
$PythonExe = Join-Path $EnvironmentDir 'Scripts\python.exe'

function Invoke-PythonChecked {
    param(
        [Parameter(Mandatory = $true)][string]$Executable,
        [Parameter(Mandatory = $true)][string[]]$Arguments,
        [Parameter(Mandatory = $true)][string]$Step
    )
    & $Executable @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Step failed with exit code $LASTEXITCODE."
    }
}

try {
    Write-Host 'NotebookX Python environment setup' -ForegroundColor Cyan
    Write-Host "Environment: $EnvironmentDir"

    if (-not (Test-Path -LiteralPath $PythonExe -PathType Leaf)) {
        New-Item -ItemType Directory -Force -Path (Split-Path -Parent $EnvironmentDir) | Out-Null
        $Launcher = Get-Command 'py.exe' -ErrorAction SilentlyContinue
        if ($Launcher) {
            & $Launcher.Source -3 -m venv $EnvironmentDir
        } else {
            $PythonCommand = Get-Command 'python.exe' -ErrorAction SilentlyContinue
            if (-not $PythonCommand) {
                throw 'Python 3 was not found. Install Python 3.10 or newer from https://www.python.org/downloads/windows/ and enable the Python Launcher, then run this setup again.'
            }
            & $PythonCommand.Source -m venv $EnvironmentDir
        }
        if ($LASTEXITCODE -ne 0) {
            throw "Could not create the virtual environment (exit code $LASTEXITCODE)."
        }
    }

    if (-not (Test-Path -LiteralPath $PythonExe -PathType Leaf)) {
        throw "The virtual environment was not created correctly: $PythonExe"
    }

    Invoke-PythonChecked -Executable $PythonExe -Arguments @('-m', 'ensurepip', '--upgrade') -Step 'Preparing pip'
    Invoke-PythonChecked -Executable $PythonExe -Arguments @('-m', 'pip', 'install', '--upgrade', 'pip') -Step 'Updating pip'
    Invoke-PythonChecked -Executable $PythonExe -Arguments @('-m', 'pip', 'install', '--upgrade', 'jupyter_client', 'ipykernel') -Step 'Installing Jupyter dependencies'
    Invoke-PythonChecked -Executable $PythonExe -Arguments @('-c', 'import sys, jupyter_client, ipykernel; print("Python:", sys.version); print("jupyter_client:", jupyter_client.__version__); print("ipykernel:", ipykernel.__version__)') -Step 'Verifying Jupyter dependencies'

    Write-Host ''
    Write-Host 'NotebookX Python environment is ready.' -ForegroundColor Green
    Write-Host "Interpreter: $PythonExe"
    Write-Host 'Open NotebookX → Settings → Python environment → Auto-detect, then Test & Apply.'
} catch {
    Write-Host ''
    Write-Host "Python setup failed: $_" -ForegroundColor Red
    Write-Host 'Check your internet connection and Python installation, then run this script again.'
    Read-Host 'Press Enter to close this window'
    exit 1
}

Write-Host ''
Read-Host 'Press Enter to close this window'
