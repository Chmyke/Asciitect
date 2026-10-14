# Asciitect — mémoire pour les sessions Claude

## À faire en priorité : un rapport de santé attend la réponse de Mickaël

Une session cloud (14 octobre 2026) a fait un check-up complet du code. Elle a fusionné ses
corrections dans `main` et laissé un rapport avec des questions auxquelles seul Mickaël peut
répondre :

- `docs/sante/2026-10-cloud.md` : le rapport. Les questions à trancher sont dans la
  **partie 8.7** (17 questions numérotées, options A/B/C et recommandations ☆) et dans la
  **partie 5** (propositions P1 à P16, chacune avec son pour et son contre).
- `docs/sante/architecture.md` : l'architecture telle qu'elle est, module par module.

**Au début de la prochaine session avec Mickaël :**

1. Rappelle-lui que ce rapport existe et qu'il attend ses réponses.
2. Propose de passer les questions une à une avec lui : partie 8.7 d'abord, puis la partie 5.
   Note chaque décision dans le rapport, sous la question.
3. Rappelle-lui la liste « À vérifier sur ton PC Windows » : parties 6 et 8.6. Le premier point
   est de lancer `verify.ps1` sur `main`.
4. Une fois toutes les questions tranchées, supprime cette section du présent fichier (ou tout
   le fichier s'il ne reste rien d'autre).

Rien de ce que demandent ces questions n'a été fait : elles touchent ce que voit l'utilisateur,
un format de fichier, l'API publique d'une crate ou une dépendance, donc des décisions de
Mickaël.
