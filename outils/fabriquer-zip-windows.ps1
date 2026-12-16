# =============================================================================
#  fabriquer-zip-windows.ps1 : fabrique le zip Windows de Penderie
#
#  À lancer sur le PC de développement, celui où les outils sont installés
#  (voir docs/INSTALLER_LES_OUTILS_WINDOWS.md) :
#    - double-clic sur outils\fabriquer-zip-windows.cmd ;
#    - ou, dans un terminal ouvert dans le dossier du projet :
#      powershell -ExecutionPolicy Bypass -File .\outils\fabriquer-zip-windows.ps1
#
#  Ce qu'il fait :
#    1. vérifie les outils, les numéros de version et les licences ;
#    2. installe les bibliothèques JavaScript si elles manquent (npm ci) ;
#    3. compile Penderie en version « release » (optimisée, sans console) ;
#    4. rassemble les fichiers du zip dans livraison\Penderie-<version>-windows-x64\ ;
#    5. fabrique livraison\Penderie-<version>-windows-x64.zip et affiche son
#       empreinte SHA-256 (pour vérifier plus tard que le zip n'a pas changé).
#
#  Il ne demande pas les droits administrateur. Internet ne sert que si des
#  bibliothèques manquent (npm et cargo les téléchargent une fois).
#  Pas de compression d'exécutable (UPX), pas de signature, pas d'obfuscation :
#  le programme est livré tel que le compilateur le produit.
#
#  Écrit pour Windows PowerShell 5.1 (la version fournie avec Windows 10 et 11).
# =============================================================================

# Toute erreur arrête le script au lieu de le laisser continuer à moitié.
$ErrorActionPreference = 'Stop'
# Signale aussi les fautes de frappe dans les noms de variables.
Set-StrictMode -Version 2.0
# Pas de barre de progression (elle ralentit la fabrication du zip).
$ProgressPreference = 'SilentlyContinue'

# Affiche le titre d'une étape (en bleu clair, après une ligne vide).
function Write-Step {
    param([string]$Text)
    # Une ligne vide, puis le titre.
    Write-Host ''
    Write-Host $Text -ForegroundColor Cyan
}

# Affiche un avertissement (en jaune), sans arrêter le script.
function Write-Caution {
    param([string]$Text)
    # « [!] » puis le texte, en jaune.
    Write-Host "  [!] $Text" -ForegroundColor Yellow
}

# Lance un programme (npm, tauri…) et s'arrête s'il signale un échec.
# $LASTEXITCODE est le code de sortie du dernier programme lancé : 0 = réussi.
function Invoke-Tool {
    param([string]$Program, [string[]]$Arguments, [string]$What)
    # & lance le programme avec ses arguments ; sa sortie s'affiche directement.
    & $Program @Arguments
    # Un code différent de 0 veut dire que le programme a échoué.
    if ($LASTEXITCODE -ne 0) { throw "$What : échec (code $LASTEXITCODE). Lis les messages ci-dessus." }
}

# Renvoie la version écrite dans un programme au moment de la compilation
# (par exemple « 0.7.0 »).
function Get-ExeVersion {
    param([string]$Path)
    # VersionInfo lit les informations affichées dans Propriétés > Détails.
    return (Get-Item -LiteralPath $Path).VersionInfo.ProductVersion
}

# Vérifie l'encodage d'un script : $WithBom = $true pour un .ps1 (UTF-8 AVEC
# BOM, sinon Windows PowerShell 5.1 affiche mal les accents), $false pour un
# .cmd (SANS BOM, sinon la première ligne ne marche pas).
function Assert-Encoding {
    param([string]$Path, [bool]$WithBom)
    # Le chemin complet (les fonctions de .NET ne connaissent pas le dossier
    # courant de PowerShell).
    $fullPath = (Resolve-Path -LiteralPath $Path).ProviderPath
    # Les octets du fichier ; seuls les trois premiers nous intéressent.
    $bytes = [System.IO.File]::ReadAllBytes($fullPath)
    # Le BOM UTF-8 est la suite d'octets EF BB BF.
    $hasBom = ($bytes.Length -ge 3) -and ($bytes[0] -eq 0xEF) -and ($bytes[1] -eq 0xBB) -and ($bytes[2] -eq 0xBF)
    # Un .ps1 sans BOM, ou un .cmd avec : on s'arrête avec une explication.
    if ($WithBom -and -not $hasBom) { throw "$Path doit être enregistré en « UTF-8 avec BOM » (voir docs/COMPRENDRE_LE_PROJET.md)." }
    if ((-not $WithBom) -and $hasBom) { throw "$Path doit être enregistré en « UTF-8 » SANS BOM (voir docs/COMPRENDRE_LE_PROJET.md)." }
}

try {
    # Le dossier du projet : celui au-dessus du dossier « outils » où est ce script.
    $projectDir = Split-Path -Parent $PSScriptRoot
    # On travaille depuis ce dossier (npm et tauri y cherchent leurs fichiers).
    Set-Location -LiteralPath $projectDir

    Write-Host ''
    Write-Host 'Fabrication du zip Windows de Penderie' -ForegroundColor Cyan
    Write-Host '--------------------------------------' -ForegroundColor Cyan

    # --- 1. Vérifications -----------------------------------------------------
    Write-Step '1. Vérifications'
    # Ce script ne sert que sous Windows.
    if ($env:OS -ne 'Windows_NT') { throw 'Ce script est fait pour Windows.' }
    # Les outils indispensables : Node.js (node), npm (npm.cmd) et Rust (cargo).
    foreach ($tool in @('node', 'npm.cmd', 'cargo')) {
        if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
            throw "L'outil « $tool » est introuvable : voir docs\INSTALLER_LES_OUTILS_WINDOWS.md."
        }
    }
    # La version de Penderie, lue dans src-tauri\tauri.conf.json (elle est aussi
    # inscrite dans Penderie.exe à la compilation).
    $tauriConf = Get-Content -LiteralPath 'src-tauri\tauri.conf.json' -Raw -Encoding UTF8 | ConvertFrom-Json
    $version = $tauriConf.version
    Write-Host "  Version : $version"
    # La même version doit être écrite dans package.json et dans Cargo.toml.
    $packageJson = Get-Content -LiteralPath 'package.json' -Raw -Encoding UTF8 | ConvertFrom-Json
    if ($packageJson.version -ne $version) { Write-Caution "package.json indique la version $($packageJson.version) (tauri.conf.json : $version)." }
    # Dans Cargo.toml, la ligne « version = "x.y.z" » de la section [package].
    $cargoVersion = (Select-String -LiteralPath 'src-tauri\Cargo.toml' -Pattern '^version = "(.+)"$' | Select-Object -First 1).Matches[0].Groups[1].Value
    if ($cargoVersion -ne $version) { Write-Caution "src-tauri\Cargo.toml indique la version $cargoVersion (tauri.conf.json : $version)." }
    # Les scripts livrés doivent avoir le bon encodage.
    Assert-Encoding 'packaging\windows\setup.ps1' $true
    Assert-Encoding 'packaging\windows\uninstall.ps1' $true
    Assert-Encoding 'packaging\windows\Installer Penderie.cmd' $false
    Assert-Encoding 'packaging\windows\Desinstaller Penderie.cmd' $false
    # Les listes de licences sont-elles à jour ? (le script répond par son code de sortie)
    & node (Join-Path $projectDir 'outils\generer-licences.mjs') --check
    if ($LASTEXITCODE -ne 0) { Write-Caution 'Le zip contiendra les listes de licences actuelles, peut-être incomplètes.' }

    # --- 2. Bibliothèques JavaScript -------------------------------------------
    Write-Step '2. Bibliothèques JavaScript'
    if (Test-Path -LiteralPath 'node_modules') {
        Write-Host '  Déjà installées (dossier node_modules).'
    } else {
        # « npm ci » installe exactement les versions de package-lock.json.
        Invoke-Tool 'npm.cmd' @('ci') 'Installation des bibliothèques JavaScript'
    }

    # --- 3. Compilation ---------------------------------------------------------
    Write-Step '3. Compilation (la première fois : 10 minutes ou plus)'
    # L'heure de départ : le programme compilé devra être plus récent.
    $buildStart = Get-Date
    # « tauri build » prépare l'interface (npm run build) puis compile le Rust en
    # mode release. --no-bundle : pas d'installateur, seulement le programme.
    Invoke-Tool (Join-Path $projectDir 'node_modules\.bin\tauri.cmd') @('build', '--no-bundle') 'Compilation'
    # Le dossier où Cargo range ce qu'il compile (CARGO_TARGET_DIR s'il est réglé).
    $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $projectDir 'src-tauri\target' }
    # Le programme compilé.
    $builtExe = Join-Path $targetDir 'release\penderie.exe'
    if (-not (Test-Path -LiteralPath $builtExe)) { throw "Programme compilé introuvable : $builtExe" }
    # Un programme plus ancien que le début de la compilation : Cargo n'avait rien
    # à refaire (la version est quand même vérifiée juste après).
    if ((Get-Item -LiteralPath $builtExe).LastWriteTime -lt $buildStart.AddMinutes(-1)) {
        Write-Host '  (rien n''a changé depuis la dernière compilation : le programme est réutilisé)'
    }
    # La version inscrite dans le programme doit être la bonne.
    $exeVersion = Get-ExeVersion $builtExe
    if ($exeVersion -ne $version) { throw "Le programme compilé indique la version « $exeVersion » au lieu de $version." }
    Write-Host "  Programme : $builtExe (version $exeVersion)"

    # --- 4. Contenu du zip ------------------------------------------------------
    Write-Step '4. Contenu du zip'
    # Le nom du zip et du dossier qui le prépare.
    $name = "Penderie-$version-windows-x64"
    $outDir = Join-Path $projectDir 'livraison'
    $stageDir = Join-Path $outDir $name
    $zipPath = Join-Path $outDir "$name.zip"
    # Repart d'un dossier vide (seulement dans livraison\, jamais ailleurs).
    if (Test-Path -LiteralPath $stageDir) { Remove-Item -LiteralPath $stageDir -Recurse -Force }
    New-Item -ItemType Directory -Path (Join-Path $stageDir 'licences') -Force | Out-Null
    # Les fichiers à copier : source -> nom dans le zip.
    $files = [ordered]@{
        $builtExe                                         = 'Penderie.exe'
        'packaging\windows\Installer Penderie.cmd'        = 'Installer Penderie.cmd'
        'packaging\windows\Desinstaller Penderie.cmd'     = 'Desinstaller Penderie.cmd'
        'packaging\windows\setup.ps1'                     = 'setup.ps1'
        'packaging\windows\uninstall.ps1'                 = 'uninstall.ps1'
        'packaging\LISEZMOI.md'                           = 'LISEZMOI.md'
        'packaging\licences\bibliotheques-rust-windows.txt' = 'licences\bibliotheques-rust.txt'
        'packaging\licences\bibliotheques-javascript.txt' = 'licences\bibliotheques-javascript.txt'
        'packaging\licences\microsoft-webview2-sdk.txt'   = 'licences\microsoft-webview2-sdk.txt'
        'src\assets\fonts\inter\OFL.txt'                  = 'licences\police-inter-OFL.txt'
        'src\assets\fonts\space-grotesk\OFL.txt'          = 'licences\police-space-grotesk-OFL.txt'
        'src-tauri\models\LICENCE-u2netp-Apache-2.0.txt'  = 'licences\modele-u2netp-Apache-2.0.txt'
        'src-tauri\models\LISEZMOI.md'                    = 'licences\modele-u2netp-LISEZMOI.md'
    }
    # Copie chaque fichier sous son nom dans le zip.
    foreach ($source in $files.Keys) {
        $destination = Join-Path $stageDir $files[$source]
        Copy-Item -LiteralPath $source -Destination $destination
        Write-Host "  $($files[$source])"
    }

    # --- 5. Zip -----------------------------------------------------------------
    Write-Step '5. Zip'
    # Remplace un zip précédent de la même version.
    if (Test-Path -LiteralPath $zipPath) { Remove-Item -LiteralPath $zipPath -Force }
    # La bibliothèque de compression de .NET, fournie avec Windows. (Pas la
    # commande Compress-Archive de PowerShell 5.1 : elle écrit les chemins avec
    # « \ », que le format zip ne prévoit pas, et qu'un Mac comprendrait mal.)
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    # Crée le zip, vide pour l'instant.
    $archive = [System.IO.Compression.ZipFile]::Open($zipPath, [System.IO.Compression.ZipArchiveMode]::Create)
    try {
        # Le chemin complet du dossier préparé, écrit comme Windows l'écrit lui-même.
        $stageFull = (Get-Item -LiteralPath $stageDir).FullName.TrimEnd('\', '/')
        # Ajoute chaque fichier du dossier préparé, sous-dossier « licences » compris.
        foreach ($file in @(Get-ChildItem -LiteralPath $stageDir -Recurse -File)) {
            # Son chemin à l'intérieur du dossier préparé (par exemple « licences\x.txt »),
            # écrit avec « / » comme le veut le format zip (« licences/x.txt »). Les
            # fichiers sont ainsi à la racine du zip : « Extraire tout » crée déjà un
            # dossier du nom du zip, inutile d'en ajouter un autre.
            $entryName = $file.FullName.Substring($stageFull.Length + 1).Replace('\', '/')
            # Copie le fichier dans le zip, compressé.
            [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $file.FullName, $entryName, [System.IO.Compression.CompressionLevel]::Optimal)
        }
    } finally {
        # Ferme le zip, même en cas d'erreur : il n'est complet qu'une fois fermé.
        $archive.Dispose()
    }
    # Taille et empreinte SHA-256 du zip.
    $sizeMb = [Math]::Round((Get-Item -LiteralPath $zipPath).Length / 1MB, 1)
    $hash = (Get-FileHash -LiteralPath $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()

    Write-Host ''
    Write-Host 'Zip prêt.' -ForegroundColor Green
    Write-Host "  Fichier  : $zipPath ($sizeMb Mo)"
    Write-Host "  SHA-256  : $hash"
    Write-Host '  Pour l''essayer : copie-le ailleurs (par exemple dans Téléchargements),'
    Write-Host '  clic droit > « Extraire tout… », puis double-clic sur « Installer Penderie ».'
    # Fin sans erreur.
    exit 0
} catch {
    # Une erreur : on l'affiche en rouge.
    Write-Host ''
    Write-Host 'La fabrication du zip a échoué :' -ForegroundColor Red
    Write-Host "  $($_.Exception.Message)" -ForegroundColor Red
    # Fin avec le code 1 : « échec ».
    exit 1
}
