@echo off
rem ===========================================================================
rem  verifier-environnement-windows.cmd
rem
rem  Double-clique sur ce fichier pour vérifier que ce PC a tous les outils
rem  pour développer Penderie. Il lance le script
rem  verifier-environnement-windows.ps1, rangé à côté, avec le PowerShell de
rem  Windows. Ce script ne fait que lire : il n'installe et ne modifie rien.
rem ===========================================================================

rem Les variables créées ici disparaissent quand ce fichier se termine.
setlocal

rem Le titre de la fenêtre.
title Verification des outils de Penderie

rem Lance le script (sans profil, autorisé pour ce lancement seulement). Le
rem script attend lui-même la touche Entrée avant de fermer la fenêtre.
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0verifier-environnement-windows.ps1"
