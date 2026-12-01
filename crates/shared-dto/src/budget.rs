use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BudgetSummaryDto {
    /// `AAAA-MM`
    pub month: String,
    pub salary: Decimal,
    /// Aucune entrée Salaire pour ce mois : salaire du dernier mois saisi.
    #[serde(default)]
    pub salary_estimated: bool,
    pub one_off_incomes: Decimal,
    pub total_income: Decimal,
    pub fixed_charges: Decimal,
    pub expenses: Decimal,
    pub average_expenses: Decimal,
    /// Virements du mois vers des comptes hors patrimoine.
    pub external_out: Decimal,
    /// Virements du mois reçus de comptes hors patrimoine.
    pub external_in: Decimal,
    pub savings_capacity: Decimal,
    pub allowance: AllowanceDto,
    /// Trois catégories les plus dépensées du mois.
    pub top_categories: Vec<CategoryAmountDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaceDto {
    OnTrack,
    Fast,
    Exceeded,
}

/// Reste à dépenser d'un mois : composantes de l'enveloppe, reste, rythme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllowanceDto {
    pub income: Decimal,
    pub external_in: Decimal,
    pub repatriated: Decimal,
    pub fixed_charges: Decimal,
    pub scheduled_savings: Decimal,
    pub external_out: Decimal,
    pub spent: Decimal,
    pub envelope: Decimal,
    pub remaining: Decimal,
    /// Jour du mois pour le mois en cours, absent pour un autre mois.
    pub today: Option<u32>,
    pub days_in_month: u32,
    pub days_left: u32,
    pub per_day: Option<Decimal>,
    pub daily_spending: Option<Decimal>,
    pub projected_end: Option<Decimal>,
    pub pace: PaceDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryAmountDto {
    pub id: String,
    pub name: String,
    pub amount: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryDto {
    pub id: String,
    pub name: String,
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalaryDto {
    pub id: String,
    /// `AAAA-MM`
    pub effective_from: String,
    pub net_amount: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneOffIncomeDto {
    pub id: String,
    pub label: String,
    pub amount: Decimal,
    pub date: NaiveDate,
    /// Compte courant crédité.
    #[serde(default)]
    pub account_id: Option<String>,
    #[serde(default)]
    pub kind: IncomeKindDto,
    /// Mois d'attribution `AAAA-MM` (toujours présent pour un salaire).
    #[serde(default)]
    pub period: Option<String>,
}

/// Type d'une entrée d'argent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncomeKindDto {
    Salary,
    Bonus,
    Refund,
    #[default]
    Other,
}

impl IncomeKindDto {
    pub const ALL: [IncomeKindDto; 4] = [
        IncomeKindDto::Salary,
        IncomeKindDto::Bonus,
        IncomeKindDto::Refund,
        IncomeKindDto::Other,
    ];

    pub const fn label(&self) -> &'static str {
        match self {
            IncomeKindDto::Salary => "Salaire",
            IncomeKindDto::Bonus => "Prime",
            IncomeKindDto::Refund => "Remboursement",
            IncomeKindDto::Other => "Autre",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeriodicityDto {
    Monthly,
    Quarterly,
    Yearly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChargeDto {
    pub id: String,
    pub label: String,
    pub amount: Decimal,
    pub monthly_equivalent: Decimal,
    pub category_id: String,
    pub periodicity: PeriodicityDto,
    pub start: String,
    pub end: Option<String>,
    /// Compte courant prélevé et jour du prélèvement.
    pub debit_account_id: Option<String>,
    pub debit_day: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpenseDto {
    pub id: String,
    pub amount: Decimal,
    pub category_id: String,
    pub date: NaiveDate,
    pub label: Option<String>,
    /// Compte courant débité.
    #[serde(default)]
    pub account_id: Option<String>,
    /// Projet que la dépense fait avancer.
    #[serde(default)]
    pub project_id: Option<String>,
}

/// Libellé déjà utilisé, proposé à la saisie d'une dépense avec sa dernière catégorie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelSuggestionDto {
    pub label: String,
    pub category_id: String,
    pub uses: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpenseListDto {
    pub month: String,
    pub category_id: Option<String>,
    pub items: Vec<ExpenseDto>,
    pub total: Decimal,
}

// --- Saisies ------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonthInput {
    /// Mois courant si absent.
    pub month: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpenseFilterInput {
    pub month: String,
    pub category_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryNameInput {
    /// Absent pour une création.
    pub category_id: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SalaryInput {
    /// Absent pour une création.
    pub id: Option<String>,
    pub effective_from: String,
    pub net_amount: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneOffIncomeInput {
    pub id: Option<String>,
    pub label: String,
    pub amount: Decimal,
    pub date: NaiveDate,
    /// Compte courant crédité, le cas échéant.
    #[serde(default)]
    pub account_id: Option<String>,
    #[serde(default)]
    pub kind: IncomeKindDto,
    /// Mois d'attribution `AAAA-MM` d'un salaire (le mois de la date par défaut).
    #[serde(default)]
    pub period: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChargeInput {
    pub id: Option<String>,
    pub label: String,
    pub amount: Decimal,
    pub category_id: String,
    pub periodicity: PeriodicityDto,
    pub start: String,
    pub end: Option<String>,
    /// Compte courant prélevé (avec `debit_day`), le cas échéant.
    #[serde(default)]
    pub debit_account_id: Option<String>,
    #[serde(default)]
    pub debit_day: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpenseInput {
    /// Absent pour une création.
    pub id: Option<String>,
    pub amount: Decimal,
    pub category_id: String,
    /// Aujourd'hui si absent.
    pub date: Option<NaiveDate>,
    pub label: Option<String>,
    /// Compte courant débité, le cas échéant.
    #[serde(default)]
    pub account_id: Option<String>,
    /// Projet que la dépense fait avancer (fléchage).
    #[serde(default)]
    pub project_id: Option<String>,
}

/// Référence à un élément à supprimer, archiver… (identifiant UUID).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdInput {
    pub id: String,
}
