# D54's second criterion, on GitHub's Windows runner: the package signed with a certificate made for
# this run, installed, its process started with its window, upgraded and removed. No device sounds
# here: a meeting folder is placed, nothing is recorded. The private key never leaves this machine's
# store, and goes with it; the public certificate stays beside the package, for a colleague to trust.
param([Parameter(Mandatory)][string]$Artefacts, [Parameter(Mandatory)][string]$Out)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot

function Check([string]$What, [bool]$Held) {
    Write-Output "  $(if ($Held) { 'ok  ' } else { 'FAIL' })  $What"
    if (-not $Held) { throw "trial: $What" }
}
function Wait-For([string]$What, [int]$Seconds, [scriptblock]$Until) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        $got = & $Until
        if ($got) { return $got }
        Start-Sleep -Seconds 2
    }
    throw "trial: $What, not within $Seconds s"
}

# Windows gives the package no data of its own for a folder already in the real AppData: the logs awaited
# below would never come, and a user's own Kitokey is no place for a trial. Said here, not after a wait.
# The third is the web engine's, named after the application's id.
foreach ($folder in (Join-Path $env:LOCALAPPDATA 'Kitokey'), (Join-Path $env:APPDATA 'kitokey'),
    (Join-Path $env:LOCALAPPDATA 'com.napkinstack.Kitokey')) {
    Check "no Kitokey outside a package has left its folder here: $folder" (-not (Test-Path $folder))
}

$identity = Get-Content (Join-Path $here 'identity.json') -Raw | ConvertFrom-Json
$version = (Get-Content (Join-Path $Artefacts 'shell/VERSION') -Raw).Trim()
$first = Join-Path $Out "Kitokey-$version-x64.msix"
$parts = $version.Split('.')
$later = "$($parts[0]).$($parts[1]).$([int]$parts[2] + 1)"
& python (Join-Path $here 'msix.py') $Artefacts $later $env:RUNNER_TEMP | Out-Host
if ($LASTEXITCODE) { throw "trial: the later version was not made" }
$second = Join-Path $env:RUNNER_TEMP "Kitokey-$later-x64.msix"

$certificate = New-SelfSignedCertificate -Type Custom -KeyUsage DigitalSignature `
    -CertStoreLocation 'Cert:\CurrentUser\My' -NotAfter (Get-Date).AddDays(30) `
    -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}') `
    -Subject $identity.publisher -FriendlyName 'Kitokey, this run only'
$public = Join-Path $Out 'Kitokey-this-run.cer'
Export-Certificate -Cert $certificate -FilePath $public | Out-Null
Import-Certificate -FilePath $public -CertStoreLocation 'Cert:\LocalMachine\TrustedPeople' | Out-Null
try {
    # No trial sends a report (D265). The package's is started by Windows, with the user's variables and not this script's.
    $env:KITOKEY_REPORTS = 'none'
    [Environment]::SetEnvironmentVariable('KITOKEY_REPORTS', 'none', 'User')
    $signtool = (Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64\signtool.exe' |
        Sort-Object FullName | Select-Object -Last 1).FullName
    foreach ($package in $first, $second) {
        & $signtool sign /fd SHA256 /sha1 $certificate.Thumbprint $package | Out-Host
        if ($LASTEXITCODE) { throw "trial: $package was not signed" }
    }

    function Start-Kitokey($Installed, $Local) {
        $logs = Join-Path $Local 'Kitokey\logs'
        $licenceRead = {
            @(Get-ChildItem $logs -Filter 'shell.*.jsonl' -ErrorAction SilentlyContinue | Get-Content |
                Where-Object { $_ -like '*"message":"shell.licence_read"*' })
        }
        $before = @(& $licenceRead).Count
        # The package's startup task as Windows holds it at this start (D84), said in the shell's log.
        $taskRead = {
            @(Get-ChildItem $logs -Filter 'shell.*.jsonl' -ErrorAction SilentlyContinue | Get-Content |
                Where-Object { $_ -like '*"message":"shell.startup_task"*' })
        }
        $tasksBefore = @(& $taskRead).Count
        Start-Process "shell:AppsFolder\$($Installed.PackageFamilyName)!Kitokey"
        $process = Wait-For 'its process with a window, from the package' 90 {
            Get-Process kitokey -ErrorAction SilentlyContinue |
                Where-Object { $_.MainWindowHandle -ne 0 -and $_.Path -like "$($Installed.InstallLocation)*" } |
                Select-Object -First 1
        }
        Check "the process runs from $($Installed.InstallLocation), its window open: $($process.MainWindowTitle)" $true
        $line = (Get-CimInstance Win32_Process -Filter "ProcessId = $($process.Id)").CommandLine
        Check "started with --window: $line" ($line -like '*--window*')
        # What the Store answers a package it did not install, read at the start and said in the
        # shell's log (D83): recorded here, and a recording not refused by it.
        $read = Wait-For 'the licence read at this start, in the log' 30 {
            $lines = @(& $licenceRead)
            if ($lines.Count -gt $before) { $lines[-1] }
        }
        $answer = $read | ConvertFrom-Json
        Write-Output "  the Store answered: licence $($answer.licence), refused $($answer.refused)"
        Check 'a recording is not refused by the licence read' ($answer.refused -eq $false)
        $task = Wait-For 'the startup task read at this start, in the log' 30 {
            $lines = @(& $taskRead)
            if ($lines.Count -gt $tasksBefore) { $lines[-1] }
        }
        $state = ($task | ConvertFrom-Json).state
        Write-Output "  the startup task, as Windows holds it: $state"
        # Off until the user turns it on in Settings, never by the package (#1085).
        Check "the startup task is off, as the package declares it: $state" ($state -eq 'Disabled')
        Stop-Process -Id $process.Id -Force
        Wait-For 'its process gone' 30 { -not (Get-Process kitokey -ErrorAction SilentlyContinue) } | Out-Null
    }

    Add-AppxPackage -Path $first
    $installed = Get-AppxPackage -Name $identity.name
    Check "installed, version $version.0" ($installed.Version -eq "$version.0")
    foreach ($program in 'kitokey', 'kitokey-capture', 'kitokey-transcription', 'kitokey-voices', 'kitokey-summary', 'kitokey-export', 'kitokey-send') {
        Check "$program.exe inside it" (Test-Path (Join-Path $installed.InstallLocation "$program.exe"))
    }
    # The Store updates the package; nothing in it updates itself (D102, criterion 2). A Tauri plugin is
    # routed by its name, so Tauri's updater registered in the shell leaves `updater` in its executable,
    # where the shell holds none today: the installed file is read, before the package's first start.
    $shell = [IO.File]::ReadAllBytes((Join-Path $installed.InstallLocation 'kitokey.exe'))
    $text = [Text.Encoding]::ASCII.GetString($shell)
    $at = $text.IndexOf('updater', [StringComparison]::Ordinal)
    if ($at -ge 0) {
        $from = [Math]::Max(0, $at - 40)
        Write-Output "  found at byte $at`: $($text.Substring($from, [Math]::Min(100, $text.Length - $from)) -replace '[^\x20-\x7e]', '.')"
    }
    Check 'no self-updater in the installed kitokey.exe: no `updater` in it' ($at -lt 0)
    $own = Join-Path $env:LOCALAPPDATA "Packages\$($installed.PackageFamilyName)\LocalCache"
    try {
        Start-Kitokey $installed (Join-Path $own 'Local')
    } finally {
        if (Test-Path $own) { Get-ChildItem $own -Recurse | ForEach-Object { Write-Output $_.FullName } }
    }
    Check "its logs are in the package's own data, as Windows redirects them" (Test-Path (Join-Path $own 'Local\Kitokey\logs'))
    Check "its web engine's folder is there too" (Test-Path (Join-Path $own 'Local\com.napkinstack.Kitokey'))

    $meeting = Join-Path ([Environment]::GetFolderPath('MyDocuments')) 'Kitokey\trial-meeting'
    New-Item -ItemType Directory -Force $meeting | Out-Null
    Set-Content (Join-Path $meeting 'transcript.md') 'A meeting placed by the trial.'
    $settings = Join-Path $own 'Roaming\kitokey\settings.toml'
    New-Item -ItemType Directory -Force (Split-Path $settings) | Out-Null
    Set-Content $settings 'welcomed = true'

    # What of the package still runs is listed, then closed by Windows as an update from the Store closes it:
    # an app of the package still running refused the upgrade one run in two (0x80073D02, #660).
    Get-Process | Where-Object { $_.Path -like "$($installed.InstallLocation)*" } |
        ForEach-Object { Write-Output "still running before the upgrade: $($_.Name) $($_.Id)" }
    Add-AppxPackage -Path $second -ForceApplicationShutdown
    $installed = Get-AppxPackage -Name $identity.name
    Check "upgraded over it, version $later.0" ($installed.Version -eq "$later.0")
    Check 'the meeting folder is still there' (Test-Path (Join-Path $meeting 'transcript.md'))
    Check 'the settings are still there' (Test-Path $settings)
    Start-Kitokey $installed (Join-Path $own 'Local')

    Remove-AppxPackage -Package $installed.PackageFullName
    Check 'removed' (-not (Get-AppxPackage -Name $identity.name))
    Check 'the meeting folder is still there' (Test-Path (Join-Path $meeting 'transcript.md'))
    Wait-For 'the settings gone with the package' 60 { -not (Test-Path $settings) } | Out-Null
    Check 'the settings went with it: certification.md says so' $true

    # D286: a person who used the zip, then the Store's package, then removed it. What stays under AppData
    # is what docs/privacy.md and docs/support.md name, no more and no less.
    $roots = [ordered]@{ '%LOCALAPPDATA%' = $env:LOCALAPPDATA; '%APPDATA%' = $env:APPDATA }
    function Get-Folders {
        foreach ($root in $roots.Keys) { Get-ChildItem $roots[$root] -Directory -Force | ForEach-Object { "$root\$($_.Name)" } }
    }
    $were = @(Get-Folders)
    $unpacked = Join-Path $env:RUNNER_TEMP 'zip-before-the-package'
    Expand-Archive (Join-Path $Out "Kitokey-$version-windows-x64.zip") $unpacked
    $zip = Start-Process (Join-Path $unpacked 'Kitokey\kitokey.exe') -PassThru
    $engine = Join-Path $env:LOCALAPPDATA 'com.napkinstack.Kitokey'
    Wait-For "the zip's Kitokey, its window open and its web engine's folder made" 90 {
        $zip.Refresh()
        if ($zip.HasExited) { throw "trial: the zip's Kitokey ended, code $($zip.ExitCode)" }
        $zip.MainWindowHandle -ne 0 -and (Test-Path $engine)
    } | Out-Null
    # Its web engine is Windows' own program, told by the folder it was given: none writes after this.
    $web = @(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'" |
        Where-Object { $_.CommandLine -like "*$engine*" } | ForEach-Object { $_.ProcessId })
    $running = @(Get-Process | Where-Object { $_.Path -like "$unpacked*" -or $web -contains $_.Id })
    $running | Stop-Process -Force -ErrorAction SilentlyContinue
    foreach ($one in $running) { Check "the zip's $($one.Name) ended" $one.WaitForExit(30000) }
    # The settings its first screen writes once answered, which nobody answers here.
    $settings = Join-Path $env:APPDATA 'kitokey\settings.toml'
    New-Item -ItemType Directory -Force (Split-Path $settings) | Out-Null
    Set-Content $settings 'welcomed = true'

    Add-AppxPackage -Path $first
    $installed = Get-AppxPackage -Name $identity.name
    $since = Get-Date
    Start-Kitokey $installed $env:LOCALAPPDATA
    $written = @(Get-ChildItem $engine -Recurse -File -Force -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $since })
    Write-Output "  the package wrote $($written.Count) files in the web engine's folder the zip had made"
    Remove-AppxPackage -Package $installed.PackageFullName
    Check 'removed, after the zip' (-not (Get-AppxPackage -Name $identity.name))
    $stay = @(Get-Folders | Where-Object { $were -notcontains $_ } | Sort-Object)
    $stay | ForEach-Object { Write-Output "  stays: $_" }
    $said = @(& python (Join-Path $here 'stays.py'))
    Check 'docs/privacy.md and docs/support.md name the same folders, in both languages' ($LASTEXITCODE -eq 0)
    Check "what stays is what they name: $($said -join ', ')" (-not (Compare-Object $stay $said))
} finally {
    [Environment]::SetEnvironmentVariable('KITOKEY_REPORTS', $null, 'User')
    Remove-Item "Cert:\LocalMachine\TrustedPeople\$($certificate.Thumbprint)" -ErrorAction SilentlyContinue
    Remove-Item "Cert:\CurrentUser\My\$($certificate.Thumbprint)" -ErrorAction SilentlyContinue
}
Write-Output 'trial: passed'
