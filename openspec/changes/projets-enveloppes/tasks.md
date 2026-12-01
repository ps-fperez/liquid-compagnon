## 1. Domaine

- [x] 1.1 `ProjectId`, `Project`, `PlannedExpense` ; validation ; tests
- [x] 1.2 `Endpoint::Project` (validation, grand livre, budget, projection) ; fléchage des virements et dépenses ; tests
- [x] 1.3 Avancement d'un projet (enveloppe, fléchage, déjà réuni, prévu, reste, effort) ; tests des scénarios de spec

## 2. Application et stockage

- [x] 2.1 Port et cas d'usage des projets (CRUD, dépenses prévues, rapport, rappels) ; fléchage dans les saisies de virements et de dépenses ; patrimoine affecté au tableau de bord ; tests
- [x] 2.2 Migration SQLite 006 et dépôts ; sauvegarde v6 ; tests

## 3. Présentation

- [x] 3.1 DTO, mapping et commandes
- [x] 3.2 UI : projets (liste, feuille, dépenses prévues, anneaux sur l'accueil), rappels, patrimoine disponible et affecté
- [x] 3.3 UI : projet comme côté de virement, fléchage dans les virements et sorties ; retrait des objectifs

## 4. Vérification et livraison

- [x] 4.1 e2e : projet Japon (déjà réuni, alimentation, fléchage, dépense prévue) ; check, smoke, e2e au vert
- [x] 4.2 README et recette, `openspec validate`, push, APK
