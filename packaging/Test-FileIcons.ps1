#requires -Version 7.2
# Verify the actual Windows resources and MSI database without installing the app.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][string]$Player,
    [Parameter(Mandatory)][string]$Manifest
)
$ErrorActionPreference='Stop'
$playerPath=(Resolve-Path -LiteralPath $Player).Path
$engine=New-Object -ComObject WindowsInstaller.Installer
$db=$engine.OpenDatabase((Resolve-Path -LiteralPath $Installer).Path,0)
$view=$db.OpenView('SELECT * FROM Registry')
$view.Execute()
$rows=@{}
try {
    while ($record=$view.Fetch()) {
        $key=$record.StringData(3)
        $name=$record.StringData(4)
        if ($key -match '\\UserChoice($|\\)' -or $key -match '^Software\\Classes\\\.[^\\]+$') {
            throw "Unexpected default app change for $key"
        }
        if ($record.IntegerData(2) -eq 1) { $rows["$key|$name"]=$record.StringData(5) }
    }
} finally { $view.Close() }

$count=0
foreach ($entry in Import-Csv -LiteralPath $Manifest) {
    $ext=$entry.Extension
    $prog="RaveMP.$ext"
    if ($rows["Software\RAVE MP\Capabilities\FileAssociations|.$ext"] -ne $prog -or
        $rows["Software\Classes\$prog\DefaultIcon|"] -ne ('"[#PlayerExe]",-' + $entry.Resource) -or
        $rows["Software\Classes\$prog\shell\open\command|"] -ne '"[#PlayerExe]" "%1"' -or
        !$rows.ContainsKey("Software\Classes\.$ext\OpenWithProgids|$prog")) {
        throw "Incomplete Windows registration for .$ext"
    }
    foreach ($offset in -800,-400,0,400) {
        $id=[int]$entry.Resource+$offset
        foreach ($side in 16,20,24,32,40,48,64,96,128,256) {
            $icon=[System.Drawing.Icon]::ExtractIcon($playerPath,-$id,$side)
            if (!$icon) { throw "Missing icon $id ($ext)" }
            try {
                if ($icon.Width -ne $side -or $icon.Height -ne $side) { throw "Invalid $side px icon $id" }
                $count++
            } finally { $icon.Dispose() }
        }
    }
}
if ($count -ne 1120) { throw "Unexpected number of icon checks ($count)." }
Write-Output "Verified $count icon extractions and 28 MSI associations."
