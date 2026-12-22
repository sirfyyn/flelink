# FLE Link installer for Windows (PowerShell 5.1+).
#   irm https://flelink.run/install.ps1 | iex
# Downloads ONE file, checks its SHA-256 and that it starts, installs to %LOCALAPPDATA%\FLELink\bin and adds it to your user
# PATH (this window included). Then offers the desktop app (the Studio in its own window): its setup, checked against the
# release's SHA256SUMS. No administrator rights, no Python, no git.
# With variables: $env:FLE_APP = 'yes' or 'no' answers the app question; FLE_BIN_DIR, FLE_REPO, FLE_URL_BASE.
# With an NVIDIA driver of release 580 or newer it installs the FLE 2.0 package instead (engine, FLE Link 2.0 and the recipes
# in one folder below %LOCALAPPDATA%\FLE, reached through the junction FLE\current, which goes on the user PATH); an FLE
# Link 0.1.x found in FLELink\bin is kept as flelink-0.1.exe (it still runs Tess v1). $env:FLE_LINE = '1' or '2' chooses
# the line, $env:FLE2_TAG the FLE release (default below), $env:FLE_DATA_DIR the folder.
param([string]$BinDir = $(if ($env:FLE_BIN_DIR) { $env:FLE_BIN_DIR } else { Join-Path $env:LOCALAPPDATA 'FLELink\bin' }),
      [string]$Repo = $(if ($env:FLE_REPO) { $env:FLE_REPO } else { 'sirfyyn/flelink' }), [string]$Base = $env:FLE_URL_BASE)

# Everything runs in a scope of its own: `irm | iex` runs in your session, and the settings below would otherwise stay in it.
& {
$ErrorActionPreference = 'Stop'
# Windows PowerShell 5.1 redraws its progress bar for every few kilobytes; with it a download takes many times as long
$ProgressPreference = 'SilentlyContinue'
# GitHub needs TLS 1.2, which Windows PowerShell 5.1 on an older Windows 10 does not offer by itself
try { [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12 } catch { }

function Say([string]$m) { Write-Host "==> $m" }
function Note([string]$m) { Write-Host "    $m" }
# a small text file from GitHub; Windows PowerShell 5.1 hands binary content types over as bytes
function Get-Text([string]$Url) {
  $c = (Invoke-WebRequest $Url -UseBasicParsing).Content
  if ($c -is [byte[]]) { $c = [Text.Encoding]::ASCII.GetString($c) }
  return [string]$c
}
# A running FLE Link (the Studio, the service) keeps its .exe locked, but Windows lets it be renamed: the old one is moved
# aside and goes with the next install.
function Install-File([string]$Src, [string]$Dst) {
  try { Copy-Item $Src $Dst -Force; return }
  catch {
    if (-not (Test-Path $Dst)) { throw }
    $aside = "$Dst.old-" + [DateTime]::Now.ToString('yyyyMMddHHmmss')
    Rename-Item $Dst (Split-Path $aside -Leaf) -Force
    Copy-Item $Src $Dst -Force
    Note "$(Split-Path $Dst -Leaf) was in use; the running one keeps going until it is closed"
  }
}
# The user PATH as written in the registry: [Environment] would expand %USERPROFILE% and friends and write them back fixed.
function Add-UserPath([string]$Dir) {
  $key = Get-Item 'HKCU:\Environment'
  $raw = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
  $parts = @($raw -split ';' | Where-Object { $_ })
  if ($parts -contains $Dir -or ([Environment]::ExpandEnvironmentVariables($raw) -split ';') -contains $Dir) { return $false }
  Set-ItemProperty 'HKCU:\Environment' -Name Path -Value (($parts + $Dir) -join ';') -Type ExpandString
  # tell Explorer and new terminals (a registry write alone reaches them only after signing in again)
  $n = 'FLELINK_INSTALL_' + [guid]::NewGuid().ToString('N')
  [Environment]::SetEnvironmentVariable($n, '1', 'User'); [Environment]::SetEnvironmentVariable($n, $null, 'User')
  return $true
}

try {
  $arch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
  if ($arch -eq 'ARM64') {
    if ([Environment]::OSVersion.Version.Build -lt 22000) { throw "Windows on ARM needs Windows 11 for FLE Link (it runs the x64 build, which Windows 10 on ARM cannot)" }
    Say "Windows on ARM: the x64 build runs through Windows' own emulation"
  } elseif ($arch -ne 'AMD64') { throw "there is no FLE Link build for $arch Windows (Windows x64 and Windows 11 on ARM)" }

  # --- which line: the FLE 2.0 package with a recent NVIDIA driver, FLE Link 0.1.x everywhere else ----------------------
  # the FLE 2.0 release this installer puts in place: raised with every FLE release
  $fle2Tag = if ($env:FLE2_TAG) { $env:FLE2_TAG } else { 'v2.0.4' }
  $fle2Repo = if ($env:FLE2_REPO) { $env:FLE2_REPO } else { 'sirfyyn/FastLocalExperts' }
  $driverMin = 580
  $line = if ($env:FLE_LINE) { $env:FLE_LINE } else { 'auto' }
  if ($line -eq 'auto') {
    $line = '1'
    if ($arch -eq 'AMD64' -and (Get-Command nvidia-smi -ErrorAction SilentlyContinue)) {
      $drv = 0
      try { $drv = [int](((& nvidia-smi --query-gpu=driver_version --format=csv,noheader 2>$null | Select-Object -First 1) -split '\.')[0]) } catch { }
      if ($drv -ge $driverMin) { $line = '2' }
      elseif ($drv -gt 0) { Note "FLE 2.0 needs an NVIDIA driver of release $driverMin or newer (this one: $drv); installing FLE Link 0.1.x" }
    }
  }
  if ($line -ne '1' -and $line -ne '2') { throw "FLE_LINE is 1 or 2, not $line" }
  if ($line -eq '2' -and $arch -ne 'AMD64') { throw "the FLE 2.0 package is for Windows x64 with an NVIDIA GPU; here use FLE Link 0.1.x (`$env:FLE_LINE = '1')" }

  # FLE 2.0, run after FLE Link 0.1.x is in place (below): 0.1.x then stays as flelink-0.1.exe for the models FLE 2.0 has no
  # recipes for yet (Rin, DeepSeek V4.1 Flash with DSpark, Katy) and for Tess v1
  $installFle2 = {
    $data = if ($env:FLE_DATA_DIR) { $env:FLE_DATA_DIR } else { Join-Path $env:LOCALAPPDATA 'FLE' }
    $b2 = "https://github.com/$fle2Repo/releases/download/$fle2Tag"
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ("fle-" + [guid]::NewGuid())
    New-Item -ItemType Directory -Path $tmp | Out-Null
    try {
      $sums = (Get-Text "$b2/SHA256SUMS") -split "`n"
      $row = $sums | Where-Object { $_ -match 'fle-[0-9a-f]+-bin-win-cuda-[0-9.]+-x64\.zip\s*$' } | Select-Object -First 1
      if (-not $row) { throw "the FLE $fle2Tag release lists no Windows package" }
      $want, $zip = $row.Trim() -split '\s+'
      Say "Downloading $zip (FLE $($fle2Tag.TrimStart('v')): engine, FLE Link and recipes)"
      Invoke-WebRequest "$b2/$zip" -OutFile "$tmp\$zip" -UseBasicParsing
      $got = (Get-FileHash "$tmp\$zip" -Algorithm SHA256).Hash.ToLower()
      if ($want.ToLower() -ne $got) { throw "checksum mismatch (wanted $want, got $got); nothing was installed" }
      Say "Checksum ok"
      $dir = [IO.Path]::GetFileNameWithoutExtension($zip)
      Expand-Archive "$tmp\$zip" -DestinationPath "$tmp\$dir" -Force
      if (-not ((Test-Path "$tmp\$dir\flelink.exe") -and (Test-Path "$tmp\$dir\llama-server.exe"))) { throw "the package has no flelink.exe and llama-server.exe" }
      # does it start here? A program that cannot start is not installed (what is there stays as it is)
      $check = ''
      try { $check = (& "$tmp\$dir\flelink.exe" --version 2>&1 | Out-String).Trim() } catch { $check = $_.Exception.Message }
      if ($LASTEXITCODE -ne 0 -or $check -notmatch '^flelink ') {
        $why = if ($LASTEXITCODE -eq -1073741515) { 'a system library is missing (for example VCRUNTIME140.dll; the Microsoft Visual C++ Redistributable at https://aka.ms/vs/17/release/vc_redist.x64.exe brings it)' } else { "exit code ${LASTEXITCODE}: $check" }
        throw "FLE Link 2.0 does not start on this machine: $why. Nothing was installed. Please report this at https://github.com/$Repo/issues"
      }
      New-Item -ItemType Directory -Force -Path $data | Out-Null
      $dst = Join-Path $data $dir
      # the same version again: the old folder is moved aside first (it fails while that FLE Link or engine still runs)
      if (Test-Path $dst) {
        try { Rename-Item $dst ("$dir.old-" + [DateTime]::Now.ToString('yyyyMMddHHmmss')) -Force }
        catch { throw "FLE $fle2Tag is installed and in use; close FLE Link and the engine, then run the installer again" }
      }
      Move-Item "$tmp\$dir" $dst
      # FLE\current points at the installed folder: a junction needs no administrator rights, and FLE Link finds the
      # engine next to itself through it
      $cur = Join-Path $data 'current'
      if (Test-Path $cur) { (Get-Item $cur -Force).Delete() }
      New-Item -ItemType Junction -Path $cur -Target $dst | Out-Null
      Get-ChildItem $data -Directory -Filter '*.old-*' -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
      Say "Installed $dst"
      # FLE Link 0.1.x in FLELink\bin would come first on the PATH: it stays usable as flelink-0.1.exe
      foreach ($n in 'flelink', 'fle') {
        $old = Join-Path $BinDir "$n.exe"
        if (Test-Path $old) {
          $v = ''; try { $v = (& $old --version 2>&1 | Out-String).Trim() } catch { }
          if ($v -match '^flelink 0\.') {
            $keep = Join-Path $BinDir "$n-0.1.exe"
            if (Test-Path $keep) { Remove-Item $keep -Force -ErrorAction SilentlyContinue }
            Rename-Item $old "$n-0.1.exe" -Force
            if ($n -eq 'flelink') { Say "FLE Link 0.1.x is now $BinDir\flelink-0.1.exe (Rin, DeepSeek V4.1 Flash, Katy, Tess v1)" }
          }
        }
      }
      if (Add-UserPath $cur) { Say "Added $cur to your PATH" }
      if (($env:Path -split ';') -notcontains $cur) { $env:Path = "$cur;$env:Path" }
      Say "Installed flelink ($check)"
      Write-Host "`nDone. Start with:"
      Write-Host "  flelink run tess-35b-a3b         Tess v2 on a 32 GB card (24 GB: tess-35b-a3b-24gb, 16 GB: tess-35b-a3b-16gb)"
      Write-Host "  flelink                          the terminal interface"
      if (Test-Path (Join-Path $BinDir 'flelink-0.1.exe')) { Write-Host "  flelink-0.1                      FLE Link 0.1.x: Rin, DeepSeek V4.1 Flash, Katy, Tess v1" }
      Write-Host "`nflelink works in this window now; terminals that were already open find it after a restart."
    } finally { Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue }
  }
  if ($line -eq '2') { Say "First FLE Link 0.1.x (kept as flelink-0.1 for the models of the 1.x engines), then FLE 2.0" }

  # --- FLE Link 0.1.x ----------------------------------------------------------------------------------------------------
  if (-not $Base) {
    # the newest release from the redirect of /releases/latest (no API: its hourly limit runs out on shared networks)
    $tag = $null
    try {
      $r = Invoke-WebRequest "https://github.com/$Repo/releases/latest" -Method Head -UseBasicParsing
      $u = if ($r.BaseResponse.ResponseUri) { $r.BaseResponse.ResponseUri.AbsoluteUri } else { $r.BaseResponse.RequestMessage.RequestUri.AbsoluteUri }
      if ($u -match '/releases/tag/([^/?#]+)') { $tag = $Matches[1] }
    } catch { }
    if (-not $tag) {
      try { $tag = (Invoke-RestMethod "https://api.github.com/repos/$Repo/releases/latest").tag_name } catch { }
    }
    if (-not $tag) { throw "could not reach GitHub to find the newest release of $Repo (check the internet connection or a proxy)" }
    $Base = "https://github.com/$Repo/releases/download/$tag"
  }
  $version = if ($Base -match '/v([0-9][^/]*)$') { $Matches[1] } else { '' }
  $file = 'flelink-x86_64-pc-windows-msvc.zip'
  $tmp = Join-Path ([IO.Path]::GetTempPath()) ("flelink-" + [guid]::NewGuid())
  New-Item -ItemType Directory -Path $tmp | Out-Null
  try {
    Say ("Downloading $file" + $(if ($version) { " (FLE Link $version)" } else { '' }))
    Invoke-WebRequest "$Base/$file" -OutFile "$tmp\$file" -UseBasicParsing
    $want = ((Get-Text "$Base/$file.sha256").Trim() -split '\s+')[0].ToLower()
    $got = (Get-FileHash "$tmp\$file" -Algorithm SHA256).Hash.ToLower()
    if ($want -ne $got) { throw "checksum mismatch (wanted $want, got $got); nothing was installed" }
    Say "Checksum ok"
    Expand-Archive "$tmp\$file" -DestinationPath $tmp -Force
    if (-not (Test-Path "$tmp\flelink.exe")) { throw "the archive has no flelink.exe" }
    # does it start here? A program that cannot start is not installed (an older one, if any, stays as it is)
    $check = ''
    try { $check = (& "$tmp\flelink.exe" --version 2>&1 | Out-String).Trim() } catch { $check = $_.Exception.Message }
    if ($LASTEXITCODE -ne 0 -or $check -notmatch '^flelink ') {
      $why = if ($LASTEXITCODE -eq -1073741515) { 'a system library is missing (for example VCRUNTIME140.dll; the Microsoft Visual C++ Redistributable at https://aka.ms/vs/17/release/vc_redist.x64.exe brings it)' } else { "exit code ${LASTEXITCODE}: $check" }
      throw "the program does not start on this machine: $why. Nothing was installed. Please report this at https://github.com/$Repo/issues"
    }
    New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
    Get-ChildItem $BinDir -Filter '*.exe.old-*' -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
    Install-File "$tmp\flelink.exe" "$BinDir\flelink.exe"
    Say "Installed $BinDir\flelink.exe ($check)"
    # the short name `fle`: a copy of the same program (Windows has no plain links without extra rights), kept up to date;
    # another program of that name stays
    $fle = "$BinDir\fle.exe"
    $ours = -not (Test-Path $fle)
    if (-not $ours) { try { $ours = ((& $fle --version 2>&1 | Out-String) -match '^flelink ') } catch { $ours = $false } }
    if ($ours) { Install-File "$tmp\flelink.exe" $fle; Say "Installed $fle (short name)" }
    # flelink-0.1: the name the site gives for the models of the 1.x engines (Rin, DeepSeek V4.1 Flash, Katy); here the same
    # program (with FLE 2.0 below, it is FLE Link 0.1.x beside FLE Link 2.0)
    if ($line -eq '1') { Install-File "$tmp\flelink.exe" "$BinDir\flelink-0.1.exe" }
    if (Add-UserPath $BinDir) { Say "Added $BinDir to your PATH" }
    # this window too: `irm | iex` runs in it, so `flelink` works right away
    if (($env:Path -split ';') -notcontains $BinDir) { $env:Path = "$env:Path;$BinDir" }
    if ($line -eq '2') { & $installFle2; return }

    # the desktop app: the same Studio in a window
    $app = $env:FLE_APP
    if (-not $app) {
      $app = 'no'
      if ([Environment]::UserInteractive -and $version) {
        $a = Read-Host "`nAlso install the desktop app (the Studio in its own window)? [y/N]"
        if ($a -match '^(y|yes|j|ja)$') { $app = 'yes' }
      }
    }
    if ($app -eq 'yes') {
      if (-not $version) { throw "cannot tell the release version for the app; set `$env:FLE_APP = 'no'" }
      $setup = "FLE.Link_${version}_x64-setup.exe"
      Say "Downloading the desktop app ($setup)"
      Invoke-WebRequest "$Base/$setup" -OutFile "$tmp\$setup" -UseBasicParsing
      $sums = (Get-Text "$Base/SHA256SUMS") -split "`n"
      $line = $sums | Where-Object { $_ -match ("\s" + [regex]::Escape($setup) + "\s*$") } | Select-Object -First 1
      $want = if ($line) { ($line.Trim() -split '\s+')[0].ToLower() } else { '' }
      $got = (Get-FileHash "$tmp\$setup" -Algorithm SHA256).Hash.ToLower()
      if (-not $want -or $want -ne $got) { throw "checksum mismatch for $setup; the app was not installed (the program is)" }
      Say "Checksum ok, starting the app's setup (not signed: if Windows asks, choose More info, then Run anyway)"
      Start-Process -FilePath "$tmp\$setup" -Wait
    }
    Write-Host "`nDone. Start with:"
    Write-Host "  flelink          the terminal interface (first run sets everything up)"
    Write-Host "  flelink studio   the browser interface"
    Write-Host "  flelink system   what this machine can do"
    if ($app -eq 'yes') { Write-Host "  the app          FLE Link in the Start menu" }
    Write-Host "`nflelink works in this window now; terminals that were already open find it after a restart."
  } finally { Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue }
} catch {
  # one plain sentence instead of a red stack trace; no `exit`, which would close the window `irm | iex` runs in
  Write-Host "`nerror: $($_.Exception.Message)" -ForegroundColor Red
}
}
