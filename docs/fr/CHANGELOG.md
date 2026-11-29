# Historique des modifications

> **Traduction assistée par machine :** cette traduction attend une relecture technique par un spécialiste de langue maternelle française. La [version anglaise canonique](../../CHANGELOG.md) fait foi et cette page ne doit pas être considérée comme une formulation contractuelle.

**Langues :** [English](../../CHANGELOG.md) | [Deutsch](../de/CHANGELOG.md) | **Français** | [Español](../es/CHANGELOG.md) | [Polski](../pl/CHANGELOG.md) | [日本語](../ja/CHANGELOG.md) | [简体中文](../zh/CHANGELOG.md)

Les numéros de version identifient le collecteur. La version du schéma
Blueprint et l’encodage des échantillons de compression sont des contrats de
compatibilité distincts ; consultez [FORMAT.md](FORMAT.md) et la
[mesure de la compression](COMPRESSION_MEASUREMENT.md).

## 1.6.1

### Collecte et corrections pour les opérateurs

- La génération du "deck" vérifie que le chemin PowerPoint est différent du chemin d'entrée ou de sortie Blueprint avant d'écrire l'un ou l'autre fichier.
- MySQL et SQL Server : les captures de repli génèrent `len_avg = 0` pour les longueurs non mesurées. Les largeurs de colonnes déclarées ne sont plus affichées sous forme de moyennes observées.
- Les scripts d’octroi de privilèges PostgreSQL renvoient une erreur si le mot de passe du collecteur est vide ou s'il est toujours défini sur la valeur de substitution.
- PostgreSQL La suppression par défaut utilise la même portée de schéma que la provision. Pour une portée sélectionnée, copiez la liste des schémas séparés par des virgules de chaque niveau dans le script de révocation. Des privilèges supplémentaires, tels que UPDATE, empêchent la suppression et annulent la transaction.
- Les constructions à partir d'archives sources décompressées indiquent la révision d'origine et un état de l'arborescence de travail inconnu.
- L'audit enregistre la version du compilateur fournie ou `rustc-unspecified` lorsque la compilation n'en a pas fourni.

### Construire à partir du code source

- Créez les binaires de publication avec Rust 1.99.1 et consignez le compilateur exact dans les informations de provenance de la version. Les compilations ordinaires à partir des sources acceptent un compilateur installé dont la version est au moins celle indiquée dans `Cargo.toml`, sans télécharger le compilateur de publication.

### Informations de type PostgreSQL

- Corrigez la valeur portable du champ `type` pour les colonnes PostgreSQL `timestamp(n) with time zone`, de `timestamp` vers `timestamptz`, conformément à la correspondance existante pour les déclarations `timestamptz` simples. Les comparaisons avec les Blueprints 1.6.0 montreront ce changement de type.
- Gardez privés les noms de types PostgreSQL définis sur le site, même si un type a été créé dans `pg_catalog` ; les déclarations natives nécessitent une preuve que le type est intégré.
- Conservez les déclarations du catalogue PostgreSQL pouvant être sérialisées
  en toute sécurité après nettoyage pour les types intégrés de base, de plage
  et multiplage, ainsi que pour les types d'extension approuvés `citext`,
  `vector`, `halfvec`, `sparsevec`, `hstore`, `geometry` et `geography`. Les
  préfixes de schéma sont supprimés avant l'écriture de la déclaration. Les
  déclarations canoniques contenant des identifiants entre guillemets,
  notamment le type intégré `"char"` de PostgreSQL, restent omises.
- Conservez les domaines, les énumérations, les types composites, les autres extensions et les autres noms de types définis par le site en dehors de Blueprint. Si la requête facultative d'origine du type ne peut pas être complétée, les nouvelles déclarations concernées sont omises sans retirer l'inventaire des tables ou des colonnes. Une ligne facultative illisible omet uniquement les données de cette ligne et laisse les autres données lisibles disponibles. Le catalogue de colonnes obligatoire fournit toujours les déclarations intégrées de temps et d'horodatage.
- Ajoutez les déclarations PostgreSQL de temps et d’horodatage, en conservant
  la précision déclarée et l'identité du fuseau horaire, sans conserver les
  identifiants de la source.
- Enregistrez les informations structurelles des colonnes PostgreSQL :
  `type_kind` pour les colonnes de type tableau, domaine, composite, plage et
  énumération, `member_count` pour le nombre exact de membres de l'énumération, et
  `domain_has_check`, qui inclut les contraintes CHECK héritées des domaines
  de base. Les noms de types et les libellés d'énumération ne sont jamais
  écrits. Si cette requête facultative ne peut pas aboutir, seules ces
  informations sont omises.

### Sécurité et dépendances

- Cette version met à jour les piles de dépendances d’Arrow, de Parquet, de TLS, du
  moteur d’exécution asynchrone et de la compression vers les versions
  compatibles actuelles, avec les
  avis et les fichiers de licence tiers correspondants. Elle supprime la
  dépendance `rustls-pemfile` non maintenue en utilisant le support maintenu
  PEM dans `rustls-pki-types` ; les contrôles des avis de sécurité ne
  conservent que les exceptions documentées pour les dépendances qui n'ont pas
  de version corrigée.
- Faites en sorte que MySQL `verify-ca` classe les échecs rustls liés au nom
  du certificat selon leur erreur typée. Il vérifie la chaîne CA fournie sans
  exiger un nom d’hôte correspondant, tandis que tout autre échec de
  certificat reste fatal.

- Acceptez les fichiers SQL Server CA contenant un ensemble de certificats PEM ou un seul certificat DER. Une marque d'ordre des octets UTF-8 en début de fichier est ignorée pour les fichiers écrits par des versions antérieures de Windows PowerShell.
- Blueprint accepte désormais les fichiers CA de PostgreSQL et de MySQL commençant par une marque d’ordre des octets UTF-8, comme il le faisait déjà pour SQL Server.

### Cœur Blueprint partagé

- La bibliothèque Blueprint partagée, qui lit et valide les fichiers
  Blueprint, a reçu des corrections internes. La sortie Blueprint du CLI n'est
  pas modifiée par celles-ci.

### Pack de capture Oracle en préversion

- Les scripts de capture Oracle Basic DBA ont été modifiés dans cette version, de sorte que leur empreinte de script enregistrée a changé. Utilisez le pack de capture fourni avec 1.6.1. Un spool capturé avec une version antérieure du pack est refusé avec `DBP1505E` et doit être capturé à nouveau.

### Présentation

- Mettez à jour la diapositive de titre avec le logo DBWarp Blueprint, la
  couleur d'accentuation Blueprint Sky et le logo DBWarp en bas à droite. Les
  autres diapositives conservent la palette de couleurs actuelle de
  l'entreprise.
- Placez la signature DBWarp Blueprint dans le pied de page de chaque
  diapositive de contenu, à la même taille que la marque précédente.

### Terminal

- Le logo du terminal est désormais la signature DBWarp Blueprint, choisie
  selon la largeur : sur une ligne à partir de 90 colonnes, avec DBWarp
  au-dessus de Blueprint à partir de 48 colonnes, puis sous forme de texte
  simple dans les terminaux plus étroits. La largeur est lue depuis la console
  sous Windows, Linux et macOS.
- `--help` et `--version` affichent le logo uniquement lorsque leur sortie est
  envoyée vers un terminal. Une sortie redirigée ou capturée ne contient donc
  que du texte. `--banner` affiche toujours le logo.
- Les rendus échantillonnés `half`, `blocks` et `braille` du logo DBWarp sont
  retirés. `--banner-mode` accepte toujours ces valeurs ; chacune affiche la
  signature DBWarp Blueprint.

### Environnement source SQL Server

- Demandez les informations facultatives sur la capacité du système
  d’exploitation SQL Server pour chaque mode de détail d’artefact autre que
  `none` : `summary`, `graph` et `analyzed`. Avec
  `--artifact-detail none`, la capacité n’est pas demandée. Une DMV indisponible réduit
  uniquement les informations complémentaires sur l’environnement source.

### Formulation pour les opérateurs et les présentations

- Utilisez des jetons de motif stables et sans identifiant pour les échecs de
  la préversion Oracle, plutôt que des noms de diagnostic propres à
  l’implémentation. Simplifiez les avertissements Oracle, l’aide de la CLI,
  les métadonnées de la présentation et la diapositive sur la confiance afin
  qu’ils décrivent le comportement visible par l’opérateur plutôt que des
  types ou méthodes d’implémentation internes.


- Conservez un Blueprint terminé lorsque son deck PowerPoint facultatif ne peut
  pas être écrit. La commande signale `DBP1506W` et se termine avec succès.
- Signalez `DBP1431W` lorsque les données requises du catalogue omettent un ou
  plusieurs propriétaires Oracle sélectionnés, tout en conservant tous les
  propriétaires lisibles.

## 1.6.0

### Schéma Blueprint v7

- Émet le schéma v7 avec une classification explicite des tables,
  l’organisation du stockage, le partitionnement, l’état des segments, les
  positions des colonnes et des sémantiques plus riches pour les types, la
  nullabilité, les valeurs générées et les identités.
- Ajoute, par table et pour l’ensemble de la capture, des preuves relatives à
  la structure, au nombre de lignes, aux octets alloués, aux statistiques et
  aux observations de l’environnement source. Les preuves absentes, refusées,
  malformées ou limitées par la sélection restent explicites au lieu d’être
  représentées par un zéro mesuré ou un inventaire complet.
- Ajoute à l’inventaire des artefacts un état des exigences par objet fondé sur
  le catalogue et des preuves de complexité bornées. L’exhaustivité globale
  reste fausse lorsqu’un catalogue requis ou la population d’évaluation
  sélectionnée ne peut pas être prouvé complet.
- Conserver la compatibilité avec les versions de schéma de la v1 à la v6. Les versions antérieures peuvent ne pas pouvoir lire les fichiers de schéma v7.
### Fidélité et sécurité de la capture

- Distingue les lectures bornées complètes, les échantillons partiels et les
  estimations de catalogue pour PostgreSQL, MySQL et SQL Server, y compris les
  limites liées à la sécurité des lignes et à l’héritage, les fenêtres de
  plages MySQL adaptatives et les tables SQL Server optimisées en mémoire.
- Renforce la cohérence de la cardinalité, des comptes NULL, des partitions,
  des relations et des agrégats afin qu’une preuve arrondie ou incomplète ne
  devienne pas une affirmation exacte.
- Signale la couverture des tables externes SQL Server comme une limitation
  explicite lorsque PolyBase n’est pas installé.
- Maintient la capture dans les limites de lignes, d’octets, de valeurs et de
  délai. Toute dégradation non fatale reste visible dans le Blueprint et
  l’audit avec un code de message stable.

### Limite de portée Oracle

- Cette version ajoute la capture de catalogue Oracle Basic pour Oracle 12c,
  19c, 21c et 23ai/26ai en version préliminaire : cette fonctionnalité est
  activée par une confirmation, ne concerne que le catalogue et ne lit aucune
  ligne de table. Consultez `sql/grants/ORACLE_PREVIEW.md` pour connaître les
  limitations.

### Artefacts de publication et authentification

- Les archives de publication Linux incluent l'authentification Kerberos/GSSAPI
  de SQL Server. Elles ne chargent l'environnement d'exécution Kerberos de la
  plateforme que lorsque l'authentification intégrée est sélectionnée. Le
  collecteur démarre donc sans bibliothèques Kerberos ; une absence
  d'environnement d'exécution n'est signalée avec `DBP1604E` que pour
  l'authentification intégrée. Les binaires de publication Windows continuent
  d'inclure l'authentification SSPI de SQL Server.
- Les deux modes intégrés utilisent les informations d'identification du
  système d'exploitation et refusent la connexion lorsque le principal du
  serveur ne correspond pas à celui attendu.

### Exploitation et compatibilité

- Les scripts d'autorisation Enhanced pour SQL Server ajoutent une autorisation
  au niveau du serveur dans un lot distinct : `VIEW SERVER STATE` pour SQL
  Server 2019 et `VIEW SERVER PERFORMANCE STATE` pour 2022 et 2025. Cela permet
  à une capture Enhanced avec `--artifact-detail graph` ou `analyzed` de
  signaler des plages approximatives de CPU et de mémoire pour un serveur
  autogéré. Basic et Standard ne l'accordent pas et signalent ces plages comme
  inconnues ; un DBA peut supprimer le lot pour conserver Enhanced sans cette
  autorisation.
- Met à jour la pile de dépendances de SQL Server, PostgreSQL, Parquet et de
  l'authentification Windows vers des versions qui corrigent des avis de
  sécurité publiés. Le pilote SQL Server passe à la version 0.13 ; `--tls-ca`
  conserve sa signification restrictive et ne fait confiance qu'à l'autorité
  de certification fournie. `--max-wall-secs` reste le délai unique pour
  l'ensemble de la capture.
- SQL Server ne lit la capacité du système d'exploitation que lorsque
  l'analyse des objets autres que les tables est demandée
  (`--artifact-detail graph` ou `analyzed`). Les autres captures enregistrent
  les plages de capacité comme non demandées plutôt que comme une lecture
  échouée.
- La documentation anglaise reste la référence. Le Markdown traduit est
supplémentaire et comporte sa propre mention de traduction.

### Présentation

- Ajoute à la présentation une diapositive sur les objets non tabulaires et une
  diapositive distincte sur la complexité des artefacts. La diapositive de
  complexité n'apparaît que si la complexité a été capturée et affiche la
  couverture à côté de chaque plage, de sorte que des preuves incomplètes ne
  soient jamais présentées comme une faible complexité.

## 1.5.1

### Capture et fidélité

- Maintien du schéma Blueprint v6 et distinction entre estimations du
  catalogue, observations échantillonnées et preuves de fraîcheur des
  statistiques indisponibles.
- Amélioration de la mesure des charges utiles binaires, du profilage des
des tests de compression limités. Les ratios provenant de différentes valeurs `sample_encoding` ne sont pas interchangeables ; vérifiez l'encodage avant de comparer les ratios.
- Nouvelles tentatives adaptatives d’échantillonnage MySQL et SQL Server
  bornées, y compris pour les valeurs surdimensionnées et l’expansion liée au
  jeu de caractères. Le biais de préfixe restant est consigné tout en
  conservant les métadonnées de longueur d’origine des valeurs échantillonnées.
- Correction de la détection de troncature MySQL lorsque le jeu de caractères
  de la connexion modifie la longueur en octets renvoyée.

### Exploitation et revue

- Clarification de la configuration des comptes dédiés à privilèges minimaux,
vérification de la construction et des versions de base de données prises en charge.
- Actualisation des documents traduits automatiquement et des formulations à
  l’exécution ; l’anglais reste la référence et les traductions restent
  complémentaires.
- Ajout de l’historique des versions et des consignes d’assistance et de
  contribution aux distributions de sources et de binaires.
### Compatibilité.

Les Blueprints existants restent lisibles par le nouveau collecteur. L'inverse n'est pas garanti : la version 1.5.0 ne prend pas en charge le nouveau champ optionnel `sample_layout`, et les versions antérieures peuvent ne pas prendre en charge les nouveaux encodages d'échantillons de compression. Utilisez la même version pour créer un fichier et pour générer une présentation à partir de celui-ci.

Fixez précisément l'artefact de version et la somme de contrôle. Les résultats d'une version ne sont pas garantis pour correspondre à ceux d'une autre.

## 1.5.0

La version précédente fournit la capture en schéma v6 pour PostgreSQL, MySQL et
SQL Server, l’inspection de fichiers structurés, la sortie locale de Blueprints
et de présentations, ainsi que des scripts d’octroi de droits tenant compte
des versions. Consultez le
[tag de version](https://github.com/DBWarp/dbwarp-blueprint/releases/tag/v1.5.0)
pour les sources et artefacts exacts.

Pour signaler un problème, consultez [SUPPORT.md](SUPPORT.md). Pour les
consignes de contribution, consultez [CONTRIBUTING.md](CONTRIBUTING.md).
