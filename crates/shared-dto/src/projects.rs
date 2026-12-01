use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Dépense prévue d'un projet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedDto {
    pub id: String,
    pub label: String,
    pub amount: Decimal,
    pub remind_on: Option<NaiveDate>,
    pub done: bool,
}

/// Projet et son avancement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDto {
    pub id: String,
    pub name: String,
    pub target: Decimal,
    /// `AAAA-MM`
    pub deadline: Option<String>,
    /// Déjà réuni avant le suivi.
    pub initial: Decimal,
    pub planned: Vec<PlannedDto>,
    /// Argent mis de côté dans l'enveloppe (hors patrimoine disponible).
    pub envelope: Decimal,
    /// Virements et sorties fléchés vers le projet.
    pub flagged: Decimal,
    pub gathered: Decimal,
    pub remaining: Decimal,
    pub planned_to_pay: Decimal,
    pub percent: Decimal,
    pub required_monthly: Option<Decimal>,
}

/// Création (`id` absent) ou modification d'un projet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectInput {
    pub id: Option<String>,
    pub name: String,
    pub target: Decimal,
    pub deadline: Option<String>,
    pub initial: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectArchiveInput {
    pub id: String,
    pub archived: bool,
}

/// Ajout (`id` absent) ou modification d'une dépense prévue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedInput {
    pub project_id: String,
    pub id: Option<String>,
    pub label: String,
    pub amount: Decimal,
    pub remind_on: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedRefInput {
    pub project_id: String,
    pub id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedDoneInput {
    pub project_id: String,
    pub id: String,
    pub done: bool,
}

/// Dépense prévue à rappeler (date de rappel passée, pas encore faite).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderDto {
    pub project_id: String,
    pub project_name: String,
    pub planned_id: String,
    pub label: String,
    pub amount: Decimal,
    pub remind_on: Option<NaiveDate>,
}
