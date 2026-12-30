#!/usr/bin/env bash
set -euo pipefail

SUITE="${1:-all}"
export BASE_URL="${BASE_URL:-http://127.0.0.1:5000}"

if ! command -v cargo >/dev/null 2>&1; then
  echo "[ERROR] cargo not found. Install Rust via https://rustup.rs" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR/.."

case "$SUITE" in
  smoke)    cargo run --bin qa-runner ;;
  public)   cargo test --test 01_public_smoke -- --nocapture --test-threads=1 ;;
  auth)     cargo test --test 02_auth_and_rbac -- --nocapture --test-threads=1 ;;
  order)    cargo test --test 03_customer_order_qr -- --nocapture --test-threads=1 ;;
  cashier)  cargo test --test 04_cashier_workflow -- --nocapture --test-threads=1 ;;
  kds)      cargo test --test 05_kitchen_staff_kds -- --nocapture --test-threads=1 ;;
  admin)    cargo test --test 06_admin_management -- --nocapture --test-threads=1 ;;
  security) cargo test --test 07_security_and_esewa -- --nocapture --test-threads=1 ;;
  browser)  cargo test --features browser-e2e --test 08_browser_e2e -- --nocapture --test-threads=1 ;;
  all)
    cargo run --bin qa-runner
    cargo test -- --nocapture --test-threads=1
    ;;
  *)
    echo "Usage: $0 {smoke|public|auth|order|cashier|kds|admin|security|browser|all}" >&2
    exit 2
    ;;
esac
