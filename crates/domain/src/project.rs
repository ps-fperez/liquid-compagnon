//! Projets-enveloppes (spec project-envelopes) : un projet a un montant visé ; il avance avec son
//! enveloppe (virements reçus), les virements et dépenses fléchés vers lui, et un montant déjà
//! réuni au départ. Ses dépenses prévues donnent le « prévu à payer » et des rappels.

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::budget::Expense;
use crate::transfer::{Endpoint, Transfer};
use crate::{DomainError, Label, Money, Month, PlannedId, ProjectId};

/// Dépense prévue d'un projet (ryokan à réserver en avril…).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedExpense {
    id: PlannedId,
    label: Label,
    amount: Money,
    remind_on: Option<NaiveDate>,
    done: bool,
}

impl PlannedExpense {
    pub fn new(
        id: PlannedId,
        label: Label,
        amount: Money,
        remind_on: Option<NaiveDate>,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            label,
            amount: amount.validate_entry()?,
            remind_on,
            done: false,
        })
    }

    pub fn with_done(mut self, done: bool) -> Self {
        self.done = done;
        self
    }

    pub fn id(&self) -> PlannedId {
        self.id
    }

    pub fn label(&self) -> &Label {
        &self.label
    }

    pub fn amount(&self) -> Money {
        self.amount
    }

    pub fn remind_on(&self) -> Option<NaiveDate> {
        self.remind_on
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    /// À rappeler : pas faite et date de rappel atteinte.
    pub fn is_due(&self, today: NaiveDate) -> bool {
        !self.done && self.remind_on.is_some_and(|on| on <= today)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    name: Label,
    target: Money,
    deadline: Option<Month>,
    /// Déjà réuni avant le suivi dans l'application.
    initial: Money,
    planned: Vec<PlannedExpense>,
    archived: bool,
}

impl Project {
    pub fn new(
        id: ProjectId,
        name: Label,
        target: Money,
        deadline: Option<Month>,
        initial: Money,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            name,
            target: target.validate_entry()?,
            deadline,
            initial: initial.validate_balance()?,
            planned: Vec::new(),
            archived: false,
        })
    }

    /// Reconstruction depuis le stockage.
    pub fn restore(mut self, planned: Vec<PlannedExpense>, archived: bool) -> Self {
        self.planned = planned;
        self.archived = archived;
        self
    }

    pub fn update(
        &mut self,
        name: Label,
        target: Money,
        deadline: Option<Month>,
        initial: Money,
    ) -> Result<(), DomainError> {
        self.target = target.validate_entry()?;
        self.initial = initial.validate_balance()?;
        self.name = name;
        self.deadline = deadline;
        Ok(())
    }

    pub fn id(&self) -> ProjectId {
        self.id
    }

    pub fn name(&self) -> &Label {
        &self.name
    }

    pub fn target(&self) -> Money {
        self.target
    }

    pub fn deadline(&self) -> Option<Month> {
        self.deadline
    }

    pub fn initial(&self) -> Money {
        self.initial
    }

    pub fn planned(&self) -> &[PlannedExpense] {
        &self.planned
    }

    pub fn is_archived(&self) -> bool {
        self.archived
    }

    pub fn set_archived(&mut self, archived: bool) {
        self.archived = archived;
    }

    /// Ajoute ou remplace une dépense prévue.
    pub fn upsert_planned(&mut self, planned: PlannedExpense) {
        match self.planned.iter_mut().find(|p| p.id == planned.id) {
            Some(existing) => *existing = planned,
            None => self.planned.push(planned),
        }
    }

    /// Retire une dépense prévue ; `false` si elle n'existait pas.
    pub fn remove_planned(&mut self, id: PlannedId) -> bool {
        let before = self.planned.len();
        self.planned.retain(|p| p.id != id);
        self.planned.len() != before
    }

    /// Avancement à la date `today` (spec project-envelopes, D2).
    pub fn progress(
        &self,
        transfers: &[Transfer],
        expenses: &[Expense],
        today: NaiveDate,
    ) -> ProjectProgress {
        let envelope_side = Endpoint::Project(self.id);
        let mut envelope = Money::ZERO;
        let mut flagged = Money::ZERO;
        for transfer in transfers {
            let count = transfer
                .schedule()
                .occurrences_between(NaiveDate::MIN, today)
                .len();
            if count == 0 {
                continue;
            }
            let times = Decimal::from(count);
            if transfer.to() == envelope_side {
                envelope += transfer.received().times(times);
                continue;
            }
            if transfer.from() == envelope_side {
                envelope -= transfer.sent().times(times);
            }
            if transfer.project() == Some(self.id) {
                flagged += transfer.sent().times(times);
            }
        }
        flagged += expenses
            .iter()
            .filter(|e| e.project() == Some(self.id))
            .map(Expense::amount)
            .sum();
        let gathered = self.initial + envelope + flagged;
        let remaining = (self.target - gathered).max(Money::ZERO);
        let planned_to_pay = self
            .planned
            .iter()
            .filter(|p| !p.done)
            .map(PlannedExpense::amount)
            .sum();
        let required_monthly = self.deadline.and_then(|deadline| {
            let months = Month::of(today).months_until(deadline).max(1);
            remaining
                .divided_by(months.unsigned_abs())
                .map(|m| m.round_to_cents())
        });
        ProjectProgress {
            envelope,
            flagged,
            gathered,
            remaining,
            planned_to_pay,
            percent: (gathered.amount() / self.target.amount() * Decimal::ONE_HUNDRED).round_dp(1),
            required_monthly,
        }
    }
}

/// Situation d'un projet à une date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectProgress {
    /// Argent mis de côté dans l'enveloppe (hors patrimoine disponible).
    pub envelope: Money,
    /// Virements et dépenses fléchés vers le projet.
    pub flagged: Money,
    /// Déjà réuni + enveloppe + fléché.
    pub gathered: Money,
    /// Reste à trouver (zéro si atteint).
    pub remaining: Money,
    /// Dépenses prévues non faites.
    pub planned_to_pay: Money,
    pub percent: Decimal,
    /// Effort mensuel pour tenir l'échéance, si elle est fixée.
    pub required_monthly: Option<Money>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transfer::Schedule;
    use crate::{AccountId, CategoryId, ExpenseId, ExternalId, TransferId};
    use chrono::{TimeZone, Utc};
    use rust_decimal_macros::dec;

    fn eur(amount: Decimal) -> Money {
        Money::new(amount)
    }

    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    fn japon() -> Project {
        Project::new(
            ProjectId::generate(),
            Label::new("Japon").unwrap(),
            eur(dec!(7500)),
            Some(Month::new(2027, 10).unwrap()),
            eur(dec!(3921)),
        )
        .unwrap()
    }

    fn once(from: Endpoint, to: Endpoint, amount: Decimal) -> Transfer {
        Transfer::new(
            TransferId::generate(),
            from,
            to,
            eur(amount),
            eur(amount),
            None,
            Schedule::Once { date: day(11, 20) },
            Utc.with_ymd_and_hms(2026, 11, 20, 9, 0, 0).unwrap(),
        )
        .unwrap()
    }

    // Spec project-envelopes : « Reprendre le Japon en cours »
    #[test]
    fn initial_amount_starts_the_progress() {
        let progress = japon().progress(&[], &[], day(12, 1));
        assert_eq!(progress.gathered, eur(dec!(3921)));
        assert_eq!(progress.percent, dec!(52.3));
        assert_eq!(progress.remaining, eur(dec!(3579)));
        // 10 mois de décembre 2026 à octobre 2027.
        assert_eq!(progress.required_monthly, Some(eur(dec!(357.90))));
    }

    // Spec project-envelopes : « Alimenter le projet », « Argent confié à la conjointe »,
    // « Payer depuis l'enveloppe »
    #[test]
    fn envelope_and_flagged_movements_make_the_project_progress() {
        let project = japon();
        let envelope = Endpoint::Project(project.id());
        let ldds = Endpoint::Account(AccountId::generate());
        let wife = Endpoint::External(ExternalId::generate());
        let joint = Endpoint::External(ExternalId::generate());
        let transfers = [
            once(ldds, envelope, dec!(500)),
            once(ldds, wife, dec!(300)).with_project(Some(project.id())),
            once(envelope, joint, dec!(200)).with_project(Some(project.id())),
        ];
        let progress = project.progress(&transfers, &[], day(12, 1));
        assert_eq!(progress.envelope, eur(dec!(300)), "500 − 200");
        assert_eq!(progress.flagged, eur(dec!(500)), "300 + 200");
        assert_eq!(progress.gathered, eur(dec!(4721)), "3 921 + 500 + 300");

        let cash = Expense::new(
            ExpenseId::generate(),
            eur(dec!(150)),
            CategoryId::generate(),
            day(11, 25),
            None,
        )
        .unwrap()
        .with_project(Some(project.id()));
        let with_cash = project.progress(&transfers, &[cash], day(12, 1));
        assert_eq!(with_cash.gathered, eur(dec!(4871)));
    }

    // Spec project-envelopes : « Ryokan »
    #[test]
    fn planned_expenses_and_reminders() {
        let mut project = japon();
        let ryokan = PlannedExpense::new(
            PlannedId::generate(),
            Label::new("Ryokan").unwrap(),
            eur(dec!(1800)),
            Some(NaiveDate::from_ymd_opt(2027, 4, 1).unwrap()),
        )
        .unwrap();
        project.upsert_planned(ryokan.clone());
        assert_eq!(
            project.progress(&[], &[], day(12, 1)).planned_to_pay,
            eur(dec!(1800))
        );
        assert!(!ryokan.is_due(day(12, 1)));
        assert!(ryokan.is_due(NaiveDate::from_ymd_opt(2027, 4, 2).unwrap()));
        project.upsert_planned(ryokan.clone().with_done(true));
        assert_eq!(
            project.progress(&[], &[], day(12, 1)).planned_to_pay,
            Money::ZERO
        );
        assert!(project.remove_planned(ryokan.id()));
    }
}
