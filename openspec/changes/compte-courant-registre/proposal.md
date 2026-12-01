## Why

Après deux mois d'usage réel, le compte courant est trop rigide : l'application redemande « quel est l'état du compte », le salaire est un montant fixe paramétré alors qu'il varie chaque mois, et les charges fixes débitent le solde automatiquement, ce qui brouille le suivi. Le bilan du mois ajoute un rituel peu utile. À l'inverse, les comptes de placement (mise à jour du solde) fonctionnent bien et restent tels quels.

Cette livraison 1 de la v0.4 fait du compte courant un registre simple ; la livraison 2 remplacera les objectifs par des projets-enveloppes.

## What Changes

- **Compte courant en registre.**
  - Solde de départ saisi une fois (à la création) ; ensuite le solde se calcule à partir des entrées et sorties. Le recalage reste possible mais n'est plus demandé.
  - **Entrée** : montant et type (Salaire, Prime, Remboursement, Autre). Une entrée « Salaire » est attribuée à un mois (mois et année préremplis à la date du téléphone).
  - **Sortie** : montant, catégorie, note facultative (les dépenses actuelles).
- **Salaire réel.** Le salaire d'un mois est la somme des entrées « Salaire » attribuées à ce mois ; à défaut, le dernier salaire saisi sert d'estimation (signalée), puis le salaire paramétré d'avant la v0.4. Le budget, le reste à dépenser et la projection l'utilisent.
- **BREAKING — charges fixes indicatives.** Elles ne débitent plus le compte courant. Selon leur jour, elles sont « à venir » ou « passées » ce mois-ci ; la fiche du compte courant affiche les charges à venir et le **disponible après charges** (solde − charges à venir).
- **Saisie rapide** : « Entrée », « Sortie », « Virement », « Mise à jour d'un solde ».
- **Retrait du bilan du mois** (ouverture automatique, cartes, historique). Les données déjà enregistrées restent dans la sauvegarde.
- **Sauvegarde v5** : type et mois d'attribution des entrées. Les fichiers v1 à v4 restent importables.

## Capabilities

### New Capabilities
- `checking-register` : compte courant en registre d'entrées typées et de sorties, salaire attribué à un mois, solde calculé.
- `indicative-charges` : charges fixes à venir et disponible après charges, sans débit du solde.

### Modified Capabilities
<!-- Spécifications principales non synchronisées : décrit dans les nouvelles capacités. Le bilan du mois (monthly-review) et le débit des charges (scheduled-debits) sont retirés. -->

## Impact

- **Domaine.** Type et mois d'attribution des entrées ; salaire du mois réel ou estimé ; le grand livre n'inclut plus les charges.
- **Application.** Synthèse budgétaire (salaire réel, estimation), charges à venir d'un compte courant.
- **Infrastructure.** Migration SQLite 005 (`kind`, `period` des revenus) ; sauvegarde v5.
- **UI.** Fiche du compte courant (registre, charges à venir, disponible), feuilles « Entrée » et « Sortie », saisie rapide, budget sans historique de salaire ; retrait du bilan.