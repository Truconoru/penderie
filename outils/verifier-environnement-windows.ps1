# =============================================================================
#  verifier-environnement-windows.ps1
#
#  Vérifie que ce PC Windows a tous les outils pour DÉVELOPPER Penderie.
#
#  Ce script ne fait QUE LIRE : il n'installe rien, ne modifie rien,
#  ne demande pas les droits administrateur et n'utilise pas internet.
#
#  Pour le lancer :
#    - double-clic sur verifier-environnement-windows.cmd, juste à côté ;
#    - ou clic droit sur ce fichier > « Exécuter avec PowerShell »
#      (Windows 11 : clic droit > « Afficher d'autres options » d'abord) ;
#    - ou, dans un terminal ouvert dans le dossier du projet :
#      powershell -ExecutionPolicy Bypass -File .\outils\verifier-environnement-windows.ps1
# =============================================================================

# Liste des choses à corriger, remplie au fur et à mesure des vérifications.
$todo = New-Object System.Collections.Generic.List[string]

# Affiche une ligne de résultat : verte si tout va bien, jaune sinon.
# Si quelque chose manque, la solution est ajoutée à la liste $todo.
function Show-Result {
    param([string]$Name, [bool]$Ok, [string]$Detail, [string]$Fix)
    if ($Ok) {
        Write-Host ("  [OK]       {0} : {1}" -f $Name, $Detail) -ForegroundColor Green
    } else {
        Write-Host ("  [A FAIRE]  {0} : {1}" -f $Name, $Detail) -ForegroundColor Yellow
        $todo.Add(("{0} : {1}" -f $Name, $Fix))
    }
}

# Lance un outil (par exemple « node --version ») et renvoie la première ligne
# de sa réponse, ou $null si l'outil n'est pas installé.
function Get-ToolOutput {
    param([string]$Command, [string[]]$Arguments)
    # Get-Command cherche le programme dans le PATH (la liste des dossiers
    # où Windows cherche les programmes).
    if (-not (Get-Command $Command -ErrorAction SilentlyContinue)) { return $null }
    try {
        # & lance le programme ; 2>$null cache ses éventuels messages d'erreur.
        $output = & $Command @Arguments 2>$null | Select-Object -First 1
        if ($output) { return "$output".Trim() } else { return $null }
    } catch {
        return $null
    }
}

Write-Host ""
Write-Host "Penderie - vérification de l'environnement de développement" -ForegroundColor Cyan
Write-Host "-------------------------------------------------------------"

# --- 1. Windows et type de processeur -----------------------------------------
# Win32_OperatingSystem contient le nom et la version de Windows.
$os = Get-CimInstance Win32_OperatingSystem
# AMD64 = processeur Intel ou AMD 64 bits ; ARM64 = processeur ARM (ex. Snapdragon).
$arch = $env:PROCESSOR_ARCHITECTURE
# Dans un PowerShell 32 bits, la vraie architecture est dans une autre variable.
if ($env:PROCESSOR_ARCHITEW6432) { $arch = $env:PROCESSOR_ARCHITEW6432 }
Write-Host ("  Système    : {0} (version {1})" -f $os.Caption, $os.Version)
Write-Host ("  Processeur : {0}" -f $arch)
Write-Host ""

# --- 2. WebView2 : le moteur d'affichage de l'interface ----------------------
# Windows note la version installée de WebView2 dans le registre (sa base de
# réglages), sous un identifiant fixe fourni par Microsoft.
$webview2Id = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
$webview2Keys = @(
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$webview2Id",
    "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$webview2Id",
    "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$webview2Id"
)
$webview2Version = $null
foreach ($key in $webview2Keys) {
    # « pv » = product version. 0.0.0.0 signifie « pas vraiment installé ».
    $value = (Get-ItemProperty -Path $key -Name pv -ErrorAction SilentlyContinue).pv
    if ($value -and $value -ne "0.0.0.0") { $webview2Version = $value; break }
}
Show-Result "WebView2" ($null -ne $webview2Version) `
    $(if ($webview2Version) { "version $webview2Version" } else { "introuvable" }) `
    "winget install --id Microsoft.EdgeWebView2Runtime"

# --- 3. Microsoft C++ Build Tools (nécessaires à Rust) -----------------------
# vswhere.exe est fourni par l'installateur de Visual Studio : il sait dire
# quels composants sont installés.
$vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
# Le composant à chercher dépend du processeur.
$vcComponent = "Microsoft.VisualStudio.Component.VC.Tools.x86.x64"
if ($arch -eq "ARM64") { $vcComponent = "Microsoft.VisualStudio.Component.VC.Tools.ARM64" }
$buildTools = $null
if (Test-Path $vswhere) {
    $buildTools = & $vswhere -latest -products * -requires $vcComponent -property displayName 2>$null |
        Select-Object -First 1
}
Show-Result "C++ Build Tools" ([bool]$buildTools) `
    $(if ($buildTools) { "$buildTools" } else { "composant $vcComponent introuvable" }) `
    "voir docs\INSTALLER_LES_OUTILS_WINDOWS.md, étape 1"

# Le SDK Windows (bibliothèques de Windows) est normalement installé avec les
# Build Tools. On vérifie qu'un de ses dossiers existe.
$sdkPath = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\Lib\*\um"
$sdkOk = Test-Path $sdkPath
Show-Result "SDK Windows" $sdkOk `
    $(if ($sdkOk) { "présent" } else { "introuvable" }) `
    "relancer l'installation des Build Tools avec la case « Développement Desktop en C++ »"

# --- 4. Rust -----------------------------------------------------------------
$rustc = Get-ToolOutput "rustc" @("--version")
Show-Result "Rust (rustc)" ([bool]$rustc) `
    $(if ($rustc) { $rustc } else { "introuvable" }) `
    "winget install --id Rustlang.Rustup, puis fermer et rouvrir le terminal"

$cargo = Get-ToolOutput "cargo" @("--version")
Show-Result "Cargo" ([bool]$cargo) `
    $(if ($cargo) { $cargo } else { "introuvable" }) `
    "installé avec Rust (voir ligne précédente)"

# La « chaîne d'outils » Rust doit être la version MSVC (celle de Microsoft).
$toolchain = Get-ToolOutput "rustup" @("show", "active-toolchain")
if ($toolchain) {
    Show-Result "Chaîne Rust" ($toolchain -like "*msvc*") $toolchain "rustup default stable-msvc"
}

# --- 5. Node.js et npm ---------------------------------------------------------
$node = Get-ToolOutput "node" @("--version")   # exemple de réponse : v24.11.1
$nodeOk = $false
if ($node -match '^v(\d+)\.(\d+)') {
    $major = [int]$Matches[1]
    $minor = [int]$Matches[2]
    # Vite (l'outil de l'interface) demande Node 20.19+ ou 22.12+.
    $nodeOk = ($major -ge 23) -or ($major -eq 22 -and $minor -ge 12) -or ($major -eq 20 -and $minor -ge 19)
}
Show-Result "Node.js" $nodeOk `
    $(if ($node) { $node } else { "introuvable" }) `
    "winget install --id OpenJS.NodeJS.LTS (version LTS récente)"

# Sous PowerShell, la commande npm est un petit script (npm.ps1) : si Windows
# interdit les scripts, « npm install » échouera. On regarde le réglage qui
# s'appliquera dans un terminal normal (celui de l'utilisateur, sinon celui du PC).
$policy = "Restricted"   # valeur par défaut de Windows (version « client »)
foreach ($scope in @("MachinePolicy", "UserPolicy", "CurrentUser", "LocalMachine")) {
    $value = "$(Get-ExecutionPolicy -Scope $scope)"
    if ($value -ne "Undefined") { $policy = $value; break }
}
$policyOk = @("RemoteSigned", "Unrestricted", "Bypass") -contains $policy
Show-Result "Scripts PowerShell" $policyOk `
    "politique d'exécution = $policy" `
    "Set-ExecutionPolicy -Scope CurrentUser -ExecutionPolicy RemoteSigned (voir le guide, étape 7)"

$npm = Get-ToolOutput "npm" @("--version")
Show-Result "npm" ([bool]$npm) `
    $(if ($npm) { "version $npm" } else { "introuvable" }) `
    "installé avec Node.js"

# --- 6. Git ------------------------------------------------------------------
$git = Get-ToolOutput "git" @("--version")
Show-Result "Git" ([bool]$git) `
    $(if ($git) { $git } else { "introuvable" }) `
    "winget install --id Git.Git"

# --- 7. Espace disque libre ----------------------------------------------------
# La compilation Rust peut occuper plusieurs Go (dossier src-tauri\target).
$drive = Get-PSDrive -Name ($env:SystemDrive.TrimEnd(':'))
$freeGb = [math]::Round($drive.Free / 1GB, 1)
Show-Result "Espace libre ($($env:SystemDrive))" ($freeGb -ge 15) "$freeGb Go" `
    "libérer de la place : il faut environ 15 Go pour les outils et la compilation"

# --- 8. Facultatif : Visual Studio Code ---------------------------------------
$code = Get-ToolOutput "code" @("--version")
if ($code) {
    Write-Host ("  [OK]       VS Code (facultatif) : version {0}" -f $code) -ForegroundColor Green
} else {
    Write-Host "  [info]     VS Code (facultatif) : non trouvé - conseillé pour modifier le code" -ForegroundColor Gray
}

# --- Bilan ---------------------------------------------------------------------
Write-Host ""
if ($todo.Count -eq 0) {
    Write-Host "Tout est prêt ! Dans le dossier du projet, tape :" -ForegroundColor Green
    Write-Host "    npm install"
    Write-Host "    npm run tauri dev"
} else {
    Write-Host ("Il reste {0} chose(s) à faire :" -f $todo.Count) -ForegroundColor Yellow
    foreach ($item in $todo) { Write-Host ("  - " + $item) }
    Write-Host ""
    Write-Host "Détails pas à pas : docs\INSTALLER_LES_OUTILS_WINDOWS.md"
    Write-Host "Après une installation, ferme et rouvre le terminal, puis relance ce script."
}
Write-Host ""

# Garde la fenêtre ouverte (sinon elle se ferme avant qu'on ait pu lire).
Read-Host "Appuie sur Entrée pour fermer"
