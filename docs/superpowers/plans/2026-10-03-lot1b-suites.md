# Lot 1b — suites et reports

Lot 1b livré le 2026-10-03 sur la branche `lot1b-application` : 10 tâches, relecture par tâche
(4 tâches corrigées une fois), relecture finale et une vague de correction. `verify.ps1` rend
`PASS` ; l'application démarre et tient ouverte. Le contrôle à l'œil (thème, icônes, netteté
du canevas zoomé) reste à faire par Mickaël.

## Arbitrages pris pendant l'exécution

| Sujet | Décision | Coût si elle est mauvaise |
|---|---|---|
| Espace de travail | Branche sur place, sans worktree | Aucun |
| Balayage préalable | Le code du plan avait été exécuté à blanc ; le balayage n'a vérifié que la cohérence du texte | Un conflit de transcription serait apparu à la relecture de la tâche |
| `#![allow(dead_code)]` dans `tests/common/mod.rs` | Gardé : chaque fichier de test n'utilise qu'une partie des aides | Un attribut à retirer |
| Constantes inutilisées du thème | Gardées : la spec impose la copie du thème de Sortypix | Trois constantes à supprimer |
| Planche de glyphes trop grande pour la carte graphique (tâche 7) | Corrigée : texture bornée, repli sur le caractère en texte | Quelques lignes à retirer |
| Test de fermeture de fenêtre (tâche 8) | Renforcé : il prouve que la fermeture est retenue | Un test plus strict à relâcher |
| Sauvegarde automatique (tâche 9) | Avis d'échec persistant, document remplacé bien sauvegardé, tests par la fenêtre | Aucun : c'étaient des pertes de travail possibles |
| Deuxième fenêtre qui voit la sauvegarde d'une fenêtre ouverte (tâche 9) | Atténué : la fenêtre propriétaire réécrit sa sauvegarde disparue sous 10 s ; un verrou par lancement attend le lot 5 | La deuxième fenêtre propose encore une fois cette sauvegarde |
| Copier (relecture finale) | Ctrl+C et Ctrl+X mettent aussi la sélection en texte dans le presse-papiers du système, sinon egui n'envoie pas Ctrl+V quand ce presse-papiers est vide | Retirer l'appel `copy_text` et `Session::clipboard_text` |
| Relectures sur sonnet, re-relectures sur haiku | Consigne de Mickaël | Une relecture d'architecture moins profonde |

## Reports, par lot

### Lot 2 (polices)

- La planche de glyphes compare toute la police et refait les noms à chaque image, sans
  défilement virtuel ; à revoir avec l'éditeur de glyphes.
- Échelle des vignettes prudente sur écran dense.
- `app.rs` devient le centre de tout (mise en page, clavier, actions, dialogues, fichiers,
  sauvegarde) : en extraire le flux fichiers et sauvegarde avant d'ajouter l'éditeur de glyphes.

### Lot 3 (calques et frames)

- Aucun test qu'une écriture refusée sur un calque verrouillé laisse la zone sale intacte.
- `flatten_rect` non testé avec un calque masqué.

### Lot 4 (exports)

- L'export PNG n'est pas atomique, et peut écraser un autre `.asciitect` quand le projet n'a pas
  encore de chemin.
- Coller du texte venu d'ailleurs comme dessin.

### Lot 5 (publication, web, raccourcis, plusieurs fenêtres)

- Sur Mac, les infobulles disent « Ctrl+ » au lieu de Cmd ; « + » (Maj+=) ne zoome pas.
- Version web : les raccourcis de fichiers ouvrent des dialogues sans effet.
- Verrou par lancement pour qu'une deuxième fenêtre ne voie jamais une sauvegarde vivante ;
  garder le chemin d'origine d'un document récupéré.
- Une sauvegarde la plus récente illisible bloque les plus anciennes.
- Aucun avis quand aucun dossier de données n'existe (sauvegardes silencieusement absentes).

### À la prochaine retouche du code concerné

- Échap pendant un glisser : egui abandonne le geste sans relâchement ; l'aperçu reste jusqu'au
  prochain appui (il faudrait une annulation de geste dans le socle).
- Espace pressé en plein trait : le trait reprend par un segment droit.
- Après Tab, un widget garde le focus et les raccourcis se taisent jusqu'au clic suivant.
- Les gestes Espace et molette ne figurent ni dans la table ni dans l'aide.
- Code hexadécimal invalide ignoré sans signe dans le dialogue de couleur ; un OK sans
  changement enregistre une étape d'annulation.
- Une demande de fermeture est ignorée sans signe quand un autre dialogue est ouvert.
- `with_extension` garde « art.v2 » sans ajouter `.asciitect`.
- Sauvegarde automatique d'une très grande toile sérialisée sur le fil de l'interface toutes
  les 10 s : à mesurer à 1024 × 1024.
- Petites lacunes de tests et de commentaires notées par les relecteurs (vue à densité
  fractionnaire, cas d'enregistrement, aide à vérifier en entier).
