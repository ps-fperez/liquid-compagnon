use chrono::{DateTime, NaiveDate, Utc};

use crate::{AccountId, CategoryId, DomainError, ExpenseId, Label, Money, Month, ProjectId};

/// Dépense ponctuelle, rattachée à une catégorie et à une date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expense {
    id: ExpenseId,
    amount: Money,
    category: CategoryId,
    date: NaiveDate,
    label: Option<Label>,
    /// Compte courant débité, le cas échéant.
    account: Option<AccountId>,
    /// Instant de la saisie (absent pour les dépenses antérieures à son introduction).
    recorded_at: Option<DateTime<Utc>>,
    /// Projet que la dépense fait avancer (fléchage), le cas échéant.
    project: Option<ProjectId>,
}

impl Expense {
    pub fn new(
        id: ExpenseId,
        amount: Money,
        category: CategoryId,
        date: NaiveDate,
        label: Option<Label>,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            amount: amount.validate_entry()?,
            category,
            date,
            label,
            account: None,
            recorded_at: None,
            project: None,
        })
    }

    /// Rattache la dépense à un compte courant (ou à aucun compte).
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

    /// Flèche la dépense vers un projet (ou aucun).
    pub fn with_project(mut self, project: Option<ProjectId>) -> Self {
        self.project = project;
        self
    }

    pub fn project(&self) -> Option<ProjectId> {
        self.project
    }

    pub fn id(&self) -> ExpenseId {
        self.id
    }

    pub fn amount(&self) -> Money {
        self.amount
    }

    pub fn category(&self) -> CategoryId {
        self.category
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn label(&self) -> Option<&Label> {
        self.label.as_ref()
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
    fn quick_expense_without_label() {
        let groceries = CategoryId::generate();
        let date = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();

        let expense = Expense::new(
            ExpenseId::generate(),
            Money::new(dec!(42.50)),
            groceries,
            date,
            None,
        )
        .unwrap();

        assert_eq!(expense.amount(), Money::new(dec!(42.5)));
        assert_eq!(expense.category(), groceries);
        assert_eq!(expense.month(), Month::new(2026, 10).unwrap());
        assert!(expense.label().is_none());
    }

    #[test]
    fn rejects_non_positive_amount() {
        let result = Expense::new(
            ExpenseId::generate(),
            Money::ZERO,
            CategoryId::generate(),
            NaiveDate::from_ymd_opt(2026, 10, 20).unwrap(),
            None,
        );
        assert_eq!(result, Err(DomainError::NonPositiveAmount));
    }
}
