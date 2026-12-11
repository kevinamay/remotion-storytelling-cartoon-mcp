# Install all Remotion skills & register the local Remotion MCP server in Antigravity (~/.gemini/config/)
$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$srcSkills = Join-Path $repoRoot "skills"
$dstSkills = Join-Path $env:USERPROFILE ".gemini\config\skills"
$mcpConfigPath = Join-Path $env:USERPROFILE ".gemini\config\mcp_config.json"
$mcpEntry = Join-Path $repoRoot "mcp-server\index.mjs"

Write-Host "[1/2] Installing Remotion skills to $dstSkills..."
New-Item -ItemType Directory -Force -Path $dstSkills | Out-Null
Get-ChildItem -LiteralPath $srcSkills -Directory | ForEach-Object {
    $target = Join-Path $dstSkills $_.Name
    if (Test-Path $target) {
        Remove-Item -LiteralPath $target -Recurse -Force
    }
    Copy-Item -LiteralPath $_.FullName -Destination $target -Recurse -Force
    Write-Host "  OK: $($_.Name)"
}

Write-Host "[2/2] Registering 'remotion' MCP server in $mcpConfigPath..."
$configDir = Split-Path -Parent $mcpConfigPath
New-Item -ItemType Directory -Force -Path $configDir | Out-Null

if (Test-Path $mcpConfigPath) {
    $raw = Get-Content -LiteralPath $mcpConfigPath -Raw
    if ($raw -and $raw.Trim().Length -gt 0) {
        $cfg = $raw | ConvertFrom-Json
    } else {
        $cfg = [pscustomobject]@{ mcpServers = [pscustomobject]@{} }
    }
} else {
    $cfg = [pscustomobject]@{ mcpServers = [pscustomobject]@{} }
}

if (-not $cfg.mcpServers) {
    $cfg | Add-Member -NotePropertyName "mcpServers" -NotePropertyValue ([pscustomobject]@{}) -Force
}

$remotionEntry = [pscustomobject]@{
    command = "node"
    args = @($mcpEntry)
    env = [pscustomobject]@{
        REMOTION_PROJECT_DIR = $repoRoot
    }
}

$cfg.mcpServers | Add-Member -NotePropertyName "remotion" -NotePropertyValue $remotionEntry -Force
$cfg | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $mcpConfigPath -Encoding UTF8

Write-Host "`nDone! Restart or refresh MCP Servers in Antigravity to use the 'remotion' MCP server and all 7 Remotion skills."
