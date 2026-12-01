-- Entrées typées (salaire, prime, remboursement, autre) et mois d'attribution d'un salaire.
ALTER TABLE one_off_incomes ADD COLUMN kind TEXT NOT NULL DEFAULT 'other';
ALTER TABLE one_off_incomes ADD COLUMN period TEXT; -- AAAA-MM
