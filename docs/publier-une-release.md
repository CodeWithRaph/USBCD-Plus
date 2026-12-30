# Publier une release d'USBCD-Plus

Guide pour les agents (et les humains) qui publient une version de ce fork. Le travail est fait par
[`.github/workflows/release.yml`](../.github/workflows/release.yml) : un tag `v*` suffit, GitHub construit et ajoute les
fichiers. **Ne jamais ajouter les fichiers à la main**, sauf dépannage décrit plus bas.

## Règles

* Publier seulement si Raphael l'a demandé. Une release est publique.
* Publier depuis `main`, une fois la pull request fusionnée et le workflow *Prüfen* réussi sur ce commit.
* Numéro : `v<version de host/Cargo.toml>-plus.<n>`, par exemple `v0.6.29-plus.2`. `<version>` est celle du projet
  d'origine. `<n>` augmente de 1 à chaque release et repart à 1 quand `<version>` change.
* Ne jamais déplacer ni réutiliser un tag publié. Pour corriger une release, publier le numéro suivant.
* Si `android/` a changé depuis la dernière release, augmenter `versionCode` dans `android/app/build.gradle.kts` avant la
  fusion.

## Étapes

1. **Vérifier `main`** et la dernière release :
   ```sh
   gh api repos/CodeWithRaph/USBCD-Plus/commits/main/check-runs --jq '.check_runs[]|[.name,.status,.conclusion]|@tsv'
   gh api repos/CodeWithRaph/USBCD-Plus/releases --jq '.[]|[.tag_name,.published_at]|@tsv'
   ```
2. **Rédiger les notes** en français, sur le modèle de
   [v0.6.29-plus.1](https://github.com/CodeWithRaph/USBCD-Plus/releases/tag/v0.6.29-plus.1) : *Nouveautés*,
   *Installation*, *À savoir*. Dire clairement ce qui n'a pas été essayé sur une vraie tablette.
3. **Créer la release**, d'une de ces deux façons :
   * **Sur GitHub.** Donner à Raphael un lien prérempli ; il colle les notes et clique sur *Publish release* :
     `https://github.com/CodeWithRaph/USBCD-Plus/releases/new?tag=v0.6.29-plus.3&target=main&title=USBCD-Plus%200.6.29-plus.3`
   * **Par un tag**, si la session a le droit d'en pousser :
     ```sh
     git fetch origin main
     git tag v0.6.29-plus.3 origin/main
     git push origin refs/tags/v0.6.29-plus.3
     ```
     La release est alors créée avec des notes automatiques, à remplacer par les notes rédigées.

   Dans une session Claude Code dans le cloud, ce push a été refusé (erreur 403) le 29 décembre 2026. Dans ce cas, ne pas
   chercher à contourner le refus : utiliser le lien prérempli.
4. **Attendre le workflow *Release*** (environ 5 minutes). Tant qu'il tourne, la release est vide, c'est normal.
5. **Vérifier les fichiers.** La release doit contenir exactement :

   | Fichier | Contenu |
   |---|---|
   | `USBCD-Setup-<version>.exe` | l'installateur Windows, application de la tablette incluse |
   | `SHA256SUMS.txt` | l'empreinte de l'installateur |

   ```sh
   gh api repos/CodeWithRaph/USBCD-Plus/releases/tags/v0.6.29-plus.3 --jq '.assets[]|[.name,.size,.digest]|@tsv'
   ```
   L'empreinte (`digest`) du `.exe` doit être celle écrite dans `SHA256SUMS.txt`.
6. **Prévenir Raphael** avec le lien de la release.

Le nom de l'installateur vient de `host/Cargo.toml`. Il ne contient donc pas `-plus.<n>` : deux releases basées sur la même
version d'origine ont un fichier du même nom.

## Installateur de test, sans publier

Onglet *Actions* → [*Release*](https://github.com/CodeWithRaph/USBCD-Plus/actions/workflows/release.yml) → *Run workflow*
sur `main`. L'installateur se télécharge en bas de la page de l'exécution, sous *Artifacts* (`USBCD-Setup`). Aucune release
n'est créée.

## Si ça échoue

* **La release reste vide :** ouvrir l'exécution *Release* du tag et lire l'étape en échec. *Setup bauen* fait les tests et
  la construction ; *Release veröffentlichen* ajoute les fichiers.
* **Panne passagère** (téléchargement, réseau) : relancer les tâches en échec. Les fichiers sont remplacés sans risque.
* **Erreur dans le code :** corriger par une pull request, puis publier le numéro suivant.
* **Construction réussie mais fichiers absents :** relancer la tâche *Release veröffentlichen*.

## Bon à savoir

* **Pas de mise à jour automatique.** La recherche de mises à jour du programme suit le projet d'origine
  (`host/src/update.rs`), et ce fork n'a pas la clé qui signe les mises à jour. Il n'y a donc pas de fichier `.exe.sig`. Les
  notes doivent rappeler de désactiver *Rechercher les mises à jour automatiquement*.
* **Installateur non signé.** Windows SmartScreen peut s'afficher ; les notes doivent l'indiquer.
* **Clé de l'application de la tablette.** `installer/keys/` n'est pas dans le dépôt, chaque construction sur GitHub crée
  donc une nouvelle clé. Android refuse alors la mise à jour directe de l'application (`UPDATE_INCOMPATIBLE`) ;
  `host/src/devices.rs` traite ce cas. Ne jamais ajouter de clé au dépôt.
