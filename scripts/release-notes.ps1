# A release's notes, from what Settings' "What's new" says (apps/dock/assets/news.json): the
# entries added since `-From`, in English and Spanish, then the commits, folded. CI writes them
# for each nightly (build.yml) and again, since the last stable, when one turns stable
# (stable.yml). Try it: .\scripts\release-notes.ps1 -From v0.3.246 -Channel stable
param(
    [Parameter(Mandatory)] [string] $From,
    [ValidateSet("nightly", "stable")] [string] $Channel = "nightly",
    [string] $Repo = "Joansitoh/lumbak",
    [string] $Out
)
$ErrorActionPreference = "Stop"

# Where news.json lived at a ref (it moved with the native Settings).
function Get-News([string] $ref) {
    foreach ($p in "apps/dock/assets/news.json", "apps/settings/src/lib/news.json") {
        # ls-tree prints nothing for a path a ref lacks (git show would write to stderr).
        $text = if (-not $ref) { if (Test-Path $p) { Get-Content $p -Raw -Encoding UTF8 } }
                elseif (git ls-tree --name-only $ref -- $p) { git show "${ref}:$p" | Out-String }
        # Assigned, then returned: Windows PowerShell 5.1 would pass the array on as one object.
        if ($text) { $j = $text | ConvertFrom-Json; return $j }
    }
    @()
}

$seen = @{}
foreach ($e in Get-News $From) { $seen[$e.id] = $true }
$items = @(Get-News "" | Where-Object { -not $seen[$_.id] } | ForEach-Object { $_.items })

# The first sentence of a commit's subject, as a list line.
$commits = @(git log --no-merges --format="%h`t%s" "$From..HEAD" | ForEach-Object {
    $sha, $s = $_ -split "`t", 2
    $s = ($s -split "(?<=\.) ", 2)[0]
    if ($s.Length -gt 140) { $s = $s.Substring(0, 137) + "..." }
    "- $s ([``$sha``](https://github.com/$Repo/commit/$sha))"
})

$md = New-Object System.Collections.Generic.List[string]
if ($Channel -eq "nightly") {
    $md.Add("> [!NOTE]")
    $md.Add("> **Nightly build**: published automatically from ``main``. lumbak offers it only with Settings > General > Updates set to **Preview**; on **Stable** you get it once it's marked a release.")
} else {
    $md.Add("> [!TIP]")
    $md.Add("> **Stable release**: every lumbak on the stable channel updates to it (Settings > General > Updates).")
}
$md.Add("")
$md.Add("**English** $([char]0xB7) [Espa$([char]0xF1)ol](#espa$([char]0xF1)ol)") # ASCII source: 5.1 reads it as ANSI
$md.Add("")
if ($items.Count) {
    $md.Add("## New")
    foreach ($i in $items) { $md.Add("- **$($i.en[0])**: $($i.en[1])") }
    $md.Add("")
    $md.Add("## Espa$([char]0xF1)ol")
    foreach ($i in $items) { $md.Add("- **$($i.es[0])**: $($i.es[1])") }
} else {
    $md.Add("Fixes and polish; nothing new to show in Settings' What's new.")
    $md.Add("")
    $md.Add("## Espa$([char]0xF1)ol")
    $md.Add("Arreglos y pulido; nada nuevo que ense$([char]0xF1)ar en Novedades.")
}
$md.Add("")
if ($commits.Count) {
    $md.Add("<details><summary><b>All changes</b> ($($commits.Count) commits)</summary>")
    $md.Add("")
    $commits | ForEach-Object { $md.Add($_) }
    $md.Add("")
    $md.Add("</details>")
    $md.Add("")
}
$md.Add("**Full changelog**: https://github.com/$Repo/compare/$From...$(git rev-parse --short HEAD)")

$text = $md -join "`n"
if ($Out) { [IO.File]::WriteAllText($Out, $text, (New-Object Text.UTF8Encoding $false)) } else { $text }
