#requires -Version 7.2
[CmdletBinding()]
param([string]$Sdk=$env:GSTREAMER_1_0_ROOT_MSVC_X86_64, [switch]$UseReleaseBuild)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
. "$PSScriptRoot\Notices.ps1"
. "$PSScriptRoot\Payload.ps1"
Push-Location "$PSScriptRoot\.."
try {
    $env:DOTNET_ROLL_FORWARD='Major'
    $sdk=(Resolve-Path -LiteralPath $Sdk).Path
    $env:PKG_CONFIG_PATH="$Sdk\lib\pkgconfig"
    $env:Path="$Sdk\bin;$env:Path"
    if (!$UseReleaseBuild) {
        cargo build --release --locked
        if ($LASTEXITCODE) { throw 'Release build failed.' }
    }
    $version = (Select-String '^version = "([^"]+)"' Cargo.toml).Matches.Groups[1].Value
    $name='RAVE MP'
    $prefix="RAVE-MP-$version-win64"
    $output=(New-Item target/packages -ItemType Directory -Force).FullName
    $work=(New-Item "target/stage/$([guid]::NewGuid())" -ItemType Directory -Force).FullName
    Write-Output "Staging in $work"
    $root="$work\app"
    $bin=(New-Item "$root\bin" -ItemType Directory -Force).FullName
    $null=New-Item "$root\lib\gstreamer-1.0","$root\libexec\gstreamer-1.0" -ItemType Directory -Force
    Copy-Item target/release/rave-mp.exe "$bin\RAVE MP.exe"
    Copy-Item "$sdk\bin\*.dll" $bin
    Copy-Item "$sdk\lib\gstreamer-1.0\*.dll" "$root\lib\gstreamer-1.0"
    Copy-Item "$sdk\libexec\gstreamer-1.0\gst-plugin-scanner.exe" "$root\libexec\gstreamer-1.0"
    Copy-Item -LiteralPath LICENSE,BRANDING.md,README.md,CHANGELOG.md,MANUAL-TESTING.md -Destination $root
    Copy-Item -LiteralPath docs/Milestones-F-K.md -Destination "$root\Release-notes.md"
    Write-DependencyNotices $sdk "$root\Notices"
    Get-ChildItem -LiteralPath $root -File -Recurse | Where-Object Extension -In '.exe','.dll' | ForEach-Object {
        [pscustomobject]@{path=[IO.Path]::GetRelativePath($root,$_.FullName); version=$_.VersionInfo.FileVersion; sha256=(Get-FileHash -LiteralPath $_.FullName).Hash}
    } | Export-Csv -NoTypeInformation -Encoding utf8 -Path "$root\Notices\Binaries.csv"
    $manifest=(Get-ChildItem target/release/build/rave-mp-*/out/file-icons.csv | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName
    $extensions=Import-Csv -LiteralPath $manifest
    if ($extensions.Count -ne 28) {throw 'Review the extension list before packaging.'}
    Write-PlayerPayload $root $name "$work\Payload.wxs" $extensions
    $terms=foreach ($file in @('LICENSE','BRANDING.md')) {
        (Get-Content -Raw $file).Replace('\','\\').Replace('{','\{').Replace('}','\}') -replace '\r?\n','\par '
    }
    $rtf='{\rtf1\ansi\fs19 '+($terms -join '\page ')+'}'
    $rtf=[regex]::Replace($rtf,'[^\x00-\x7F]',{param($m) '\u'+[int][char]$m.Value+'?'})
    [IO.File]::WriteAllText("$work\Terms.rtf",$rtf)
    $icon=Join-Path (Split-Path $manifest) 'rave.ico'
    $buildArgs=@('build','-arch','x64','-ext','WixToolset.UI.wixext/4.0.6','-d',"Name=$name",'-d',"Version=$version",'-d',"Icon=$icon",'-d',"Terms=$work\Terms.rtf",'-d','Upgrade=44C08467-B032-4475-8CDA-92115254B833','-intermediateFolder',"$work\obj",'packaging\Windows.wxs',"$work\Payload.wxs",'-o',"$work\$prefix.msi")
    & target\wix\wix.exe @buildArgs
    if ($LASTEXITCODE) {throw 'Windows Installer build failed.'}
    & "$PSScriptRoot/Test-FileIcons.ps1" -Installer "$work\$prefix.msi" -Player "$bin\RAVE MP.exe" -Manifest $manifest
    Copy-Item -LiteralPath "$work\$prefix.msi" -Destination $output -Force
    'Launch bin\RAVE MP.exe. Settings and playlists are stored in the Data folder next to this file.' | Set-Content "$root\portable.txt"
    [IO.Compression.ZipFile]::CreateFromDirectory($root,"$work\$prefix-portable.zip")
    Copy-Item -LiteralPath "$work\$prefix-portable.zip" -Destination $output -Force
    Get-ChildItem -LiteralPath $output | Select-Object Name,Length
} finally { Pop-Location }
