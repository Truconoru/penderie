# =============================================================================
#  essayer-zip-windows.ps1 : essaie le zip Windows comme le fera la personne
#  qui le reçoit
#
#  GitHub Actions le lance après la fabrication du zip, sur un Windows de
#  GitHub. À ne lancer que sur un PC d'essai : il installe Penderie, l'ouvre,
#  la ferme, puis la désinstalle.
#      powershell -ExecutionPolicy Bypass -File outils\essayer-zip-windows.ps1 -Zip <le zip> -Shots <dossier>
#
#  Ce qu'il vérifie :
#    1. le zip s'ouvre ; ses fichiers reçoivent la « marque internet », comme
#       après un téléchargement ;
#    2. setup.ps1 installe Penderie (programme, raccourcis, entrée dans
#       Paramètres > Applications) et retire la marque internet ;
#    3. une deuxième installation (même version) marche aussi ;
#    4. Penderie s'ouvre : elle crée sa base de données et fait sa sauvegarde
#       automatique ; une capture d'écran est prise ;
#    5. Penderie se ferme quand on ferme sa fenêtre ;
#    6. uninstall.ps1 (la copie installée, celle qu'utilise Paramètres >
#       Applications) retire tout, sauf les données et les sauvegardes.
#
#  Écrit pour Windows PowerShell 5.1.
# =============================================================================

param(
    # Le zip à essayer.
    [Parameter(Mandatory = $true)][string]$Zip,
    # Le dossier où ranger la capture d'écran.
    [Parameter(Mandatory = $true)][string]$Shots
)

# Toute erreur arrête le script (voir le bloc « catch », tout en bas).
$ErrorActionPreference = 'Stop'
# Signale aussi les fautes de frappe dans les noms de variables.
Set-StrictMode -Version 2.0
# Pas de barre de progression.
$ProgressPreference = 'SilentlyContinue'

# Affiche le titre d'une étape (en bleu clair, après une ligne vide).
function Write-Step {
    param([string]$Text)
    Write-Host ''
    Write-Host $Text -ForegroundColor Cyan
}

# Affiche ce qui a été vérifié (en vert).
function Write-Passed {
    param([string]$Text)
    Write-Host "  [OK] $Text" -ForegroundColor Green
}

# Attend (au plus $Seconds secondes) que la condition $Condition soit vraie.
# Renvoie $true si elle l'est devenue, $false sinon.
function Wait-Until {
    param([int]$Seconds, [scriptblock]$Condition)
    # L'heure limite.
    $deadline = (Get-Date).AddSeconds($Seconds)
    # On vérifie chaque seconde.
    while ((Get-Date) -lt $deadline) {
        if (& $Condition) { return $true }
        Start-Sleep -Seconds 1
    }
    # Dernière vérification à l'heure limite.
    return [bool](& $Condition)
}

# Lance un script PowerShell du zip comme le font les lanceurs .cmd, avec des
# options d'essai ; s'arrête si son code de sortie n'est pas 0.
function Invoke-PackagedScript {
    param([string]$Path, [string[]]$Options)
    # Le même PowerShell que les .cmd (par son chemin complet), mêmes réglages.
    $powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    & $powershell -NoProfile -ExecutionPolicy Bypass -File $Path @Options
    if ($LASTEXITCODE -ne 0) { throw "$Path a échoué (code $LASTEXITCODE)." }
}

# Vrai si le fichier porte la marque internet (un « flux » caché nommé
# Zone.Identifier, attaché au fichier).
function Test-InternetMark {
    param([string]$Path)
    return $null -ne (Get-Item -LiteralPath $Path -Stream 'Zone.Identifier' -ErrorAction SilentlyContinue)
}

# Renvoie la cible d'un raccourci .lnk (le programme qu'il ouvre).
function Get-ShortcutTarget {
    param([string]$Path)
    return (New-Object -ComObject WScript.Shell).CreateShortcut($Path).TargetPath
}

# Vrai si Penderie (le programme installé) tourne.
function Test-PenderieRunning {
    param([string]$ExePath)
    # Les programmes nommés « Penderie » dont le chemin est celui installé.
    $running = @(Get-Process -Name 'Penderie' -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $ExePath })
    return $running.Count -gt 0
}

try {
    # Les chemins utiles (les mêmes que dans setup.ps1 et uninstall.ps1).
    $zipPath = (Resolve-Path -LiteralPath $Zip).ProviderPath
    New-Item -ItemType Directory -Force -Path $Shots | Out-Null
    $shotsDir = (Resolve-Path -LiteralPath $Shots).ProviderPath
    $installDir = Join-Path $env:LOCALAPPDATA 'Programs\Penderie'
    $exe = Join-Path $installDir 'Penderie.exe'
    $dataDir = Join-Path $env:LOCALAPPDATA 'Penderie'
    $webViewDir = Join-Path $env:LOCALAPPDATA 'fr.penderie.garderobe'
    $startMenuLink = Join-Path ([Environment]::GetFolderPath('Programs')) 'Penderie.lnk'
    $desktopLink = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Penderie.lnk'
    $uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\fr.penderie.garderobe'
    # La version, lue dans le nom du zip (Penderie-<version>-windows-x64.zip).
    $zipName = [IO.Path]::GetFileNameWithoutExtension($zipPath)
    if ($zipName -notmatch '^Penderie-(.+)-windows-x64$') { throw "Nom de zip inattendu : $zipName" }
    $version = $Matches[1]
    Write-Host "Essai du zip Windows (Penderie $version) sur $((Get-CimInstance Win32_OperatingSystem).Caption)" -ForegroundColor Cyan

    # Penderie ne doit pas être déjà là (un PC d'essai neuf).
    if ((Test-Path -LiteralPath $exe) -or (Test-Path -LiteralPath $dataDir)) {
        throw "Penderie ou ses données sont déjà sur ce PC : l'essai demande un PC neuf."
    }

    # --- 1. Ouverture du zip ---------------------------------------------------
    Write-Step '1. Ouverture du zip'
    # Un dossier de travail neuf, comme Téléchargements.
    $work = Join-Path $env:TEMP ('essai-penderie-' + [guid]::NewGuid().ToString('N'))
    $extracted = Join-Path $work $zipName
    # « Extraire tout » : le contenu du zip dans un dossier du nom du zip.
    Expand-Archive -LiteralPath $zipPath -DestinationPath $extracted
    # Le zip doit contenir ses 13 fichiers.
    $files = @(Get-ChildItem -LiteralPath $extracted -Recurse -File)
    if ($files.Count -ne 13) { throw "Le zip contient $($files.Count) fichiers au lieu de 13." }
    # La marque internet que le navigateur aurait posée, puis « Extraire tout »
    # recopiée (zone 3 = internet).
    foreach ($file in $files) {
        Set-Content -LiteralPath $file.FullName -Stream 'Zone.Identifier' -Value "[ZoneTransfer]`r`nZoneId=3"
    }
    Write-Passed 'Zip ouvert (13 fichiers), marque internet posée sur chaque fichier.'

    # --- 2. Installation -------------------------------------------------------
    Write-Step '2. Installation'
    # -Yes : ce PC d'essai tourne en administrateur, setup.ps1 demanderait
    # « Continuer quand même ? ».
    Invoke-PackagedScript (Join-Path $extracted 'setup.ps1') @('-NoPause', '-NoLaunch', '-Yes')
    if (-not (Test-Path -LiteralPath $exe)) { throw "Penderie.exe n'est pas dans $installDir." }
    if (Test-InternetMark $exe) { throw 'Le programme installé porte encore la marque internet.' }
    Write-Passed "Programme installé dans $installDir, sans marque internet."
    # La version inscrite dans le programme.
    $exeVersion = (Get-Item -LiteralPath $exe).VersionInfo.ProductVersion
    if ($exeVersion -ne $version) { throw "Penderie.exe indique la version $exeVersion au lieu de $version." }
    Write-Passed "Version du programme : $exeVersion."
    # Les deux raccourcis, qui doivent ouvrir le programme installé.
    foreach ($link in @($startMenuLink, $desktopLink)) {
        if (-not (Test-Path -LiteralPath $link)) { throw "Raccourci absent : $link" }
        $target = Get-ShortcutTarget $link
        if ($target -ne $exe) { throw "Le raccourci $link ouvre « $target » au lieu de $exe." }
    }
    Write-Passed 'Raccourcis du menu Démarrer et du Bureau.'
    # L'entrée de Paramètres > Applications.
    $entry = Get-ItemProperty -LiteralPath $uninstallKey
    if ($entry.DisplayName -ne 'Penderie') { throw "Nom affiché inattendu : $($entry.DisplayName)" }
    if ($entry.DisplayVersion -ne $version) { throw "Version affichée inattendue : $($entry.DisplayVersion)" }
    if ($entry.UninstallString -notlike '*uninstall.ps1*') { throw "Commande de désinstallation inattendue : $($entry.UninstallString)" }
    Write-Passed 'Entrée dans Paramètres > Applications.'

    # --- 3. Deuxième installation ----------------------------------------------
    Write-Step '3. Deuxième installation (même version)'
    Invoke-PackagedScript (Join-Path $extracted 'setup.ps1') @('-NoPause', '-NoLaunch', '-Yes')
    if (-not (Test-Path -LiteralPath $exe)) { throw 'Penderie.exe a disparu après la réinstallation.' }
    Write-Passed 'Réinstallation réussie.'

    # --- 4. Ouverture de Penderie ----------------------------------------------
    Write-Step '4. Ouverture de Penderie'
    # Comme un double-clic sur le raccourci du Bureau.
    $process = Start-Process -FilePath $exe -PassThru
    if (-not (Wait-Until 60 { Test-Path -LiteralPath (Join-Path $dataDir 'data\penderie.db') })) {
        throw "La base de données n'a pas été créée."
    }
    Write-Passed "Base de données créée dans $dataDir\data."
    # La sauvegarde automatique du jour, faite 5 secondes après l'ouverture.
    $backupPattern = Join-Path $dataDir 'sauvegardes\penderie-*-auto.zip'
    if (-not (Wait-Until 60 { @(Get-ChildItem -Path $backupPattern -ErrorAction SilentlyContinue).Count -gt 0 })) {
        throw "La sauvegarde automatique n'a pas été faite."
    }
    Write-Passed "Sauvegarde automatique : $((Get-ChildItem -Path $backupPattern).Name)"
    # Le temps que l'interface s'affiche, puis la capture de tout l'écran.
    Start-Sleep -Seconds 5
    try {
        Add-Type -AssemblyName System.Windows.Forms
        Add-Type -AssemblyName System.Drawing
        $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
        $bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
        $shot = Join-Path $shotsDir 'penderie-windows.png'
        $bitmap.Save($shot, [System.Drawing.Imaging.ImageFormat]::Png)
        $graphics.Dispose()
        $bitmap.Dispose()
        Write-Passed "Capture d'écran : $shot"
    } catch {
        Write-Host "  (capture d'écran impossible : $($_.Exception.Message))"
    }

    # --- 5. Fermeture ----------------------------------------------------------
    Write-Step '5. Fermeture de la fenêtre'
    # Comme un clic sur la croix de la fenêtre.
    [void]$process.CloseMainWindow()
    if (Wait-Until 30 { -not (Test-PenderieRunning $exe) }) {
        Write-Passed 'Penderie s''est fermée.'
    } else {
        throw 'Penderie ne s''est pas fermée avec sa fenêtre.'
    }
    # Les processus de WebView2 (l'affichage de la page) se ferment juste après.
    [void](Wait-Until 20 { @(Get-Process -Name 'msedgewebview2' -ErrorAction SilentlyContinue).Count -eq 0 })

    # --- 6. Désinstallation ----------------------------------------------------
    Write-Step '6. Désinstallation'
    # La copie installée de uninstall.ps1, celle que lance Paramètres > Applications.
    Invoke-PackagedScript (Join-Path $installDir 'uninstall.ps1') @('-NoPause', '-Yes')
    foreach ($path in @($installDir, $startMenuLink, $desktopLink, $uninstallKey)) {
        if (Test-Path -LiteralPath $path) { throw "Encore présent après la désinstallation : $path" }
    }
    Write-Passed 'Programme, raccourcis et entrée de Paramètres > Applications retirés.'
    if (Test-Path -LiteralPath $webViewDir) {
        Write-Host "  [!] Le cache de WebView2 est resté ($webViewDir)." -ForegroundColor Yellow
    } else {
        Write-Passed 'Cache de WebView2 retiré.'
    }
    # Les données et les sauvegardes, elles, restent.
    if (-not (Test-Path -LiteralPath (Join-Path $dataDir 'data\penderie.db'))) { throw 'La désinstallation a effacé les données !' }
    if (@(Get-ChildItem -Path $backupPattern -ErrorAction SilentlyContinue).Count -eq 0) { throw 'La désinstallation a effacé les sauvegardes !' }
    Write-Passed 'Données et sauvegardes gardées.'

    Remove-Item -LiteralPath $work -Recurse -Force
    Write-Host ''
    Write-Host 'Essai réussi.' -ForegroundColor Green
    exit 0
} catch {
    Write-Host ''
    Write-Host "Échec de l'essai :" -ForegroundColor Red
    Write-Host "  $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
