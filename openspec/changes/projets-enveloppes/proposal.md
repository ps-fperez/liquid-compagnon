## Why

Pour suivre un projet (le voyage au Japon : 7 500 € prévus, 3 921 € déjà réunis), l'utilisateur a dû créer un compte fictif « Projet Japon ». L'argent mis de côté pour un projet ne doit plus compter comme disponible, et les dépenses déjà faites pour le projet (billets payés via le compte joint, argent confié à sa conjointe, liquide retiré pour le change) doivent faire avancer le projet, quel que soit l'endroit où l'argent est parti. Les objectifs d'épargne liés à des comptes ne répondent pas à ce besoin.

Cette livraison 2 de la v0.4 remplace les objectifs par des projets-enveloppes.

## What Changes

- **Projet** : nom, montant visé, échéance facultative, montant « déjà réuni » au départ (pour reprendre un projet en cours sans tout ressaisir).
- **Enveloppe** : un virement peut aller vers un projet (« Alimenter le projet »). Le compte de départ baisse, l'enveloppe monte ; un virement récurrent alimente le projet chaque mois. L'argent d'une enveloppe sort du patrimoine disponible.
- **Fléchage** : un virement ou une sortie peut être fléché vers un projet (« Pour le projet Japon ») ; il fait avancer le projet.
- **Avancement** : réuni = déjà réuni + enveloppe + virements et sorties fléchés ; reste à trouver = visé − réuni ; effort mensuel jusqu'à l'échéance.
- **Dépenses prévues** : libellé, montant estimé, date de rappel (ryokan à réserver en avril). Le projet affiche « prévu à payer » ; à la date de rappel, l'accueil le rappelle jusqu'à ce qu'elle soit marquée faite.
- **Patrimoine** : l'accueil affiche le patrimoine disponible (les comptes) et, à part, le montant affecté aux projets.
- **Les objectifs d'épargne disparaissent de l'interface** (leurs données restent dans la sauvegarde).
- **Sauvegarde v6** : projets, dépenses prévues, fléchage. Les fichiers v1 à v5 restent importables.

## Capabilities

### New Capabilities
- `project-envelopes` : projets, enveloppe alimentée par virement, fléchage des virements et sorties, avancement, dépenses prévues et rappels.

### Modified Capabilities
<!-- Spécifications principales non synchronisées. Les objectifs (savings-goals) sont retirés de l'interface. -->

## Impact

- **Domaine.** `Project`, `PlannedExpense` ; côté de virement `Endpoint::Project` ; fléchage `project` des virements et dépenses ; calcul de l'avancement.
- **Application.** Cas d'usage des projets (création, modification, dépenses prévues, rapport, rappels) ; budget : alimenter un projet depuis un compte courant est de l'épargne programmée.
- **Infrastructure.** Migration SQLite 006 ; sauvegarde v6.
- **UI.** Projets dans Projection et sur l'accueil (anneaux), feuille de projet, choix d'un projet dans les virements et sorties, rappels, patrimoine disponible et affecté.
