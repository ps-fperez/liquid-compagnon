## Context

Les virements ont deux côtés possibles : un compte suivi ou un compte hors patrimoine. Le grand livre ne connaît que les comptes. Les objectifs suivaient la valeur de comptes liés, ce qui obligeait à créer un compte fictif par projet.

## Decisions

### D1 — Un projet est une destination de virement, pas un compte
`Endpoint::Project(ProjectId)` : un virement d'un compte vers un projet fait baisser le compte (grand livre, comme une sortie) et remplit l'enveloppe. L'enveloppe = virements reçus − virements partis du projet, occurrences jusqu'à aujourd'hui. Un projet compte comme un côté « interne » (un virement de l'extérieur vers un projet est accepté), mais n'est ni un compte suivi ni projeté.

### D2 — Fléchage
`Transfer` et `Expense` portent un projet facultatif. Réuni = déjà réuni + enveloppe + virements fléchés (hors virements depuis ou vers l'enveloppe du même projet) + sorties fléchées. Payer depuis l'enveloppe une dépense fléchée laisse le réuni inchangé (−enveloppe, +fléché). Un virement partant d'une enveloppe est fléché vers son projet par défaut dans l'interface.

### D3 — Patrimoine disponible et affecté
Le total de l'accueil, les snapshots et la projection restent calculés sur les comptes : c'est le patrimoine disponible. L'accueil affiche à part le total des enveloppes (« affecté aux projets »). Les virements fléchés vers l'extérieur (conjointe, liquide, compte joint) ont quitté le patrimoine et n'apparaissent que dans l'avancement du projet.

### D4 — Budget
Un virement d'un compte courant vers un projet est de l'épargne programmée (il réduit le reste à dépenser) ; un virement d'un projet vers un compte courant est un rapatriement. Une sortie fléchée reste une dépense du mois.

### D5 — Dépenses prévues et rappels
Une dépense prévue a un libellé, un montant estimé, une date de rappel facultative et un état « faite ». « Prévu à payer » = somme des dépenses prévues non faites. Les rappels échus (date ≤ aujourd'hui, non faits) s'affichent sur l'accueil avec l'action « C'est fait ».

### D6 — Retrait des objectifs
L'interface des objectifs disparaît ; leurs données restent stockées et sauvegardées.

## Risks / Trade-offs

- **Double comptage** si l'utilisateur alimente l'enveloppe puis flèche aussi le virement de la même somme vers l'extérieur sans passer par l'enveloppe : c'est au choix de l'utilisateur, l'interface ne propose le fléchage que pour les virements qui ne touchent pas l'enveloppe.
