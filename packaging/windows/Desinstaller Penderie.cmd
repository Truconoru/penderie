@echo off
rem ===========================================================================
rem  Desinstaller Penderie.cmd
rem
rem  Double-clique sur ce fichier pour désinstaller Penderie. Tes données
rem  et tes sauvegardes sont gardées.
rem
rem  Ce fichier lance le script uninstall.ps1 (rangé dans le même dossier) avec
rem  PowerShell, l'outil de scripts fourni avec Windows : tu n'as rien à
rem  ouvrir ni à taper. Tout le travail est fait, et expliqué, dans uninstall.ps1.
rem
rem  (« rem » marque une ligne de commentaire : elle n'est pas exécutée.)
rem ===========================================================================

rem Les variables créées ici disparaissent quand ce fichier se termine.
setlocal

rem Le titre de la fenêtre.
title Desinstaller Penderie

rem « %~dp0 » désigne le dossier de ce fichier (avec un \ à la fin).
rem Si uninstall.ps1 n'est pas à côté, on saute à l'explication « :missing » plus bas.
if not exist "%~dp0uninstall.ps1" goto missing

rem Lance uninstall.ps1 avec le PowerShell de Windows, désigné par son chemin complet :
rem   -NoProfile              : sans les réglages personnels de PowerShell ;
rem   -ExecutionPolicy Bypass : autorise ce script pour ce lancement seulement
rem                             (le réglage de Windows n'est pas modifié) ;
rem   -File                   : le script à exécuter.
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0uninstall.ps1"

rem Code de retour 1 : PowerShell n'a pas pu lancer le script (son message est
rem affiché au-dessus). Les autres cas sont déjà expliqués par uninstall.ps1.
if errorlevel 1 if not errorlevel 2 goto failed

rem Fin normale : la fenêtre se ferme en gardant le code de retour du script.
exit /b %errorlevel%

:missing
rem Explication quand uninstall.ps1 manque. Les messages affichés (echo) sont
rem écrits sans accents : depuis un fichier .cmd, la fenêtre noire les
rem afficherait mal.
echo.
echo   Le fichier uninstall.ps1 manque dans ce dossier.
echo   Il faut d'abord extraire tout le zip : clic droit sur le zip, puis Extraire tout.
echo   Autre solution : Parametres de Windows, Applications, Penderie, Desinstaller.
echo.
rem Attend une touche, pour laisser le temps de lire.
pause
exit /b 1

:failed
rem Explication quand PowerShell n'a pas pu lancer uninstall.ps1.
echo.
echo   PowerShell n'a pas pu lancer uninstall.ps1 : lis le message ci-dessus.
echo   Le LISEZMOI, partie Si quelque chose ne marche pas, explique quoi faire.
echo.
rem Attend une touche, pour laisser le temps de lire.
pause
exit /b 1
