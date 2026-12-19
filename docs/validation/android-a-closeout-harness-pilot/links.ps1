$ErrorActionPreference = 'Stop'
$repositoryRoot = (Get-Location).Path
  Write-Host "`n==> Local Markdown-link sanity" -ForegroundColor Cyan
  $linkFailures = [System.Collections.Generic.List[string]]::new()
  Get-ChildItem -Path $repositoryRoot -Recurse -File -Filter *.md |
    Where-Object { $_.FullName -notmatch '[\\/]node_modules[\\/]|[\\/]\.git[\\/]|[\\/]\.tools[\\/]' } |
    ForEach-Object {
      $document = $_
      $matches = [regex]::Matches((Get-Content -LiteralPath $document.FullName -Raw -Encoding UTF8), '\]\(([^)]+)\)')
      foreach ($match in $matches) {
        $target = $match.Groups[1].Value.Trim()
        if ($target -match '^(https?://|mailto:|#)' -or $target -notmatch '\.md(?:#.*)?$') { continue }
        $pathOnly = $target.Split('#')[0]
        $resolved = if ([System.IO.Path]::IsPathRooted($pathOnly)) { $pathOnly } else { Join-Path $document.DirectoryName $pathOnly }
        if (-not (Test-Path -LiteralPath $resolved -PathType Leaf)) {
          $linkFailures.Add("$($document.FullName): $target")
        }
      }
    }
  if ($linkFailures.Count -gt 0) { throw "Broken local Markdown links: $($linkFailures -join '; ')" }
  Write-Host 'Local Markdown-link sanity passed.'

