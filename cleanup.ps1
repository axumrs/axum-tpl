$ErrorActionPreference = "Stop"

$useEmbed = [System.Convert]::ToBoolean("{{ use_embed }}")
$useAskama = [System.Convert]::ToBoolean("{{ use_askama }}")

Set-Location -Path $PSScriptRoot

if (-not $useEmbed) {
    Remove-Item -Path ".\assets", ".\src\asset.rs" -Recurse -Force -ErrorAction SilentlyContinue
}

if (-not $useAskama) {
    Remove-Item -Path ".\templates" -Recurse -Force -ErrorAction SilentlyContinue
}

Remove-Item -Path ".\.cargo-generate-hooks" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path ".\cleanup.*" -Recurse -Force -ErrorAction SilentlyContinue