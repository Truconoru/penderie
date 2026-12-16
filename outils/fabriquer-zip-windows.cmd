@echo off
rem ===========================================================================
rem  fabriquer-zip-windows.cmd
rem
rem  Double-clique sur ce fichier pour fabriquer le zip Windows de Penderie
rem  (dossier « livraison » du projet). Il lance le script
rem  fabriquer-zip-windows.ps1, rangé à côté, avec le PowerShell de Windows.
rem  Les outils de développement doivent être installés : voir
rem  docs\INSTALLER_LES_OUTILS_WINDOWS.md.
rem ===========================================================================

rem Les variables créées ici disparaissent quand ce fichier se termine.
setlocal

rem Le titre de la fenêtre.
title Fabrication du zip Windows de Penderie

rem Lance le script (mêmes options que dans « Installer Penderie.cmd » :
rem sans profil, autorisé pour ce lancement seulement).
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0fabriquer-zip-windows.ps1"

rem Attend une touche avant de fermer la fenêtre, pour laisser lire le résultat.
pause
