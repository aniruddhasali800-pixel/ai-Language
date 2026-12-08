# Check toolchains and install project npm dependencies on Windows
$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

foreach ($tool in @("node", "npm")) {
  if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
    Write-Warning "$tool not found. Install Node.js LTS: winget install OpenJS.NodeJS.LTS"
    exit 1
  }
}

if (-not (Test-Path "node_modules")) {
  npm install
}
Write-Host "Setup complete. Run: npm run dev"
