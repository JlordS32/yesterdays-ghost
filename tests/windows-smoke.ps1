param([string]$Built = "target/release", [string]$Out = "smoke")

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Win -Name Dpi -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();'
[Win.Dpi]::SetProcessDPIAware() | Out-Null

$Built = (Resolve-Path $Built).Path
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$data = Join-Path $Out "data"
New-Item -ItemType Directory -Force $data | Out-Null
$env:GHOST_DIR = $data
$screen = [System.Windows.Forms.SystemInformation]::PrimaryMonitorSize

function Step { & "$Built/examples/drive.exe" @args; if ($LASTEXITCODE) { throw "drive failed: $args" } }
function Shot($name) {
    $picture = New-Object System.Drawing.Bitmap $screen.Width, $screen.Height
    $canvas = [System.Drawing.Graphics]::FromImage($picture)
    $canvas.CopyFromScreen(0, 0, 0, 0, $picture.Size)
    $picture.Save("$Out/$name.png")
}
function Check($what, $ok) {
    if (-not $ok) { Shot "failed"; throw "FAILED: $what" }
    Write-Host "ok: $what"
}
function Settings { Get-Content "$data/settings.txt" }

$now = Get-Date
$ms = [int][Math]::Max(0, ($now - $now.Date).TotalMilliseconds - 60000)
foreach ($back in 1..3) {
    & "$Built/examples/fake.exe" $data $now.AddDays(-$back).ToString("yyyy-MM-dd") $ms 10 $screen.Width $screen.Height
}
$rings = & "$Built/examples/course.exe" $data
Set-Content "$data/settings.txt" "recording=on", "ghost=on"

$app = Start-Process "$Built/yesterdays-ghost.exe" -PassThru
Start-Sleep 4
Check "the app is running" (-not $app.HasExited)
Shot "1-ghost"

Step "keys 17 18 71" "wait 300" "glide $($rings[0]) 200" "wait 500"
Shot "2-race"
Start-Sleep -Milliseconds 2700
$moves = $rings[1..($rings.Count - 1)] | ForEach-Object { "glide $_ 120" }
Step @moves
Start-Sleep -Milliseconds 400
Shot "3-won"
Check "winning saves the best run" (Test-Path "$data/best.run")
Check "winning starts a streak" ((Settings) -contains "win-streak=1")
Step "keys 17 18 71" "wait 400"
Shot "4-rematch"
Step "keys 27" "wait 200"

$middle = "$([int]($screen.Width / 3)) $([int]($screen.Height / 3))"
Step "glide $middle 100" "menu"
Shot "5-menu"
Step "keys 40" "keys 40" "keys 40" "keys 40" "keys 39" "wait 200" "keys 40" "keys 40" "keys 13" "wait 2000"
Check "the week can haunt you" ((Settings) -contains "haunted-by=week")
Shot "6-week"

Step "menu" "keys 38" "keys 38" "keys 13" "wait 500"
$run = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
Check "start with Windows can be turned on" ((Get-ItemProperty $run).YesterdaysGhost -like "*yesterdays-ghost.exe*")
$approved = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
if (-not (Test-Path $approved)) { New-Item $approved -Force | Out-Null }
Set-ItemProperty $approved YesterdaysGhost ([byte[]](3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)) -Type Binary
Step "menu" "keys 38" "keys 38" "keys 13" "wait 500"
Check "start with Windows undoes a block in Task Manager" ((Get-ItemProperty $run).YesterdaysGhost -and -not (Get-ItemProperty $approved).YesterdaysGhost)
Step "menu" "keys 38" "keys 38" "keys 13" "wait 500"
Check "start with Windows can be turned off" (-not (Get-ItemProperty $run).YesterdaysGhost)

$before = $app.TotalProcessorTime
Start-Sleep 5
$app.Refresh()
$share = ($app.TotalProcessorTime - $before).TotalMilliseconds / 50
Write-Host "processor while haunting: $share % of one core, memory: $([int]($app.WorkingSet64 / 1MB)) MB, handles: $($app.HandleCount)"

$today = "$data/$($now.ToString('yyyy-MM-dd')).ghost"
Check "today is being recorded" (Test-Path $today)
Step "menu" "keys 38" "keys 38" "keys 38" "keys 38" "keys 13" "wait 700"
Shot "7-delete"
Step "keys 37" "keys 13" "wait 700"
Check "recordings can be deleted" (-not (Test-Path "$data/best.run"))

Step "menu" "keys 38" "keys 13"
Check "quit closes the app" $app.WaitForExit(8000)
