<#
.SYNOPSIS
    One-command runner for Quick-Cafe-Canteen Rust QA automation suites.
.EXAMPLE
    .\scripts\run_tests.ps1 -Suite smoke
    .\scripts\run_tests.ps1 -Suite all -StrictKnownBugs
    .\scripts\run_tests.ps1 -Suite browser
#>
param(
    [ValidateSet("smoke", "public", "auth", "order", "cashier", "kds", "admin", "security", "browser", "all")]
    [string]$Suite = "all",
    [switch]$StrictKnownBugs,
    [string]$BaseUrl = "http://127.0.0.1:5000",
    [string]$AdminPassword = $env:ADMIN_PASSWORD
)

$ErrorActionPreference = "Stop"

# Ensure Cargo is available
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path (Join-Path $cargoBin "cargo.exe")) {
        $env:PATH = "$cargoBin;$env:PATH"
    } else {
        Write-Host "[ERROR] Rust (cargo) is not installed or not on PATH." -ForegroundColor Red
        Write-Host "Install Rust using:  winget install Rustlang.Rustup" -ForegroundColor Yellow
        exit 1
    }
}

$env:BASE_URL = $BaseUrl
if ($AdminPassword) { $env:ADMIN_PASSWORD = $AdminPassword }
if ($StrictKnownBugs) { $env:STRICT_KNOWN_BUGS = "true" }

$qaRoot = Split-Path -Parent $PSScriptRoot
Push-Location $qaRoot
try {
    switch ($Suite) {
        "smoke"    { cargo run --bin qa-runner }
        "public"   { cargo test --test 01_public_smoke -- --nocapture --test-threads=1 }
        "auth"     { cargo test --test 02_auth_and_rbac -- --nocapture --test-threads=1 }
        "order"    { cargo test --test 03_customer_order_qr -- --nocapture --test-threads=1 }
        "cashier"  { cargo test --test 04_cashier_workflow -- --nocapture --test-threads=1 }
        "kds"      { cargo test --test 05_kitchen_staff_kds -- --nocapture --test-threads=1 }
        "admin"    { cargo test --test 06_admin_management -- --nocapture --test-threads=1 }
        "security" { cargo test --test 07_security_and_esewa -- --nocapture --test-threads=1 }
        "browser"  { cargo test --features browser-e2e --test 08_browser_e2e -- --nocapture --test-threads=1 }
        "all" {
            cargo run --bin qa-runner
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            cargo test -- --nocapture --test-threads=1
        }
    }
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
