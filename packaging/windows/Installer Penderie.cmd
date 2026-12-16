@echo off
rem ===========================================================================
rem  Installer Penderie.cmd
rem
rem  Double-clique sur ce fichier pour installer Penderie pour ton compte
rem  Windows, sans droits administrateur.
rem
rem  Ce fichier lance le script setup.ps1 (rangé dans le même dossier) avec
rem  PowerShell, l'outil de scripts fourni avec Windows : tu n'as rien à
rem  ouvrir ni à taper. Tout le travail est fait, et expliqué, dans setup.ps1.
rem
rem  (« rem » marque une ligne de commentaire : elle n'est pas exécutée.)
rem ===========================================================================

rem Les variables créées ici disparaissent quand ce fichier se termine.
setlocal

rem Le titre de la fenêtre.
title Installer Penderie

rem « %~dp0 » désigne le dossier de ce fichier (avec un \ à la fin).
rem Si setup.ps1 n'est pas à côté, on saute à l'explication « :missing » plus bas.
if not exist "%~dp0setup.ps1" goto missing

rem Lance setup.ps1 avec le PowerShell de Windows, désigné par son chemin complet :
rem   -NoProfile              : sans les réglages personnels de PowerShell ;
rem   -ExecutionPolicy Bypass : autorise ce script pour ce lancement seulement
rem                             (le réglage de Windows n'est pas modifié) ;
rem   -File                   : le script à exécuter.
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup.ps1"

rem Code de retour 1 : PowerShell n'a pas pu lancer le script (son message est
rem affiché au-dessus). Les autres cas sont déjà expliqués par setup.ps1.
if errorlevel 1 if not errorlevel 2 goto failed

rem Fin normale : la fenêtre se ferme en gardant le code de retour du script.
exit /b %errorlevel%

:missing
rem Explication quand setup.ps1 manque. Les messages affichés (echo) sont
rem écrits sans accents : depuis un fichier .cmd, la fenêtre noire les
rem afficherait mal.
echo.
echo   Le fichier setup.ps1 manque dans ce dossier.
echo   Il faut d'abord extraire tout le zip : clic droit sur le zip, puis Extraire tout.
echo   Ensuite, double-clic sur Installer Penderie dans le dossier obtenu.
echo.
rem Attend une touche, pour laisser le temps de lire.
pause
exit /b 1

:failed
rem Explication quand PowerShell n'a pas pu lancer setup.ps1.
echo.
echo   PowerShell n'a pas pu lancer setup.ps1 : lis le message ci-dessus.
echo   Le LISEZMOI, partie Si quelque chose ne marche pas, explique quoi faire.
echo.
rem Attend une touche, pour laisser le temps de lire.
pause
exit /b 1
