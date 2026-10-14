# Asciitect — mémoire pour les sessions Claude

## À faire en priorité : vérifier sur le PC Windows ce que le cloud n'a pas pu voir

Les 31 questions du rapport de santé (`docs/sante/2026-10-cloud.md`) sont tranchées et
appliquées. Le détail, décision par décision, est dans la **partie 9**.

Un conteneur Linux ne peut ni lancer `verify.ps1`, ni l'installateur, ni Edge.

**Au début de la prochaine session avec Mickaël :**

1. Rappelle-lui la liste « À vérifier sur ton PC Windows ». Elle est répartie en trois
   endroits : la partie 9.5 d'abord, puis les parties 6 et 8.6.
2. Le premier point est de lancer `verify.ps1` sur `main`, puis `verify.ps1 -Installer`. P7
   efface maintenant le verrou d'une session finie, et le test de l'installateur cherche ce
   verrou pendant que le programme tourne.
3. Passe les points un à un avec lui. Note chaque résultat dans le rapport, sous le point.
4. Corrige ce qui échoue, test d'abord.
5. Quand tout est vérifié, supprime cette section (ou tout ce fichier s'il ne reste rien
   d'autre).

Une question peut revenir : **P11**, les GIF de 10 ms. Le scénario Edge est dans 9.5, point 7.
Si Edge ralentit bien ces GIF, il faudra lui redemander s'il veut encoder au moins 20 ms.
