# lumbak: install, update or uninstall from PowerShell.
#
#   irm https://raw.githubusercontent.com/Joansitoh/lumbak/main/install.ps1 | iex
#
# Options (as environment variables, since `iex` takes no arguments):
#   $env:LUMBAK_NIGHTLY = 1   the newest nightly (pre-release) instead of the newest stable release
#   $env:LUMBAK_YES = 1       no questions: install or update, whatever is newer
# or run it as a script block: & ([scriptblock]::Create((irm <url>))) -Nightly -Yes [-Uninstall]
#
# It downloads the installer from this repo's GitHub Releases only, checks it against the SHA-256
# GitHub lists for it, and runs it silently (per user, no admin). Nothing is left in %TEMP%.
# It never calls `exit`: piped into `iex`, that would close the user's terminal.

param([switch]$Nightly, [switch]$Yes, [switch]$Uninstall)

& {
    param([bool]$Nightly, [bool]$Yes, [bool]$Uninstall)
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

    $Repo = 'Joansitoh/lumbak'
    $Key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\lumbak'
    $Nightly = $Nightly -or [bool]$env:LUMBAK_NIGHTLY
    $Yes = $Yes -or [bool]$env:LUMBAK_YES
    $es = (Get-UICulture).TwoLetterISOLanguageName -eq 'es'
    function T([string]$en, [string]$sp) { if ($es) { $sp } else { $en } }

    # ---- output ----
    function Step([string]$text) { Write-Host '  > ' -ForegroundColor Cyan -NoNewline; Write-Host $text }
    function Ok([string]$text) { Write-Host '  + ' -ForegroundColor Green -NoNewline; Write-Host $text }
    function Note([string]$text) { Write-Host "    $text" -ForegroundColor DarkGray }
    function Fail([string]$text) { Write-Host '  x ' -ForegroundColor Red -NoNewline; Write-Host $text -ForegroundColor Red }
    function Ask([string]$text, [bool]$default) {
        if ($Yes) { return $default }
        $hint = if ($default) { T '[Y/n]' '[S/n]' } else { T '[y/N]' '[s/N]' }
        Write-Host '  ? ' -ForegroundColor Yellow -NoNewline
        $a = (Read-Host "$text $hint").Trim().ToLower()
        if ($a -eq '') { return $default }
        return $a -in @('y', 'yes', 's', 'si', 'sí')
    }
    function Choose([string]$text, [object[]]$options) {
        # $options: @(key, label) pairs; the first is the default.
        if ($Yes) { return $options[0][0] }
        Write-Host '  ? ' -ForegroundColor Yellow -NoNewline; Write-Host $text
        foreach ($o in $options) { Write-Host "      [$($o[0].ToUpper())] " -ForegroundColor Yellow -NoNewline; Write-Host $o[1] }
        while ($true) {
            $a = (Read-Host "    $(T 'Choice' 'Opción') [$($options[0][0].ToUpper())]").Trim().ToLower()
            if ($a -eq '') { return $options[0][0] }
            foreach ($o in $options) { if ($a -eq $o[0]) { return $a } }
        }
    }

    Write-Host ''
    Write-Host '  lumbak' -ForegroundColor Cyan -NoNewline
    Write-Host (T '  a better taskbar for Windows' '  una barra de tareas mejor para Windows') -ForegroundColor DarkGray
    Write-Host ''

    if ([Environment]::OSVersion.Version.Major -lt 10 -or -not [Environment]::Is64BitOperatingSystem) {
        return Fail (T 'lumbak needs 64-bit Windows 10 or 11.' 'lumbak necesita Windows 10 u 11 de 64 bits.')
    }

    # ---- what's installed ----
    $installed = Get-ItemProperty $Key -ErrorAction SilentlyContinue
    $current = if ($installed) { [string]$installed.DisplayVersion } else { $null }
    $uninstaller = if ($installed) { ([string]$installed.UninstallString).Trim('"') } else { $null }

    function Remove-Lumbak {
        if (-not $uninstaller -or -not (Test-Path $uninstaller)) { return Fail (T "lumbak's uninstaller wasn't found." 'No se encuentra el desinstalador de lumbak.') }
        Step (T 'Uninstalling lumbak...' 'Desinstalando lumbak...')
        $p = Start-Process $uninstaller -ArgumentList '/S' -Wait -PassThru
        # The NSIS uninstaller copies itself to %TEMP% and returns at once: wait for the folder to go.
        $dir = Split-Path $uninstaller
        for ($i = 0; $i -lt 60 -and (Test-Path (Join-Path $dir 'lumbak.exe')); $i++) { Start-Sleep -Milliseconds 500 }
        if ($p.ExitCode -ne 0 -or (Test-Path (Join-Path $dir 'lumbak.exe'))) { return Fail (T 'The uninstall did not finish.' 'La desinstalación no ha terminado.') }
        Ok (T 'lumbak was uninstalled. Your taskbar is back; your settings stay in %APPDATA%\lumbak.' 'lumbak se ha desinstalado. Tu barra de tareas ha vuelto; tus ajustes siguen en %APPDATA%\lumbak.')
    }

    if ($Uninstall) {
        if (-not $current) { return Ok (T "lumbak isn't installed." 'lumbak no está instalado.') }
        if (Ask (T "Uninstall lumbak $current?" "¿Desinstalar lumbak $current?") $true) { Remove-Lumbak }
        return
    }

    # ---- the release to install ----
    Step (T 'Looking for the newest version...' 'Buscando la última versión...')
    try {
        $releases = Invoke-RestMethod "https://api.github.com/repos/$Repo/releases?per_page=30" -Headers @{ 'User-Agent' = 'lumbak-install'; Accept = 'application/vnd.github+json' }
    } catch {
        return Fail ((T "Couldn't reach GitHub: " 'No se ha podido conectar con GitHub: ') + $_.Exception.Message)
    }
    $version = { param($r) [version]($r.tag_name.TrimStart('v')) }
    $release = $releases |
        Where-Object { -not $_.draft -and ($Nightly -or -not $_.prerelease) -and ($_.assets | Where-Object name -like '*-setup.exe') } |
        Sort-Object { & $version $_ } -Descending | Select-Object -First 1
    if (-not $release) { return Fail (T 'No release to install was found.' 'No se ha encontrado ninguna versión para instalar.') }
    $latest = $release.tag_name.TrimStart('v')
    $asset = $release.assets | Where-Object name -like '*-setup.exe' | Select-Object -First 1
    $channel = if ($release.prerelease) { T 'nightly' 'de prueba' } else { T 'stable' 'estable' }

    # ---- what to do ----
    $update = $false
    if (-not $current) {
        Note (T "lumbak $latest ($channel) will be installed for your user. No admin rights needed." "Se instalará lumbak $latest ($channel) para tu usuario. No hace falta ser administrador.")
        if (-not (Ask (T 'Install it?' '¿Instalarlo?') $true)) { return Note (T 'Nothing was changed.' 'No se ha cambiado nada.') }
    } elseif ([version]$current -lt [version]$latest) {
        Ok (T "lumbak $current is installed." "lumbak $current está instalado.")
        $c = Choose (T "Version $latest ($channel) is out." "Ha salido la versión $latest ($channel).") @(
            @('a', (T "Update to $latest" "Actualizar a $latest")),
            @('d', (T 'Uninstall' 'Desinstalar')),
            @('s', (T 'Leave it as it is' 'Dejarlo como está')))
        if ($c -eq 'd') { return Remove-Lumbak }
        if ($c -eq 's') { return Note (T 'Nothing was changed.' 'No se ha cambiado nada.') }
        $update = $true
    } else {
        $newer = [version]$current -gt [version]$latest
        Ok ((T "lumbak $current is installed" "lumbak $current está instalado") + $(if ($newer) { T ", newer than the $channel $latest." ", más nueva que la $channel $latest." } else { T ': the newest.' ': es la última.' }))
        if ($newer -and -not $Nightly) { Note (T 'Nightlies: set $env:LUMBAK_NIGHTLY = 1 first.' 'Versiones de prueba: pon antes $env:LUMBAK_NIGHTLY = 1.') }
        if ($Yes) { return }
        $c = Choose (T 'What do you want to do?' '¿Qué quieres hacer?') @(
            @('s', (T 'Nothing' 'Nada')),
            @('r', (T "Reinstall $latest (repairs it; your settings stay)" "Reinstalar $latest (lo repara; tus ajustes se quedan)")),
            @('d', (T 'Uninstall' 'Desinstalar')))
        if ($c -eq 'd') { return Remove-Lumbak }
        if ($c -eq 's') { return Note (T 'Nothing was changed.' 'No se ha cambiado nada.') }
        $update = $true
    }

    # ---- download ----
    $dir = Join-Path ([IO.Path]::GetTempPath()) ("lumbak-install-" + [guid]::NewGuid().ToString('N').Substring(0, 8))
    New-Item -ItemType Directory $dir | Out-Null
    $setup = Join-Path $dir $asset.name
    try {
        $mb = '{0:N1} MB' -f ($asset.size / 1MB)
        Step ((T "Downloading lumbak $latest" "Descargando lumbak $latest") + " ($mb)")
        Add-Type -AssemblyName System.Net.Http
        $http = New-Object System.Net.Http.HttpClient
        $http.DefaultRequestHeaders.Add('User-Agent', 'lumbak-install')
        $res = $http.GetAsync($asset.browser_download_url, [System.Net.Http.HttpCompletionOption]::ResponseHeadersRead).Result
        if (-not $res.IsSuccessStatusCode) { throw "HTTP $([int]$res.StatusCode)" }
        $in = $res.Content.ReadAsStreamAsync().Result
        $out = [IO.File]::Create($setup)
        $buf = New-Object byte[] 262144
        $done = 0; $total = [double]$asset.size; $shown = -1
        while (($n = $in.Read($buf, 0, $buf.Length)) -gt 0) {
            $out.Write($buf, 0, $n); $done += $n
            $pct = [int](100 * $done / [Math]::Max($total, 1))
            if ($pct -ne $shown) {
                $shown = $pct; $w = 30; $fill = [int]($w * $pct / 100)
                Write-Host ("`r    [" + ('#' * $fill) + ('.' * ($w - $fill)) + "] $pct% ") -NoNewline -ForegroundColor DarkCyan
            }
        }
        $out.Close(); $in.Close(); $http.Dispose()
        Write-Host ''
        if ($done -ne $asset.size) { throw (T 'the download was cut short' 'la descarga se ha cortado') }

        # ---- verify ----
        if ($asset.digest -match '^sha256:([0-9a-f]{64})$') {
            $hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
            if ($hash -ne $Matches[1]) { throw (T "the file doesn't match GitHub's SHA-256: not installed" 'el archivo no coincide con el SHA-256 de GitHub: no se instala') }
            Ok (T 'Checked: SHA-256 matches the release.' 'Comprobado: el SHA-256 coincide con el de la versión.')
        }

        # ---- install ----
        Step $(if ($update) { T 'Installing (lumbak closes and opens again)...' 'Instalando (lumbak se cierra y se vuelve a abrir)...' } else { T 'Installing...' 'Instalando...' })
        $flags = if ($update) { '/S /UPDATE /R' } else { '/S /R' }
        $p = Start-Process $setup -ArgumentList $flags -Wait -PassThru
        if ($p.ExitCode -ne 0) { throw ((T 'the installer ended with code ' 'el instalador terminó con el código ') + $p.ExitCode) }
        $now = Get-ItemProperty $Key -ErrorAction SilentlyContinue
        if (-not $now -or $now.DisplayVersion -ne $latest) { throw (T "the installer didn't install it" 'el instalador no lo ha instalado') }
        if (-not $current) {
            # What the installer's "Run lumbak when Windows starts" box does (checked by default).
            $exe = Join-Path ([string]$now.InstallLocation).Trim('"') 'lumbak.exe'
            Set-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' lumbak "`"$exe`" --autostart"
        }
        Write-Host ''
        if ($update) {
            Ok (T "lumbak $latest is installed. Settings and pins are as you left them." "lumbak $latest está instalado. Tus ajustes y anclados siguen igual.")
        } else {
            Ok (T "lumbak $latest is installed and running: it's your new taskbar." "lumbak $latest está instalado y abierto: es tu nueva barra de tareas.")
            Note (T 'Right-click the bar > Settings to pick a design. It starts with Windows.' 'Clic derecho en la barra > Configuración para elegir un diseño. Se abre al iniciar Windows.')
        }
        Note (T 'Uninstall: Settings > Apps, or run this command again.' 'Desinstalar: Configuración > Aplicaciones, o vuelve a ejecutar este comando.')
    } catch {
        Write-Host ''
        Fail ((T 'Install failed: ' 'No se ha podido instalar: ') + $_.Exception.Message)
    } finally {
        Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
    }
    Write-Host ''
} $Nightly.IsPresent $Yes.IsPresent $Uninstall.IsPresent
