//! Projets-enveloppes (spec project-envelopes) : création, modification, archivage, dépenses
//! prévues, avancement et rappels.

use std::sync::Arc;

use chrono::NaiveDate;
use lc_domain::project::{PlannedExpense, Project, ProjectProgress};
use lc_domain::transfer::Endpoint;
use lc_domain::{Label, Money, Month, PlannedId, ProjectId};

use crate::ports::{BudgetRepository, Clock, PlanningRepository, TransferRepository};
use crate::{AppError, AppResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInput {
    pub name: String,
    pub target: Money,
    pub deadline: Option<Month>,
    /// Déjà réuni avant le suivi (zéro par défaut).
    pub initial: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedInput {
    pub label: String,
    pub amount: Money,
    pub remind_on: Option<NaiveDate>,
}

/// Un projet et son avancement à aujourd'hui.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectReport {
    pub project: Project,
    pub progress: ProjectProgress,
}

/// Dépense prévue dont la date de rappel est passée et qui n'est pas faite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reminder {
    pub project_id: ProjectId,
    pub project_name: Label,
    pub planned: PlannedExpense,
}

pub struct ProjectUseCases {
    planning: Arc<dyn PlanningRepository>,
    transfers: Arc<dyn TransferRepository>,
    budget: Arc<dyn BudgetRepository>,
    clock: Arc<dyn Clock>,
}

impl ProjectUseCases {
    pub fn new(
        planning: Arc<dyn PlanningRepository>,
        transfers: Arc<dyn TransferRepository>,
        budget: Arc<dyn BudgetRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            planning,
            transfers,
            budget,
            clock,
        }
    }

    pub fn projects(&self, include_archived: bool) -> AppResult<Vec<Project>> {
        let mut projects = self.planning.projects()?;
        projects.retain(|p| include_archived || !p.is_archived());
        Ok(projects)
    }

    fn project(&self, id: ProjectId) -> AppResult<Project> {
        self.planning
            .projects()?
            .into_iter()
            .find(|p| p.id() == id)
            .ok_or(AppError::NotFound("Projet"))
    }

    pub fn create_project(&self, input: ProjectInput) -> AppResult<ProjectId> {
        let project = Project::new(
            ProjectId::generate(),
            Label::new(&input.name)?,
            input.target,
            input.deadline,
            input.initial,
        )?;
        self.planning.save_project(&project)?;
        Ok(project.id())
    }

    pub fn update_project(&self, id: ProjectId, input: ProjectInput) -> AppResult<()> {
        let mut project = self.project(id)?;
        project.update(
            Label::new(&input.name)?,
            input.target,
            input.deadline,
            input.initial,
        )?;
        Ok(self.planning.save_project(&project)?)
    }

    pub fn set_archived(&self, id: ProjectId, archived: bool) -> AppResult<()> {
        let mut project = self.project(id)?;
        project.set_archived(archived);
        Ok(self.planning.save_project(&project)?)
    }

    /// Supprime un projet qu'aucun virement ni aucune dépense ne vise ; sinon, l'archiver.
    pub fn delete_project(&self, id: ProjectId) -> AppResult<()> {
        let side = Endpoint::Project(id);
        let used = self
            .transfers
            .transfers()?
            .iter()
            .any(|t| t.involves(side) || t.project() == Some(id))
            || self
                .budget
                .expenses()?
                .iter()
                .any(|e| e.project() == Some(id));
        if used {
            return Err(AppError::ProjectInUse);
        }
        if self.planning.delete_project(id)? {
            Ok(())
        } else {
            Err(AppError::NotFound("Projet"))
        }
    }

    /// Ajoute (`planned` absent) ou modifie une dépense prévue.
    pub fn save_planned(
        &self,
        project_id: ProjectId,
        planned: Option<PlannedId>,
        input: PlannedInput,
    ) -> AppResult<PlannedId> {
        let mut project = self.project(project_id)?;
        let done = planned
            .and_then(|id| project.planned().iter().find(|p| p.id() == id))
            .is_some_and(PlannedExpense::is_done);
        let expense = PlannedExpense::new(
            planned.unwrap_or_else(PlannedId::generate),
            Label::new(&input.label)?,
            input.amount,
            input.remind_on,
        )?
        .with_done(done);
        let id = expense.id();
        project.upsert_planned(expense);
        self.planning.save_project(&project)?;
        Ok(id)
    }

    pub fn set_planned_done(
        &self,
        project_id: ProjectId,
        planned: PlannedId,
        done: bool,
    ) -> AppResult<()> {
        let mut project = self.project(project_id)?;
        let expense = project
            .planned()
            .iter()
            .find(|p| p.id() == planned)
            .cloned()
            .ok_or(AppError::NotFound("Dépense prévue"))?;
        project.upsert_planned(expense.with_done(done));
        Ok(self.planning.save_project(&project)?)
    }

    pub fn delete_planned(&self, project_id: ProjectId, planned: PlannedId) -> AppResult<()> {
        let mut project = self.project(project_id)?;
        if !project.remove_planned(planned) {
            return Err(AppError::NotFound("Dépense prévue"));
        }
        Ok(self.planning.save_project(&project)?)
    }

    /// Avancement des projets actifs.
    pub fn report(&self) -> AppResult<Vec<ProjectReport>> {
        let (transfers, expenses, today) = (
            self.transfers.transfers()?,
            self.budget.expenses()?,
            self.clock.today(),
        );
        Ok(self
            .projects(false)?
            .into_iter()
            .map(|project| {
                let progress = project.progress(&transfers, &expenses, today);
                ProjectReport { project, progress }
            })
            .collect())
    }

    /// Montant des enveloppes des projets actifs : il sort du patrimoine disponible.
    pub fn assigned_total(&self) -> AppResult<Money> {
        Ok(self.report()?.iter().map(|r| r.progress.envelope).sum())
    }

    /// Rappels échus des projets actifs, du plus ancien au plus récent.
    pub fn reminders(&self) -> AppResult<Vec<Reminder>> {
        let today = self.clock.today();
        let mut reminders: Vec<Reminder> = self
            .projects(false)?
            .into_iter()
            .flat_map(|project| {
                project
                    .planned()
                    .iter()
                    .filter(|p| p.is_due(today))
                    .map(|planned| Reminder {
                        project_id: project.id(),
                        project_name: project.name().clone(),
                        planned: planned.clone(),
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        reminders.sort_by_key(|r| r.planned.remind_on());
        Ok(reminders)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::NewAccount;
    use crate::budget::ExpenseInput;
    use crate::testing::TestEnv;
    use crate::transfers::TransferInput;
    use chrono::Duration;
    use lc_domain::account::AccountType;
    use lc_domain::transfer::Schedule;
    use pollster::block_on;
    use rust_decimal_macros::dec;

    fn japon(env: &TestEnv) -> ProjectId {
        env.projects()
            .create_project(ProjectInput {
                name: "Japon".into(),
                target: Money::new(dec!(7500)),
                deadline: Some(Month::of(env.clock.today()).plus_months(10)),
                initial: Money::new(dec!(3921)),
            })
            .unwrap()
    }

    // Spec project-envelopes : « Alimenter le projet », « Argent confié à la conjointe »
    #[test]
    fn envelope_leaves_the_available_wealth_and_flagged_money_counts() {
        let env = TestEnv::new();
        let ldds = env
            .accounts()
            .create_account(NewAccount {
                name: "LDDS".into(),
                account_type: AccountType::Ldds,
                color: None,
            })
            .unwrap();
        env.accounts()
            .update_balance(ldds, Money::new(dec!(10000)))
            .unwrap();
        env.clock.advance(Duration::minutes(5));
        let project = japon(&env);
        let transfers = env.transfers();
        let wife = transfers
            .create_external_account("Compte de ma femme")
            .unwrap();
        let today = env.clock.today();
        for (to, amount, flag) in [
            (Endpoint::Project(project), dec!(500), None),
            (Endpoint::External(wife), dec!(300), Some(project)),
        ] {
            transfers
                .create_transfer(TransferInput {
                    from: Endpoint::Account(ldds),
                    to,
                    sent: Money::new(amount),
                    received: None,
                    label: None,
                    schedule: Schedule::Once { date: today },
                    project: flag,
                })
                .unwrap();
        }
        let budget = env.budget();
        budget.ensure_default_categories().unwrap();
        budget
            .add_expense(ExpenseInput {
                amount: Money::new(dec!(150)),
                category: budget.categories(false).unwrap()[0].id(),
                date: None,
                label: Some("Change en yens".into()),
                account: None,
                project: Some(project),
            })
            .unwrap();

        let value = block_on(env.accounts().valued_account(ldds))
            .unwrap()
            .1
            .value;
        assert_eq!(value, Money::new(dec!(9200)), "10 000 − 500 − 300");
        let report = env.projects().report().unwrap();
        assert_eq!(report[0].progress.envelope, Money::new(dec!(500)));
        assert_eq!(report[0].progress.gathered, Money::new(dec!(4871)));
        assert_eq!(
            env.projects().assigned_total().unwrap(),
            Money::new(dec!(500))
        );
        assert_eq!(
            env.projects().delete_project(project),
            Err(AppError::ProjectInUse)
        );
    }

    // Spec project-envelopes : « Ryokan »
    #[test]
    fn planned_expense_is_reminded_until_done() {
        let env = TestEnv::new();
        let project = japon(&env);
        let projects = env.projects();
        let remind_on = env.clock.today() + Duration::days(3);
        let ryokan = projects
            .save_planned(
                project,
                None,
                PlannedInput {
                    label: "Ryokan".into(),
                    amount: Money::new(dec!(1800)),
                    remind_on: Some(remind_on),
                },
            )
            .unwrap();
        assert!(projects.reminders().unwrap().is_empty());
        assert_eq!(
            projects.report().unwrap()[0].progress.planned_to_pay,
            Money::new(dec!(1800))
        );

        env.clock.set_date(remind_on);
        let reminders = projects.reminders().unwrap();
        assert_eq!(reminders.len(), 1);
        assert_eq!(reminders[0].planned.label().as_str(), "Ryokan");

        projects.set_planned_done(project, ryokan, true).unwrap();
        assert!(projects.reminders().unwrap().is_empty());
        assert_eq!(
            projects.report().unwrap()[0].progress.planned_to_pay,
            Money::ZERO
        );
    }

    #[test]
    fn transfers_to_an_archived_project_are_refused() {
        let env = TestEnv::new();
        let project = japon(&env);
        env.projects().set_archived(project, true).unwrap();
        let checking = env
            .accounts()
            .create_account(NewAccount {
                name: "Compte courant".into(),
                account_type: AccountType::Checking,
                color: None,
            })
            .unwrap();
        let refused = env.transfers().create_transfer(TransferInput {
            from: Endpoint::Account(checking),
            to: Endpoint::Project(project),
            sent: Money::new(dec!(10)),
            received: None,
            label: None,
            schedule: Schedule::Once {
                date: env.clock.today(),
            },
            project: None,
        });
        assert_eq!(refused, Err(AppError::NotFound("Projet")));
    }
}
