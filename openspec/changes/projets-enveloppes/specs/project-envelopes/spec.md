## ADDED Requirements

### Requirement: Projet
L'utilisateur SHALL pouvoir créer, modifier et archiver un projet : nom, montant visé positif, échéance facultative (mois), montant déjà réuni (zéro par défaut).

#### Scenario: Reprendre le Japon en cours
- **WHEN** l'utilisateur crée « Japon » visé à 7 500 €, échéance octobre 2027, déjà réuni 3 921 €
- **THEN** le projet affiche 3 921 € réunis sur 7 500 €, soit 52 %, et 3 579 € restant à trouver

### Requirement: Enveloppe
Un virement SHALL pouvoir avoir un projet comme destination ou comme origine. Le compte d'origine baisse ; l'enveloppe du projet vaut les virements reçus moins les virements partis, occurrences passées comprises. Le montant des enveloppes MUST être exclu du patrimoine disponible et affiché à part.

#### Scenario: Alimenter le projet
- **WHEN** 500 € sont virés du LDDS vers le projet Japon
- **THEN** le LDDS baisse de 500 €, l'enveloppe Japon vaut 500 €, le patrimoine disponible baisse de 500 € et l'accueil affiche 500 € affectés aux projets

### Requirement: Fléchage
Un virement ou une sortie SHALL pouvoir être fléché vers un projet ; son montant s'ajoute au réuni du projet. Un virement fléché partant de l'enveloppe du même projet MUST laisser le réuni inchangé.

#### Scenario: Argent confié à la conjointe
- **WHEN** 300 € sont virés du compte courant vers le compte hors patrimoine « Compte de ma femme », fléchés Japon
- **THEN** le projet Japon gagne 300 € réunis

#### Scenario: Payer depuis l'enveloppe
- **WHEN** l'enveloppe Japon contient 500 € et que 200 € en partent vers le compte joint, fléchés Japon
- **THEN** l'enveloppe vaut 300 € et le réuni ne change pas

### Requirement: Dépenses prévues et rappels
Un projet SHALL accepter des dépenses prévues (libellé, montant estimé, date de rappel facultative). Le projet MUST afficher le total prévu à payer (dépenses non faites). Une dépense prévue dont la date de rappel est passée et qui n'est pas faite SHALL être rappelée sur l'accueil jusqu'à ce qu'elle soit marquée faite.

#### Scenario: Ryokan
- **WHEN** le ryokan (1 800 € estimés) est prévu avec un rappel le 1er avril
- **THEN** le projet affiche 1 800 € prévus à payer et, à partir du 1er avril, l'accueil rappelle « Japon : Ryokan » jusqu'à « C'est fait »
