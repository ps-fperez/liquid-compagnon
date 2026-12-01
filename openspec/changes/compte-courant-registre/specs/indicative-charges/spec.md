## ADDED Requirements

### Requirement: Charges indicatives
Les charges fixes MUST NOT modifier le solde d'un compte courant. Une charge rattachée à un compte courant SHALL être « à venir » si son échéance du mois en cours est postérieure à aujourd'hui, « passée » sinon.

#### Scenario: Abonnement du 5
- **WHEN** on est le 3 du mois et qu'un abonnement de 15,99 € est prévu le 5
- **THEN** il apparaît dans les charges à venir et le solde ne change pas le 5

### Requirement: Disponible après charges
La fiche du compte courant SHALL afficher les charges à venir du mois, leur total et le disponible après charges (solde − total à venir).

#### Scenario: Disponible
- **WHEN** le solde est de 900 € et qu'il reste 686 € de charges à venir
- **THEN** le disponible après charges est de 214 €