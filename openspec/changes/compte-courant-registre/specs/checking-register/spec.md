## ADDED Requirements

### Requirement: Entrées typées
Le compte courant SHALL accepter des entrées d'argent avec un montant, une date et un type parmi Salaire, Prime, Remboursement, Autre. Une entrée « Salaire » MUST être attribuée à un mois, prérempli au mois courant du téléphone et modifiable. Une entrée augmente le solde du compte à sa date.

#### Scenario: Salaire d'octobre versé le 29 septembre
- **WHEN** l'utilisateur saisit le 29 septembre une entrée Salaire de 3 412,50 € attribuée à octobre
- **THEN** le solde augmente de 3 412,50 € le 29 septembre et le salaire d'octobre vaut 3 412,50 €

### Requirement: Salaire réel ou estimé
Le salaire d'un mois SHALL être la somme des entrées Salaire attribuées à ce mois. Sans entrée pour le mois, le salaire du dernier mois qui en a MUST servir d'estimation, signalée comme telle.

#### Scenario: Mois sans salaire saisi
- **WHEN** octobre a un salaire saisi de 3 340 € et que novembre n'en a pas encore
- **THEN** le budget de novembre affiche un salaire estimé de 3 340 €

### Requirement: Sorties
Le compte courant SHALL accepter des sorties avec un montant, une catégorie et une note facultative ; une sortie diminue le solde à sa date.

#### Scenario: Café
- **WHEN** l'utilisateur saisit une sortie de 4,20 € en Alimentation
- **THEN** le solde baisse de 4,20 €

### Requirement: Solde calculé
Le solde du compte courant SHALL être saisi une fois à la création, puis calculé à partir des entrées, sorties et virements. L'application MUST NOT demander le solde automatiquement ; un recalage manuel reste possible.

#### Scenario: Création
- **WHEN** l'utilisateur crée un compte courant avec un solde actuel de 250 €
- **THEN** le compte vaut 250 € puis évolue avec les entrées et sorties