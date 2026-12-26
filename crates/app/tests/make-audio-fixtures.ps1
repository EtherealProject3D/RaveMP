# Generate silent local test streams. The short noise sample is for muted analyzer checks.
$ErrorActionPreference = 'Stop'
$dir = New-Item -ItemType Directory -Path 'target\audio-check' -Force
foreach ($file in @('01.flac','03.mp3','05.wav','06.ogg','07.m4a','08.aac','09.opus','10.flac')) {
    $dest = Join-Path $dir.FullName $file
    if (Test-Path -LiteralPath $dest) {continue}
    $duration = if ($file -eq '01.flac') {272} else {9}
    $source = if ($file -eq '10.flac') {'anoisesrc=color=pink:amplitude=0.001:sample_rate=44100'} else {'anullsrc=r=44100:cl=stereo'}
    $cover = @()
    $tags = @('-metadata',"title=Silence $file")
    if ($file -eq '01.flac') {
        $cover = @('-i','Branding\Play-Stacks\Icons\B-Motion.png','-map','0:a','-map','1:v','-c:v','copy','-disposition:v','attached_pic')
        $tags = @('-metadata','title=Afterglow','-metadata','artist=Mira Vale','-metadata','album=Coastal Light','-metadata','date=2026')
    }
    ffmpeg -v error -n -f lavfi -i $source @cover -t $duration @tags $dest
    if ($LASTEXITCODE -ne 0) {throw "Could not create $file"}
}
foreach ($file in @('02.mp4','04.jpg','broken.mp3')) {
    $dest = Join-Path $dir.FullName $file
    if (!(Test-Path -LiteralPath $dest)) {New-Item -ItemType File -Path $dest | Out-Null}
}
# Include the other two viewers when their local fixtures are available.
if ((Test-Path 'target\video-check\1080p.mp4') -and (Test-Path 'target\image-check\03.png')) {
    $mixed = New-Item -ItemType Directory -Path "$dir\mixed" -Force
    Copy-Item -LiteralPath "$dir\01.flac",'target\image-check\03.png',"$dir\05.wav" -Destination $mixed
    Copy-Item -LiteralPath 'target\video-check\1080p.mp4' -Destination "$mixed\02.mp4"
}
$review = New-Item -ItemType Directory -Path 'target\review' -Force
$testList = @{ name = 'Unavailable test'; paths = @("$dir\missing-file.flac", "$dir\03.mp3") }
ConvertTo-Json -InputObject @($testList) -Depth 4 | Set-Content -LiteralPath "$review\playlists-audioMissing.json" -Encoding utf8NoBOM
