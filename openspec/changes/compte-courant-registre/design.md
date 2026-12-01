## Context

Le grand livre compte déjà les dépenses et revenus rattachés à un compte courant depuis le dernier solde saisi. Ce qui gêne : le salaire n'est pas un mouvement (c'est un paramètre fixe), les charges prélevées débitent le solde sans que l'utilisateur les ait saisies, et le bilan du mois redemande le solde.

## Decisions

### D1 — Une entrée est un revenu typé, éventuellement attribué à un mois
`OneOffIncome` gagne un type (`Salary`, `Bonus`, `Refund`, `Other`) et un mois d'attribution facultatif. Une entrée « Salaire » porte toujours un mois (prérempli au mois courant) : un salaire versé le 29 octobre peut compter pour novembre. Le mois budgétaire d'une entrée est son mois d'attribution, sinon le mois de sa date. Le solde, lui, bouge à la date de l'entrée.

### D2 — Salaire du mois : réel, sinon estimé
`salary_for(M)` = somme des entrées « Salaire » attribuées à `M`. S'il n'y en a aucune : le salaire du dernier mois qui en a (estimation, signalée dans l'UI), sinon le salaire paramétré (`SalaryEntry`, conservé pour les données d'avant la v0.4 mais plus saisissable). Les revenus ponctuels du mois excluent les salaires.

### D3 — Charges indicatives
Le grand livre n'inclut plus les charges : le solde ne bouge qu'avec les entrées, sorties et virements. Une charge garde son compte et son jour. Pour un compte courant, les charges « à venir » sont les échéances du mois en cours strictement après aujourd'hui ; disponible après charges = solde − total à venir.

### D4 — Solde de départ à la création
Créer un compte courant demande son solde actuel (référence). Plus aucune invite automatique ; « Recaler le solde » reste dans la fiche.

### D5 — Retrait du bilan
L'UI du bilan (ouverture, cartes, historique) et ses commandes disparaissent. Le domaine, le stockage et la sauvegarde des bilans restent pour ne pas casser les données existantes.

## Risks / Trade-offs

- **Reste à dépenser en début de mois** sans salaire saisi : l'estimation du dernier salaire évite une enveloppe négative trompeuse ; elle est signalée.
- **Charges sans compte** : elles restent comptées dans le budget mais n'apparaissent pas dans les charges à venir d'un compte courant.