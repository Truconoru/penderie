# =============================================================================
#  setup.ps1 : installe Penderie pour ton compte Windows
#
#  Pas besoin d'ouvrir ce fichier : double-clique sur « Installer Penderie »
#  (le fichier « Installer Penderie.cmd », juste à côté). C'est lui qui lance
#  ce script avec PowerShell, l'outil de scripts fourni avec Windows.
#
#  Ce que fait ce script, dans l'ordre :
#    1. vérifie que tout est prêt : Windows 10 ou 11 en 64 bits, fichiers du
#       zip présents, WebView2 installé, Penderie fermée ;
#    2. retire la « marque internet » des fichiers du zip (Unblock-File) ;
#    3. copie le programme dans %LOCALAPPDATA%\Programs\Penderie ;
#    4. crée le raccourci « Penderie » dans le menu Démarrer et sur le Bureau ;
#    5. ajoute Penderie à Paramètres > Applications, pour pouvoir la désinstaller ;
#    6. propose d'ouvrir Penderie.
#
#  Ce qu'il ne fait jamais : demander les droits administrateur, installer un
#  service ou une tâche planifiée, lancer Penderie au démarrage de Windows,
#  utiliser internet, toucher à tes données (dossier %LOCALAPPDATA%\Penderie).
#
#  Relancer ce script, par exemple avec le zip d'une nouvelle version, remplace
#  le programme installé. Tes données et tes sauvegardes ne bougent pas.
#
#  Écrit pour Windows PowerShell 5.1 (la version fournie avec Windows 10 et 11).
# =============================================================================

# Trois options, utiles seulement pour les essais automatiques :
#   -NoPause  : ne pas attendre la touche Entrée à la fin ;
#   -NoLaunch : ne pas proposer d'ouvrir Penderie à la fin ;
#   -Yes      : répondre « oui » à toutes les questions, sans les poser.
param(
    [switch]$NoPause,
    [switch]$NoLaunch,
    [switch]$Yes
)

# Toute erreur arrête le script au lieu de le laisser continuer à moitié :
# elle est alors expliquée par le bloc « catch », tout en bas.
$ErrorActionPreference = 'Stop'
# Signale aussi les fautes de frappe dans les noms de variables.
Set-StrictMode -Version 2.0
# Pas de barre de progression pendant les copies (elle les ralentit).
$ProgressPreference = 'SilentlyContinue'


# -----------------------------------------------------------------------------
#  Petites fonctions utilisées plus bas
# -----------------------------------------------------------------------------

# Affiche le titre d'une étape (en bleu clair, après une ligne vide).
function Write-Step {
    param([string]$Text)
    # Une ligne vide pour aérer.
    Write-Host ''
    # Le titre.
    Write-Host $Text -ForegroundColor Cyan
}

# Affiche une information (dans la couleur normale de la fenêtre).
function Write-Info {
    param([string]$Text)
    # Deux espaces devant, pour décaler le texte sous le titre de l'étape.
    Write-Host "  $Text"
}

# Affiche ce qui vient d'être fait (en vert).
function Write-Done {
    param([string]$Text)
    # « [OK] » puis le texte, en vert.
    Write-Host "  [OK] $Text" -ForegroundColor Green
}

# Affiche un avertissement (en jaune) : quelque chose à savoir, qui
# n'empêche pas l'installation.
function Write-Caution {
    param([string]$Text)
    # « [!] » puis le texte, en jaune.
    Write-Host "  [!] $Text" -ForegroundColor Yellow
}

# Pose une question à laquelle on répond par oui ou par non.
# Appuyer juste sur Entrée donne la réponse par défaut ($Default).
function Read-YesNo {
    param([string]$Question, [bool]$Default)
    # Avec l'option -Yes (essais automatiques), la réponse est oui, sans question.
    if ($Yes) { return $true }
    # Rappelle la réponse par défaut : la lettre en majuscule.
    $choices = if ($Default) { '(O/n)' } else { '(o/N)' }
    # Repose la question tant que la réponse n'est pas comprise.
    while ($true) {
        # Lit la réponse tapée au clavier.
        $answer = Read-Host "$Question $choices"
        # Enlève les espaces autour et passe en minuscules pour comparer.
        $answer = "$answer".Trim().ToLowerInvariant()
        # Rien de tapé : réponse par défaut.
        if ($answer -eq '') { return $Default }
        # Les façons de dire oui.
        if (@('o', 'oui', 'y', 'yes') -contains $answer) { return $true }
        # Les façons de dire non.
        if (@('n', 'non', 'no') -contains $answer) { return $false }
        # Autre chose : on explique et on recommence.
        Write-Info 'Réponds par O (oui) ou par N (non).'
    }
}

# Termine le script : attend la touche Entrée (pour te laisser le temps de
# lire), puis ferme la fenêtre. $Code vaut 0 si tout va bien.
function Exit-Setup {
    param([int]$Code)
    # Sans l'option -NoPause, on attend la touche Entrée.
    if (-not $NoPause) { [void](Read-Host 'Appuie sur Entrée pour fermer cette fenêtre') }
    # Quitte le script avec ce code (lu par « Installer Penderie.cmd »).
    exit $Code
}

# Vérifie que ce Windows peut faire tourner Penderie ; sinon, s'arrête avec
# une explication.
function Assert-SupportedWindows {
    # $env:OS vaut « Windows_NT » sur tous les Windows récents.
    if ($env:OS -ne 'Windows_NT') { throw 'Ce script est fait pour Windows.' }
    # Windows 11 se présente aussi comme une version 10 : 10 ou plus convient.
    if ([Environment]::OSVersion.Version.Major -lt 10) { throw 'Penderie a besoin de Windows 10 ou 11.' }
    # Penderie est un programme 64 bits (comme presque tous les PC récents).
    if (-not [Environment]::Is64BitOperatingSystem) { throw "Penderie a besoin d'un Windows 64 bits." }
}

# Vrai si ce script tourne « en tant qu'administrateur » (inutile ici).
function Test-Elevated {
    # L'identité Windows de la personne qui lance le script.
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    # Agit-elle, en ce moment, avec les droits du groupe « Administrateurs » ?
    return ([Security.Principal.WindowsPrincipal]$identity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

# Renvoie l'emplacement d'un dossier « connu » de Windows (Bureau, menu
# Démarrer…). Windows donne le vrai chemin, même si le dossier a été déplacé,
# par exemple un Bureau synchronisé avec OneDrive.
function Get-KnownFolder {
    param([string]$Name)
    # Demande le chemin à Windows.
    $path = [Environment]::GetFolderPath($Name)
    # Chemin vide : Windows ne connaît pas ce dossier ; on s'arrête plutôt que de deviner.
    if ([string]::IsNullOrEmpty($path)) { throw "Windows ne donne pas l'emplacement du dossier « $Name »." }
    # Renvoie le chemin.
    return $path
}

# Renvoie la version écrite dans un programme (par exemple « 0.7.0 »),
# ou $null si le programme n'existe pas ou n'a pas de version.
function Get-ExeVersion {
    param([string]$Path)
    # Programme absent : pas de version.
    if (-not (Test-Path -LiteralPath $Path)) { return $null }
    # La version inscrite dans le fichier au moment de la compilation.
    $text = (Get-Item -LiteralPath $Path).VersionInfo.ProductVersion
    # Rien d'inscrit : pas de version.
    if ([string]::IsNullOrEmpty($text)) { return $null }
    # Renvoie la version, sans espaces autour.
    return $text.Trim()
}

# Vrai si la version $New est plus ancienne que la version $Old.
# (Faux si l'une des deux est inconnue ou ne ressemble pas à « 1.2.3 ».)
function Test-OlderVersion {
    param([string]$New, [string]$Old)
    # Les deux versions, transformées en nombres comparables.
    $parsedNew = $null
    $parsedOld = $null
    # TryParse renvoie faux (sans erreur) si le texte n'est pas une version.
    if (-not [version]::TryParse($New, [ref]$parsedNew)) { return $false }
    if (-not [version]::TryParse($Old, [ref]$parsedOld)) { return $false }
    # Compare : 0.6.0 est plus petit que 0.7.0.
    return ($parsedNew -lt $parsedOld)
}

# Cherche WebView2, le moteur d'affichage de Microsoft qui dessine la fenêtre
# de Penderie. Renvoie sa version, ou $null s'il est introuvable.
function Get-WebView2Version {
    # L'identifiant fixe donné par Microsoft au « runtime » WebView2.
    $id = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
    # Windows note sa version à l'un de ces trois endroits du registre
    # (le registre est la grande base de réglages de Windows).
    $keys = @(
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$id",
        "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$id",
        "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$id"
    )
    # Regarde chaque endroit, l'un après l'autre.
    foreach ($key in $keys) {
        # Lit la valeur « pv » (version du produit) ; rien si la clé n'existe pas.
        $item = Get-ItemProperty -LiteralPath $key -Name 'pv' -ErrorAction SilentlyContinue
        # 0.0.0.0 veut dire « pas vraiment installé ».
        if ($item -and $item.pv -and ($item.pv -ne '0.0.0.0')) { return $item.pv }
    }
    # Trouvé nulle part.
    return $null
}

# Attend que Penderie, celle installée à l'emplacement $ExePath, soit fermée :
# on ne peut pas remplacer un programme ouvert.
function Wait-PenderieClosed {
    param([string]$ExePath)
    # Recommence tant qu'une Penderie installée est ouverte.
    while ($true) {
        # Liste les programmes « Penderie » ouverts depuis cet emplacement-là
        # (@(...) garantit une liste, même avec 0 ou 1 élément).
        $open = @(Get-Process -Name 'Penderie' -ErrorAction SilentlyContinue |
            Where-Object { $_.Path -and ($_.Path -ieq $ExePath) })
        # Aucune Penderie ouverte : on peut continuer.
        if ($open.Count -eq 0) { return }
        # Sinon, on demande de la fermer.
        Write-Caution "Penderie est ouverte. Ferme sa fenêtre (si tu numérisais un vêtement, enregistre-le d'abord)."
        # En mode essai (-NoPause), personne ne peut répondre : on s'arrête.
        if ($NoPause) { throw 'Penderie est ouverte : ferme-la, puis relance.' }
        # Attend la touche Entrée, puis la boucle vérifie de nouveau.
        [void](Read-Host '  Appuie ensuite sur Entrée pour continuer')
    }
}

# Supprime un dossier et tout son contenu. Réessaie pendant quelques secondes :
# juste après la fermeture de Penderie, Windows ou l'antivirus peuvent encore
# garder un fichier ouvert un court instant.
function Remove-FolderWithRetry {
    param([string]$Path)
    # Jusqu'à 10 essais, espacés d'une seconde.
    for ($attempt = 1; $attempt -le 10; $attempt++) {
        # Plus rien à supprimer : terminé.
        if (-not (Test-Path -LiteralPath $Path)) { return }
        try {
            # Supprime le dossier, ses sous-dossiers et ses fichiers.
            Remove-Item -LiteralPath $Path -Recurse -Force
            # Réussi : terminé.
            return
        } catch {
            # Dixième échec : on abandonne et l'erreur remonte.
            if ($attempt -eq 10) { throw }
            # Sinon, on attend une seconde avant de réessayer.
            Start-Sleep -Seconds 1
        }
    }
}

# Crée (ou remplace) un raccourci qui ouvre Penderie.
function New-PenderieShortcut {
    param([string]$ShortcutPath, [string]$ExePath)
    # « WScript.Shell » est un composant de Windows qui sait fabriquer les raccourcis.
    $shell = New-Object -ComObject WScript.Shell
    # Prépare le raccourci (rien n'est écrit sur le disque avant Save()).
    $shortcut = $shell.CreateShortcut($ShortcutPath)
    # Le programme que le raccourci ouvre.
    $shortcut.TargetPath = $ExePath
    # Le dossier « de départ » du programme : le sien.
    $shortcut.WorkingDirectory = Split-Path -Parent $ExePath
    # L'icône : la première (numéro 0) contenue dans Penderie.exe.
    $shortcut.IconLocation = "$ExePath,0"
    # Le texte affiché quand la souris passe sur le raccourci.
    $shortcut.Description = 'Penderie : ta garde-robe, sur ton ordinateur'
    # Écrit le fichier du raccourci (extension .lnk) sur le disque.
    $shortcut.Save()
}

# Écrit une valeur dans une clé du registre (en remplaçant l'ancienne).
# $Type : « String » pour un texte, « DWord » pour un nombre.
function Set-RegistryValue {
    param([string]$Key, [string]$Name, $Value, [string]$Type)
    # -Force remplace la valeur si elle existe déjà ; Out-Null cache le compte rendu.
    New-ItemProperty -LiteralPath $Key -Name $Name -Value $Value -PropertyType $Type -Force | Out-Null
}

# Ajoute Penderie à la liste de Paramètres > Applications, avec un bouton
# « Désinstaller » qui lance uninstall.ps1. La clé est rangée dans HKCU
# (« HKEY_CURRENT_USER ») : la partie du registre propre à ton compte, où l'on
# peut écrire sans droits administrateur.
function Register-Uninstaller {
    param([string]$Key, [string]$InstallDir, [string]$ExePath, [string]$Version)
    # Crée la clé si elle n'existe pas encore (-Force crée aussi les clés au-dessus).
    if (-not (Test-Path -LiteralPath $Key)) { New-Item -Path $Key -Force | Out-Null }
    # Le PowerShell de Windows, désigné par son chemin complet.
    $powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    # Le script de désinstallation copié avec le programme.
    $uninstallScript = Join-Path $InstallDir 'uninstall.ps1'
    # La commande lancée par le bouton « Désinstaller » (mêmes options que dans
    # « Desinstaller Penderie.cmd » : voir les explications dans ce fichier).
    $command = '"{0}" -NoProfile -ExecutionPolicy Bypass -File "{1}"' -f $powershell, $uninstallScript
    # La place prise par le programme, en octets (somme de la taille des fichiers).
    $bytes = (Get-ChildItem -LiteralPath $InstallDir -Recurse -File | Measure-Object -Property Length -Sum).Sum
    # Le nom affiché dans la liste.
    Set-RegistryValue $Key 'DisplayName' 'Penderie' 'String'
    # La version affichée.
    Set-RegistryValue $Key 'DisplayVersion' $Version 'String'
    # L'éditeur affiché sous le nom.
    Set-RegistryValue $Key 'Publisher' 'Penderie (projet personnel)' 'String'
    # L'icône : celle de Penderie.exe.
    Set-RegistryValue $Key 'DisplayIcon' "$ExePath,0" 'String'
    # Le dossier du programme.
    Set-RegistryValue $Key 'InstallLocation' $InstallDir 'String'
    # La commande du bouton « Désinstaller ».
    Set-RegistryValue $Key 'UninstallString' $command 'String'
    # La date d'installation, sous la forme AAAAMMJJ attendue par Windows.
    Set-RegistryValue $Key 'InstallDate' (Get-Date -Format 'yyyyMMdd') 'String'
    # La taille, en kilo-octets.
    Set-RegistryValue $Key 'EstimatedSize' ([int][Math]::Ceiling($bytes / 1KB)) 'DWord'
    # Pas de bouton « Modifier » ni « Réparer » : seulement « Désinstaller ».
    Set-RegistryValue $Key 'NoModify' 1 'DWord'
    Set-RegistryValue $Key 'NoRepair' 1 'DWord'
}


# -----------------------------------------------------------------------------
#  Le programme principal
# -----------------------------------------------------------------------------

# Tout ce qui suit est dans un bloc « try » : si une erreur survient, on saute
# directement au bloc « catch », qui l'explique.
try {
    # Le titre de la fenêtre.
    Write-Host ''
    Write-Host 'Installation de Penderie' -ForegroundColor Cyan
    Write-Host '------------------------' -ForegroundColor Cyan

    # --- 1. Vérifications -----------------------------------------------------
    Write-Step '1. Vérifications'

    # Ce Windows convient-il ? (sinon, le script s'arrête avec une explication)
    Assert-SupportedWindows
    # Le dossier où se trouve ce script : le dossier décompressé du zip.
    $sourceDir = $PSScriptRoot
    # Le programme Penderie, normalement juste à côté de ce script.
    $sourceExe = Join-Path $sourceDir 'Penderie.exe'
    # Le script de désinstallation, lui aussi à côté.
    $sourceUninstall = Join-Path $sourceDir 'uninstall.ps1'
    # Penderie.exe absent : le zip n'a sans doute pas été décompressé.
    if (-not (Test-Path -LiteralPath $sourceExe)) {
        throw ("Penderie.exe est introuvable dans le dossier de ce script :`n" +
            "  $sourceDir`n" +
            "Décompresse d'abord tout le zip : clic droit sur le zip, puis « Extraire tout… ».`n" +
            "Ensuite, double-clique sur « Installer Penderie » dans le dossier obtenu.`n" +
            "Si le zip était bien décompressé, ton antivirus a peut-être mis Penderie.exe de côté :`n" +
            "voir le LISEZMOI, partie « Si quelque chose ne marche pas ».")
    }
    # uninstall.ps1 absent : le zip est incomplet.
    if (-not (Test-Path -LiteralPath $sourceUninstall)) {
        throw "Le fichier uninstall.ps1 manque : décompresse de nouveau le zip d'origine, en entier."
    }

    # Le dossier « données locales » de ton compte : C:\Users\<toi>\AppData\Local
    # (c'est ce que désigne %LOCALAPPDATA%).
    $localAppData = Get-KnownFolder 'LocalApplicationData'
    # Le programme sera installé ici, l'emplacement habituel des applications
    # installées pour un seul compte.
    $installDir = Join-Path $localAppData 'Programs\Penderie'
    # Le chemin complet du programme installé.
    $installedExe = Join-Path $installDir 'Penderie.exe'
    # Le dossier de tes données : Penderie le crée elle-même à sa première ouverture.
    $dataDir = Join-Path $localAppData 'Penderie\data'
    # Le raccourci du menu Démarrer (dossier « Programmes » de ton compte).
    $startMenuShortcut = Join-Path (Get-KnownFolder 'Programs') 'Penderie.lnk'
    # Le raccourci du Bureau.
    $desktopShortcut = Join-Path (Get-KnownFolder 'DesktopDirectory') 'Penderie.lnk'
    # La clé de registre de Paramètres > Applications. Son nom est l'identifiant
    # de Penderie (le même que dans src-tauri/tauri.conf.json).
    $uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\fr.penderie.garderobe'

    # Le zip a-t-il été décompressé directement dans le dossier d'installation ?
    # Alors les fichiers sont déjà à leur place : il ne faudra rien copier.
    $sameFolder = ($sourceDir.TrimEnd('\') -ieq $installDir)
    # Ou dans un sous-dossier du dossier d'installation ? Remplacer l'ancienne
    # version effacerait alors ce script en pleine installation : on refuse.
    if ($sourceDir.StartsWith($installDir + '\', [StringComparison]::OrdinalIgnoreCase)) {
        throw ("Le zip a été décompressé à l'intérieur du dossier d'installation de Penderie.`n" +
            "Décompresse-le ailleurs (par exemple dans Téléchargements), puis relance « Installer Penderie ».")
    }

    # La version contenue dans ce zip, et celle déjà installée s'il y en a une.
    $newVersion = Get-ExeVersion $sourceExe
    $oldVersion = Get-ExeVersion $installedExe
    # Version introuvable dans le programme : on l'écrit « inconnue ».
    if ($null -eq $newVersion) { $newVersion = 'inconnue' }
    # Pas encore installée : première installation.
    if ($null -eq $oldVersion) {
        Write-Info "Version à installer : $newVersion"
    # Même version : simple réinstallation.
    } elseif ($oldVersion -eq $newVersion) {
        Write-Info "Penderie $newVersion est déjà installée : elle va être réinstallée."
    # Version différente : mise à jour.
    } else {
        Write-Info "Mise à jour de Penderie : $oldVersion -> $newVersion"
    }

    # Le zip contient-il une version PLUS ANCIENNE que celle installée ?
    if ($oldVersion -and (Test-OlderVersion $newVersion $oldVersion)) {
        # Une ancienne version peut refuser d'ouvrir des données enregistrées
        # par une version plus récente (rien n'est abîmé, mais elle ne s'ouvre pas).
        Write-Caution "La version installée ($oldVersion) est plus récente que celle de ce zip ($newVersion)."
        Write-Caution "Une version plus ancienne peut refuser d'ouvrir tes données si elles ont été modifiées par la plus récente."
        # On demande confirmation (réponse par défaut : non).
        if (-not (Read-YesNo '  Installer quand même cette version plus ancienne ?' $false)) {
            Write-Info "Installation annulée : rien n'a été modifié."
            Exit-Setup 0
        }
    }

    # WebView2 est-il installé ? (sans lui, la fenêtre de Penderie resterait vide)
    $webView2Version = Get-WebView2Version
    if ($webView2Version) {
        Write-Info "WebView2 (le moteur d'affichage de Windows) : version $webView2Version"
    } else {
        # Simple avertissement : on ne télécharge rien, et on continue.
        Write-Caution "WebView2, le moteur d'affichage de Windows dont Penderie a besoin, est introuvable."
        Write-Caution 'Il est présent sur presque tous les Windows 10 et 11. Si la fenêtre de Penderie reste vide,'
        Write-Caution "installe « Microsoft Edge WebView2 Runtime » depuis le site de Microsoft (voir le LISEZMOI)."
    }

    # Lancer ce script en administrateur est inutile (il ne s'en sert pas).
    $elevated = Test-Elevated
    if ($elevated) {
        Write-Caution "Inutile de lancer l'installation en administrateur : un double-clic suffit."
        # Avec le mot de passe d'un autre compte, %LOCALAPPDATA% serait celui de ce compte-là.
        Write-Caution "Si Windows t'a demandé le mot de passe d'un autre compte, Penderie serait installée pour ce compte-là, pas pour le tien."
        # On laisse le choix (réponse par défaut : oui, pour les PC où tout tourne en administrateur).
        if (-not (Read-YesNo '  Continuer quand même ?' $true)) {
            Write-Info "Installation annulée : rien n'a été modifié. Relance-la d'un simple double-clic sur « Installer Penderie »."
            Exit-Setup 0
        }
    }

    # Une Penderie déjà installée et ouverte empêcherait de la remplacer.
    Wait-PenderieClosed $installedExe
    # Tout est prêt.
    Write-Done 'Tout est prêt.'

    # --- 2. Marque internet -----------------------------------------------------
    Write-Step '2. Retrait de la « marque internet »'
    # Windows marque les fichiers téléchargés comme « venus d'internet » et demande
    # alors une confirmation avant de les ouvrir. Unblock-File retire cette marque
    # des fichiers du zip (-ErrorAction SilentlyContinue : un échec n'est pas grave,
    # Windows redemanderait seulement une confirmation).
    Get-ChildItem -LiteralPath $sourceDir -Recurse -File | Unblock-File -ErrorAction SilentlyContinue
    Write-Done 'Marque retirée des fichiers du zip.'

    # --- 3. Copie du programme --------------------------------------------------
    Write-Step '3. Copie du programme'
    Write-Info "Dossier : $installDir"
    if ($sameFolder) {
        # Le zip a été décompressé ici : les fichiers sont déjà en place.
        Write-Info 'Les fichiers sont déjà à cet endroit : rien à copier.'
    } else {
        # Retire l'ancienne version, s'il y en a une. Seul le programme est dans
        # ce dossier : tes données sont ailleurs et ne sont pas touchées.
        Remove-FolderWithRetry $installDir
        # Crée le dossier d'installation (-Force crée aussi « Programs » s'il manque).
        New-Item -ItemType Directory -Path $installDir -Force | Out-Null
        # Copie le programme.
        Copy-Item -LiteralPath $sourceExe -Destination $installDir
        # Copie le script de désinstallation (utilisé par Paramètres > Applications).
        Copy-Item -LiteralPath $sourceUninstall -Destination $installDir
        # Copie aussi le mode d'emploi et les licences, s'ils sont là.
        foreach ($name in @('LISEZMOI.md', 'licences')) {
            # Le chemin de l'élément dans le dossier du zip.
            $item = Join-Path $sourceDir $name
            # -Recurse copie un dossier avec tout son contenu.
            if (Test-Path -LiteralPath $item) { Copy-Item -LiteralPath $item -Destination $installDir -Recurse }
        }
    }
    # Par précaution, retire aussi la marque internet des fichiers installés.
    Get-ChildItem -LiteralPath $installDir -Recurse -File | Unblock-File -ErrorAction SilentlyContinue
    Write-Done 'Programme copié.'

    # --- 4. Raccourcis ----------------------------------------------------------
    Write-Step '4. Raccourcis'
    # Le dossier du menu Démarrer existe presque toujours ; sinon, on le crée.
    $startMenuDir = Split-Path -Parent $startMenuShortcut
    if (-not (Test-Path -LiteralPath $startMenuDir)) { New-Item -ItemType Directory -Path $startMenuDir -Force | Out-Null }
    # Le raccourci du menu Démarrer est indispensable : une erreur arrête l'installation.
    New-PenderieShortcut $startMenuShortcut $installedExe
    Write-Done 'Menu Démarrer : « Penderie »'
    # Le raccourci du Bureau est un plus : s'il échoue (par exemple bloqué par la
    # protection contre les rançongiciels de Windows), on continue quand même.
    try {
        # Crée le raccourci sur le Bureau.
        New-PenderieShortcut $desktopShortcut $installedExe
        Write-Done 'Bureau : « Penderie »'
    } catch {
        # Explique, sans arrêter l'installation.
        Write-Caution "Le raccourci du Bureau n'a pas pu être créé : $($_.Exception.Message)"
        Write-Caution 'Penderie est quand même installée : tu la trouves dans le menu Démarrer.'
    }

    # --- 5. Paramètres > Applications ------------------------------------------
    Write-Step '5. Ajout à Paramètres > Applications'
    # La version réellement installée (celle du programme copié).
    $installedVersion = Get-ExeVersion $installedExe
    if ($null -eq $installedVersion) { $installedVersion = $newVersion }
    # Écrit la ligne « Penderie » et son bouton « Désinstaller ».
    Register-Uninstaller $uninstallKey $installDir $installedExe $installedVersion
    Write-Done 'Penderie apparaît dans Paramètres > Applications.'

    # --- Fin --------------------------------------------------------------------
    Write-Host ''
    Write-Host "Penderie $installedVersion est installée." -ForegroundColor Green
    Write-Info "Programme   : $installDir"
    Write-Info "Tes données : $dataDir"
    # Le dossier des données existe déjà (mise à jour) ou pas encore (première fois).
    if (Test-Path -LiteralPath $dataDir) {
        Write-Info "              (déjà là : l'installation n'y a pas touché)"
    } else {
        Write-Info '              (créé à la première ouverture de Penderie)'
    }
    Write-Info 'Pour ouvrir Penderie : le raccourci « Penderie » du Bureau ou du menu Démarrer.'
    Write-Info 'Pour la désinstaller : Paramètres > Applications > Penderie > Désinstaller'
    Write-Info '                       (tes données et tes sauvegardes sont toujours gardées).'
    # Si le programme a été copié, le dossier du zip ne sert plus.
    if (-not $sameFolder) { Write-Info 'Le zip et ce dossier ne servent plus : tu peux les supprimer.' }
    Write-Host ''

    # Propose d'ouvrir Penderie (sauf en mode essai, ou si le script tourne en
    # administrateur : Penderie serait alors elle aussi ouverte en administrateur,
    # et le glisser-déposer depuis l'Explorateur n'y marcherait pas).
    if ((-not $NoLaunch) -and (-not $elevated)) {
        # Réponse par défaut : oui.
        if (Read-YesNo 'Ouvrir Penderie maintenant ?' $true) {
            # Start-Process ouvre Penderie à part : fermer cette fenêtre ne la ferme pas.
            Start-Process -FilePath $installedExe -WorkingDirectory $installDir
        }
    }
    # Terminé, sans erreur.
    Exit-Setup 0
} catch {
    # Une erreur est survenue : on l'affiche en rouge, avec quoi faire ensuite.
    Write-Host ''
    Write-Host "L'installation n'a pas pu se terminer." -ForegroundColor Red
    # Le message de l'erreur, ligne par ligne, décalé de deux espaces.
    foreach ($line in ($_.Exception.Message -split "`n")) { Write-Host "  $line" -ForegroundColor Red }
    Write-Host ''
    Write-Info "Tes données ne sont pas touchées par l'installation."
    Write-Info "Causes fréquentes : Penderie encore ouverte, ou l'antivirus qui analyse les fichiers"
    Write-Info '(attends un peu, puis relance « Installer Penderie »).'
    Write-Info 'Le LISEZMOI (partie « Si quelque chose ne marche pas ») aide pour les autres cas.'
    Write-Host ''
    # Termine avec le code 2 : « problème expliqué ».
    Exit-Setup 2
}
