# Portable Windows setup & compiler build script for Sali (.si / .one)
$ErrorActionPreference = "Stop"

$KitRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$CompilerDir = Join-Path $KitRoot "compiler"

Write-Host "Checking prerequisites (Rust stable and Node.js LTS)..."
foreach ($tool in @("rustc", "cargo", "node", "npm")) {
  if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
    Write-Warning "$tool was not found on PATH."
    Write-Host "Install Node.js LTS: winget install OpenJS.NodeJS.LTS"
    Write-Host "Install Rust stable: winget install Rustlang.Rustup"
    exit 1
  }
  Write-Host ("  {0}: {1}" -f $tool, (& $tool --version))
}

function Find-VcVars64 {
  $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
  if (Test-Path $vswhere) {
    $installPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
    if ($installPath) {
      $candidate = Join-Path $installPath "VC\Auxiliary\Build\vcvars64.bat"
      if (Test-Path $candidate) { return $candidate }
    }
  }
  $vsRoot = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio"
  if (Test-Path $vsRoot) {
    $found = Get-ChildItem -Path $vsRoot -Filter "vcvars64.bat" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found) { return $found.FullName }
  }
  return $null
}

$hasLinker = Get-Command "link.exe" -ErrorAction SilentlyContinue
if ($hasLinker) {
  Push-Location $CompilerDir
  try {
    cargo test
    cargo build --release
  } finally {
    Pop-Location
  }
} else {
  $vcvars = Find-VcVars64
  if (-not $vcvars) {
    Write-Error "MSVC linker (link.exe) was not found. Install Visual Studio Build Tools with 'Desktop development with C++'."
    exit 1
  }
  cmd /c "`"$vcvars`" && cd /d `"$CompilerDir`" && cargo test && cargo build --release"
  if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host ""
Write-Host "Sali Rust compiler built successfully."
Write-Host "Next steps:"
Write-Host "  node sali\bin\sali.js check examples\hello.si"
Write-Host "  node sali\bin\sali.js check examples\pages\Home.one"
Write-Host "  node sali\bin\sali.js build path\to\your-page.si --out .\out"
