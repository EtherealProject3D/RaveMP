# Optional local image review inputs. Requires FFmpeg with drawtext.
$ErrorActionPreference = 'Stop'
$root = New-Item -ItemType Directory -Path 'target\image-check' -Force
$sub = New-Item -ItemType Directory -Path "$root\Subfolder" -Force
foreach ($file in @('01.jpg','03.png','05.jpeg','06.webp','07.bmp','08.gif','09.jpg','10.jpg','11.jpg','12.jpg','13.jpg','14.jpg','15.jpg','16.jpg','17.jpg','18.jpg','19.jpg','20.jpg','Subfolder\small.png')) {
    $dest = Join-Path $root.FullName $file
    if (Test-Path -LiteralPath $dest) {continue}
    $res = switch ($file) {
        'Subfolder\small.png' { '180x110' }
        '06.webp' { '800x1200' }
        '07.bmp' { '1024x768' }
        '08.gif' { '540x360' }
        '03.png' { '4096x2048' }
        default { '6000x4000' }
    }
    $label = [IO.Path]::GetFileName($file)
    $vf = "drawtext=fontfile='C\:/Windows/Fonts/consolab.ttf':text='$label':x=(w-tw)/2:y=(h-th)/2:fontsize=h/6:fontcolor=white:box=1:boxcolor=black:boxborderw=12"
    ffmpeg -v error -n -f lavfi -i "testsrc2=size=$res" -vf $vf -frames:v 1 -q:v 3 -update 1 $dest
    if ($LASTEXITCODE -ne 0) {throw "Fixture failed $file"}
}
# Extension-only entries for routing and error handling. No real media is needed.
foreach ($name in @('02.mp4','04.mp3','notes.txt','Subfolder\bad.jpg')) {
    $dest = Join-Path $root.FullName $name
    if (!(Test-Path -LiteralPath $dest)) {New-Item -ItemType File -Path $dest | Out-Null}
}
