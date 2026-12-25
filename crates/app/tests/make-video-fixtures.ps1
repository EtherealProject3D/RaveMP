# Run from the repository root. FFmpeg needs drawtext and libx264.
# Existing clips are never overwritten.
$ErrorActionPreference='Stop'
$clips=New-Item -ItemType Directory -Path 'target\video-check' -Force
foreach ($variant in @('1080p','Variable','4K')) {
    $output = Join-Path $clips.FullName "$variant.mp4"
    if (Test-Path -LiteralPath $output) { continue }
    $res=if($variant -eq '4K') {'3840x2160'} else {'1920x1080'}
    $vf="drawtext=fontfile='C\:/Windows/Fonts/consolab.ttf':text='%{n}':x=(w-tw)/2:y=(h-th)/2:fontsize=h/4:fontcolor=white:box=1:boxcolor=black:boxborderw=18"
    if($variant -eq 'Variable'){$vf += ",setpts='N+floor(N/3)+2*floor(N/7)'"}
    ffmpeg -v error -n -f lavfi -i "testsrc2=size=$($res):rate=30:duration=7" -vf $vf -fps_mode vfr -an -c:v libx264 -preset veryfast -threads 8 -g 90 -keyint_min 90 -sc_threshold 0 -bf 3 -pix_fmt yuv420p $output
    if($LASTEXITCODE -ne 0){throw "generation failed $variant"}
}
