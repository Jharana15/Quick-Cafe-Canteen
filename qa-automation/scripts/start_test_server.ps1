<#
.SYNOPSIS
    Starts Quick-Cafe-Canteen against a disposable copy of the SQLite database
    so QA automation NEVER mutates your real `instance/quick_cafe.db`.
#>
param(
    [string]$AppDir = (Split-Path -Parent (Split-Path -Parent $PSScriptRoot)),
    [string]$VenvPython = "C:\Users\princ\Desktop\Quick-Cafe-Canteen\venv\Scripts\python.exe",
    [string]$AdminPassword = "ChangeMeAdmin123!",
    [int]$Port = 5000
)

$ErrorActionPreference = "Stop"

$runPy = Join-Path $AppDir "run.py"
if (-not (Test-Path $runPy)) {
    Write-Host "[ERROR] run.py is missing at: $runPy" -ForegroundColor Red
    Write-Host "Restore it first with:" -ForegroundColor Yellow
    Write-Host "  git -C `"$AppDir`" restore run.py" -ForegroundColor Cyan
    exit 1
}

if (-not (Test-Path $VenvPython)) {
    Write-Host "[ERROR] Python venv not found at: $VenvPython" -ForegroundColor Red
    exit 1
}

# Backup original DB and keep a clean backup copy for restoration
$prodDb = Join-Path $AppDir "instance\quick_cafe.db"
$backupDb = Join-Path $AppDir "instance\quick_cafe.qa_backup.db"
if ((Test-Path $prodDb) -and -not (Test-Path $backupDb)) {
    Copy-Item $prodDb $backupDb -Force
    Write-Host "[QA] Backed up original DB to $backupDb" -ForegroundColor Green
}

$env:ADMIN_PASSWORD = $AdminPassword
$env:SECRET_KEY = "qa-test-secret-key-do-not-use-in-prod"
$env:FLASK_APP = "run.py"

Write-Host "[QA] Starting Flask on http://127.0.0.1:$Port ..." -ForegroundColor Cyan
Write-Host "[QA] NOTE: Stop with Ctrl+C, then restore DB from $backupDb if desired." -ForegroundColor Yellow

Push-Location $AppDir
try {
    & $VenvPython -m flask run --host=127.0.0.1 --port=$Port --no-reload
} finally {
    Pop-Location
}
