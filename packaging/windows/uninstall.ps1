# =============================================================================
#  uninstall.ps1 : désinstalle Penderie de ton compte Windows
#
#  Pas besoin d'ouvrir ce fichier. Pour désinstaller Penderie, au choix :
#    - Paramètres > Applications > Penderie > Désinstaller ;
#    - double-clic sur « Desinstaller Penderie » (dans le dossier du zip).
#  Les deux lancent ce script avec PowerShell, l'outil de scripts de Windows.
#
#  Ce qu'il retire : tout ce que setup.ps1 a créé, et rien d'autre.
#    - le programme : dossier %LOCALAPPDATA%\Programs\Penderie ;
#    - les raccourcis vers Penderie du menu Démarrer et du Bureau ;
#    - la ligne « Penderie » de Paramètres > Applications ;
#    - le cache d'affichage : dossier %LOCALAPPDATA%\fr.penderie.garderobe
#      (créé par WebView2, le moteur d'affichage, à la première ouverture de
#      Penderie ; il ne contient aucun de tes vêtements).
#
#  Ce qu'il GARDE : tes données et tes sauvegardes, dans le dossier
#  %LOCALAPPDATA%\Penderie. Si tu réinstalles Penderie, tu les retrouves.
#  Pour les effacer aussi, supprime ce dossier toi-même : le script t'indique
#  où il se trouve.
#
#  Ne demande pas les droits administrateur.
#  Écrit pour Windows PowerShell 5.1 (la version fournie avec Windows 10 et 11).
# =============================================================================

# Deux options, utiles seulement pour les essais :
#   -NoPause : ne pas attendre la touche Entrée à la fin ;
#   -Yes     : ne pas demander de confirmation avant de désinstaller.
param(
    [switch]$NoPause,
    [switch]$Yes
)

# Toute erreur arrête le script au lieu de le laisser continuer à moitié :
# elle est alors expliquée par le bloc « catch », tout en bas.
$ErrorActionPreference = 'Stop'
# Signale aussi les fautes de frappe dans les noms de variables.
Set-StrictMode -Version 2.0
# Pas de barre de progression pendant les suppressions.
$ProgressPreference = 'SilentlyContinue'


# -----------------------------------------------------------------------------
#  Petites fonctions utilisées plus bas (les mêmes que dans setup.ps1)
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

# Affiche un avertissement (en jaune).
function Write-Caution {
    param([string]$Text)
    # « [!] » puis le texte, en jaune.
    Write-Host "  [!] $Text" -ForegroundColor Yellow
}

# Pose une question à laquelle on répond par oui ou par non.
# Appuyer juste sur Entrée donne la réponse par défaut ($Default).
function Read-YesNo {
    param([string]$Question, [bool]$Default)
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
function Exit-Uninstall {
    param([int]$Code)
    # Sans l'option -NoPause, on attend la touche Entrée.
    if (-not $NoPause) { [void](Read-Host 'Appuie sur Entrée pour fermer cette fenêtre') }
    # Quitte le script avec ce code.
    exit $Code
}

# Renvoie l'emplacement d'un dossier « connu » de Windows (Bureau, menu
# Démarrer…), même s'il a été déplacé (par exemple dans OneDrive).
function Get-KnownFolder {
    param([string]$Name)
    # Demande le chemin à Windows.
    $path = [Environment]::GetFolderPath($Name)
    # Chemin vide : Windows ne connaît pas ce dossier ; on s'arrête plutôt que de deviner.
    if ([string]::IsNullOrEmpty($path)) { throw "Windows ne donne pas l'emplacement du dossier « $Name »." }
    # Renvoie le chemin.
    return $path
}

# Attend que Penderie, celle installée à l'emplacement $ExePath, soit fermée :
# on ne peut pas supprimer un programme ouvert.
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
# juste après la fermeture de Penderie, Windows, WebView2 ou l'antivirus
# peuvent encore garder un fichier ouvert un court instant.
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

# Renvoie le programme qu'ouvre un raccourci (fichier .lnk).
function Get-ShortcutTarget {
    param([string]$ShortcutPath)
    # « WScript.Shell » est un composant de Windows qui sait lire les raccourcis.
    $shell = New-Object -ComObject WScript.Shell
    # Malgré son nom, CreateShortcut ouvre ici un raccourci existant sans rien écrire.
    return $shell.CreateShortcut($ShortcutPath).TargetPath
}

# Supprime, dans un dossier, les raccourcis qui ouvrent Penderie installée
# (même renommés). Les autres raccourcis ne sont jamais touchés.
# Renvoie le nombre de raccourcis supprimés.
function Remove-PenderieShortcuts {
    param([string]$Folder, [string]$ExePath, [string]$Label)
    # Compte les raccourcis supprimés.
    $removed = 0
    # Dossier absent : rien à faire.
    if (-not (Test-Path -LiteralPath $Folder)) { return $removed }
    # Passe en revue les raccourcis (.lnk) rangés directement dans ce dossier.
    foreach ($file in @(Get-ChildItem -LiteralPath $Folder -Filter '*.lnk' -File)) {
        # Le programme visé par ce raccourci ($null s'il est illisible).
        $target = $null
        try { $target = Get-ShortcutTarget $file.FullName } catch { $target = $null }
        # Seuls les raccourcis vers Penderie installée sont supprimés.
        if ($target -and ($target -ieq $ExePath)) {
            # Supprime le fichier du raccourci.
            Remove-Item -LiteralPath $file.FullName -Force
            Write-Done "$Label : raccourci « $($file.BaseName) » retiré."
            # Un de plus.
            $removed++
        }
    }
    # Renvoie le compte.
    return $removed
}


# -----------------------------------------------------------------------------
#  Le programme principal
# -----------------------------------------------------------------------------

# Tout ce qui suit est dans un bloc « try » : si une erreur survient, on saute
# directement au bloc « catch », qui l'explique.
try {
    # Le titre de la fenêtre.
    Write-Host ''
    Write-Host 'Désinstallation de Penderie' -ForegroundColor Cyan
    Write-Host '---------------------------' -ForegroundColor Cyan

    # Ce script ne sert que sous Windows.
    if ($env:OS -ne 'Windows_NT') { throw 'Ce script est fait pour Windows.' }

    # Le dossier « données locales » de ton compte : C:\Users\<toi>\AppData\Local.
    $localAppData = Get-KnownFolder 'LocalApplicationData'
    # Le dossier du programme installé par setup.ps1.
    $installDir = Join-Path $localAppData 'Programs\Penderie'
    # Le chemin complet du programme installé.
    $installedExe = Join-Path $installDir 'Penderie.exe'
    # Le cache de WebView2 : un dossier nommé d'après l'identifiant de Penderie.
    $cacheDir = Join-Path $localAppData 'fr.penderie.garderobe'
    # Le dossier de tes données et de tes sauvegardes : GARDÉ.
    $userDir = Join-Path $localAppData 'Penderie'
    # Le menu Démarrer (dossier « Programmes » de ton compte) et le Bureau.
    $startMenuDir = Get-KnownFolder 'Programs'
    $desktopDir = Get-KnownFolder 'DesktopDirectory'
    # La clé de registre de Paramètres > Applications.
    $uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\fr.penderie.garderobe'

    # Explique ce qui va se passer, avant de demander confirmation.
    Write-Host ''
    Write-Info 'Seront retirés :'
    Write-Info "  - le programme : $installDir"
    Write-Info '  - les raccourcis « Penderie » du menu Démarrer et du Bureau'
    Write-Info '  - la ligne « Penderie » de Paramètres > Applications'
    Write-Info "  - le cache d'affichage : $cacheDir"
    Write-Info 'Seront GARDÉES : tes données et tes sauvegardes, dans'
    Write-Info "    $userDir"
    Write-Host ''
    # Demande confirmation (réponse par défaut : non), sauf avec l'option -Yes.
    if (-not $Yes) {
        if (-not (Read-YesNo 'Désinstaller Penderie ?' $false)) {
            Write-Info "Désinstallation annulée : rien n'a été modifié."
            Exit-Uninstall 0
        }
    }

    # On ne peut pas supprimer un dossier dans lequel un programme « se trouve »
    # (son dossier de travail) : on se place dans ton dossier personnel, au cas
    # où ce script aurait été lancé depuis le dossier du programme.
    $userProfile = Get-KnownFolder 'UserProfile'
    Set-Location -LiteralPath $userProfile
    [Environment]::CurrentDirectory = $userProfile

    # Penderie ouverte : on attend qu'elle soit fermée.
    Wait-PenderieClosed $installedExe

    # Devient vrai dès que quelque chose est retiré (pour le message de fin).
    $removedSomething = $false

    # --- 1. Raccourcis ----------------------------------------------------------
    Write-Step '1. Raccourcis'
    # Ceux du menu Démarrer, puis ceux du Bureau.
    $count = (Remove-PenderieShortcuts $startMenuDir $installedExe 'Menu Démarrer')
    $count += (Remove-PenderieShortcuts $desktopDir $installedExe 'Bureau')
    # Aucun trouvé : on le dit.
    if ($count -eq 0) { Write-Info 'Aucun raccourci vers Penderie trouvé.' } else { $removedSomething = $true }

    # --- 2. Programme -----------------------------------------------------------
    Write-Step '2. Programme'
    if (Test-Path -LiteralPath $installDir) {
        # Supprime le dossier du programme (ce script compris, s'il y est :
        # PowerShell l'a déjà lu en entier, il continue sans lui). Le programme
        # passe avant la ligne de Paramètres > Applications : si sa suppression
        # échoue, la ligne reste là pour relancer la désinstallation.
        Remove-FolderWithRetry $installDir
        Write-Done "Dossier supprimé : $installDir"
        $removedSomething = $true
    } else {
        Write-Info "Le programme n'était pas installé à cet endroit."
    }

    # --- 3. Paramètres > Applications ------------------------------------------
    Write-Step '3. Paramètres > Applications'
    if (Test-Path -LiteralPath $uninstallKey) {
        # Supprime la clé (et ses valeurs) : la ligne disparaît de la liste.
        Remove-Item -LiteralPath $uninstallKey -Recurse -Force
        Write-Done 'Penderie retirée de la liste des applications.'
        $removedSomething = $true
    } else {
        Write-Info "Penderie n'était pas dans la liste."
    }

    # --- 4. Cache d'affichage ---------------------------------------------------
    Write-Step "4. Cache d'affichage"
    if (Test-Path -LiteralPath $cacheDir) {
        try {
            # WebView2 peut garder un fichier ouvert quelques secondes après la
            # fermeture de Penderie : la fonction réessaie.
            Remove-FolderWithRetry $cacheDir
            Write-Done "Dossier supprimé : $cacheDir"
            $removedSomething = $true
        } catch {
            # Pas grave : ce dossier ne contient pas tes données. On explique.
            Write-Caution "Le cache n'a pas pu être supprimé en entier : $($_.Exception.Message)"
            Write-Caution "Tu peux supprimer ce dossier toi-même plus tard : $cacheDir"
        }
    } else {
        Write-Info 'Aucun cache à supprimer.'
    }

    # --- Fin --------------------------------------------------------------------
    Write-Host ''
    if ($removedSomething) {
        Write-Host 'Penderie est désinstallée.' -ForegroundColor Green
    } else {
        # Rien trouvé : Penderie n'était pas (ou plus) installée sur ce compte.
        Write-Host "Penderie n'était pas installée sur ce compte : il n'y avait rien à retirer." -ForegroundColor Green
    }
    # Rappelle où sont les données gardées, s'il y en a.
    if (Test-Path -LiteralPath $userDir) {
        Write-Info 'Tes données et tes sauvegardes sont gardées dans :'
        Write-Info "  $userDir"
        Write-Info 'Si tu réinstalles Penderie, tu les retrouveras.'
        Write-Info "Pour les effacer définitivement, supprime ce dossier toi-même (garde d'abord"
        Write-Info "une copie d'une sauvegarde si tu veux pouvoir les récupérer un jour)."
    } else {
        Write-Info "Aucune donnée de Penderie n'a été trouvée sur ce compte."
    }
    # Une icône épinglée à la barre des tâches n'est pas un fichier que ce script
    # peut retirer proprement : on explique comment l'enlever.
    if ($removedSomething) {
        Write-Info "Si tu avais épinglé Penderie à la barre des tâches : clic droit sur son icône > « Détacher »."
    }
    Write-Host ''
    # Terminé, sans erreur.
    Exit-Uninstall 0
} catch {
    # Une erreur est survenue : on l'affiche en rouge, avec quoi faire ensuite.
    Write-Host ''
    Write-Host "La désinstallation n'a pas pu se terminer." -ForegroundColor Red
    # Le message de l'erreur, ligne par ligne, décalé de deux espaces.
    foreach ($line in ($_.Exception.Message -split "`n")) { Write-Host "  $line" -ForegroundColor Red }
    Write-Host ''
    Write-Info 'Tes données ne sont pas touchées par la désinstallation.'
    Write-Info "Causes fréquentes : Penderie encore ouverte, ou l'antivirus qui analyse les fichiers"
    Write-Info '(attends un peu, puis relance la désinstallation : elle reprend là où elle en était).'
    Write-Host ''
    # Termine avec le code 2 : « problème expliqué ».
    Exit-Uninstall 2
}
