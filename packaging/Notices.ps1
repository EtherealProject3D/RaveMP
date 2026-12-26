# Include build dependencies as well as runtime crates so this inventory errs on the inclusive side.
function Write-DependencyNotices([string]$Sdk, [string]$Destination) {
    $null = New-Item -ItemType Directory -Force -Path $Destination
    Copy-Item -LiteralPath "$Sdk\share\licenses" -Recurse -Destination "$Destination\GStreamer"
    Copy-Item -LiteralPath "$Sdk\share\versions.txt" -Destination $Destination
    $metadata = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'Could not inventory Rust crates.' }
    $text = [System.Text.StringBuilder]::new()
    $inventory = foreach ($pkg in $metadata.packages | Sort-Object name,version) {
        $dir = Split-Path $pkg.manifest_path
        $files = @(Get-ChildItem -LiteralPath $dir -File | Where-Object Name -Match '^(LICENSE|LICENCE|COPYING|NOTICE|COPYRIGHT|AUTHORS|UNLICENSE)([-._].*)?$')
        $null = $text.AppendLine("==== $($pkg.name) $($pkg.version) | $($pkg.license) ====")
        foreach ($file in $files) {
            $null = $text.AppendLine($file.Name).AppendLine([IO.File]::ReadAllText($file.FullName))
        }
        [pscustomobject]@{crate=$pkg.name; version=$pkg.version; license=$pkg.license; repository=$pkg.repository; notices=$files.Count}
    }
    $inventory | Export-Csv -NoTypeInformation -Encoding utf8 -Path "$Destination\Rust.csv"
    [IO.File]::WriteAllText("$Destination\Rust-notices.txt",$text.ToString())
    $missing = @($inventory | Where-Object notices -eq 0)
    Write-Output "$($inventory.Count) packages, $($missing.Count) without top-level license files."
    $missing | Format-Table crate,version,license
}
