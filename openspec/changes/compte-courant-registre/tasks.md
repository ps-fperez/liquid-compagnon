## 1. Domaine et application

- [x] 1.1 `IncomeKind` et mois d'attribution des entrées ; mois budgétaire ; tests
- [x] 1.2 Calculateur : salaire réel ou estimé, revenus ponctuels hors salaire ; tests
- [x] 1.3 Grand livre sans charges ; charges à venir d'un compte courant ; tests
- [x] 1.4 Cas d'usage : entrées typées, solde de départ à la création d'un compte courant ; tests

## 2. Stockage et sauvegarde

- [x] 2.1 Migration SQLite 005 (`kind`, `period`) ; dépôt ; tests
- [x] 2.2 Sauvegarde v5 (type et mois des entrées, migration v4 → v5) ; tests

## 3. Présentation

- [x] 3.1 DTO, mapping et commandes (entrées typées, charges à venir, solde de départ, salaire estimé) ; retrait des commandes du bilan
- [x] 3.2 UI : fiche du compte courant (registre, charges à venir, disponible après charges), feuilles « Entrée » et « Sortie »
- [x] 3.3 UI : saisie rapide, création du compte courant avec solde, budget (entrées du mois, salaire estimé), retrait du bilan

## 4. Vérification et livraison

- [x] 4.1 e2e mis à jour ; check, smoke, e2e au vert
- [x] 4.2 README et recette, `openspec validate`, push, APK