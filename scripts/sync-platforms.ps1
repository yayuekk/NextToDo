[CmdletBinding()]
param(
    [ValidateSet('windows', 'macos', 'ios', 'android')]
    [string[]]$Platforms = @('windows', 'macos', 'ios', 'android'),

    [switch]$Push
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Invoke-Git {
    param([Parameter(Mandatory)][string[]]$GitArgs)

    & git @GitArgs
    if ($LASTEXITCODE -ne 0) {
        throw "git $($GitArgs -join ' ') failed (exit code $LASTEXITCODE)"
    }
}

$repoRoot = Split-Path -Parent $PSScriptRoot
$originalBranch = $null
Push-Location $repoRoot

try {
    $dirty = @(& git status --porcelain)
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to read Git working tree status.'
    }
    if ($dirty.Count -gt 0) {
        throw 'Working tree has uncommitted changes. Commit or stash them before syncing.'
    }

    $originalBranch = [string](& git branch --show-current)
    $originalBranch = $originalBranch.Trim()
    if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace($originalBranch)) {
        throw 'Not on a local branch (detached HEAD). Switch back to main first.'
    }

    Invoke-Git -GitArgs @('switch', 'main')
    Invoke-Git -GitArgs @('fetch', 'origin', 'main')

    $ahead = [int]((& git rev-list --count 'origin/main..main').Trim())
    if ($LASTEXITCODE -ne 0) {
        throw 'Unable to compare local main with origin/main.'
    }
    if ($ahead -gt 0) {
        throw "Local main has $ahead unpushed commit(s). Run 'git push origin main' before syncing platform branches."
    }
    Invoke-Git -GitArgs @('merge', '--ff-only', 'origin/main')

    $synced = [System.Collections.Generic.List[string]]::new()
    foreach ($platform in $Platforms) {
        Write-Host "`n==> Sync main -> $platform" -ForegroundColor Cyan

        Invoke-Git -GitArgs @('fetch', 'origin', $platform)
        Invoke-Git -GitArgs @('switch', $platform)
        Invoke-Git -GitArgs @('merge', '--ff-only', "origin/$platform")

        & git merge --no-edit main
        if ($LASTEXITCODE -ne 0) {
            & git merge --abort 2>$null
            throw "Conflict while syncing $platform. The merge was aborted; resolve it manually and retry."
        }

        if ($Push) {
            Invoke-Git -GitArgs @('push', 'origin', $platform)
        }
        $synced.Add($platform)
    }

    Write-Host "`nSync finished: $($synced -join ', ')" -ForegroundColor Green
    if (-not $Push) {
        Write-Host 'Not pushed. Review the merges and push each branch, or rerun this script with -Push.' -ForegroundColor Yellow
    }
}
finally {
    if ($originalBranch) {
        & git switch $originalBranch | Out-Null
    }
    Pop-Location
}
