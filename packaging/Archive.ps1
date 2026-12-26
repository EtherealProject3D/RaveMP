#requires -Version 7.2
# Run immediately after the local Windows package build, from the matching clean commit.
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot\.."
try {
    $changes = git status --porcelain
    if ($LASTEXITCODE -or $changes) { throw 'Archive a clean, committed source tree.' }
    $version=(Select-String '^version = "([^"]+)"' Cargo.toml).Matches.Groups[1].Value
    $name="RAVE-MP-$version"
    $output=(Resolve-Path 'target/packages').Path
    $artifacts=@("$name-win64.msi","$name-win64-portable.zip","$name-source.zip")
    $commit=git rev-parse HEAD
    if ($LASTEXITCODE) {throw 'Missing source commit.'}
    git archive --format=zip "--prefix=$name/" "--output=$output\$name-source.zip" $commit
    if ($LASTEXITCODE) { throw 'Could not archive the tracked project.' }
    $sums=foreach ($file in $artifacts) {
        $hash=Get-FileHash -Algorithm SHA256 -LiteralPath "$output\$file"
        "$($hash.Hash.ToLowerInvariant())  $file"
    }
    $sums | Set-Content -Encoding ascii -LiteralPath "$output\SHA256SUMS.txt"
    "Source commit $commit"
    $sums
} finally { Pop-Location }
