# Run from the repository root after make-video-fixtures.ps1.
$ErrorActionPreference = 'Stop'
$null = New-Item -Path target/format-check -ItemType Directory -Force
@'
1
00:00:00,000 --> 00:00:04,000
Caption check

2
00:00:04,000 --> 00:00:06,000
Second cue
'@ | Set-Content -Encoding ascii target/format-check/sidecar.srt
Copy-Item target/video-check/1080p.mp4 target/format-check/sidecar.mp4 -Force
ffmpeg -v error -y -i target/video-check/1080p.mp4 -f lavfi -i anullsrc=r=48000:cl=stereo -i target/format-check/sidecar.srt -map 0:v -map 1:a -map 1:a -map 2:s -c:v copy -c:a aac -c:s srt -metadata:s:a:0 language=eng -metadata:s:a:1 language=fra -t 6 target/format-check/tracks.mkv
if ($LASTEXITCODE) {throw 'Video fixture failed'}
ffmpeg -v error -y -f lavfi -i testsrc=size=240x135:rate=8 -t 2 target/format-check/animated.gif
if ($LASTEXITCODE) {throw 'GIF fixture failed'}
foreach ($ext in @('ico','ppm','tga')) {
    ffmpeg -v error -y -f lavfi -i testsrc=size=128x128 -frames:v 1 "target/format-check/check.$ext"
    if ($LASTEXITCODE) {throw "Image fixture failed for $ext"}
}
