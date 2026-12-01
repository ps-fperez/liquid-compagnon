use chrono::{DateTime, NaiveDate, Utc};

use crate::{AccountId, DomainError, IncomeId, Label, Money, Month, SalaryId};

/// Salaire net mensuel (net à payer) applicable à partir d'un mois donné.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalaryEntry {
    id: SalaryId,
    effective_from: Month,
    net_amount: Money,
}

impl SalaryEntry {
    pub fn new(
        id: SalaryId,
        effective_from: Month,
        net_amount: Money,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            effective_from,
            net_amount: net_amount.validate_entry()?,
        })
    }

    pub fn id(&self) -> SalaryId {
        self.id
    }

    pub fn effective_from(&self) -> Month {
        self.effective_from
    }

    pub fn net_amount(&self) -> Money {
        self.net_amount
    }
}

/// Type d'une entrée d'argent sur un compte courant.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum IncomeKind {
    /// Salaire, attribué à un mois (pas forcément celui de son versement).
    Salary,
    Bonus,
    Refund,
    #[default]
    Other,
}

/// Entrée d'argent (salaire, prime, remboursement…), comptée dans son mois d'attribution ou, à
/// défaut, dans le mois de sa date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OneOffIncome {
    id: IncomeId,
    label: Label,
    amount: Money,
    date: NaiveDate,
    /// Compte courant crédité, le cas échéant.
    account: Option<AccountId>,
    /// Instant de la saisie (absent pour les revenus antérieurs à son introduction).
    recorded_at: Option<DateTime<Utc>>,
    kind: IncomeKind,
    /// Mois budgétaire auquel l'entrée est attribuée (toujours présent pour un salaire).
    period: Option<Month>,
}

impl OneOffIncome {
    pub fn new(
        id: IncomeId,
        label: Label,
        amount: Money,
        date: NaiveDate,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            label,
            amount: amount.validate_entry()?,
            date,
            account: None,
            recorded_at: None,
            kind: IncomeKind::Other,
            period: None,
        })
    }

    /// Type de l'entrée et mois d'attribution ; un salaire sans mois est attribué au mois de sa date.
    pub fn with_kind(mut self, kind: IncomeKind, period: Option<Month>) -> Self {
        self.kind = kind;
        self.period = match (kind, period) {
            (IncomeKind::Salary, None) => Some(Month::of(self.date)),
            (_, period) => period,
        };
        self
    }

    pub fn kind(&self) -> IncomeKind {
        self.kind
    }

    pub fn period(&self) -> Option<Month> {
        self.period
    }

    /// Mois où l'entrée compte dans le budget : son mois d'attribution, sinon celui de sa date.
    pub fn budget_month(&self) -> Month {
        self.period.unwrap_or_else(|| self.month())
    }

    pub fn is_salary(&self) -> bool {
        self.kind == IncomeKind::Salary
    }

    /// Rattache le revenu à un compte courant (ou à aucun compte).
    pub fn linked_to(mut self, account: Option<AccountId>) -> Self {
        self.account = account;
        self
    }

    pub fn recorded(mut self, at: Option<DateTime<Utc>>) -> Self {
        self.recorded_at = at;
        self
    }

    pub fn account(&self) -> Option<AccountId> {
        self.account
    }

    pub fn recorded_at(&self) -> Option<DateTime<Utc>> {
        self.recorded_at
    }

    pub fn id(&self) -> IncomeId {
        self.id
    }

    pub fn label(&self) -> &Label {
        &self.label
    }

    pub fn amount(&self) -> Money {
        self.amount
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn month(&self) -> Month {
        Month::of(self.date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn salary_must_be_positive() {
        let result = SalaryEntry::new(
            SalaryId::generate(),
            Month::new(2026, 1).unwrap(),
            Money::new(dec!(-100)),
        );
        assert_eq!(result, Err(DomainError::NonPositiveAmount));
    }

    #[test]
    fn salary_keeps_effective_month_and_amount() {
        let salary = SalaryEntry::new(
            SalaryId::generate(),
            Month::new(2026, 1).unwrap(),
            Money::new(dec!(3200.00)),
        )
        .unwrap();
        assert_eq!(salary.effective_from(), Month::new(2026, 1).unwrap());
        assert_eq!(salary.net_amount(), Money::new(dec!(3200)));
    }

    #[test]
    fn one_off_income_belongs_to_its_month() {
        let bonus = OneOffIncome::new(
            IncomeId::generate(),
            Label::new("Prime de fin d'année").unwrap(),
            Money::new(dec!(1500)),
            NaiveDate::from_ymd_opt(2026, 12, 15).unwrap(),
        )
        .unwrap();
        assert_eq!(bonus.month(), Month::new(2026, 12).unwrap());
    }

    // Spec checking-register : « Salaire d'octobre versé le 29 septembre »
    #[test]
    fn salary_counts_in_its_attributed_month() {
        let salary = OneOffIncome::new(
            IncomeId::generate(),
            Label::new("Salaire").unwrap(),
            Money::new(dec!(3412.50)),
            NaiveDate::from_ymd_opt(2026, 9, 29).unwrap(),
        )
        .unwrap()
        .with_kind(IncomeKind::Salary, Some(Month::new(2026, 10).unwrap()));
        assert_eq!(salary.month(), Month::new(2026, 9).unwrap());
        assert_eq!(salary.budget_month(), Month::new(2026, 10).unwrap());
        let unattributed = OneOffIncome::new(
            IncomeId::generate(),
            Label::new("Salaire").unwrap(),
            Money::new(dec!(10)),
            NaiveDate::from_ymd_opt(2026, 9, 29).unwrap(),
        )
        .unwrap()
        .with_kind(IncomeKind::Salary, None);
        assert_eq!(unattributed.period(), Some(Month::new(2026, 9).unwrap()));
    }

    #[test]
    fn one_off_income_rejects_sub_cent_amounts() {
        let result = OneOffIncome::new(
            IncomeId::generate(),
            Label::new("Remboursement").unwrap(),
            Money::new(dec!(12.345)),
            NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
        );
        assert_eq!(result, Err(DomainError::TooManyDecimals));
    }
}
