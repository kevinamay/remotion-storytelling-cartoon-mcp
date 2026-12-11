# One-click installer for Rust Cartoon Storytelling Skills & Native Rust MCP Server (Antigravity)
$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $PSScriptRoot
$GeminiConfig = Join-Path $env:USERPROFILE ".gemini\config"
$SkillsDest = Join-Path $GeminiConfig "skills"
$McpConfigPath = Join-Path $GeminiConfig "mcp_config.json"

Write-Host "Building native Rust cartoon-studio binary (release)..." -ForegroundColor Cyan
Push-Location $RepoRoot
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build --release
Pop-Location

$BinPath = Join-Path $RepoRoot "target\release\cartoon-studio.exe"
if (-not (Test-Path $BinPath)) {
    throw "Build failed: $BinPath not found"
}

Write-Host "Installing Agent Skills to $SkillsDest ..." -ForegroundColor Cyan
New-Item -ItemType Directory -Force -Path $SkillsDest | Out-Null
Get-ChildItem (Join-Path $RepoRoot "skills") -Directory | ForEach-Object {
    $dest = Join-Path $SkillsDest $_.Name
    if (Test-Path $dest) { Remove-Item -Recurse -Force $dest }
    Copy-Item -Recurse -Force $_.FullName $dest
    Write-Host "  + Skill installed: $($_.Name)" -ForegroundColor Green
}

Write-Host "Registering native Rust MCP Server in $McpConfigPath ..." -ForegroundColor Cyan
New-Item -ItemType Directory -Force -Path $GeminiConfig | Out-Null
$cfg = if (Test-Path $McpConfigPath) {
    Get-Content $McpConfigPath -Raw | ConvertFrom-Json
} else {
    [PSCustomObject]@{ mcpServers = [PSCustomObject]@{} }
}
if (-not $cfg.mcpServers) {
    $cfg | Add-Member -NotePropertyName "mcpServers" -NotePropertyValue ([PSCustomObject]@{}) -Force
}

$serverEntry = [PSCustomObject]@{
    command = $BinPath
    args = @("mcp")
    env = [PSCustomObject]@{
        CARTOON_PROJECT_DIR = $RepoRoot
    }
}
$cfg.mcpServers | Add-Member -NotePropertyName "cartoon-studio-rust" -NotePropertyValue $serverEntry -Force
$cfg | ConvertTo-Json -Depth 10 | Set-Content -Encoding UTF8 $McpConfigPath

Write-Host "Done! Restart or refresh MCP Servers in Antigravity to activate `cartoon-studio-rust`." -ForegroundColor Green
