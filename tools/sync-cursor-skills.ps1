# Re-create .cursor/skills junctions (same targets as ~/.codex/skills + Orca workflow skills).
# Run after Impeccable / ui-ux-pro-max / superpowers plugin version updates.
$ErrorActionPreference = "Stop"

$ProjectRoot = Split-Path $PSScriptRoot -Parent
$SkillsDir = Join-Path $ProjectRoot ".cursor\skills"

$Superpowers = "C:\Users\Administrator\.claude\plugins\cache\superpowers-dev\superpowers\7.0.1\skills"
$UiUx = "C:\Users\Administrator\.claude\plugins\cache\ui-ux-pro-max-skill\ui-ux-pro-max\2.15.0\.claude\skills"
$Impeccable = "C:\Users\Administrator\.claude\plugins\cache\impeccable\impeccable\4.7.0\skills\impeccable"
$ClaudeSkills = "C:\Users\Administrator\.claude\skills"

$Junctions = [ordered]@{
    "impeccable"                     = $Impeccable
    "ui-ux-pro-max"                  = Join-Path $UiUx "ui-ux-pro-max"
    "design-system"                  = Join-Path $UiUx "design-system"
    "ui-styling"                     = Join-Path $UiUx "ui-styling"
    "design"                         = Join-Path $UiUx "design"
    "brand"                          = Join-Path $UiUx "brand"
    "banner-design"                  = Join-Path $UiUx "banner-design"
    "brainstorming"                  = Join-Path $Superpowers "brainstorming"
    "writing-plans"                  = Join-Path $Superpowers "writing-plans"
    "test-driven-development"        = Join-Path $Superpowers "test-driven-development"
    "verification-before-completion" = Join-Path $Superpowers "verification-before-completion"
    "systematic-debugging"           = Join-Path $Superpowers "systematic-debugging"
    "executing-plans"                = Join-Path $Superpowers "executing-plans"
    "subagent-driven-development"  = Join-Path $Superpowers "subagent-driven-development"
    "using-git-worktrees"            = Join-Path $Superpowers "using-git-worktrees"
    "finishing-a-development-branch" = Join-Path $Superpowers "finishing-a-development-branch"
    "receiving-code-review"          = Join-Path $Superpowers "receiving-code-review"
    "requesting-code-review"         = Join-Path $Superpowers "requesting-code-review"
    "using-superpowers"              = Join-Path $Superpowers "using-superpowers"
    "orca-cli"                       = Join-Path $ClaudeSkills "orca-cli"
    "orchestration"                  = Join-Path $ClaudeSkills "orchestration"
}

New-Item -ItemType Directory -Force -Path $SkillsDir | Out-Null

foreach ($entry in $Junctions.GetEnumerator()) {
    $name = $entry.Key
    $target = $entry.Value
  if (-not (Test-Path -LiteralPath $target)) {
        Write-Warning "Skip $name — target missing: $target"
        continue
    }
    $link = Join-Path $SkillsDir $name
    if (Test-Path -LiteralPath $link) {
        $item = Get-Item -LiteralPath $link
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            Remove-Item -LiteralPath $link -Force
        } else {
            Write-Warning "Skip $name — exists and is not a junction: $link"
            continue
        }
    }
    cmd /c mklink /J "$link" "$target" | Out-Null
    Write-Host "Linked $name -> $target"
}

Write-Host "Done. Native skills (non-junction): trickcal-agent-workflow"