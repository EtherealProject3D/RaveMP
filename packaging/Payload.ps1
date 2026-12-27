# Generate WiX input only from a fresh staging directory. Stable IDs follow relative paths.
function Get-FileId([string]$Relative) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $bytes = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($Relative.ToLowerInvariant()))
        return 'P' + [Convert]::ToHexString($bytes).Substring(0,32)
    } finally { $sha.Dispose() }
}

function Write-PlayerPayload([string]$Root, [string]$Name, [string]$Output, [object[]]$Extensions) {
    $w = [Text.StringBuilder]::new()
    $null = $w.AppendLine('<Wix xmlns="http://wixtoolset.org/schemas/v4/wxs"><Fragment>')
    $dirs = @{'.'='INSTALLFOLDER'; 'bin'='PlayerBin'}
    foreach ($dir in Get-ChildItem -LiteralPath $Root -Directory -Recurse | Sort-Object FullName) {
        $relative = [IO.Path]::GetRelativePath($Root,$dir.FullName)
        if (!$dirs.ContainsKey($relative)) { $dirs[$relative] = Get-FileId $relative }
        $parent = $dirs[[IO.Path]::GetRelativePath($Root,$dir.Parent.FullName)]
        $null = $w.AppendLine(('<DirectoryRef Id="{0}"><Directory Id="{1}" Name="{2}" /></DirectoryRef>' -f $parent,$dirs[$relative],[Security.SecurityElement]::Escape($dir.Name)))
    }
    $null = $w.AppendLine('<ComponentGroup Id="Payload">')
    foreach ($file in Get-ChildItem -LiteralPath $Root -Recurse -File) {
        $relative = [IO.Path]::GetRelativePath($Root,$file.FullName)
        $id = if ($relative -eq 'bin\RAVE MP.exe') { 'PlayerExe' } else { Get-FileId $relative }
        $parent = $dirs[[IO.Path]::GetRelativePath($Root,$file.DirectoryName)]
        $null = $w.AppendLine(('<Component Id="C{0}" Directory="{1}" Guid="*"><File Id="{0}" Source="{2}" KeyPath="yes" /></Component>' -f $id,$parent,[Security.SecurityElement]::Escape($file.FullName)))
    }
    $null = $w.AppendLine('</ComponentGroup><ComponentGroup Id="Verbs"><Component Id="OpenWith" Directory="INSTALLFOLDER" Guid="*">')
    $command = '&quot;[#PlayerExe]&quot; &quot;%1&quot;'
    $app = "Software\Classes\Applications\$Name.exe"
    $null = $w.AppendLine(('<RegistryValue Root="HKCU" Key="{0}\shell\open\command" Type="string" Value="{1}" KeyPath="yes"/>' -f $app,$command))
    $capabilities = "Software\$Name\Capabilities"
    $null = $w.AppendLine(('<RegistryValue Root="HKCU" Key="Software\RegisteredApplications" Name="{0}" Type="string" Value="{1}"/>' -f $Name,$capabilities))
    $null = $w.AppendLine(('<RegistryKey Root="HKCU" Key="{0}"><RegistryValue Name="ApplicationName" Type="string" Value="{1}"/><RegistryValue Name="ApplicationDescription" Type="string" Value="View images and play audio, video and playlists."/><RegistryValue Name="ApplicationIcon" Type="string" Value="&quot;[#PlayerExe]&quot;,0"/></RegistryKey>' -f $capabilities,$Name))
    foreach ($item in $Extensions) {
        $ext = $item.Extension
        $prog = "RaveMP.$ext"
        $null = $w.AppendLine(('<RegistryValue Root="HKCU" Key="{0}\FileAssociations" Name=".{1}" Type="string" Value="{2}"/>' -f $capabilities,$ext,$prog))
        $null = $w.AppendLine(('<RegistryValue Root="HKCU" Key="Software\Classes\.{0}\OpenWithProgids" Name="{1}" Type="string" Value=""/>' -f $ext,$prog))
        $null = $w.AppendLine(('<RegistryKey Root="HKCU" Key="Software\Classes\{0}"><RegistryValue Type="string" Value="{1} {2} file"/><RegistryKey Key="DefaultIcon"><RegistryValue Type="string" Value="&quot;[#PlayerExe]&quot;,-{3}"/></RegistryKey><RegistryKey Key="shell\open\command"><RegistryValue Type="string" Value="{4}"/></RegistryKey></RegistryKey>' -f $prog,$Name,$ext.ToUpperInvariant(),$item.Resource,$command))
        $key = "Software\Classes\SystemFileAssociations\.$ext\shell\RaveMP.Open"
        $null = $w.AppendLine(('<RegistryValue Root="HKCU" Key="{0}\SupportedTypes" Name=".{1}" Type="string" Value=""/>' -f $app,$ext))
        $null = $w.AppendLine(('<RegistryKey Root="HKCU" Key="{0}"><RegistryValue Type="string" Value="Open with RAVE MP"/><RegistryValue Name="MultiSelectModel" Type="string" Value="Single"/><RegistryValue Name="Icon" Type="string" Value="&quot;[#PlayerExe]&quot;,0"/><RegistryKey Key="command"><RegistryValue Type="string" Value="{1}"/></RegistryKey></RegistryKey>' -f $key,$command))
    }
    $null = $w.AppendLine('</Component></ComponentGroup></Fragment></Wix>')
    [IO.File]::WriteAllText($Output,$w.ToString())
}
