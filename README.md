# Périphériques · Dendro App

Règle la PRO X3 et le casque A50 X, organise tes profils et accède à IO Center pour ton clavier.

## Ajouter l’onglet

Dans une édition modulaire de **Dendro App** sous Windows, ouvre **Modules**, colle le lien ci-dessous et clique sur **Ajouter**. Valide la sélection et relance l’application si elle te le propose.

```text
https://github.com/Valeence/Dendro-Peripheriques
```

Le dépôt est public. La version 1.21.1 en préparation permet le téléchargement sans compte GitHub. Avec la 1.21.0, connecte d’abord [GitHub CLI](https://cli.github.com/) avec `gh auth login`. Dendro vérifie la signature du fichier `dendro-devices-win-x64.dmod` qui correspond exactement au lanceur installé. Les sources Git ne sont jamais exécutées lors de l’ajout.

## Développer

Les vues Windows et modèles 3D des périphériques se trouvent dans `ui/`. L’entrée du module est `ui/entry.rs`. Les niveaux de sensibilité sont définis dans `resources/dpi.json`.

Le manifeste [dendro.module.json](dendro.module.json) indique l’identité, la version et les libellés de cet onglet. Le code est versionné ici. La compilation des bibliothèques et du lanceur partage les types Rust du [socle](https://github.com/Valeence/Dendro-App/tree/modules-github), avec la même chaîne de compilation et les mêmes dépendances.

1. Si tu as accès au dépôt du socle, clone sa branche `modules-github` et exécute `npm ci --ignore-scripts` puis `npm run modules:sync` à sa racine.
2. Dans `extensions/devices`, crée une branche de travail. Ce répertoire est un dépôt Git distinct.
3. Depuis la racine du socle, exécute `npm run build:unsigned` sous Windows x64, puis essaie le module dans `artifacts/development/DendroApp.exe`.
4. Pour une nouvelle édition, publie le commit de ce module et actualise son entrée dans `modules/sources.lock.json` du socle. Suis le [guide des modules](https://github.com/Valeence/Dendro-App/blob/modules-github/docs/Modules.md) pour les tests et la publication des paquets compatibles.

## Ressources graphiques

Les maillages et vignettes dans `ui/gear_model/` proviennent des scènes Blender du projet Dendro. Les outils de génération sont documentés dans `scripts/blender/README.md` du socle. Les références aux matériels servent à identifier les périphériques. Les marques appartiennent à leurs titulaires.

Consulte [SECURITY.md](SECURITY.md) pour signaler un problème en privé.

## Licence

Le code et les visuels originaux de Dendro présents dans cette révision sont distribués sous la [Licence publique générale GNU, version 3 uniquement](LICENSE) (`GPL-3.0-only`). Tu peux les utiliser, les modifier et les redistribuer, y compris à des fins commerciales. Si tu redistribues des exécutables, conserve les mentions requises et fournis le code source correspondant selon les modalités de la licence.

Les noms de périphériques désignent les matériels concernés. Les marques et les ressources tierces conservent leurs conditions propres.
